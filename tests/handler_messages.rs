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

/// Builds a message asking to change a pin's level.
fn set_pin_level_message(id: &str, number: u32, level: PinLevel) -> ClientMessage {
    ClientMessage::SetPinLevel {
        id: id.to_string(),
        number,
        level,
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

#[test]
fn set_pin_level_replies_pin_level_changed() {
    let mut controller = GpioController::default();

    // Set up a registered pin that starts low.
    handle_client_message(&mut controller, register_pin_message("1", 17));
    let reply = handle_client_message(
        &mut controller,
        set_pin_level_message("2", 17, PinLevel::High),
    );

    // The reply must echo back the id, pin number and new level.
    assert!(matches!(
        reply,
        ServerMessage::PinLevelChanged { id, number: 17, level: PinLevel::High } if id == "2"
    ));

    // The pin inside the controller must really be high now.
    let pin = controller.get_pin(17).expect("pin 17 should be registered");
    assert_eq!(pin.level, PinLevel::High);
}

#[test]
fn set_level_on_unregistered_pin_replies_error() {
    let mut controller = GpioController::default();

    let reply = handle_client_message(
        &mut controller,
        set_pin_level_message("1", 99, PinLevel::High),
    );

    // No pin 99 exists, so the reply must be an error carrying the request's id.
    assert!(matches!(reply, ServerMessage::Error { id, .. } if id == "1"));
}

#[test]
fn list_pins_replies_with_all_registered_pins() {
    let mut controller = GpioController::default();

    // Set up two registered pins.
    handle_client_message(&mut controller, register_pin_message("1", 17));
    handle_client_message(&mut controller, register_pin_message("2", 22));

    let reply = handle_client_message(
        &mut controller,
        ClientMessage::ListPins {
            id: "3".to_string(),
        },
    );

    // The reply must be a `PinList`; any other reply fails the test.
    let ServerMessage::PinList { id, pins } = reply else {
        panic!("expected PinList, got {reply:?}");
    };
    assert_eq!(id, "3");

    // Pins come back in no particular order, so sort the numbers before comparing.
    let mut numbers: Vec<u32> = pins.iter().map(|pin| pin.number).collect();
    numbers.sort();
    assert_eq!(numbers, vec![17, 22]);
}
