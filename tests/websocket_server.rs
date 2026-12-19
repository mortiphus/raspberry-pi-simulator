/// End-to-end tests that talk to the real server over a real WebSocket.
use futures_util::{SinkExt, StreamExt};
use raspberry_pi_simulator::server::serve;
use std::time::Duration;
use tokio::net::{TcpListener, TcpStream};
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream, connect_async, tungstenite::Message};

/// A client connection to the server under test.
type TestSocket = WebSocketStream<MaybeTlsStream<TcpStream>>;

/// Starts the server on a free port in the background and returns its address.
async fn start_server() -> String {
    // Port 0 asks the operating system for any free port.
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();

    tokio::spawn(serve(listener));

    format!("ws://{address}/ws")
}

/// Waits for the next message from the server, returned as text.
///
/// Gives up after a few seconds, so a message that never arrives fails the
/// test instead of leaving it waiting forever.
async fn receive(socket: &mut TestSocket) -> String {
    let next = tokio::time::timeout(Duration::from_secs(5), socket.next());
    let message = next
        .await
        .expect("timed out waiting for a message from the server")
        .unwrap()
        .unwrap()
        .into_text()
        .unwrap();
    message.to_string()
}

/// Sends one message and waits for the server's reply, returned as text.
async fn send_and_receive(socket: &mut TestSocket, request: &str) -> String {
    socket.send(Message::Text(request.into())).await.unwrap();
    receive(socket).await
}

/// A request to register pin 17 as an output that starts low.
const REGISTER_PIN_17: &str =
    r#"{"type":"register_pin","id":"1","number":17,"mode":"output","initial_level":"low"}"#;

#[tokio::test]
async fn register_pin_over_websocket_replies_pin_registered() {
    let url = start_server().await;
    let (mut socket, _) = connect_async(url).await.unwrap();

    let reply = send_and_receive(&mut socket, REGISTER_PIN_17).await;

    assert_eq!(reply, r#"{"type":"pin_registered","id":"1","number":17}"#);
}

#[tokio::test]
async fn duplicate_register_over_websocket_replies_error() {
    let url = start_server().await;
    let (mut socket, _) = connect_async(url).await.unwrap();

    send_and_receive(&mut socket, REGISTER_PIN_17).await;
    let reply = send_and_receive(
        &mut socket,
        &REGISTER_PIN_17.replace(r#""id":"1""#, r#""id":"2""#),
    )
    .await;

    // The error must reach the client as JSON and carry the second request's id.
    assert!(reply.starts_with(r#"{"type":"error","id":"2""#));
}

#[tokio::test]
async fn invalid_message_replies_and_keeps_connection_open() {
    let url = start_server().await;
    let (mut socket, _) = connect_async(url).await.unwrap();

    let reply = send_and_receive(&mut socket, r#"{"type":"nonsense"}"#).await;
    assert!(reply.starts_with(r#"{"type":"invalid_message""#));

    // A bad message must not close the connection, so a valid one still works.
    let reply = send_and_receive(&mut socket, r#"{"type":"list_pins","id":"3"}"#).await;
    assert_eq!(reply, r#"{"type":"pin_list","id":"3","pins":[]}"#);
}

#[tokio::test]
async fn two_connections_share_the_same_pins() {
    let url = start_server().await;
    let (mut first, _) = connect_async(&url).await.unwrap();
    let (mut second, _) = connect_async(&url).await.unwrap();

    // The first connection registers pin 17.
    send_and_receive(&mut first, REGISTER_PIN_17).await;

    // The second connection must see that pin, so registering it again fails.
    let reply = send_and_receive(&mut second, REGISTER_PIN_17).await;
    assert!(reply.contains("PinAlreadyRegistered"));
}

#[tokio::test]
async fn level_change_is_announced_to_every_connection() {
    let url = start_server().await;
    let (mut first, _) = connect_async(&url).await.unwrap();
    let (mut second, _) = connect_async(&url).await.unwrap();

    // Wait for an answer on the second connection. Once it answers, the server
    // is ready to send it events, so it cannot miss the announcement below.
    send_and_receive(&mut second, r#"{"type":"list_pins","id":"0"}"#).await;

    // The first connection registers pin 17 (it starts low) and then sets it high.
    send_and_receive(&mut first, REGISTER_PIN_17).await;
    let set_high = r#"{"type":"set_pin_level","id":"2","number":17,"level":"high"}"#;
    let reply = send_and_receive(&mut first, set_high).await;
    assert_eq!(
        reply,
        r#"{"type":"pin_level_changed","id":"2","number":17,"level":"high"}"#
    );

    // Both connections must now hear that pin 17 had a rising edge. The first
    // one hears it after its own reply.
    let event = r#"{"type":"pin_edge","number":17,"edge":"rising"}"#;
    assert_eq!(receive(&mut first).await, event);
    assert_eq!(receive(&mut second).await, event);
}
