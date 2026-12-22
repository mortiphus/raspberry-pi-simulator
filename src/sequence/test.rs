//! Tests for repeating sequences and stopping conditions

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
