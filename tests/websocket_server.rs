/// End-to-end tests that talk to the real server over a real WebSocket.
use futures_util::{SinkExt, StreamExt};
use raspberry_pi_simulator::server::serve;
use tokio::net::TcpListener;
use tokio_tungstenite::{connect_async, tungstenite::Message};

/// Starts the server on a free port in the background and returns its address.
async fn start_server() -> String {
    // Port 0 asks the operating system for any free port.
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();

    tokio::spawn(serve(listener));

    format!("ws://{address}/ws")
}

#[tokio::test]
async fn register_pin_over_websocket_replies_pin_registered() {
    let url = start_server().await;
    let (mut socket, _) = connect_async(url).await.unwrap();

    // Send a register request, exactly as a real client would.
    let request =
        r#"{"type":"register_pin","id":"1","number":17,"mode":"output","initial_level":"low"}"#;
    socket.send(Message::Text(request.into())).await.unwrap();

    // Wait for the server's reply and read it as text.
    let reply = socket.next().await.unwrap().unwrap().into_text().unwrap();

    assert_eq!(
        reply.as_str(),
        r#"{"type":"pin_registered","id":"1","number":17}"#
    );
}
