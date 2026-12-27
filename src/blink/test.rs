use super::*;
use crate::gpio::{PinMode, VirtualPin};

const TIMING: BlinkTiming = BlinkTiming {
    high_time: Duration::from_millis(300),
    low_time: Duration::from_millis(100),
};

fn controller_with_outputs(numbers: &[u32]) -> Arc<Mutex<GpioController>> {
    let mut controller = GpioController::default();
    for number in numbers {
        let pin = VirtualPin {
            number: *number,
            mode: PinMode::Output,
            level: PinLevel::Low,
        };
        controller.register_pin(pin).unwrap();
    }
    Arc::new(Mutex::new(controller))
}

fn level(controller: &Mutex<GpioController>, number: u32) -> PinLevel {
    controller.lock().unwrap().get_pin(number).unwrap().level
}

async fn wait(milliseconds: u64) {
    tokio::time::sleep(Duration::from_millis(milliseconds)).await;
}

// These tests use tokio's paused clock, so the waits are exact and instant.

#[tokio::test(start_paused = true)]
async fn pin_follows_its_high_and_low_times() {
    let controller = controller_with_outputs(&[17]);
    let mut blinkers = Blinkers::default();
    blinkers.start(Arc::clone(&controller), 17, TIMING);

    // High from 0 to 300 ms, low until 400 ms, then high again.
    wait(250).await;
    assert_eq!(level(&controller, 17), PinLevel::High);
    wait(100).await;
    assert_eq!(level(&controller, 17), PinLevel::Low);
    wait(100).await;
    assert_eq!(level(&controller, 17), PinLevel::High);
}

#[tokio::test(start_paused = true)]
async fn stopping_one_pin_leaves_the_others_blinking() {
    let controller = controller_with_outputs(&[4, 17]);
    let mut blinkers = Blinkers::default();
    blinkers.start(Arc::clone(&controller), 4, TIMING);
    blinkers.start(Arc::clone(&controller), 17, TIMING);

    wait(50).await;
    assert!(blinkers.stop(4));
    assert!(!blinkers.stop(4));
    wait(300).await;

    assert_eq!(level(&controller, 4), PinLevel::High);
    assert_eq!(level(&controller, 17), PinLevel::Low);
    assert!(!blinkers.is_blinking(4));
    assert!(blinkers.is_blinking(17));
}

#[tokio::test(start_paused = true)]
async fn starting_again_replaces_the_timing() {
    let controller = controller_with_outputs(&[17]);
    let mut blinkers = Blinkers::default();
    blinkers.start(Arc::clone(&controller), 17, TIMING);
    let slow = BlinkTiming {
        high_time: Duration::from_secs(60),
        low_time: Duration::from_secs(60),
    };
    blinkers.start(Arc::clone(&controller), 17, slow);

    wait(350).await;
    assert_eq!(level(&controller, 17), PinLevel::High);
    assert!(blinkers.stop_all());
    assert!(!blinkers.stop_all());
}
