//! Turns messages received from clients into replies, using the GPIO controller.

use crate::gpio::{GpioController, VirtualPin};
use crate::protocol::{ClientMessage, ServerMessage};

/// What the handler produced for one client message.
pub struct Handled {
    /// The reply for the client that sent the message.
    pub reply: ServerMessage,
    /// An event for every connected client, if the message changed something
    /// they should hear about.
    pub event: Option<ServerMessage>,
}

/// Turns a message from a client into a reply for that client, plus an event
/// for all clients when the message changed a pin's level.
///
/// `controller_used` is borrowed mutably because handling a message can change
/// the pins it holds. `msg` is taken by value because the caller no longer
/// needs it afterwards.
pub fn handle_client_message(controller_used: &mut GpioController, msg: ClientMessage) -> Handled {
    // Most messages produce no event, so it starts empty.
    let mut event = None;

    // Look at which kind of message arrived. The compiler requires an arm for
    // every `ClientMessage` variant, so a new message type will cause an error
    // here until it is handled.
    let reply = match msg {
        // Client asks to add a new pin to the controller.
        ClientMessage::RegisterPin {
            id,
            number,
            mode,
            initial_level,
        } => {
            let pin = VirtualPin {
                number,
                mode,
                level: initial_level,
            };
            let result = controller_used.register_pin(pin);
            match result {
                Ok(_) => ServerMessage::PinRegistered { id, number },
                Err(e) => ServerMessage::Error {
                    id,
                    message: format!("{e:?}"),
                },
            }
        }

        // Client asks to change a pin's level.
        ClientMessage::SetPinLevel { id, number, level } => {
            let result = controller_used.set_pin_level(number, level);
            match result {
                Ok(edge) => {
                    // `edge` is `None` when the level did not change, so only a
                    // real change produces an event.
                    event = edge.map(|edge| ServerMessage::PinEdge { number, edge });
                    ServerMessage::PinLevelChanged { id, number, level }
                }
                Err(e) => ServerMessage::Error {
                    id,
                    message: format!("{e:?}"),
                },
            }
        }

        // Client asks for every pin the controller currently holds.
        ClientMessage::ListPins { id } => {
            let pins: Vec<VirtualPin> = controller_used.get_pins().cloned().collect();
            ServerMessage::PinList { id, pins }
        }
    };

    Handled { reply, event }
}
