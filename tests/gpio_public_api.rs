/// Tests for the public API of the Raspberry Pi GPIO simulator.
use raspberry_pi_simulator::gpio::{
    GpioController, GpioError, PinEdge, PinLevel, PinMode, VirtualPin,
};

#[test]
fn test_register_and_set_pin() -> Result<(), GpioError> {
    let mut controller = GpioController::default();

    controller.register_pin(VirtualPin {
        number: 17,
        mode: PinMode::Input,
        level: PinLevel::Low,
    })?;

    let edge = controller.set_pin_level(17, PinLevel::High)?;
    assert_eq!(edge, Some(PinEdge::Rising));

    Ok(())
}
