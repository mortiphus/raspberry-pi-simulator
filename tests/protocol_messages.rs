/// Tests for the JSON that the protocol messages turn into.
use raspberry_pi_simulator::gpio::PinEdge;
use raspberry_pi_simulator::protocol::ServerMessage;

#[test]
fn invalid_message_serializes_without_an_id() {
    let reply = ServerMessage::InvalidMessage {
        message: "unknown message type".to_string(),
    };

    let json = serde_json::to_string(&reply).unwrap();

    // The `type` tag comes from the variant name, written in snake_case.
    assert_eq!(
        json,
        r#"{"type":"invalid_message","message":"unknown message type"}"#
    );
}

#[test]
fn pin_edge_serializes_with_number_and_edge() {
    let event = ServerMessage::PinEdge {
        number: 17,
        edge: PinEdge::Rising,
    };

    let json = serde_json::to_string(&event).unwrap();

    // Both the message type and the edge are written in snake_case.
    assert_eq!(json, r#"{"type":"pin_edge","number":17,"edge":"rising"}"#);
}
