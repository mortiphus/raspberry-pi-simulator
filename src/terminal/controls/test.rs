use ratatui::crossterm::event::KeyModifiers;

use super::*;
use crate::gpio::{PinLevel, PinMode};

fn pins(numbers: std::ops::Range<u32>) -> Vec<VirtualPin> {
    numbers
        .map(|number| VirtualPin {
            number,
            mode: PinMode::Input,
            level: PinLevel::Low,
        })
        .collect()
}

fn click_target(controls: &mut Controls, target: Target, pins: &[VirtualPin]) -> Outcome {
    click(controls, Some(target), pins)
}

fn mouse_event(kind: MouseEventKind) -> MouseEvent {
    MouseEvent {
        kind,
        column: 0,
        row: 0,
        modifiers: KeyModifiers::NONE,
    }
}

#[test]
fn set_buttons_need_a_selected_pin() {
    let mut controls = Controls::default();
    let pins = pins(4..5);
    let set_high = Target::Button(Button::SetHigh);
    assert_eq!(
        click_target(&mut controls, set_high, &pins),
        Outcome::Nothing
    );

    click_target(&mut controls, Target::Pin(4), &pins);
    assert_eq!(
        click_target(&mut controls, set_high, &pins),
        Outcome::Submit("set 4 high".to_string())
    );
}

#[test]
fn form_choices_become_a_register_command() {
    let mut controls = Controls::default();
    let pins = pins(0..2);
    click_target(&mut controls, Target::Button(Button::AddPin), &pins);

    // Pins 0 and 1 are taken, so entry 1 in the menu is pin 3.
    click_target(&mut controls, Target::Field(Field::Number), &pins);
    click_target(&mut controls, Target::MenuItem(1), &pins);
    click_target(&mut controls, Target::Field(Field::Mode), &pins);
    click_target(&mut controls, Target::MenuItem(1), &pins);

    assert_eq!(
        click_target(&mut controls, Target::ConfirmForm, &pins),
        Outcome::Submit("register 3 output low".to_string())
    );
    assert!(controls.form.is_none());
    assert_eq!(controls.selected_pin, Some(3));
}

#[test]
fn confirming_does_nothing_when_every_number_is_taken() {
    let mut controls = Controls::default();
    let pins = pins(0..LAST_GPIO_NUMBER + 1);
    click_target(&mut controls, Target::Button(Button::AddPin), &pins);
    assert_eq!(
        click_target(&mut controls, Target::ConfirmForm, &pins),
        Outcome::Nothing
    );
}

#[test]
fn clicking_elsewhere_closes_the_menu_but_keeps_the_form() {
    let mut controls = Controls::default();
    click_target(&mut controls, Target::Button(Button::AddPin), &[]);
    click_target(&mut controls, Target::Field(Field::Level), &[]);
    click(&mut controls, None, &[]);
    assert!(controls.form.unwrap().menu.is_none());
}

#[test]
fn overlapping_areas_use_the_one_drawn_last() {
    let area = Rect::new(0, 0, 5, 1);
    let areas = [Target::ConfirmForm, Target::MenuItem(2)].map(|target| ClickArea { area, target });
    assert_eq!(
        target_at(&areas, Position::new(1, 0)),
        Some(Target::MenuItem(2))
    );
    assert_eq!(target_at(&areas, Position::new(9, 9)), None);
}

#[test]
fn wheel_scrolls_pins_and_stops_at_both_ends() {
    let mut controls = Controls::default();
    let pins = pins(0..3);
    // Two of the three pins fit on screen, so only one step is possible.
    let areas = [0, 1].map(|number| ClickArea {
        area: Rect::new(0, number as u16, 5, 1),
        target: Target::Pin(number),
    });

    for _ in 0..4 {
        let down = mouse_event(MouseEventKind::ScrollDown);
        handle_mouse(&mut controls, &areas, &pins, down);
    }
    assert_eq!(controls.pin_scroll, 1);

    for _ in 0..4 {
        handle_mouse(
            &mut controls,
            &areas,
            &pins,
            mouse_event(MouseEventKind::ScrollUp),
        );
    }
    assert_eq!(controls.pin_scroll, 0);
}

#[test]
fn a_click_acts_when_the_button_is_released() {
    let mut controls = Controls::default();
    let areas = [ClickArea {
        area: Rect::new(0, 0, 5, 1),
        target: Target::Button(Button::Quit),
    }];
    let press = mouse_event(MouseEventKind::Down(MouseButton::Left));
    let release = mouse_event(MouseEventKind::Up(MouseButton::Left));
    assert_eq!(
        handle_mouse(&mut controls, &areas, &[], press),
        Outcome::Nothing
    );
    assert_eq!(
        handle_mouse(&mut controls, &areas, &[], release),
        Outcome::Quit
    );
}
