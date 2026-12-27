//! Draws the dashboard: the board, the pin panel, events and the input line.

use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Position, Rect};
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph};

use crate::gpio::VirtualPin;

use super::controls::{Button, ClickArea, Controls, Target};
use super::input::InputLine;

mod board;
mod panel;

use board::{BOARD_HEIGHT, draw_board};
use panel::{PANEL_HEIGHT, PANEL_WIDTH, draw_open_menu, draw_panel};

/// Buttons that are always shown, whichever pin is selected.
const BUTTONS: [(Button, &str); 3] = [
    (Button::StopAll, "Stop all"),
    (Button::Help, "Help"),
    (Button::Quit, "Quit"),
];

/// Everything the dashboard needs to draw one frame.
pub struct ViewState<'a> {
    pub pins: &'a [VirtualPin],
    pub log: &'a [String],
    pub input: &'a InputLine,
    pub controls: &'a Controls,
    /// Whether a sequence is repeating.
    pub is_repeating: bool,
    /// Whether the selected pin is blinking.
    pub is_blinking: bool,
}

/// Draws one frame and returns every area that reacts to a click.
pub fn draw(frame: &mut Frame, state: &ViewState) -> Vec<ClickArea> {
    let rows = Layout::vertical([
        Constraint::Length(BOARD_HEIGHT),
        Constraint::Min(PANEL_HEIGHT),
        Constraint::Length(3),
        Constraint::Length(3),
        Constraint::Length(1),
    ])
    .split(frame.area());
    let middle =
        Layout::horizontal([Constraint::Length(PANEL_WIDTH), Constraint::Min(20)]).split(rows[1]);

    let mut areas = draw_board(frame, rows[0], state.pins, state.controls.selected_pin);
    areas.extend(draw_panel(frame, middle[0], state));
    frame.render_widget(event_log(state.log, middle[1].height), middle[1]);
    areas.extend(draw_buttons(frame, rows[2]));
    frame.render_widget(input_box(state.input), rows[3]);
    frame.render_widget(status_line(state.is_repeating), rows[4]);

    // Place the cursor inside the input box, past the "> " prompt.
    if state.controls.time_edit.is_none() {
        let x = rows[3].x + 3 + state.input.cursor() as u16;
        frame.set_cursor_position(Position::new(x, rows[3].y + 1));
    }

    areas.extend(draw_open_menu(frame, middle[0], state.controls));
    areas
}

fn draw_buttons(frame: &mut Frame, area: Rect) -> Vec<ClickArea> {
    let mut areas = Vec::new();
    let mut x = area.x;
    for (button, label) in BUTTONS {
        // One border and one space on each side of the label.
        let width = label.len() as u16 + 4;
        // Buttons that do not fit in a narrow window are cut off.
        let button_area = Rect::new(x, area.y, width, area.height).intersection(area);
        let widget = Paragraph::new(format!(" {label}"))
            .block(Block::bordered())
            .style(Style::new().fg(Color::Cyan));
        frame.render_widget(widget, button_area);
        areas.push(ClickArea {
            area: button_area,
            target: Target::Button(button),
        });
        x += width;
    }
    areas
}

// Draws one line of text that can be clicked.
fn draw_target(
    frame: &mut Frame,
    area: Rect,
    text: &str,
    style: Style,
    target: Target,
) -> ClickArea {
    draw_text(frame, area, text, style);
    ClickArea { area, target }
}

// Skips anything outside a very small window instead of crashing.
fn draw_text(frame: &mut Frame, area: Rect, text: &str, style: Style) {
    let visible_area = area.intersection(frame.area());
    frame.render_widget(Paragraph::new(text).style(style), visible_area);
}

// Shows the newest lines that fit in the box (two rows are its borders).
fn event_log(log: &[String], height: u16) -> Paragraph<'_> {
    let visible = height.saturating_sub(2) as usize;
    let first = log.len().saturating_sub(visible);
    let lines: Vec<Line> = log[first..].iter().map(|text| log_line(text)).collect();
    Paragraph::new(lines).block(Block::bordered().title(" Events "))
}

// Errors are red, edges yellow, and the user's own commands are cyan.
fn log_line(text: &str) -> Line<'_> {
    let style = if text.starts_with("error") {
        Style::new().fg(Color::Red)
    } else if text.contains(" edge") {
        Style::new().fg(Color::Yellow)
    } else if text.starts_with("> ") {
        Style::new().fg(Color::Cyan)
    } else {
        Style::new()
    };
    Line::from(Span::styled(text, style))
}

fn input_box(input: &InputLine) -> Paragraph<'static> {
    Paragraph::new(format!("> {}", input.text())).block(Block::bordered().title(" Command "))
}

fn status_line(is_repeating: bool) -> Paragraph<'static> {
    let repeating = if is_repeating { "repeating  " } else { "" };
    let text = format!("{repeating}Click, or type and press Enter · Tab complete · ↑↓ history");
    Paragraph::new(text).style(Style::new().fg(Color::DarkGray))
}

#[cfg(test)]
mod test;
