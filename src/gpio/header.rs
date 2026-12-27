//! The 40-pin header found on current Raspberry Pi boards.

/// What one pin on the header is connected to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeaderPin {
    Power3V3,
    Power5V,
    Ground,
    /// A pin programs can use, by its GPIO number.
    Gpio(u32),
}

use HeaderPin::{Gpio, Ground, Power3V3, Power5V};

/// Every header pin in order, so physical pin 1 is at index 0.
///
/// On the board, odd pins form one row and even pins the other.
#[rustfmt::skip]
pub const HEADER_PINS: [HeaderPin; 40] = [
    Power3V3, Power5V, // 1, 2
    Gpio(2), Power5V, // 3, 4
    Gpio(3), Ground, // 5, 6
    Gpio(4), Gpio(14), // 7, 8
    Ground, Gpio(15), // 9, 10
    Gpio(17), Gpio(18), // 11, 12
    Gpio(27), Ground, // 13, 14
    Gpio(22), Gpio(23), // 15, 16
    Power3V3, Gpio(24), // 17, 18
    Gpio(10), Ground, // 19, 20
    Gpio(9), Gpio(25), // 21, 22
    Gpio(11), Gpio(8), // 23, 24
    Ground, Gpio(7), // 25, 26
    Gpio(0), Gpio(1), // 27, 28
    Gpio(5), Ground, // 29, 30
    Gpio(6), Gpio(12), // 31, 32
    Gpio(13), Ground, // 33, 34
    Gpio(19), Gpio(16), // 35, 36
    Gpio(26), Gpio(20), // 37, 38
    Ground, Gpio(21), // 39, 40
];

/// Finds the physical position, from 1 to 40, of a GPIO number.
pub fn physical_number(gpio_number: u32) -> Option<usize> {
    HEADER_PINS
        .iter()
        .position(|pin| *pin == Gpio(gpio_number))
        .map(|index| index + 1)
}

#[cfg(test)]
mod test;
