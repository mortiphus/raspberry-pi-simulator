//! The clickable parts of the dashboard: buttons, pin rows and dropdowns.
//!
//! A click becomes the same command line the user could have typed, so
//! clicking and typing always do the same thing.

use ratatui::crossterm::event::{MouseButton, MouseEvent, MouseEventKind};
use ratatui::layout::{Position, Rect};

use crate::gpio::VirtualPin;

use super::input::Outcome;

/// GPIO numbers on the Raspberry Pi header go from 0 to this one.
const LAST_GPIO_NUMBER: u32 = 27;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Button {
    AddPin,
    SetHigh,
    SetLow,
    Stop,
    Help,
    Quit,
}

/// One dropdown in the "Add pin" form.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    Number,
    Mode,
    Level,
}

/// Something on the screen that reacts to a click.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    Button(Button),
    /// A row in the pin table, by pin number.
    Pin(u32),
    /// A closed dropdown. Clicking it opens its menu.
    Field(Field),
    /// An entry in the open menu, by its position in the options.
    MenuItem(usize),
    ConfirmForm,
    CancelForm,
}

/// Where a target was drawn. The view returns one for everything clickable.
#[derive(Debug, Clone, Copy)]
pub struct ClickArea {
    pub area: Rect,
    pub target: Target,
}

/// The menu that is currently open, and how far it is scrolled.
#[derive(Debug, Clone, Copy)]
pub struct OpenMenu {
    pub field: Field,
    pub scroll: usize,
}

/// The "Add pin" form. The values are the words used in the command.
#[derive(Debug)]
pub struct AddPinForm {
    pub number: String,
    pub mode: String,
    pub level: String,
    pub menu: Option<OpenMenu>,
}

impl AddPinForm {
    // Starts on the first free number, or empty when every number is taken.
    fn new(pins: &[VirtualPin]) -> Self {
        let free_numbers = field_options(Field::Number, pins);
        AddPinForm {
            number: free_numbers.into_iter().next().unwrap_or_default(),
            mode: "input".to_string(),
            level: "low".to_string(),
            menu: None,
        }
    }

    pub fn value(&self, field: Field) -> &str {
        match field {
            Field::Number => &self.number,
            Field::Mode => &self.mode,
            Field::Level => &self.level,
        }
    }

    fn set_value(&mut self, field: Field, value: String) {
        match field {
            Field::Number => self.number = value,
            Field::Mode => self.mode = value,
            Field::Level => self.level = value,
        }
    }
}

/// What the user has selected, opened and scrolled.
#[derive(Debug, Default)]
pub struct Controls {
    pub selected_pin: Option<u32>,
    pub pin_scroll: usize,
    /// The "Add pin" form, while it is open.
    pub form: Option<AddPinForm>,
}

/// Lists the choices in a dropdown. Pin numbers already in use are left out.
pub fn field_options(field: Field, pins: &[VirtualPin]) -> Vec<String> {
    match field {
        Field::Number => (0..=LAST_GPIO_NUMBER)
            .filter(|number| pins.iter().all(|pin| pin.number != *number))
            .map(|number| number.to_string())
            .collect(),
        Field::Mode => vec!["input".to_string(), "output".to_string()],
        Field::Level => vec!["low".to_string(), "high".to_string()],
    }
}

/// Applies one mouse event, using the areas from the last drawn frame.
pub fn handle_mouse(
    controls: &mut Controls,
    areas: &[ClickArea],
    pins: &[VirtualPin],
    mouse: MouseEvent,
) -> Outcome {
    match mouse.kind {
        // Acting on release means quitting leaves no half-finished click behind.
        MouseEventKind::Up(MouseButton::Left) => {
            let position = Position::new(mouse.column, mouse.row);
            click(controls, target_at(areas, position), pins)
        }
        MouseEventKind::ScrollUp => {
            scroll(controls, areas, pins, |offset| offset.saturating_sub(1));
            Outcome::Nothing
        }
        MouseEventKind::ScrollDown => {
            scroll(controls, areas, pins, |offset| offset + 1);
            Outcome::Nothing
        }
        _ => Outcome::Nothing,
    }
}

