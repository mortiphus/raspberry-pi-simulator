//! Defines the basic types for representing virtual GPIO pins and their state.

use serde::{Deserialize, Serialize};

/// The direction a virtual GPIO pin uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PinMode {
    Input,
    Output,
}

/// The current logic level of a virtual GPIO pin.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PinLevel {
    Low,
    High,
}

/// The edge detected on a virtual GPIO pin when its level changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PinEdge {
    Rising,
    Falling,
}

/// A virtual GPIO pin and its current state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct VirtualPin {
    pub number: u32,
    pub mode: PinMode,
    pub level: PinLevel,
}

impl VirtualPin {
    /// Changes the pin level and reports the edge if applicable.
    pub fn set_level(&mut self, level: PinLevel) -> Option<PinEdge> {
        let edge = match (self.level, level) {
            (PinLevel::Low, PinLevel::High) => Some(PinEdge::Rising),
            (PinLevel::High, PinLevel::Low) => Some(PinEdge::Falling),
            _ => None,
        };
        self.level = level;
        edge
    }
}

mod controller;
mod header;
pub use controller::{GpioController, GpioError};
pub use header::{HEADER_PINS, HeaderPin, physical_number};

#[cfg(test)]
mod tests;
