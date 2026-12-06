//! Tramas de `proto/testdata`, que también leen las pruebas del cliente.

use prost::Message;
use smokechat_core::proto::{
    Algorithm, ClientFrame, ServerFrame, client_frame::Body as Request, event::Kind,
    server_frame::Body as Response,
};

#[test]
fn client_send_message() {
    let bytes = include_bytes!("../../../../proto/testdata/client_send_message.binpb");
    let frame = ClientFrame::decode(&bytes[..]).unwrap();
    assert_eq!(frame.encode_to_vec(), bytes);
    assert_eq!(frame.request_id, 300);
    let Some(Request::SendMessage(message)) = frame.body else { panic!("{frame:?}") };
    assert_eq!(message.message_id, (0..16).collect::<Vec<u8>>());
    assert_eq!(message.conversation_id, (16..32).collect::<Vec<u8>>());
    assert_eq!(message.blob_ids, [(32..48).collect::<Vec<u8>>()]);
    let envelope = message.envelope.unwrap();
    assert_eq!((envelope.version, envelope.algorithm()), (1, Algorithm::None));
    assert_eq!(envelope.payload, b"\x0a\x05hola!");
}

#[test]
fn server_event_deleted() {
    let bytes = include_bytes!("../../../../proto/testdata/server_event_deleted.binpb");
    let frame = ServerFrame::decode(&bytes[..]).unwrap();
    assert_eq!(frame.encode_to_vec(), bytes);
    assert_eq!(frame.request_id, 0);
    let Some(Response::Event(event)) = frame.body else { panic!("{frame:?}") };
    assert_eq!((event.seq, event.time_ms), (5_000_000_000, 1_796_255_422_329));
    let Some(Kind::MessagePosted(message)) = event.kind else { panic!("{event:?}") };
    assert!(message.deleted && message.envelope.is_none() && message.blob_ids.is_empty());
}
