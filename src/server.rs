// Web server

use axum::{
    Router,
    extract::ws::{Message, WebSocket, WebSocketUpgrade},
    response::IntoResponse,
    routing::get,
};

use tokio::net::TcpListener;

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

// Waits for messages
async fn handle_socket(mut socket: WebSocket) {
    while let Some(result) = socket.recv().await {
        match result {
            Ok(Message::Text(text)) => println!("Received: {text}"),
            Ok(Message::Close(_)) => break,
            Ok(_) => {}
            Err(error) => {
                eprintln!("WebSocket receive failed: {error}");
                break;
            }
        }
    }
}
