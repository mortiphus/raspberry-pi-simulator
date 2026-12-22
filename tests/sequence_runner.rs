//! Tests ordered signal changes, timing, and validation in the sequence runner.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use raspberry_pi_simulator::gpio::{
    GpioController, GpioError, PinEdge, PinLevel, PinMode, VirtualPin,
};
use raspberry_pi_simulator::sequence::{SequenceError, SequenceStep, SignalSequence, run_sequence};

fn pin(number: u32, mode: PinMode) -> VirtualPin {
    VirtualPin {
        number,
        mode,
        level: PinLevel::Low,
    }
}

fn controller(pins: &[VirtualPin]) -> Mutex<GpioController> {
    let mut gpio = GpioController::default();
    for pin in pins {
        gpio.register_pin(*pin).unwrap();
    }
    Mutex::new(gpio)
}

fn step(pin_number: u32, level: PinLevel, delay_after: Duration) -> SequenceStep {
    SequenceStep {
        pin_number,
        level,
        delay_after,
    }
}

fn sequence(steps: Vec<SequenceStep>) -> SignalSequence {
    SignalSequence { steps }
}

#[tokio::test]
async fn applies_steps_in_order_and_reports_edges_after_the_delay() {
    let controller = controller(&[pin(17, PinMode::Input)]);
    let delay = Duration::from_millis(10);
    let sequence = sequence(vec![
        step(17, PinLevel::High, delay),
        step(17, PinLevel::Low, Duration::ZERO),
    ]);
    let mut events = Vec::new();
    let mut event_times = Vec::new();

    run_sequence(&sequence, &controller, |event| {
        assert_eq!(event.pin_number, 17);
        events.push(event.edge);
        event_times.push(Instant::now());
    })
    .await
    .unwrap();

    assert_eq!(events, vec![PinEdge::Rising, PinEdge::Falling]);
    assert!(event_times[1].duration_since(event_times[0]) >= delay);
    assert_eq!(
        controller.lock().unwrap().get_pin(17).unwrap().level,
        PinLevel::Low
    );
}

#[tokio::test]
async fn rejects_output_pins_before_changing_any_pin() {
    let controller = controller(&[pin(17, PinMode::Input), pin(18, PinMode::Output)]);
    let sequence = sequence(vec![
        step(17, PinLevel::High, Duration::ZERO),
        step(18, PinLevel::High, Duration::ZERO),
    ]);

    let result = run_sequence(&sequence, &controller, |_| {}).await;

    assert_eq!(result, Err(SequenceError::PinIsNotInput { number: 18 }));
    assert_eq!(
        controller.lock().unwrap().get_pin(17).unwrap().level,
        PinLevel::Low
    );
}

#[tokio::test]
async fn rejects_unregistered_pins_before_changing_any_pin() {
    let controller = controller(&[pin(17, PinMode::Input)]);
    let sequence = sequence(vec![
        step(17, PinLevel::High, Duration::ZERO),
        step(18, PinLevel::High, Duration::ZERO),
    ]);

    let result = run_sequence(&sequence, &controller, |_| {}).await;

    assert_eq!(
        result,
        Err(SequenceError::Gpio(GpioError::PinNotRegistered {
            number: 18
        }))
    );
    assert_eq!(
        controller.lock().unwrap().get_pin(17).unwrap().level,
        PinLevel::Low
    );
}
