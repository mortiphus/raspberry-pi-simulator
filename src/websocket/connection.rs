//! Handles WebSocket upgrades, client connections, and broadcast events.

use axum::{
    extract::{
        State,
        ws::{Message, WebSocket, WebSocketUpgrade},
    },
    response::IntoResponse,
};
use tokio::sync::broadcast::error::RecvError;

use super::messages::handle_text_message;
use super::server::AppState;

// Switch web request into websocket connection
pub(super) async fn websocket_handler(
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
                        if !super::messages::send_reply(&mut socket, &event).await {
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
