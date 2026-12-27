//! Draws the Raspberry Pi board with its 40-pin header.

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Paragraph};

use crate::gpio::{HEADER_PINS, HeaderPin, PinLevel, VirtualPin};
use crate::terminal::controls::{ClickArea, Target};

use super::draw_text;

/// Height of the board, including its border.
pub const BOARD_HEIGHT: u16 = 9;
const BOARD_WIDTH: u16 = 78;
/// Two characters for the label and one space between pins.
const PIN_WIDTH: u16 = 3;

/// The parts around the header. The first four rows leave room for the pins.
const BOARD_PARTS: [&str; 7] = [
    "                                                               ┌─────────┐",
    "                                                               │   USB   │",
    "                                                               └─────────┘",
    "                                                               ┌─────────┐",
    "      ┌───────────┐    ┌───────┐                               │ Network │",
    "      │ Processor │    │  RAM  │                               └─────────┘",
    "      └───────────┘    └───────┘                                          ",
];

/// Draws the board and returns the area of every GPIO pin.
pub fn draw_board(
    frame: &mut Frame,
    area: Rect,
    pins: &[VirtualPin],
    selected_pin: Option<u32>,
) -> Vec<ClickArea> {
    let board = Rect {
        width: area.width.min(BOARD_WIDTH),
        ..area
    };
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(Color::Green))
        .title(" Raspberry Pi: click a numbered pin ")
        .title_bottom(legend());
    let inside = block.inner(board);
    frame.render_widget(block, board);

    let parts: Vec<Line> = BOARD_PARTS.into_iter().map(Line::from).collect();
    let parts = Paragraph::new(parts).style(Style::new().fg(Color::DarkGray));
    frame.render_widget(parts, inside);

    let mut areas = Vec::new();
    for (index, header_pin) in HEADER_PINS.into_iter().enumerate() {
        // Like on the real board, even pins are the row nearest the edge.
        let is_even_pin = index % 2 == 1;
        let x = inside.x + 1 + (index as u16 / 2) * PIN_WIDTH;
        let y = inside.y + if is_even_pin { 1 } else { 2 };
        let pin_area = Rect::new(x, y, 2, 1);

        draw_text(
            frame,
            pin_area,
            &pin_label(header_pin),
            pin_style(header_pin, pins),
        );

        let HeaderPin::Gpio(number) = header_pin else {
            continue;
        };
        if selected_pin == Some(number) {
            let (marker, marker_y) = if is_even_pin {
                ("▼▼", y - 1)
            } else {
                ("▲▲", y + 1)
            };
            let style = Style::new().fg(Color::Yellow);
            draw_text(frame, Rect::new(x, marker_y, 2, 1), marker, style);
        }
        areas.push(ClickArea {
            area: pin_area.intersection(inside),
            target: Target::Pin(number),
        });
    }
    areas
}

fn pin_label(header_pin: HeaderPin) -> String {
    match header_pin {
        HeaderPin::Power3V3 => "3V".to_string(),
        HeaderPin::Power5V => "5V".to_string(),
        HeaderPin::Ground => "G".to_string(),
        HeaderPin::Gpio(number) => format!("{number:>2}"),
    }
}

fn pin_style(header_pin: HeaderPin, pins: &[VirtualPin]) -> Style {
    let number = match header_pin {
        HeaderPin::Power3V3 | HeaderPin::Power5V => return Style::new().fg(Color::Red),
        HeaderPin::Ground => return Style::new().fg(Color::DarkGray),
        HeaderPin::Gpio(number) => number,
    };
    let level = pins
        .iter()
        .find(|pin| pin.number == number)
        .map(|pin| pin.level);
    match level {
        Some(PinLevel::High) => high_style(),
        Some(PinLevel::Low) => low_style(),
        // Without a color it would look dim, like a pin that cannot be used.
        None => Style::new().fg(Color::Reset),
    }
}

fn high_style() -> Style {
    Style::new()
        .fg(Color::Black)
        .bg(Color::LightGreen)
        .add_modifier(Modifier::BOLD)
}

fn low_style() -> Style {
    Style::new().fg(Color::White).bg(Color::Blue)
}

fn legend() -> Line<'static> {
    Line::from(vec![
        Span::raw(" "),
        Span::styled(" high ", high_style()),
        Span::raw(" "),
        Span::styled(" low ", low_style()),
        Span::raw("  plain = not used yet "),
    ])
}
