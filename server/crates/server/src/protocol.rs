//! Reglas de una conexión, sin red: recibe una trama y decide la respuesta.

use smokechat_core::{
    LIMITS, MAX_PROTOCOL_VERSION, MIN_PROTOCOL_VERSION,
    proto::{
        ClientFrame, Error, ErrorCode, InitialStateComplete, Pong, RetentionPolicy, ServerFrame,
        Welcome, client_frame::Body as Request, server_frame::Body as Response,
    },
};

use crate::Config;

#[derive(Default)]
pub struct Connection {
    greeted: bool,
}

#[derive(Debug, PartialEq)]
pub struct Reply {
    pub frames: Vec<ServerFrame>,
    /// Cerrar la conexión después de enviar las tramas.
    pub close: bool,
}

impl Connection {
    pub fn greeted(&self) -> bool {
        self.greeted
    }

    pub fn handle(&mut self, frame: ClientFrame, config: &Config) -> Reply {
        let id = frame.request_id;
        if id == 0 {
            return fail(0, ErrorCode::Invalid, true);
        }
        match (self.greeted, frame.body) {
            (false, Some(Request::Hello(hello))) => {
                if hello.protocol_version < MIN_PROTOCOL_VERSION {
                    return fail(id, ErrorCode::ClientTooOld, true);
                }
                if hello.protocol_version > MAX_PROTOCOL_VERSION {
                    return fail(id, ErrorCode::ServerTooOld, true);
                }
                self.greeted = true;
                let welcome = Welcome {
                    epoch: config.epoch.as_bytes().to_vec(),
                    retention: Some(RetentionPolicy { delete_after_s: 0 }),
                    limits: Some(LIMITS),
                    heartbeat_interval_ms: config.heartbeat.as_millis() as u32,
                };
                Reply {
                    frames: vec![
                        response(id, Response::Welcome(welcome)),
                        // Aquí irá antes el estado de cada conversación.
                        response(0, Response::InitialStateComplete(InitialStateComplete {})),
                    ],
                    close: false,
                }
            }
            // La primera trama es siempre `Hello`, y solo hay una.
            (false, _) | (true, Some(Request::Hello(_))) => fail(id, ErrorCode::Invalid, true),
            (true, Some(Request::Ping(_))) => {
                Reply { frames: vec![response(id, Response::Pong(Pong {}))], close: false }
            }
            // Peticiones sin implementar, o de una versión más nueva.
            (true, _) => fail(id, ErrorCode::Invalid, false),
        }
    }
}

pub fn fail(request_id: u64, code: ErrorCode, close: bool) -> Reply {
    Reply { frames: vec![response(request_id, Response::Error(Error::new(code)))], close }
}

fn response(request_id: u64, body: Response) -> ServerFrame {
    ServerFrame { request_id, body: Some(body) }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use smokechat_core::proto::{Hello, LeaveGroup, Ping};
    use uuid::Uuid;

    use super::*;

    fn config() -> Config {
        Config {
            name: "Prueba".into(),
            heartbeat: Duration::from_secs(240),
            hello_timeout: Duration::from_secs(10),
            epoch: Uuid::from_u128(7),
        }
    }

    fn request(request_id: u64, body: Request) -> ClientFrame {
        ClientFrame { request_id, body: Some(body) }
    }

    fn hello(protocol_version: u32) -> Request {
        Request::Hello(Hello { protocol_version, app_version: "test".into() })
    }

    fn greeted() -> Connection {
        Connection { greeted: true }
    }

    #[test]
    fn hello_gets_welcome_and_then_the_end_of_the_state() {
        let mut connection = Connection::default();
        let reply = connection.handle(request(5, hello(1)), &config());
        assert!(!reply.close && connection.greeted());
        let [welcome, complete] = &reply.frames[..] else { panic!("{reply:?}") };
        assert_eq!(welcome.request_id, 5);
        let Some(Response::Welcome(body)) = &welcome.body else { panic!("{welcome:?}") };
        assert_eq!(body.epoch, Uuid::from_u128(7).as_bytes());
        assert_eq!(body.heartbeat_interval_ms, 240_000);
        assert_eq!(complete.request_id, 0);
        assert!(matches!(complete.body, Some(Response::InitialStateComplete(_))));
    }

    #[test]
    fn incompatible_versions_say_which_side_to_update() {
        for (version, code) in [(0, ErrorCode::ClientTooOld), (2, ErrorCode::ServerTooOld)] {
            let mut connection = Connection::default();
            let reply = connection.handle(request(1, hello(version)), &config());
            assert_eq!(reply, fail(1, code, true));
            assert!(!connection.greeted());
        }
    }

    #[test]
    fn hello_must_be_first_and_only_once() {
        let ping = request(1, Request::Ping(Ping {}));
        assert_eq!(
            Connection::default().handle(ping, &config()),
            fail(1, ErrorCode::Invalid, true)
        );
        assert_eq!(
            greeted().handle(request(2, hello(1)), &config()),
            fail(2, ErrorCode::Invalid, true)
        );
    }

    #[test]
    fn request_id_zero_is_rejected() {
        let ping = request(0, Request::Ping(Ping {}));
        assert_eq!(greeted().handle(ping, &config()), fail(0, ErrorCode::Invalid, true));
    }

    #[test]
    fn unknown_or_unsupported_requests_keep_the_connection() {
        let unknown = ClientFrame { request_id: 3, body: None };
        assert_eq!(greeted().handle(unknown, &config()), fail(3, ErrorCode::Invalid, false));
        let leave = request(4, Request::LeaveGroup(LeaveGroup::default()));
        assert_eq!(greeted().handle(leave, &config()), fail(4, ErrorCode::Invalid, false));
    }
}
