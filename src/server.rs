// Web server
use crate::gpio::GpioController;
use crate::handler::handle_client_message;
use crate::protocol::{ClientMessage, ServerMessage};

use axum::{
    Router,
    extract::{
        State,
        ws::{Message, WebSocket, WebSocketUpgrade},
    },
    response::IntoResponse,
    routing::get,
};

use std::sync::{Arc, Mutex};

use tokio::net::TcpListener;
use tokio::sync::broadcast::{self, error::RecvError};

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
struct AppState {
    controller: SharedController,
    /// Announces pin changes to every connection.
    events: broadcast::Sender<ServerMessage>,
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

// Switch web request into websocket connection
async fn websocket_handler(
    // axum fills this in with the state stored by `with_state`.
    State(state): State<AppState>,
    websocket: WebSocketUpgrade,
) -> impl IntoResponse {
    // The closure takes the state with it, so `handle_socket` can use it
    // for as long as this connection stays open.
    websocket.on_upgrade(move |socket| handle_socket(socket, state))
}

// Serves one client: answers its messages, and passes on pin events
async fn handle_socket(mut socket: WebSocket, state: AppState) {
    // Start listening for events as soon as the client connects, so none are missed.
    let mut events = state.events.subscribe();

    loop {
        // Wait for whichever happens first: a message from the client,
        // or an event announced by any connection.
        tokio::select! {
            incoming = socket.recv() => {
                // `None` means the client has closed the connection.
                let Some(result) = incoming else { break };

                match result {
                    Ok(Message::Text(text)) => {
                        // Stop handling this connection if the client is gone.
                        if !handle_text_message(&mut socket, &state, &text).await {
                            break;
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

            event = events.recv() => {
                match event {
                    // Pass the event on to this client.
                    Ok(event) => {
                        if !send_reply(&mut socket, &event).await {
                            break;
                        }
                    }
                    // This client was too slow and missed some events. Carry on.
                    Err(RecvError::Lagged(missed)) => {
                        eprintln!("Client missed {missed} events");
                    }
                    Err(RecvError::Closed) => break,
                }
            }
        }
    }
}

/// Parses one text message from a client, handles it, and sends the reply.
///
/// Returns `false` if the client can no longer be reached, so the caller can
/// stop handling the connection. Returns `true` otherwise.
async fn handle_text_message(socket: &mut WebSocket, state: &AppState, text: &str) -> bool {
    let parsed_message: serde_json::Result<ClientMessage> = serde_json::from_str(text);

    // Work out the reply, whether or not the message could be understood.
    let reply = match parsed_message {
        Ok(message_received) => {
            // Lock the controller only while the handler runs.
            // The lock is released at the end of this block.
            let handled = {
                let mut controller = state.controller.lock().unwrap();
                handle_client_message(&mut controller, message_received)
            };

            // Announce a pin change to everyone. Sending fails only when
            // nobody is listening, which is fine, so the result is ignored.
            if let Some(event) = handled.event {
                let _ = state.events.send(event);
            }

            handled.reply
        }
        Err(message_failed) => {
            eprintln!("Message failed: {message_failed:?}");

            // Tell the client what was wrong. The connection stays open.
            ServerMessage::InvalidMessage {
                message: message_failed.to_string(),
            }
        }
    };

    send_reply(socket, &reply).await
}

/// Sends a reply to the client as JSON text.
///
/// Returns `false` if the client can no longer be reached, so the caller can
/// stop handling the connection. Returns `true` otherwise.
async fn send_reply(socket: &mut WebSocket, reply: &ServerMessage) -> bool {
    // Turn the reply into JSON text.
    let json = match serde_json::to_string(reply) {
        Ok(json) => json,
        Err(error) => {
            // Keep the connection open if one reply can't be built.
            eprintln!("Reply failed to serialize: {error}");
            return true;
        }
    };

    // A failed send means the client is gone.
    if let Err(error) = socket.send(Message::Text(json.into())).await {
        eprintln!("WebSocket send failed: {error}");
        return false;
    }

    true
}
