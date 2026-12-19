/// Tests for how the handler replies to messages from clients.
use raspberry_pi_simulator::gpio::{GpioController, PinLevel, PinMode};
use raspberry_pi_simulator::handler::handle_client_message;
use raspberry_pi_simulator::protocol::{ClientMessage, ServerMessage};

/// Builds a message asking to register an output pin that starts low.
fn register_pin_message(id: &str, number: u32) -> ClientMessage {
    ClientMessage::RegisterPin {
        id: id.to_string(),
        number,
        mode: PinMode::Output,
        initial_level: PinLevel::Low,
    }
}

#[test]
fn register_pin_replies_pin_registered() {
    let mut controller = GpioController::default();

    let reply = handle_client_message(&mut controller, register_pin_message("1", 17));

    // The reply must be `PinRegistered` and echo back the id and pin number.
    assert!(matches!(
        reply,
        ServerMessage::PinRegistered { id, number: 17 } if id == "1"
    ));
}

#[test]
fn register_same_pin_twice_replies_error() {
    let mut controller = GpioController::default();

    handle_client_message(&mut controller, register_pin_message("1", 17));
    let reply = handle_client_message(&mut controller, register_pin_message("2", 17));

    // The second registration must fail, and the error must carry its own id.
    assert!(matches!(reply, ServerMessage::Error { id, .. } if id == "2"));
}
