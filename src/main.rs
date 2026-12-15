/// Example usage of the Raspberry Pi GPIO simulator.
use raspberry_pi_simulator::gpio::{GpioController, GpioError, PinLevel, PinMode, VirtualPin};

fn main() -> Result<(), GpioError> {
    let mut controller = GpioController::default();

    controller.register_pin(VirtualPin {
        number: 17,
        mode: PinMode::Output,
        level: PinLevel::Low,
    })?;

    controller.register_pin(VirtualPin {
        number: 18,
        mode: PinMode::Output,
        level: PinLevel::Low,
    })?;

    let edge = controller.set_pin_level(17, PinLevel::High)?;
    match edge {
        Some(edge) => println!("Pin 17 edge: {edge:?}"),
        None => println!("Pin 17 edge: None"),
    }

    for pin in controller.get_pins() {
        println!(
            "Pin {}: mode: {:?}, level: {:?}",
            pin.number, pin.mode, pin.level
        );
    }

    Ok(())
}
