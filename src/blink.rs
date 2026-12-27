//! Switches pins high and low again and again, each at its own pace.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::task::JoinHandle;

use crate::gpio::{GpioController, PinLevel};

/// How long a blinking pin stays at each level.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BlinkTiming {
    pub high_time: Duration,
    pub low_time: Duration,
}

/// The pins that are blinking right now, each with its background task.
///
/// Unlike a signal sequence, blinking works on output pins as well as inputs.
#[derive(Debug, Default)]
pub struct Blinkers {
    tasks: HashMap<u32, JoinHandle<()>>,
}

impl Blinkers {
    /// Starts blinking a pin. A pin that already blinks gets the new timing.
    pub fn start(
        &mut self,
        controller: Arc<Mutex<GpioController>>,
        number: u32,
        timing: BlinkTiming,
    ) {
        self.stop(number);
        let task = tokio::spawn(blink(controller, number, timing));
        self.tasks.insert(number, task);
    }

    /// Stops one pin, which keeps its current level. Returns `false` when the
    /// pin was not blinking.
    pub fn stop(&mut self, number: u32) -> bool {
        match self.tasks.remove(&number) {
            Some(task) => {
                // The task only pauses while sleeping, so this never
                // interrupts it halfway through changing a pin.
                task.abort();
                true
            }
            None => false,
        }
    }

    /// Stops every pin. Returns `false` when none was blinking.
    pub fn stop_all(&mut self) -> bool {
        let was_blinking = !self.tasks.is_empty();
        for (_, task) in self.tasks.drain() {
            task.abort();
        }
        was_blinking
    }

    pub fn is_blinking(&self, number: u32) -> bool {
        self.tasks.contains_key(&number)
    }
}

impl Drop for Blinkers {
    fn drop(&mut self) {
        self.stop_all();
    }
}

// Runs until its task is stopped, or until the pin can no longer be changed.
async fn blink(controller: Arc<Mutex<GpioController>>, number: u32, timing: BlinkTiming) {
    let steps = [
        (PinLevel::High, timing.high_time),
        (PinLevel::Low, timing.low_time),
    ];
    for (level, time) in steps.into_iter().cycle() {
        let is_changed = match controller.lock() {
            Ok(mut controller) => controller.set_pin_level(number, level).is_ok(),
            Err(_) => false,
        };
        if !is_changed {
            return;
        }
        tokio::time::sleep(time).await;
    }
}

#[cfg(test)]
mod test;
