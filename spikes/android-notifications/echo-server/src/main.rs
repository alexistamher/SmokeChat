//! Server desechable para medir la entrega de notificaciones en Android.
//!
//! Genera mensajes a intervalos aleatorios para cada dispositivo, también mientras está
//! desconectado, y los reenvía al reconectar hasta recibir su confirmación. El retraso va
//! desde que se crea el mensaje hasta que llega la confirmación, siempre con el reloj de
//! esta máquina, así que incluye el viaje de vuelta.

use std::{
    collections::HashMap,
    env,
    fs::{File, OpenOptions},
    io::Write,
    sync::{Arc, Mutex},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use actix_web::{App, HttpRequest, HttpResponse, HttpServer, http::header, web};
use actix_ws::Message;
use rand::Rng;
use serde::{Deserialize, Serialize};
use tokio::sync::mpsc;

#[derive(Serialize)]
#[serde(tag = "t", rename_all = "lowercase")]
enum ToClient {
    Msg { run: u64, seq: u64 },
    Hb { interval_s: u64 },
}

#[derive(Deserialize)]
#[serde(tag = "t", rename_all = "lowercase")]
enum FromClient {
    Ack {
        run: u64,
        seq: u64,
        battery: i32,
        charging: bool,
        idle: bool,
    },
    Hb {
        battery: i32,
        charging: bool,
        idle: bool,
    },
}

struct Sent {
    created_ms: u64,
    latency_ms: Option<u64>,
}

struct Device {
    run: u64,
    started_ms: u64,
    sent: Vec<Sent>,
    connection: Option<(u64, mpsc::UnboundedSender<ToClient>)>,
    connects: u32,
    battery_first: Option<i32>,
    battery_last: Option<i32>,
    charged: bool,
    idle_samples: u32,
    samples: u32,
}

impl Device {
    fn new(run: u64) -> Self {
        Self {
            run,
            started_ms: now_ms(),
            sent: Vec::new(),
            connection: None,
            connects: 0,
            battery_first: None,
            battery_last: None,
            charged: false,
            idle_samples: 0,
            samples: 0,
        }
    }

    fn sample(&mut self, battery: i32, charging: bool, idle: bool) {
        self.battery_first.get_or_insert(battery);
        self.battery_last = Some(battery);
        self.charged |= charging;
        self.samples += 1;
        self.idle_samples += u32::from(idle);
    }

    /// Guarda la confirmación. Devuelve el retraso solo la primera vez.
    fn ack(&mut self, run: u64, seq: u64, at_ms: u64) -> Option<u64> {
        if run != self.run {
            return None;
        }
        let sent = self.sent.get_mut(seq.checked_sub(1)? as usize)?;
        if sent.latency_ms.is_some() {
            return None;
        }
        let latency = at_ms.saturating_sub(sent.created_ms);
        sent.latency_ms = Some(latency);
        Some(latency)
    }

    fn report(&self, name: &str, at_ms: u64) -> String {
        // Lo pendiente cuenta con su antigüedad actual, para que una caída no mejore el resultado.
        let mut delays: Vec<u64> = self
            .sent
            .iter()
            .map(|s| s.latency_ms.unwrap_or(at_ms.saturating_sub(s.created_ms)))
            .collect();
        delays.sort_unstable();
        let acked = self.sent.iter().filter(|s| s.latency_ms.is_some()).count();
        let secs = |v: Option<u64>| v.map_or("-".into(), |v| format!("{:.1} s", v as f64 / 1000.0));
        let level = |v: Option<i32>| v.map_or("-".into(), |v| format!("{v} %"));
        format!(
            "{name}\n  duración:        {:.1} h\n  confirmados:     {acked} de {}\n  retraso p50:     {}\n  retraso p95:     {}\n  retraso máximo:  {}\n  conexiones:      {}\n  conectado ahora: {}\n  batería:         {} -> {}{}\n  muestras en Doze: {} de {}\n",
            at_ms.saturating_sub(self.started_ms) as f64 / 3_600_000.0,
            self.sent.len(),
            secs(percentile(&delays, 50)),
            secs(percentile(&delays, 95)),
            secs(delays.last().copied()),
            self.connects,
            if self.connection.is_some() { "sí" } else { "no" },
            level(self.battery_first),
            level(self.battery_last),
            if self.charged { "  (¡estuvo cargando, no es válido!)" } else { "" },
            self.idle_samples,
            self.samples,
        )
    }
}

/// Percentil por rango más cercano sobre una lista ordenada.
fn percentile(sorted: &[u64], p: usize) -> Option<u64> {
    let rank = (sorted.len() * p).div_ceil(100);
    sorted.get(rank.checked_sub(1)?).copied()
}

struct Config {
    token: String,
    gap_s: (u64, u64),
    heartbeat_s: u64,
}

struct Shared {
    config: Config,
    devices: Mutex<HashMap<String, Device>>,
    log: Mutex<File>,
}

impl Shared {
    fn log(&self, device: &str, event: &str, detail: &str) {
        let line = format!("{},{device},{event},{detail}\n", now_ms());
        if let Err(e) = self.log.lock().unwrap().write_all(line.as_bytes()) {
            eprintln!("no se pudo escribir el registro: {e}");
        }
        print!("{line}");
    }

    fn authorized(&self, req: &HttpRequest) -> bool {
        req.headers()
            .get(header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.strip_prefix("Bearer "))
            == Some(self.config.token.as_str())
    }
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("reloj anterior a 1970")
        .as_millis() as u64
}

fn valid_name(name: &str) -> bool {
    (1..=32).contains(&name.len())
        && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// Crea mensajes para un dispositivo mientras siga siendo la misma ejecución.
async fn generate(shared: Arc<Shared>, name: String, run: u64) {
    loop {
        let (min, max) = shared.config.gap_s;
        let gap = rand::rng().random_range(min..=max);
        tokio::time::sleep(Duration::from_secs(gap)).await;
        let seq = {
            let mut devices = shared.devices.lock().unwrap();
            let Some(device) = devices.get_mut(&name).filter(|d| d.run == run) else {
                return;
            };
            device.sent.push(Sent { created_ms: now_ms(), latency_ms: None });
            let seq = device.sent.len() as u64;
            if let Some((_, tx)) = &device.connection {
                let _ = tx.send(ToClient::Msg { run, seq });
            }
            seq
        };
        shared.log(&name, "created", &seq.to_string());
    }
}

async fn ws(
    req: HttpRequest,
    body: web::Payload,
    path: web::Path<String>,
    shared: web::Data<Arc<Shared>>,
) -> actix_web::Result<HttpResponse> {
    if !shared.authorized(&req) {
        return Ok(HttpResponse::Unauthorized().finish());
    }
    let name = path.into_inner();
    if !valid_name(&name) {
        return Ok(HttpResponse::BadRequest().body("nombre no válido"));
    }
    let (response, mut session, mut stream) = actix_ws::handle(&req, body)?;
    let shared = shared.get_ref().clone();
    let (tx, mut rx) = mpsc::unbounded_channel();
    let connection_id: u64 = rand::rng().random();

    let new_run = {
        let mut devices = shared.devices.lock().unwrap();
        let is_new = !devices.contains_key(&name);
        let device = devices.entry(name.clone()).or_insert_with(|| Device::new(now_ms()));
        device.connects += 1;
        for (i, _) in device.sent.iter().enumerate().filter(|(_, s)| s.latency_ms.is_none()) {
            let _ = tx.send(ToClient::Msg { run: device.run, seq: i as u64 + 1 });
        }
        // Sustituir el canal cierra la conexión anterior, si seguía abierta.
        device.connection = Some((connection_id, tx));
        is_new.then_some(device.run)
    };
    if let Some(run) = new_run {
        actix_web::rt::spawn(generate(shared.clone(), name.clone(), run));
    }
    shared.log(&name, "connected", "");

    actix_web::rt::spawn(async move {
        let heartbeat = shared.config.heartbeat_s;
        let mut ticker = tokio::time::interval(Duration::from_secs(heartbeat));
        let mut last_seen = tokio::time::Instant::now();
        let reason = loop {
            let outgoing = tokio::select! {
                _ = ticker.tick() => {
                    if last_seen.elapsed() > Duration::from_secs(heartbeat * 2 + 10) {
                        break "timeout";
                    }
                    ToClient::Hb { interval_s: heartbeat }
                }
                message = rx.recv() => match message {
                    Some(message) => message,
                    None => break "replaced",
                },
                incoming = stream.recv() => {
                    last_seen = tokio::time::Instant::now();
                    match incoming {
                        Some(Ok(Message::Text(text))) => {
                            handle_text(&shared, &name, &text);
                            continue;
                        }
                        Some(Ok(Message::Ping(bytes))) => {
                            if session.pong(&bytes).await.is_err() { break "send_failed"; }
                            continue;
                        }
                        Some(Ok(Message::Close(_))) | None => break "closed",
                        Some(Ok(_)) => continue,
                        Some(Err(_)) => break "error",
                    }
                }
            };
            let json = serde_json::to_string(&outgoing).expect("mensaje serializable");
            if session.text(json).await.is_err() {
                break "send_failed";
            }
        };
        if let Some(device) = shared.devices.lock().unwrap().get_mut(&name)
            && device.connection.as_ref().is_some_and(|(id, _)| *id == connection_id)
        {
            device.connection = None;
        }
        shared.log(&name, "disconnected", reason);
        let _ = session.close(None).await;
    });
    Ok(response)
}

fn handle_text(shared: &Shared, name: &str, text: &str) {
    let message = match serde_json::from_str::<FromClient>(text) {
        Ok(message) => message,
        Err(_) => return shared.log(name, "invalid", ""),
    };
    let (event, detail) = {
        let mut devices = shared.devices.lock().unwrap();
        let Some(device) = devices.get_mut(name) else { return };
        match message {
            FromClient::Ack { run, seq, battery, charging, idle } => {
                device.sample(battery, charging, idle);
                let Some(latency) = device.ack(run, seq, now_ms()) else { return };
                ("ack", format!("{seq},{latency},{battery},{charging},{idle}"))
            }
            FromClient::Hb { battery, charging, idle } => {
                device.sample(battery, charging, idle);
                ("heartbeat", format!("{battery},{charging},{idle}"))
            }
        }
    };
    shared.log(name, event, &detail);
}

async fn report(req: HttpRequest, shared: web::Data<Arc<Shared>>) -> HttpResponse {
    if !shared.authorized(&req) {
        return HttpResponse::Unauthorized().finish();
    }
    let devices = shared.devices.lock().unwrap();
    let mut names: Vec<_> = devices.keys().collect();
    names.sort();
    let body: Vec<_> = names.iter().map(|n| devices[*n].report(n, now_ms())).collect();
    HttpResponse::Ok()
        .content_type("text/plain; charset=utf-8")
        .body(if body.is_empty() { "Ningún dispositivo todavía\n".into() } else { body.join("\n") })
}

/// Empieza una medición nueva. El móvil se reconecta solo.
async fn reset(
    req: HttpRequest,
    path: web::Path<String>,
    shared: web::Data<Arc<Shared>>,
) -> HttpResponse {
    if !shared.authorized(&req) {
        return HttpResponse::Unauthorized().finish();
    }
    let name = path.into_inner();
    if shared.devices.lock().unwrap().remove(&name).is_none() {
        return HttpResponse::NotFound().finish();
    }
    shared.log(&name, "reset", "");
    HttpResponse::Ok().body("Medición reiniciada\n")
}

fn env_u64(key: &str, default: u64) -> u64 {
    env::var(key).map_or(default, |v| {
        v.parse().unwrap_or_else(|_| panic!("{key} debe ser un número"))
    })
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let token = env::var("SPIKE_TOKEN").unwrap_or_default();
    assert!(token.len() >= 16, "SPIKE_TOKEN debe tener al menos 16 caracteres");
    let config = Config {
        token,
        gap_s: (env_u64("GAP_MIN_S", 60), env_u64("GAP_MAX_S", 900)),
        heartbeat_s: env_u64("HEARTBEAT_S", 240),
    };
    assert!(config.gap_s.0 <= config.gap_s.1, "GAP_MIN_S no puede superar GAP_MAX_S");
    assert!(config.heartbeat_s > 0, "HEARTBEAT_S debe ser mayor que 0");
    let bind = env::var("BIND").unwrap_or_else(|_| "0.0.0.0:8080".into());
    let log_path = env::var("LOG_FILE").unwrap_or_else(|_| "events.csv".into());
    let log = OpenOptions::new().create(true).append(true).open(&log_path)?;
    println!("Escuchando en {bind}; registro en {log_path}");

    let shared = Arc::new(Shared {
        config,
        devices: Mutex::new(HashMap::new()),
        log: Mutex::new(log),
    });
    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(shared.clone()))
            .route("/ws/{device}", web::get().to(ws))
            .route("/report", web::get().to(report))
            .route("/reset/{device}", web::post().to(reset))
    })
    .workers(1)
    .bind(bind)?
    .run()
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percentile_uses_nearest_rank() {
        let values: Vec<u64> = (1..=20).collect();
        assert_eq!(percentile(&values, 50), Some(10));
        assert_eq!(percentile(&values, 95), Some(19));
        assert_eq!(percentile(&[7], 95), Some(7));
        assert_eq!(percentile(&[], 95), None);
    }

    #[test]
    fn ack_counts_once_and_only_for_its_run() {
        let mut device = Device::new(1);
        device.sent.push(Sent { created_ms: 1_000, latency_ms: None });
        assert_eq!(device.ack(2, 1, 1_500), None);
        assert_eq!(device.ack(1, 0, 1_500), None);
        assert_eq!(device.ack(1, 2, 1_500), None);
        assert_eq!(device.ack(1, 1, 1_500), Some(500));
        assert_eq!(device.ack(1, 1, 9_000), None);
    }

    #[test]
    fn pending_messages_count_towards_the_maximum_delay() {
        let mut device = Device::new(1);
        device.sent.push(Sent { created_ms: 0, latency_ms: Some(100) });
        device.sent.push(Sent { created_ms: 0, latency_ms: None });
        let report = device.report("x", 60_000);
        assert!(report.contains("1 de 2"));
        assert!(report.contains("retraso máximo:  60.0 s"));
    }
}
