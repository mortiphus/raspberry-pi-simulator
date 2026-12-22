//! Parses client requests and sends server replies over WebSocket.

use axum::extract::ws::{Message, WebSocket};

use crate::handler::handle_client_message;
use crate::protocol::{ClientMessage, ServerMessage};

use super::server::AppState;

/// Parses one text message from a client, handles it, and sends the reply.
///
/// Returns `false` if the client can no longer be reached, so the caller can
/// stop handling the connection. Returns `true` otherwise.
pub(super) async fn handle_text_message(
    socket: &mut WebSocket,
    state: &AppState,
    text: &str,
) -> bool {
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
pub(super) async fn send_reply(socket: &mut WebSocket, reply: &ServerMessage) -> bool {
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
