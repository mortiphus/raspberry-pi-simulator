//! Draws the dashboard: pins, events, buttons and the input line.

use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Position, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Cell, Paragraph, Row, Table};

use crate::gpio::{PinLevel, PinMode, VirtualPin};

use super::controls::{Button, ClickArea, Controls, Target};
use super::input::InputLine;

mod form;

const BUTTONS: [(Button, &str); 6] = [
    (Button::AddPin, "Add pin"),
    (Button::SetHigh, "Set high"),
    (Button::SetLow, "Set low"),
    (Button::Stop, "Stop"),
    (Button::Help, "Help"),
    (Button::Quit, "Quit"),
];

/// Everything the dashboard needs to draw one frame.
pub struct ViewState<'a> {
    pub pins: &'a [VirtualPin],
    pub log: &'a [String],
    pub input: &'a InputLine,
    pub controls: &'a Controls,
    pub is_repeating: bool,
}

/// Draws one frame and returns every area that reacts to a click.
pub fn draw(frame: &mut Frame, state: &ViewState) -> Vec<ClickArea> {
    let rows = Layout::vertical([
        Constraint::Min(5),
        Constraint::Length(3),
        Constraint::Length(3),
        Constraint::Length(1),
    ])
    .split(frame.area());
    let top = Layout::horizontal([Constraint::Length(34), Constraint::Min(20)]).split(rows[0]);

    let mut areas = draw_pins(frame, top[0], state);
    frame.render_widget(event_log(state.log, top[1].height), top[1]);
    areas.extend(draw_buttons(frame, rows[1], state));
    frame.render_widget(input_box(state.input), rows[2]);
    frame.render_widget(status_line(state.is_repeating), rows[3]);

    // Place the cursor inside the input box, past the "> " prompt.
    let x = rows[2].x + 3 + state.input.cursor() as u16;
    frame.set_cursor_position(Position::new(x, rows[2].y + 1));

    // While the form is open, only the form itself can be clicked.
    match &state.controls.form {
        Some(form) => form::draw_form(frame, form, state.pins),
        None => areas,
    }
}

fn draw_pins(frame: &mut Frame, area: Rect, state: &ViewState) -> Vec<ClickArea> {
    // Two rows are borders and one is the header.
    let visible = area.height.saturating_sub(3) as usize;
    // The window may have grown since the last scroll, so limit it again.
    let last_offset = state.pins.len().saturating_sub(visible);
    let offset = state.controls.pin_scroll.min(last_offset);
    let shown: Vec<&VirtualPin> = state.pins.iter().skip(offset).take(visible).collect();

    let selected_pin = state.controls.selected_pin;
    let rows = shown
        .iter()
        .map(|pin| pin_row(pin, selected_pin == Some(pin.number)))
        .collect();
    frame.render_widget(pin_table(rows), area);

    shown
        .iter()
        .enumerate()
        .map(|(index, pin)| ClickArea {
            area: Rect::new(
                area.x + 1,
                area.y + 2 + index as u16,
                area.width.saturating_sub(2),
                1,
            ),
            target: Target::Pin(pin.number),
        })
        .collect()
}

fn pin_table(rows: Vec<Row<'static>>) -> Table<'static> {
    let header =
        Row::new(["Pin", "Mode", "Level"]).style(Style::new().add_modifier(Modifier::BOLD));
    let widths = [
        Constraint::Length(5),
        Constraint::Length(8),
        Constraint::Min(6),
    ];
    Table::new(rows, widths)
        .header(header)
        .block(Block::bordered().title(" Pins (click to select) "))
}

fn pin_row(pin: &VirtualPin, is_selected: bool) -> Row<'static> {
    let mode = match pin.mode {
        PinMode::Input => "input",
        PinMode::Output => "output",
    };
    let (level, color) = match pin.level {
        PinLevel::High => ("● high", Color::Green),
        PinLevel::Low => ("○ low", Color::DarkGray),
    };
    let row = Row::new([
        Cell::from(pin.number.to_string()),
        Cell::from(mode),
        Cell::from(level).style(Style::new().fg(color)),
    ]);
    if is_selected {
        row.style(Style::new().add_modifier(Modifier::REVERSED))
    } else {
        row
    }
}

fn draw_buttons(frame: &mut Frame, area: Rect, state: &ViewState) -> Vec<ClickArea> {
    let mut areas = Vec::new();
    let mut x = area.x;
    for (button, label) in BUTTONS {
        // One border and one space on each side of the label.
        let width = label.len() as u16 + 4;
        // Buttons that do not fit in a narrow window are cut off.
        let button_area = Rect::new(x, area.y, width, area.height).intersection(area);

        let needs_pin = matches!(button, Button::SetHigh | Button::SetLow);
        let is_enabled = !needs_pin || state.controls.selected_pin.is_some();
        let color = if is_enabled {
            Color::Cyan
        } else {
            Color::DarkGray
        };

        let widget = Paragraph::new(format!(" {label}"))
            .block(Block::bordered())
            .style(Style::new().fg(color));
        frame.render_widget(widget, button_area);
        areas.push(ClickArea {
            area: button_area,
            target: Target::Button(button),
        });
        x += width;
    }
    areas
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
