//! Reglas de negocio del server, sin HTTP ni WebSocket.

pub mod proto;

/// Versiones mayores del protocolo que admite este server, ambas incluidas.
pub const MIN_PROTOCOL_VERSION: u32 = 1;
pub const MAX_PROTOCOL_VERSION: u32 = 1;

/// Límites de la spec 03, que se comunican al cliente.
pub const LIMITS: proto::Limits = proto::Limits {
    max_envelope_bytes: 64 * 1024,
    max_blob_bytes: 10 * 1024 * 1024,
    max_blobs_per_message: 10,
    max_events_per_page: 200,
    max_group_members: 500,
};
