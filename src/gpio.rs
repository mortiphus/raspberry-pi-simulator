//! Defines the basic types for representing virtual GPIO pins and their state.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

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

/// Manages a collection of virtual GPIO pins.
#[derive(Debug, Default)]
pub struct GpioController {
    pins: HashMap<u32, VirtualPin>,
}

/// Errors that can occur when managing virtual pins.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GpioError {
    PinAlreadyRegistered { number: u32 },
    PinNotRegistered { number: u32 },
}

impl GpioController {
    /// Registers a new virtual pin with the controller.
    pub fn register_pin(&mut self, pin: VirtualPin) -> Result<(), GpioError> {
        if self.pins.contains_key(&pin.number) {
            return Err(GpioError::PinAlreadyRegistered { number: pin.number });
        }
        self.pins.insert(pin.number, pin);
        Ok(())
    }

    /// Retrieves a virtual pin by its number. If found, returns a reference to the pin.
    /// Returns `None` if the pin is not registered.
    pub fn get_pin(&self, number: u32) -> Option<&VirtualPin> {
        self.pins.get(&number)
    }

    /// Changes a registered pin's level and reports the edge if applicable.
    /// Returns an error if the pin is not registered.
    pub fn set_pin_level(
        &mut self,
        number: u32,
        level: PinLevel,
    ) -> Result<Option<PinEdge>, GpioError> {
        if let Some(pin) = self.pins.get_mut(&number) {
            Ok(pin.set_level(level))
        } else {
            Err(GpioError::PinNotRegistered { number })
        }
    }

    /// Returns all registered pins in no particular order.
    pub fn get_pins(&self) -> impl Iterator<Item = &VirtualPin> {
        self.pins.values()
    }
}

#[cfg(test)]
mod tests {

    use super::*;

    // Checks that a low-to-high change reports a rising edge.
    #[test]
    fn reports_rising_edge() {
        let mut pin = VirtualPin {
            number: 1,
            mode: PinMode::Output,
            level: PinLevel::Low,
        };
        assert_eq!(pin.set_level(PinLevel::High), Some(PinEdge::Rising));
        assert_eq!(pin.level, PinLevel::High);
    }

    // Checks that a high-to-low change reports a falling edge.
    #[test]
    fn reports_falling_edge() {
        let mut pin = VirtualPin {
            number: 1,
            mode: PinMode::Output,
            level: PinLevel::High,
        };
        assert_eq!(pin.set_level(PinLevel::Low), Some(PinEdge::Falling));
        assert_eq!(pin.level, PinLevel::Low);
    }

    // Checks that setting the current level reports no edge.
    #[test]
    fn reports_no_edge_when_level_unchanged() {
        let mut pin: VirtualPin = VirtualPin {
            number: 1,
            mode: PinMode::Output,
            level: PinLevel::Low,
        };
        assert_eq!(pin.set_level(PinLevel::Low), None);
        assert_eq!(pin.level, PinLevel::Low);
    }

    fn test_pin(number: u32) -> VirtualPin {
        VirtualPin {
            number,
            mode: PinMode::Output,
            level: PinLevel::Low,
        }
    }

    // Checks that a new pin is registered successfully.
    #[test]
    fn registers_new_pin() {
        let mut controller = GpioController::default();

        assert_eq!(controller.register_pin(test_pin(17)), Ok(()));
    }

    // Checks that a pin number cannot be registered twice.
    #[test]
    fn rejects_duplicate_pin_number() {
        let mut controller = GpioController::default();

        assert_eq!(controller.register_pin(test_pin(17)), Ok(()));
        assert_eq!(
            controller.register_pin(test_pin(17)),
            Err(GpioError::PinAlreadyRegistered { number: 17 })
        );
    }

    #[test]
    /// Checks that a registered pin can be retrieved successfully.
    fn retrieves_registered_pin() {
        let mut controller = GpioController::default();
        let pin: VirtualPin = test_pin(17);
        controller.register_pin(pin).unwrap();
        assert!(controller.get_pin(17).is_some());
    }

    /// Checks that retrieving an unregistered pin returns `None`.
    #[test]
    fn retrieves_unregistered_pin() {
        let controller = GpioController::default();
        assert!(controller.get_pin(17).is_none());
    }

    // Checks that the controller changes a pin's level and reports the correct edge.
    #[test]
    fn changes_pin_level_and_reports_edge() {
        let mut controller = GpioController::default();
        let pin: VirtualPin = test_pin(17);
        controller.register_pin(pin).unwrap();

        // Change the pin level to High and check the reported edge.
        assert_eq!(
            controller.set_pin_level(17, PinLevel::High),
            Ok(Some(PinEdge::Rising))
        );

        // Checks that the pin level is correctly updated after changing it.
        assert_eq!(controller.get_pin(17).unwrap().level, PinLevel::High);
        assert_eq!(controller.set_pin_level(17, PinLevel::High), Ok(None));

        // Change the pin level to Low and check the reported edge.
        assert_eq!(
            controller.set_pin_level(17, PinLevel::Low),
            Ok(Some(PinEdge::Falling))
        );
    }

    /// Checks that changing the level of an unregistered pin returns an error.
    #[test]
    fn changing_level_of_unregistered_pin_returns_error() {
        let mut controller = GpioController::default();
        assert_eq!(
            controller.set_pin_level(17, PinLevel::High),
            Err(GpioError::PinNotRegistered { number: 17 })
        );
    }

    /// Checks that the controller returns all registered pins.
    #[test]
    fn lists_all_registered_pins() {
        let mut controller = GpioController::default();
        controller.register_pin(test_pin(17)).unwrap();
        controller.register_pin(test_pin(18)).unwrap();

        let mut numbers: Vec<u32> = controller.get_pins().map(|pin| pin.number).collect();
        numbers.sort();
        assert_eq!(numbers, vec![17, 18]);
    }
}
