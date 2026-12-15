mod gpio;

use gpio::{GpioController, GpioError, PinLevel, PinMode, VirtualPin};

fn main() -> Result<(), GpioError> {
    let mut controller = GpioController::default();

    controller.register_pin(VirtualPin {
        number: 17,
        mode: PinMode::Output,
        level: PinLevel::Low,
    })?;

    let edge = controller.set_pin_level(17, PinLevel::High)?;
    println!("Pin 17 edge: {edge:?}");

    Ok(())
}
