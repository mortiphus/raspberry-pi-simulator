//! Runs ordered, timed changes on registered input pins.

use std::sync::Mutex;
use std::time::Duration;

use crate::gpio::{GpioController, GpioError, PinEdge, PinLevel, PinMode};

/// A finite list of signal changes to apply in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignalSequence {
    pub steps: Vec<SequenceStep>,
}

/// A pin level to apply and the delay before the next step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SequenceStep {
    pub pin_number: u32,
    pub level: PinLevel,
    /// Time to wait after this step before applying the next one.
    pub delay_after: Duration,
}

/// An edge caused by a sequence step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PinEdgeEvent {
    pub pin_number: u32,
    pub edge: PinEdge,
}

/// Errors that can stop a sequence before or during execution.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SequenceError {
    PinIsNotInput { number: u32 },
    Gpio(GpioError),
    ControllerLockPoisoned,
}

/// Validates and applies each step, reporting each edge as soon as it occurs.
///
/// The first step is applied immediately. Each delay is observed between its
/// step and the next one. All pins are validated before any step is applied.
pub async fn run_sequence<F>(
    sequence: &SignalSequence,
    controller: &Mutex<GpioController>,
    mut on_edge: F,
) -> Result<(), SequenceError>
where
    F: FnMut(PinEdgeEvent) + Send,
{
    {
        let controller = controller
            .lock()
            .map_err(|_| SequenceError::ControllerLockPoisoned)?;

        for step in &sequence.steps {
            let pin = controller
                .get_pin(step.pin_number)
                .ok_or(SequenceError::Gpio(GpioError::PinNotRegistered {
                    number: step.pin_number,
                }))?;
            if pin.mode != PinMode::Input {
                return Err(SequenceError::PinIsNotInput {
                    number: step.pin_number,
                });
            }
        }
    }

    for (index, step) in sequence.steps.iter().enumerate() {
        let edge = {
            let mut controller = controller
                .lock()
                .map_err(|_| SequenceError::ControllerLockPoisoned)?;
            controller
                .set_pin_level(step.pin_number, step.level)
                .map_err(SequenceError::Gpio)?
        };

        if let Some(edge) = edge {
            on_edge(PinEdgeEvent {
                pin_number: step.pin_number,
                edge,
            });
        }

        if index + 1 < sequence.steps.len() && !step.delay_after.is_zero() {
            tokio::time::sleep(step.delay_after).await;
        }
    }

    Ok(())
}
