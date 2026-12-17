// Web server
use raspberry_pi_simulator::protocol::ClientMessage;

use axum::{
    Router,
    extract::ws::{Message, WebSocket, WebSocketUpgrade},
    response::IntoResponse,
    routing::get,
};

use tokio::net::TcpListener;

// Starts web server
pub async fn run() -> std::io::Result<()> {
    let app = Router::new().route("/ws", get(websocket_handler));

    let listener = TcpListener::bind("127.0.0.1:3000").await?;
    println!("Server is listening at http://127.0.0.1:3000");

    axum::serve(listener, app).await
}

// Switch web request into websocket connection
async fn websocket_handler(websocket: WebSocketUpgrade) -> impl IntoResponse {
    websocket.on_upgrade(handle_socket)
}

// Waits for, receives & parses messages
async fn handle_socket(mut socket: WebSocket) {
    while let Some(result) = socket.recv().await {
        match result {
            Ok(Message::Text(text)) => {
                let parsed_message: serde_json::Result<ClientMessage> = serde_json::from_str(&text);

                match parsed_message {
                    Ok(message_received) => println!("Message received: {message_received:?}"),
                    Err(message_failed) => eprintln!("Message failed: {message_failed:?}"),
                }
            }
            Ok(Message::Close(_)) => break,
            Ok(_) => {}
            Err(error) => {
                eprintln!("WebSocket receive failed: {error}");
                break;
            }
        }
    }
}

