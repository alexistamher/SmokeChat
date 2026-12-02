//! Tipos generados desde `proto/`.

use std::fmt;

include!(concat!(env!("OUT_DIR"), "/smokechat.v1.rs"));

impl Error {
    pub fn new(code: ErrorCode) -> Self {
        Self {
            code: code.into(),
            retryable: matches!(code, ErrorCode::RateLimited | ErrorCode::Internal),
            retry_after_ms: 0,
        }
    }
}

// Los logs no pueden incluir contenido, contraseñas, tokens ni códigos (spec 06).

impl fmt::Debug for Envelope {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Envelope")
            .field("version", &self.version)
            .field("algorithm", &self.algorithm)
            .field("payload_len", &self.payload.len())
            .finish()
    }
}

macro_rules! redacted_debug {
    ($($name:ident),+) => {$(
        impl fmt::Debug for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.debug_struct(stringify!($name)).finish_non_exhaustive()
            }
        }
    )+};
}

redacted_debug!(RegisterRequest, LoginRequest, SessionCreated, ChangePasswordRequest);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debug_never_shows_content_or_secrets() {
        let message = SendMessage {
            envelope: Some(Envelope { version: 1, algorithm: 1, payload: vec![201, 202, 203] }),
            ..Default::default()
        };
        let text = format!("{message:?}");
        assert!(text.contains("payload_len: 3"));
        assert!(!text.contains("201"));

        let register = RegisterRequest {
            invite_code: "secreto".into(),
            password: "secreto".into(),
            ..Default::default()
        };
        let login = LoginRequest { password: "secreto".into(), ..Default::default() };
        let session = SessionCreated { token: "secreto".into(), ..Default::default() };
        let change = ChangePasswordRequest {
            new_password: "secreto".into(),
            proof: Some(change_password_request::Proof::ResetCode("secreto".into())),
            ..Default::default()
        };
        assert!(!format!("{register:?}{login:?}{session:?}{change:?}").contains("secreto"));
    }
}
