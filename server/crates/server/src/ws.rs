//! Transporte WebSocket: límites, plazos y conversión entre bytes y tramas.

use actix_web::{HttpRequest, HttpResponse, web};
use actix_ws::{AggregatedMessage, AggregatedMessageStream, CloseCode, Session};
use prost::Message;
use smokechat_core::{
    LIMITS,
    proto::{ClientFrame, ErrorCode},
};
use tokio::time::{Instant, timeout_at};

use crate::{
    Config,
    protocol::{Connection, fail},
};

/// Un sobre del tamaño máximo más los demás campos de su trama.
const MAX_FRAME_BYTES: usize = LIMITS.max_envelope_bytes as usize + 16 * 1024;

pub async fn open(
    request: HttpRequest,
    body: web::Payload,
    config: web::Data<Config>,
) -> actix_web::Result<HttpResponse> {
    let (response, session, stream) = actix_ws::handle(&request, body)?;
    let stream = stream
        .max_frame_size(MAX_FRAME_BYTES)
        .aggregate_continuations()
        .max_continuation_size(MAX_FRAME_BYTES);
    actix_web::rt::spawn(async move {
        let mut session = session;
        let code = serve(&mut session, stream, &config).await;
        tracing::debug!(?code, "conexión cerrada");
        // Si el otro lado ya se fue, no hay nada que cerrar.
        let _ = session.close(code.map(Into::into)).await;
    });
    Ok(response)
}

/// Atiende la conexión hasta que termina y devuelve el código de cierre, si procede.
async fn serve(
    session: &mut Session,
    mut stream: AggregatedMessageStream,
    config: &Config,
) -> Option<CloseCode> {
    let mut connection = Connection::default();
    let mut deadline = Instant::now() + config.hello_timeout;
    loop {
        let Ok(message) = timeout_at(deadline, stream.recv()).await else {
            return Some(CloseCode::Policy);
        };
        let reply = match message {
            Some(Ok(AggregatedMessage::Binary(bytes))) => match ClientFrame::decode(bytes) {
                Ok(frame) => connection.handle(frame, config),
                Err(_) => fail(0, ErrorCode::Invalid, true),
            },
            Some(Ok(AggregatedMessage::Ping(bytes))) => {
                if session.pong(&bytes).await.is_err() {
                    return None;
                }
                extend(&mut deadline, &connection, config);
                continue;
            }
            Some(Ok(AggregatedMessage::Pong(_))) => {
                extend(&mut deadline, &connection, config);
                continue;
            }
            Some(Ok(AggregatedMessage::Text(_))) => return Some(CloseCode::Unsupported),
            Some(Ok(AggregatedMessage::Close(_))) | None => return None,
            // Incluye las tramas que superan el tamaño máximo.
            Some(Err(_)) => return Some(CloseCode::Protocol),
        };
        for frame in reply.frames {
            if session.binary(frame.encode_to_vec()).await.is_err() {
                return None;
            }
        }
        if reply.close {
            return Some(CloseCode::Policy);
        }
        extend(&mut deadline, &connection, config);
    }
}

/// Cualquier tráfico cuenta como señal de vida, pero no alarga el plazo para saludar.
fn extend(deadline: &mut Instant, connection: &Connection, config: &Config) {
    if connection.greeted() {
        *deadline = Instant::now() + config.heartbeat * 2;
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use actix_web::{App, web::Bytes};
    use awc::ws::{Frame, Message as WsMessage};
    use futures_util::{SinkExt, StreamExt};
    use smokechat_core::proto::{
        Hello, Ping, ServerFrame, client_frame::Body as Request, server_frame::Body as Response,
    };
    use uuid::Uuid;

    use super::*;

    fn start(heartbeat_ms: u64, hello_ms: u64) -> actix_test::TestServer {
        let config = web::Data::new(Config {
            name: "Prueba".into(),
            heartbeat: Duration::from_millis(heartbeat_ms),
            hello_timeout: Duration::from_millis(hello_ms),
            epoch: Uuid::nil(),
        });
        actix_test::start(move || App::new().app_data(config.clone()).configure(crate::routes))
    }

    fn binary(request_id: u64, body: Request) -> WsMessage {
        let frame = ClientFrame { request_id, body: Some(body) };
        WsMessage::Binary(frame.encode_to_vec().into())
    }

    fn hello() -> WsMessage {
        binary(1, Request::Hello(Hello { protocol_version: 1, app_version: "test".into() }))
    }

    fn decode(frame: Frame) -> ServerFrame {
        let Frame::Binary(bytes) = frame else { panic!("{frame:?}") };
        ServerFrame::decode(bytes).unwrap()
    }

    fn close_code(frame: Frame) -> CloseCode {
        let Frame::Close(Some(reason)) = frame else { panic!("{frame:?}") };
        reason.code
    }

    #[actix_web::test]
    async fn greets_and_answers_pings() {
        let mut server = start(60_000, 5_000);
        let mut ws = server.ws_at("/v1/ws").await.unwrap();
        ws.send(hello()).await.unwrap();
        let welcome = decode(ws.next().await.unwrap().unwrap());
        assert!(matches!(welcome.body, Some(Response::Welcome(_))));
        let complete = decode(ws.next().await.unwrap().unwrap());
        assert!(matches!(complete.body, Some(Response::InitialStateComplete(_))));
        ws.send(binary(2, Request::Ping(Ping {}))).await.unwrap();
        let pong = decode(ws.next().await.unwrap().unwrap());
        assert_eq!(pong.request_id, 2);
        assert!(matches!(pong.body, Some(Response::Pong(_))));
    }

    #[actix_web::test]
    async fn closes_without_hello_even_with_websocket_pings() {
        let mut server = start(60_000, 300);
        let mut ws = server.ws_at("/v1/ws").await.unwrap();
        ws.send(WsMessage::Ping(Bytes::new())).await.unwrap();
        assert!(matches!(ws.next().await.unwrap().unwrap(), Frame::Pong(_)));
        assert_eq!(close_code(ws.next().await.unwrap().unwrap()), CloseCode::Policy);
    }

    #[actix_web::test]
    async fn closes_after_two_silent_heartbeats() {
        let mut server = start(150, 5_000);
        let mut ws = server.ws_at("/v1/ws").await.unwrap();
        ws.send(hello()).await.unwrap();
        ws.next().await.unwrap().unwrap();
        ws.next().await.unwrap().unwrap();
        let start = std::time::Instant::now();
        assert_eq!(close_code(ws.next().await.unwrap().unwrap()), CloseCode::Policy);
        assert!(start.elapsed() >= Duration::from_millis(250));
    }

    #[actix_web::test]
    async fn rejects_garbage_and_oversized_frames() {
        let mut server = start(60_000, 5_000);
        let mut ws = server.ws_at("/v1/ws").await.unwrap();
        ws.send(WsMessage::Binary(Bytes::from_static(&[0xff; 8]))).await.unwrap();
        let error = decode(ws.next().await.unwrap().unwrap());
        assert!(matches!(error.body, Some(Response::Error(_))));
        assert_eq!(close_code(ws.next().await.unwrap().unwrap()), CloseCode::Policy);

        let mut ws = server.ws_at("/v1/ws").await.unwrap();
        ws.send(WsMessage::Binary(vec![0; MAX_FRAME_BYTES + 1].into())).await.unwrap();
        assert_eq!(close_code(ws.next().await.unwrap().unwrap()), CloseCode::Protocol);
    }
}
