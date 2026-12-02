//! API HTTP y WebSocket de SmokeChat.
//!
//! Esqueleto: todavía no hay base de datos ni sesiones, así que el WebSocket **no autentica** y
//! solo admite el saludo y el latido. Por eso escucha en local por defecto.

mod protocol;
mod ws;

use std::{env, time::Duration};

use actix_web::{App, HttpResponse, HttpServer, web};
use prost::Message;
use smokechat_core::{LIMITS, MAX_PROTOCOL_VERSION, MIN_PROTOCOL_VERSION, proto};
use uuid::Uuid;

pub struct Config {
    pub name: String,
    pub heartbeat: Duration,
    /// Plazo para recibir `Hello` tras abrir el WebSocket.
    pub hello_timeout: Duration,
    /// Provisional: cambia en cada arranque hasta que se guarde en `server_state`.
    pub epoch: Uuid,
}

async fn healthz() -> HttpResponse {
    HttpResponse::Ok().body("ok")
}

async fn server_info(config: web::Data<Config>) -> HttpResponse {
    let info = proto::ServerInfo {
        name: config.name.clone(),
        min_protocol_version: MIN_PROTOCOL_VERSION,
        max_protocol_version: MAX_PROTOCOL_VERSION,
        limits: Some(LIMITS),
    };
    HttpResponse::Ok().content_type("application/x-protobuf").body(info.encode_to_vec())
}

fn routes(app: &mut web::ServiceConfig) {
    app.route("/healthz", web::get().to(healthz))
        .route("/v1/server", web::get().to(server_info))
        .route("/v1/ws", web::get().to(ws::open));
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .init();
    let bind = env::var("BIND").unwrap_or_else(|_| "127.0.0.1:8080".into());
    let config = web::Data::new(Config {
        name: env::var("SERVER_NAME").unwrap_or_else(|_| "SmokeChat".into()),
        heartbeat: Duration::from_secs(240),
        hello_timeout: Duration::from_secs(10),
        epoch: Uuid::new_v4(),
    });
    tracing::info!(%bind, "escuchando");
    HttpServer::new(move || App::new().app_data(config.clone()).configure(routes))
        .bind(bind)?
        .run()
        .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use actix_web::{body::to_bytes, test};

    #[actix_web::test]
    async fn server_info_is_protobuf() {
        let config = web::Data::new(Config {
            name: "Prueba".into(),
            heartbeat: Duration::from_secs(240),
            hello_timeout: Duration::from_secs(10),
            epoch: Uuid::nil(),
        });
        let app = test::init_service(App::new().app_data(config).configure(routes)).await;
        let request = test::TestRequest::get().uri("/v1/server").to_request();
        let response = test::call_service(&app, request).await;
        assert_eq!(response.headers().get("content-type").unwrap(), "application/x-protobuf");
        let body = to_bytes(response.into_body()).await.unwrap();
        let info = proto::ServerInfo::decode(body).unwrap();
        assert_eq!(info.name, "Prueba");
        assert_eq!(info.limits, Some(LIMITS));
    }
}
