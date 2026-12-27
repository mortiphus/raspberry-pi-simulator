//! Draws the "Add pin" form and its dropdown menus.

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::Line;
use ratatui::widgets::{Block, Clear, Paragraph};

use crate::gpio::VirtualPin;
use crate::terminal::controls::{AddPinForm, ClickArea, Field, OpenMenu, Target, field_options};

const FIELDS: [(Field, &str); 3] = [
    (Field::Number, "Pin"),
    (Field::Mode, "Mode"),
    (Field::Level, "Level"),
];

const FORM_WIDTH: u16 = 30;
const FORM_HEIGHT: u16 = 8;
/// How far the dropdowns sit from the form's left edge, past their labels.
const DROPDOWN_LEFT: u16 = 10;
const DROPDOWN_WIDTH: u16 = 17;
/// Longer menus scroll with the mouse wheel.
const MAX_MENU_ITEMS: usize = 8;

/// Draws the form over the dashboard and returns its clickable areas.
pub fn draw_form(frame: &mut Frame, form: &AddPinForm, pins: &[VirtualPin]) -> Vec<ClickArea> {
    let screen = frame.area();
    let area = Rect::new(
        screen.width.saturating_sub(FORM_WIDTH) / 2,
        screen.height.saturating_sub(FORM_HEIGHT) / 4,
        FORM_WIDTH,
        FORM_HEIGHT,
    )
    .intersection(screen);
    frame.render_widget(Clear, area);
    frame.render_widget(Block::bordered().title(" Add pin "), area);

    let mut areas = Vec::new();
    let mut menu_position = None;
    for (index, (field, label)) in FIELDS.into_iter().enumerate() {
        let y = area.y + 1 + index as u16;
        draw_text(frame, Rect::new(area.x + 2, y, 7, 1), label, Style::new());

        let dropdown = Rect::new(area.x + DROPDOWN_LEFT, y, DROPDOWN_WIDTH, 1);
        let text = format!(" {:<13} ▼ ", form.value(field));
        let style = Style::new().add_modifier(Modifier::REVERSED);
        areas.push(draw_target(
            frame,
            dropdown,
            &text,
            style,
            Target::Field(field),
        ));

        if let Some(menu) = form.menu.filter(|menu| menu.field == field) {
            menu_position = Some((menu, dropdown));
        }
    }

    let y = area.y + 6;
    let add = Rect::new(area.x + 2, y, 9, 1);
    let cancel = Rect::new(area.x + 13, y, 12, 1);
    let add_style = Style::new().fg(Color::Black).bg(Color::Green);
    let cancel_style = Style::new().fg(Color::Black).bg(Color::Gray);
    areas.push(draw_target(
        frame,
        add,
        "   Add   ",
        add_style,
        Target::ConfirmForm,
    ));
    areas.push(draw_target(
        frame,
        cancel,
        "   Cancel   ",
        cancel_style,
        Target::CancelForm,
    ));

    // The open menu covers other parts of the form, so it is drawn last.
    if let Some((menu, dropdown)) = menu_position {
        areas.extend(draw_menu(frame, form, menu, dropdown, pins));
    }
    areas
}

fn draw_menu(
    frame: &mut Frame,
    form: &AddPinForm,
    menu: OpenMenu,
    dropdown: Rect,
    pins: &[VirtualPin],
) -> Vec<ClickArea> {
    let options = field_options(menu.field, pins);
    let visible = options.len().min(MAX_MENU_ITEMS);
    let area = Rect::new(
        dropdown.x,
        dropdown.y + 1,
        dropdown.width,
        visible as u16 + 2,
    )
    .intersection(frame.area());
    frame.render_widget(Clear, area);
    let block = Block::bordered().title(if options.len() > visible {
        " scroll "
    } else {
        ""
    });
    let inside = block.inner(area);
    frame.render_widget(block, area);

    options
        .iter()
        .enumerate()
        .skip(menu.scroll)
        .take(inside.height as usize)
        .enumerate()
        .map(|(row, (index, option))| {
            let line = Rect::new(inside.x, inside.y + row as u16, inside.width, 1);
            let style = if option == form.value(menu.field) {
                Style::new().add_modifier(Modifier::REVERSED)
            } else {
                Style::new()
            };
            let text = format!(" {option:<14}");
            draw_target(frame, line, &text, style, Target::MenuItem(index))
        })
        .collect()
}

// Draws text that can be clicked.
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
    let line = Line::from(text.to_string());
    frame.render_widget(Paragraph::new(line).style(style), visible_area);
}
