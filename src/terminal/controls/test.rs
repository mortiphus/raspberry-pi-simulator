use super::*;
use crate::gpio::{PinLevel, PinMode};

// Clicks a target by giving it an area of its own.
fn click(controls: &mut Controls, target: Target, pins: &[VirtualPin]) -> Outcome {
    let areas = [ClickArea {
        area: Rect::new(0, 0, 1, 1),
        target,
    }];
    handle_click(controls, &areas, pins, Position::new(0, 0))
}

fn type_time(controls: &mut Controls, field: Field, text: &str) -> Outcome {
    click(controls, Target::TimeBox(field), &[]);
    for letter in text.chars() {
        press(controls, KeyCode::Char(letter));
    }
    press(controls, KeyCode::Enter).unwrap()
}

fn press(controls: &mut Controls, code: KeyCode) -> Option<Outcome> {
    handle_panel_key(controls, KeyEvent::new(code, KeyModifiers::NONE))
}

fn with_selected_pin(number: u32) -> Controls {
    Controls {
        selected_pin: Some(number),
        ..Controls::default()
    }
}

fn submit(lines: &[&str]) -> Outcome {
    Outcome::Submit(lines.iter().map(|line| line.to_string()).collect())
}

const START: Target = Target::Button(Button::StartSwitching);

#[test]
fn starting_an_unused_pin_sets_it_up_first() {
    let mut controls = Controls::default();
    assert_eq!(click(&mut controls, START, &[]), Outcome::Nothing);

    click(&mut controls, Target::Pin(17), &[]);
    assert_eq!(
        click(&mut controls, START, &[]),
        submit(&["register 17 output", "blink 17 500 500"])
    );
}

#[test]
fn a_pin_in_use_is_not_set_up_again() {
    let mut controls = with_selected_pin(4);
    let pins = [VirtualPin {
        number: 4,
        mode: PinMode::Input,
        level: PinLevel::Low,
    }];
    let high = Target::Button(Button::SetHigh);
    assert_eq!(click(&mut controls, high, &pins), submit(&["set 4 high"]));
}

#[test]
fn dropdown_choices_change_the_command() {
    let mut controls = with_selected_pin(17);
    click(&mut controls, Target::Dropdown(Field::Mode), &[]);
    click(&mut controls, Target::MenuItem(1), &[]);
    click(&mut controls, Target::Dropdown(Field::HighTime), &[]);
    click(&mut controls, Target::MenuItem(4), &[]);

    assert_eq!(
        click(&mut controls, START, &[]),
        submit(&["register 17 input", "blink 17 2000 500"])
    );
}

#[test]
fn typed_times_are_in_seconds() {
    let mut controls = with_selected_pin(17);
    assert_eq!(
        type_time(&mut controls, Field::LowTime, "1.25"),
        Outcome::Nothing
    );
    assert_eq!(controls.settings().low_time, Duration::from_millis(1250));
}

#[test]
fn clicking_start_saves_the_time_being_typed() {
    let mut controls = with_selected_pin(17);
    click(&mut controls, Target::TimeBox(Field::HighTime), &[]);
    press(&mut controls, KeyCode::Char('3'));
    assert_eq!(
        click(&mut controls, START, &[]),
        submit(&["register 17 output", "blink 17 3000 500"])
    );
}

#[test]
fn bad_times_show_an_error_and_keep_the_old_time() {
    let mut controls = with_selected_pin(17);
    for text in ["0", "1.2.3", ".", "9999999"] {
        let outcome = type_time(&mut controls, Field::HighTime, text);
        assert!(matches!(outcome, Outcome::ShowError(_)), "{text}");
    }
    assert_eq!(controls.settings(), PinSettings::default());
}

#[test]
fn escape_cancels_typing_and_an_empty_box_keeps_the_time() {
    let mut controls = with_selected_pin(17);
    click(&mut controls, Target::TimeBox(Field::HighTime), &[]);
    press(&mut controls, KeyCode::Char('9'));
    press(&mut controls, KeyCode::Esc);
    type_time(&mut controls, Field::HighTime, "");
    assert_eq!(controls.settings(), PinSettings::default());
}

#[test]
fn keys_go_to_the_command_line_when_no_time_is_being_typed() {
    let mut controls = with_selected_pin(17);
    assert_eq!(press(&mut controls, KeyCode::Char('1')), None);

    click(&mut controls, Target::TimeBox(Field::HighTime), &[]);
    let ctrl_c = KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL);
    assert_eq!(handle_panel_key(&mut controls, ctrl_c), None);
}

#[test]
fn each_pin_keeps_its_own_times() {
    let mut controls = with_selected_pin(17);
    type_time(&mut controls, Field::HighTime, "2");
    click(&mut controls, Target::Pin(4), &[]);
    assert_eq!(controls.settings(), PinSettings::default());
    click(&mut controls, Target::Pin(17), &[]);
    assert_eq!(controls.settings().high_time, Duration::from_secs(2));
}

#[test]
fn clicking_elsewhere_closes_the_menu() {
    let mut controls = with_selected_pin(17);
    click(&mut controls, Target::Dropdown(Field::Mode), &[]);
    assert_eq!(controls.open_menu, Some(Field::Mode));
    handle_click(&mut controls, &[], &[], Position::new(0, 0));
    assert_eq!(controls.open_menu, None);
}

#[test]
fn overlapping_areas_use_the_one_drawn_last() {
    let area = Rect::new(0, 0, 5, 1);
    let areas = [START, Target::MenuItem(2)].map(|target| ClickArea { area, target });
    let position = Position::new(1, 0);
    assert_eq!(target_at(&areas, position), Some(Target::MenuItem(2)));
}
