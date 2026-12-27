//! Turns server messages and sequence errors into text for the terminal.

use crate::gpio::{PinEdge, PinLevel, PinMode, VirtualPin};
use crate::protocol::ServerMessage;
use crate::sequence::SequenceError;

pub const HELP_TEXT: &str = "\
Commands:
  register <pin> <input|output> [low|high]   add a pin (starts low)
  set <pin> <low|high>                       change a pin's level
  list                                       show all pins
  run <pin>=<level>[:<ms>] ...               play a sequence once
  repeat <pin>=<level>[:<ms>] ...            loop a sequence in the background
  blink <pin> <high ms> <low ms>             keep switching a pin
  blink <pin> off                            stop switching a pin
  stop                                       stop everything that repeats
  settings                                   show the settings
  settings folder <path>                     write each pin to <path>/pin<N>.txt
  settings folder off                        stop writing pin files
  help                                       show this help
  quit                                       leave the simulator

A sequence step sets an input pin to a level, then waits <ms> milliseconds.
Example: run 17=high:500 17=low:500";

/// Describes a message from the handler in one or more lines.
pub fn format_message(message: &ServerMessage) -> String {
    match message {
        ServerMessage::PinRegistered { number, .. } => {
            format!("registered pin {number}")
        }
        ServerMessage::PinLevelChanged { number, level, .. } => {
            format!("pin {number} set to {}", level_name(*level))
        }
        ServerMessage::PinList { pins, .. } => format_pin_list(pins),
        ServerMessage::Error { message, .. } => format!("error: {message}"),
        ServerMessage::InvalidMessage { message } => {
            format!("invalid message: {message}")
        }
        ServerMessage::PinEdge { number, edge } => {
            format!("pin {number}: {} edge", edge_name(*edge))
        }
    }
}

/// Describes why a sequence could not start or had to stop.
pub fn format_sequence_error(error: &SequenceError) -> String {
    match error {
        SequenceError::EmptySequence => "the sequence has no steps".to_string(),
        SequenceError::PinIsNotInput { number } => {
            format!("pin {number} is not an input pin")
        }
        SequenceError::Gpio(error) => format!("{error:?}"),
        SequenceError::ControllerLockPoisoned => "the pin controller is unavailable".to_string(),
    }
}

fn format_pin_list(pins: &[VirtualPin]) -> String {
    if pins.is_empty() {
        return "no pins registered".to_string();
    }
    // The controller returns pins in no particular order.
    let mut sorted = pins.to_vec();
    sorted.sort_by_key(|pin| pin.number);

    let lines: Vec<String> = sorted
        .iter()
        .map(|pin| {
            format!(
                "pin {:>2}  {:<6}  {}",
                pin.number,
                mode_name(pin.mode),
                level_name(pin.level)
            )
        })
        .collect();
    lines.join("\n")
}

fn level_name(level: PinLevel) -> &'static str {
    match level {
        PinLevel::Low => "low",
        PinLevel::High => "high",
    }
}

fn mode_name(mode: PinMode) -> &'static str {
    match mode {
        PinMode::Input => "input",
        PinMode::Output => "output",
    }
}

fn edge_name(edge: PinEdge) -> &'static str {
    match edge {
        PinEdge::Rising => "rising",
        PinEdge::Falling => "falling",
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn empty_pin_list_says_so() {
        assert_eq!(format_pin_list(&[]), "no pins registered");
    }

    #[test]
    fn pin_list_is_sorted_by_number() {
        let pin = |number| VirtualPin {
            number,
            mode: PinMode::Input,
            level: PinLevel::High,
        };
        let text = format_pin_list(&[pin(22), pin(4)]);
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines, ["pin  4  input   high", "pin 22  input   high"]);
    }

    #[test]
    fn edge_message_names_the_edge() {
        let message = ServerMessage::PinEdge {
            number: 17,
            edge: PinEdge::Rising,
        };
        assert_eq!(format_message(&message), "pin 17: rising edge");
    }
}