// Later areas are drawn on top of earlier ones, so the last match wins.
fn target_at(areas: &[ClickArea], position: Position) -> Option<Target> {
    areas
        .iter()
        .rev()
        .find(|click_area| click_area.area.contains(position))
        .map(|click_area| click_area.target)
}

fn click(controls: &mut Controls, target: Option<Target>, pins: &[VirtualPin]) -> Outcome {
    match target {
        Some(Target::Button(button)) => return press_button(controls, button, pins),
        Some(Target::Pin(number)) => controls.selected_pin = Some(number),
        Some(Target::Field(field)) => toggle_menu(controls, field),
        Some(Target::MenuItem(index)) => choose_item(controls, index, pins),
        Some(Target::ConfirmForm) => return confirm_form(controls),
        Some(Target::CancelForm) => controls.form = None,
        // A click anywhere else closes the open menu.
        None => {
            if let Some(form) = &mut controls.form {
                form.menu = None;
            }
        }
    }
    Outcome::Nothing
}

fn press_button(controls: &mut Controls, button: Button, pins: &[VirtualPin]) -> Outcome {
    match button {
        Button::AddPin => {
            controls.form = Some(AddPinForm::new(pins));
            Outcome::Nothing
        }
        Button::SetHigh => set_selected_pin(controls, "high"),
        Button::SetLow => set_selected_pin(controls, "low"),
        Button::Stop => Outcome::Submit("stop".to_string()),
        Button::Help => Outcome::Submit("help".to_string()),
        Button::Quit => Outcome::Quit,
    }
}

// Does nothing without a selected pin. The view dims the buttons then.
fn set_selected_pin(controls: &Controls, level: &str) -> Outcome {
    match controls.selected_pin {
        Some(number) => Outcome::Submit(format!("set {number} {level}")),
        None => Outcome::Nothing,
    }
}

fn toggle_menu(controls: &mut Controls, field: Field) {
    let Some(form) = &mut controls.form else {
        return;
    };
    let is_open = form.menu.is_some_and(|menu| menu.field == field);
    form.menu = if is_open {
        None
    } else {
        Some(OpenMenu { field, scroll: 0 })
    };
}

fn choose_item(controls: &mut Controls, index: usize, pins: &[VirtualPin]) {
    let Some(form) = &mut controls.form else {
        return;
    };
    if let Some(menu) = form.menu.take()
        && let Some(value) = field_options(menu.field, pins).into_iter().nth(index)
    {
        form.set_value(menu.field, value);
    }
}

// Closes the form and selects the new pin, ready for "Set high".
fn confirm_form(controls: &mut Controls) -> Outcome {
    let Some(form) = controls.form.take() else {
        return Outcome::Nothing;
    };
    let Ok(number) = form.number.parse() else {
        // Every pin number is taken, so there is nothing to add.
        return Outcome::Nothing;
    };
    controls.selected_pin = Some(number);
    Outcome::Submit(format!("register {number} {} {}", form.mode, form.level))
}

// The wheel moves the open menu, or the pin table when no form is open.
fn scroll(
    controls: &mut Controls,
    areas: &[ClickArea],
    pins: &[VirtualPin],
    move_offset: impl Fn(usize) -> usize,
) {
    if let Some(form) = &mut controls.form {
        if let Some(menu) = &mut form.menu {
            let shown = count_areas(areas, |target| matches!(target, Target::MenuItem(_)));
            let total = field_options(menu.field, pins).len();
            menu.scroll = move_offset(menu.scroll).min(total.saturating_sub(shown));
        }
        return;
    }
    let shown = count_areas(areas, |target| matches!(target, Target::Pin(_)));
    let last_offset = pins.len().saturating_sub(shown);
    controls.pin_scroll = move_offset(controls.pin_scroll).min(last_offset);
}

// Each visible row has one area, so this is how many rows fit on screen.
fn count_areas(areas: &[ClickArea], is_wanted: impl Fn(Target) -> bool) -> usize {
    areas.iter().filter(|area| is_wanted(area.target)).count()
}

#[cfg(test)]
mod test;
