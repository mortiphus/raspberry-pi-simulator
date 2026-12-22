//! Manages registered virtual GPIO pins, enforcing unique numbers and reporting level changes.

use std::collections::HashMap;

use super::{PinEdge, PinLevel, VirtualPin};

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
