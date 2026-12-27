use ratatui::Terminal;
use ratatui::backend::TestBackend;

use super::*;

// Draws one frame on a fake screen and returns its text, one string per row.
fn render(pins: &[VirtualPin], log: &[String]) -> Vec<String> {
    let input = InputLine::default();
    let state = ViewState {
        pins,
        log,
        input: &input,
        is_repeating: false,
    };
    let mut terminal = Terminal::new(TestBackend::new(80, 12)).unwrap();
    terminal.draw(|frame| draw(frame, &state)).unwrap();

    let buffer = terminal.backend().buffer().clone();
    buffer
        .content()
        .chunks(80)
        .map(|row| row.iter().map(|cell| cell.symbol()).collect())
        .collect()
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
