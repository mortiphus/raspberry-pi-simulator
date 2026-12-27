//! Draws the dashboard: a pin table, an event log and the input line.

use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Position};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Cell, Paragraph, Row, Table};

use crate::gpio::{PinLevel, PinMode, VirtualPin};

use super::input::InputLine;

/// Everything the dashboard needs to draw one frame.
pub struct ViewState<'a> {
    pub pins: &'a [VirtualPin],
    pub log: &'a [String],
    pub input: &'a InputLine,
    pub is_repeating: bool,
}

/// Draws one frame.
pub fn draw(frame: &mut Frame, state: &ViewState) {
    let rows = Layout::vertical([
        Constraint::Min(5),
        Constraint::Length(3),
        Constraint::Length(1),
    ])
    .split(frame.area());
    let top = Layout::horizontal([Constraint::Length(34), Constraint::Min(20)]).split(rows[0]);

    frame.render_widget(pin_table(state.pins), top[0]);
    frame.render_widget(event_log(state.log, top[1].height), top[1]);
    frame.render_widget(input_box(state.input), rows[1]);
    frame.render_widget(status_line(state.is_repeating), rows[2]);

    // Place the cursor inside the input box, past the "> " prompt.
    let x = rows[1].x + 3 + state.input.cursor() as u16;
    frame.set_cursor_position(Position::new(x, rows[1].y + 1));
}

fn pin_table(pins: &[VirtualPin]) -> Table<'static> {
    let header =
        Row::new(["Pin", "Mode", "Level"]).style(Style::new().add_modifier(Modifier::BOLD));
    let rows: Vec<Row> = pins.iter().map(pin_row).collect();
    let widths = [
        Constraint::Length(5),
        Constraint::Length(8),
        Constraint::Min(6),
    ];
    Table::new(rows, widths)
        .header(header)
        .block(Block::bordered().title(" Pins "))
}

fn pin_row(pin: &VirtualPin) -> Row<'static> {
    let mode = match pin.mode {
        PinMode::Input => "input",
        PinMode::Output => "output",
    };
    let (level, color) = match pin.level {
        PinLevel::High => ("● high", Color::Green),
        PinLevel::Low => ("○ low", Color::DarkGray),
    };
    Row::new([
        Cell::from(pin.number.to_string()),
        Cell::from(mode),
        Cell::from(level).style(Style::new().fg(color)),
    ])
}

// Shows the newest lines that fit in the box (two rows are its borders).
fn event_log(log: &[String], height: u16) -> Paragraph<'_> {
    let visible = height.saturating_sub(2) as usize;
    let first = log.len().saturating_sub(visible);
    let lines: Vec<Line> = log[first..].iter().map(|text| log_line(text)).collect();
    Paragraph::new(lines).block(Block::bordered().title(" Events "))
}

// Errors are red, edges yellow, and the user's own commands are dimmed.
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
    let text =
        format!("{repeating}Enter run · Tab complete · ↑↓ history · Ctrl-C quit · type help");
    Paragraph::new(text).style(Style::new().fg(Color::DarkGray))
}

#[cfg(test)]
mod test;
