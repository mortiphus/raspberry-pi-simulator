//! Draws the panel that controls the selected pin.

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::widgets::{Block, Clear};

use crate::gpio::{PinLevel, PinMode, VirtualPin, physical_number};
use crate::terminal::controls::{
    Button, ClickArea, Controls, Field, Target, field_options, seconds_text,
};

use super::{ViewState, draw_target, draw_text};

/// Height of the panel, including its border.
pub const PANEL_HEIGHT: u16 = 8;
pub const PANEL_WIDTH: u16 = 41;

/// How far the boxes sit from the panel's left edge, past their labels.
const BOX_LEFT: u16 = 11;
const BOX_WIDTH: u16 = 9;
const ARROW_WIDTH: u16 = 3;

/// Draws the panel and returns its clickable areas.
pub fn draw_panel(frame: &mut Frame, area: Rect, state: &ViewState) -> Vec<ClickArea> {
    let Some(number) = state.controls.selected_pin else {
        frame.render_widget(Block::bordered().title(" No pin selected "), area);
        let line = Rect::new(area.x + 2, area.y + 1, area.width.saturating_sub(3), 1);
        draw_text(
            frame,
            line,
            "Click a numbered pin on the board.",
            Style::new(),
        );
        return Vec::new();
    };

    let title = match physical_number(number) {
        Some(position) => format!(" GPIO {number} (header pin {position}) "),
        None => format!(" GPIO {number} "),
    };
    frame.render_widget(Block::bordered().title(title), area);

    let pin = state.pins.iter().find(|pin| pin.number == number);
    let status = Rect::new(area.x + 2, area.y + 1, area.width.saturating_sub(3), 1);
    draw_text(
        frame,
        status,
        &status_text(pin, state.is_blinking),
        Style::new(),
    );

    let mut areas = draw_mode_row(frame, area, state.controls, pin);
    areas.extend(draw_time_row(frame, area, state.controls, Field::HighTime));
    areas.extend(draw_time_row(frame, area, state.controls, Field::LowTime));
    areas.extend(draw_pin_buttons(frame, area, state.is_blinking));
    areas
}

/// Draws the open menu, if any. Call this last, since it covers other parts.
pub fn draw_open_menu(frame: &mut Frame, panel: Rect, controls: &Controls) -> Vec<ClickArea> {
    let Some(field) = controls.open_menu else {
        return Vec::new();
    };
    let options = field_options(field);
    let area = Rect::new(
        panel.x + BOX_LEFT,
        panel.y + field_row(field) + 1,
        BOX_WIDTH + ARROW_WIDTH,
        options.len() as u16 + 2,
    )
    .intersection(frame.area());
    let block = Block::bordered();
    let inside = block.inner(area);
    frame.render_widget(Clear, area);
    frame.render_widget(block, area);

    options
        .iter()
        .take(inside.height as usize)
        .enumerate()
        .map(|(index, option)| {
            let line = Rect::new(inside.x, inside.y + index as u16, inside.width, 1);
            let text = format!(" {option}");
            draw_target(frame, line, &text, Style::new(), Target::MenuItem(index))
        })
        .collect()
}

// Which row of the panel a setting is on, counted from its top border.
fn field_row(field: Field) -> u16 {
    match field {
        Field::Mode => 2,
        Field::HighTime => 3,
        Field::LowTime => 4,
    }
}

fn status_text(pin: Option<&VirtualPin>, is_blinking: bool) -> String {
    let Some(pin) = pin else {
        return "not used yet".to_string();
    };
    let level = match pin.level {
        PinLevel::High => "● high",
        PinLevel::Low => "○ low",
    };
    let switching = if is_blinking { ", switching" } else { "" };
    format!("{level}{switching}")
}

// A pin keeps its mode once it is set up, so the dropdown goes away then.
fn draw_mode_row(
    frame: &mut Frame,
    panel: Rect,
    controls: &Controls,
    pin: Option<&VirtualPin>,
) -> Vec<ClickArea> {
    let value = draw_label(frame, panel, Field::Mode, "Mode");
    if let Some(pin) = pin {
        let mode = match pin.mode {
            PinMode::Input => "input",
            PinMode::Output => "output",
        };
        draw_text(frame, value, &format!(" {mode}"), Style::new());
        return Vec::new();
    }
    let dropdown = Target::Dropdown(Field::Mode);
    let text = format!(" {}", controls.settings().mode);
    vec![
        draw_target(frame, value, &text, box_style(), dropdown),
        draw_arrow(frame, value, Field::Mode),
    ]
}

fn draw_time_row(
    frame: &mut Frame,
    panel: Rect,
    controls: &Controls,
    field: Field,
) -> Vec<ClickArea> {
    let settings = controls.settings();
    let (label, time) = match field {
        Field::LowTime => ("Low for", settings.low_time),
        _ => ("High for", settings.high_time),
    };
    let value = draw_label(frame, panel, field, label);

    let edit = controls
        .time_edit
        .as_ref()
        .filter(|edit| edit.field == field);
    let (text, style) = match edit {
        // The block after the text looks like a cursor.
        Some(edit) => (format!(" {}█", edit.text), Style::new().fg(Color::Yellow)),
        None => (format!(" {}", seconds_text(time)), box_style()),
    };
    let time_box = draw_target(frame, value, &text, style, Target::TimeBox(field));
    let arrow = draw_arrow(frame, value, field);

    let unit = Rect::new(arrow.area.right() + 1, value.y, 8, 1);
    draw_text(frame, unit, "seconds", Style::new());
    vec![time_box, arrow]
}

// Draws a row's label and returns where its value goes.
fn draw_label(frame: &mut Frame, panel: Rect, field: Field, label: &str) -> Rect {
    let y = panel.y + field_row(field);
    draw_text(frame, Rect::new(panel.x + 2, y, 9, 1), label, Style::new());
    Rect::new(panel.x + BOX_LEFT, y, BOX_WIDTH, 1)
}

fn draw_arrow(frame: &mut Frame, value: Rect, field: Field) -> ClickArea {
    let area = Rect::new(value.right(), value.y, ARROW_WIDTH, 1);
    draw_target(frame, area, " ▼ ", box_style(), Target::Dropdown(field))
}

fn box_style() -> Style {
    Style::new().add_modifier(Modifier::REVERSED)
}

fn draw_pin_buttons(frame: &mut Frame, panel: Rect, is_blinking: bool) -> Vec<ClickArea> {
    let mut buttons = vec![
        (Button::SetHigh, " High ", Color::LightGreen),
        (Button::SetLow, " Low ", Color::Blue),
    ];
    if is_blinking {
        buttons.push((Button::StartSwitching, " Update ", Color::Yellow));
        buttons.push((Button::StopSwitching, " Stop ", Color::Red));
    } else {
        buttons.push((Button::StartSwitching, " Start switching ", Color::Yellow));
    }

    let mut x = panel.x + 2;
    let mut areas = Vec::new();
    for (button, label, color) in buttons {
        let area = Rect::new(x, panel.y + 6, label.len() as u16, 1);
        let style = Style::new().fg(Color::Black).bg(color);
        areas.push(draw_target(
            frame,
            area,
            label,
            style,
            Target::Button(button),
        ));
        x = area.right() + 1;
    }
    areas
}
