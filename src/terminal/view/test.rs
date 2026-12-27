use ratatui::Terminal;
use ratatui::backend::TestBackend;

use super::*;
use crate::terminal::controls::{AddPinForm, Field, OpenMenu};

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

fn form_with_menu(field: Field) -> Controls {
    Controls {
        form: Some(AddPinForm {
            number: "0".to_string(),
            mode: "input".to_string(),
            level: "low".to_string(),
            menu: Some(OpenMenu { field, scroll: 3 }),
        }),
        ..Controls::default()
    }
}

#[test]
fn pins_and_log_lines_appear_on_screen() {
    let pins = [VirtualPin {
        number: 17,
        mode: PinMode::Output,
        level: PinLevel::High,
    }];
    let log = ["registered pin 17".to_string()];
    let screen = render(&pins, &log).join("\n");

    assert!(screen.contains("Pins"));
    assert!(screen.contains("17"));
    assert!(screen.contains("● high"));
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
fn pin_areas_follow_the_scroll_position() {
    let controls = Controls {
        pin_scroll: 5,
        ..Controls::default()
    };
    let (rows, areas) = render_with(&input_pins(28), &[], &controls, (80, 24));
    assert_eq!(areas[0].target, Target::Pin(5));
    assert!(text_in(&rows, areas[0].area).starts_with("5 "));
}

#[test]
fn menu_areas_match_their_options_and_block_the_dashboard() {
    let controls = form_with_menu(Field::Number);
    let (rows, areas) = render_with(&[], &[], &controls, (80, 24));

    let items: Vec<&ClickArea> = areas
        .iter()
        .filter(|area| matches!(area.target, Target::MenuItem(_)))
        .collect();
    assert_eq!(items.len(), 8);
    assert_eq!(items[0].target, Target::MenuItem(3));
    assert_eq!(text_in(&rows, items[0].area).trim(), "3");
    assert!(
        !areas
            .iter()
            .any(|area| matches!(area.target, Target::Button(_)))
    );
}

#[test]
fn tiny_windows_do_not_crash() {
    for width in 1..40 {
        for height in 1..20 {
            let controls = form_with_menu(Field::Number);
            render_with(&input_pins(3), &[], &controls, (width, height));
            render_with(&input_pins(3), &[], &Controls::default(), (width, height));
        }
    }
}
