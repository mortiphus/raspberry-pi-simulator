//! Starts the HTTP server and configures its WebSocket route.

use crate::gpio::GpioController;
use crate::protocol::ServerMessage;

use axum::{Router, routing::get};
use std::sync::{Arc, Mutex};
use tokio::net::TcpListener;
use tokio::sync::broadcast;

use super::connection::websocket_handler;

/// The GPIO controller shared by all WebSocket connections.
///
/// `Arc` lets every connection hold a handle to the same controller.
/// `Mutex` lets only one connection change the pins at a time.
type SharedController = Arc<Mutex<GpioController>>;

/// Everything the connections share.
///
/// Each connection gets its own copy of this struct, but every copy points at
/// the same controller and the same channel.
#[derive(Clone)]
pub(super) struct AppState {
    pub(super) controller: SharedController,
    /// Announces pin changes to every connection.
    pub(super) events: broadcast::Sender<ServerMessage>,
}

/// Starts the web server on the default address, `127.0.0.1:3000`.
pub async fn run() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:3000").await?;
    serve(listener).await
}

/// Serves WebSocket connections on a listener that is already bound.
///
/// The caller chooses the address. Tests bind port 0 so the operating system
/// picks a free port, which keeps them from clashing with a running server.
pub async fn serve(listener: TcpListener) -> std::io::Result<()> {
    // Create the channel that carries pin events. It holds up to 100 unread
    // events per listener. The first receiver is not needed, so it is dropped.
    let (events, _) = broadcast::channel(100);

    // Create the one controller, empty, with no pins registered yet.
    let state = AppState {
        controller: Arc::new(Mutex::new(GpioController::default())),
        events,
    };

    // Store the shared state in the router so handlers can ask for it.
    let app = Router::new()
        .route("/ws", get(websocket_handler))
        .with_state(state);

    println!("Server is listening at http://{}", listener.local_addr()?);

    axum::serve(listener, app).await
}
