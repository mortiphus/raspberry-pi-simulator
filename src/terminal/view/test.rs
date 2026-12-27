use ratatui::Terminal;
use ratatui::backend::TestBackend;

use super::*;
use crate::gpio::{PinLevel, PinMode};
use crate::terminal::controls::{Field, field_options};

// Draws one frame on a fake screen. Returns its rows and click areas.
fn render_with(
    pins: &[VirtualPin],
    log: &[String],
    controls: &Controls,
    size: (u16, u16),
) -> (Vec<String>, Vec<ClickArea>) {
    let state = ViewState {
        pins,
        log,
        input: &InputLine::default(),
        controls,
        is_repeating: false,
        is_blinking: false,
    };
    let mut terminal = Terminal::new(TestBackend::new(size.0, size.1)).unwrap();
    let mut areas = Vec::new();
    terminal.draw(|frame| areas = draw(frame, &state)).unwrap();

    let rows = terminal
        .backend()
        .buffer()
        .content()
        .chunks(size.0 as usize)
        .map(|row| row.iter().map(|cell| cell.symbol()).collect())
        .collect();
    (rows, areas)
}

fn render(pins: &[VirtualPin], log: &[String]) -> Vec<String> {
    render_with(pins, log, &Controls::default(), (80, 24)).0
}

// Reads the text drawn inside an area. Every cell here is one character.
fn text_in(rows: &[String], area: Rect) -> String {
    (area.y..area.bottom())
        .map(|y| {
            let row = rows[y as usize].chars();
            row.skip(area.x as usize)
                .take(area.width as usize)
                .collect::<String>()
        })
        .collect()
}

fn input_pins(count: u32) -> Vec<VirtualPin> {
    (0..count)
        .map(|number| VirtualPin {
            number,
            mode: PinMode::Input,
            level: PinLevel::Low,
        })
        .collect()
}

fn controls_with_menu(field: Field) -> Controls {
    Controls {
        selected_pin: Some(17),
        open_menu: Some(field),
        ..Controls::default()
    }
}

fn find_area(areas: &[ClickArea], target: Target) -> Rect {
    let found = areas.iter().find(|area| area.target == target);
    found.expect("target should be on screen").area
}

#[test]
fn board_and_log_lines_appear_on_screen() {
    let pins = [VirtualPin {
        number: 17,
        mode: PinMode::Output,
        level: PinLevel::High,
    }];
    let log = ["registered pin 17".to_string()];
    let screen = render(&pins, &log).join("\n");

    assert!(screen.contains("Raspberry Pi"));
    assert!(screen.contains("registered pin 17"));
}

#[test]
fn only_the_newest_log_lines_are_shown() {
    let log: Vec<String> = (0..50).map(|number| format!("line {number}")).collect();
    let screen = render(&[], &log).join("\n");

    assert!(screen.contains("line 49"));
    assert!(!screen.contains("line 0\n"));
}

#[test]
fn button_areas_match_where_the_labels_are_drawn() {
    let (rows, areas) = render_with(&[], &[], &Controls::default(), (80, 24));
    for (button, label) in BUTTONS {
        let found = areas
            .iter()
            .find(|area| area.target == Target::Button(button))
            .unwrap();
        assert!(text_in(&rows, found.area).contains(label));
    }
}

#[test]
fn every_gpio_pin_can_be_clicked_where_its_number_is_drawn() {
    let (rows, areas) = render_with(&[], &[], &Controls::default(), (80, 24));
    for number in 0..=27 {
        let area = find_area(&areas, Target::Pin(number));
        assert_eq!(text_in(&rows, area).trim(), number.to_string());
    }
}

#[test]
fn panel_shows_the_selected_pin() {
    let pins = [VirtualPin {
        number: 17,
        mode: PinMode::Output,
        level: PinLevel::High,
    }];
    let controls = Controls {
        selected_pin: Some(17),
        ..Controls::default()
    };
    let (rows, areas) = render_with(&pins, &[], &controls, (80, 24));
    let screen = rows.join("\n");

    assert!(screen.contains("GPIO 17 (header pin 11)"));
    assert!(screen.contains("● high"));
    let start = find_area(&areas, Target::Button(Button::StartSwitching));
    assert_eq!(text_in(&rows, start).trim(), "Start switching");
}

#[test]
fn every_menu_item_fits_on_a_normal_screen() {
    for field in [Field::Mode, Field::HighTime, Field::LowTime] {
        let (rows, areas) = render_with(&[], &[], &controls_with_menu(field), (80, 24));
        for (index, option) in field_options(field).iter().enumerate() {
            let area = find_area(&areas, Target::MenuItem(index));
            assert_eq!(text_in(&rows, area).trim(), option);
        }
    }
}

#[test]
fn tiny_windows_do_not_crash() {
    for width in (1..90).step_by(3) {
        for height in 1..26 {
            let controls = controls_with_menu(Field::LowTime);
            render_with(&input_pins(3), &[], &controls, (width, height));
        }
    }
}
