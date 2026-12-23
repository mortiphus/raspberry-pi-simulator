//! Tests for repeating sequences and stopping conditions

use crate::gpio::VirtualPin;
use crate::sequence;

use super::*;

#[tokio::test]
async fn rejects_empty_repeating_sequence() {
    let sequence = SignalSequence { steps: vec![] };
    let controller = Mutex::new(GpioController::default());
    let (_stop_sender, stop_receiver) = watch::channel(false);
    let result = sequence::repeat_sequence(&sequence, &controller, stop_receiver, |_| {}).await;
    assert_eq!(result, Err(SequenceError::EmptySequence));
}

#[tokio::test]
async fn stops_repeating_sequence_on_stop_signal() {
    let pin = VirtualPin {
        number: 17,
        mode: PinMode::Input,
        level: PinLevel::Low,
    };

    let mut gpio = GpioController::default();
    gpio.register_pin(pin).unwrap();

    // Share the controller so the test can check the final pin level.
    let controller = std::sync::Arc::new(Mutex::new(gpio));
    let sequence = SignalSequence {
        steps: vec![SequenceStep {
            pin_number: 17,
            level: PinLevel::High,
            // Leave time for the test to stop the repeating task.
            delay_after: Duration::from_secs(60),
        }],
    };
    let (stop_sender, stop_receiver) = watch::channel(false);
    // The edge callback signals that the first step has run.
    let (started_sender, mut started_receiver) = tokio::sync::mpsc::unbounded_channel();
    let task_controller = std::sync::Arc::clone(&controller);

    let task = tokio::spawn(async move {
        sequence::repeat_sequence(&sequence, &task_controller, stop_receiver, move |_| {
            started_sender.send(()).unwrap()
        })
        .await
    });

    started_receiver.recv().await.unwrap();
    stop_sender.send(true).unwrap();

    assert_eq!(task.await.unwrap(), Ok(()));
    assert_eq!(
        controller.lock().unwrap().get_pin(17).unwrap().level,
        PinLevel::High
    );
}
