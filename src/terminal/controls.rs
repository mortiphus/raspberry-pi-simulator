//! The clickable parts of the dashboard: board pins, buttons and dropdowns.
//!
//! A click becomes the same command lines the user could have typed, so
//! clicking and typing always do the same thing.

use std::collections::HashMap;
use std::time::Duration;

use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::{Position, Rect};

use crate::gpio::VirtualPin;

use super::command::{MAX_BLINK_TIME, MIN_BLINK_TIME};
use super::input::Outcome;

/// Times offered in the dropdowns. Other times can be typed in.
const PRESET_TIMES_MS: [u64; 7] = [100, 250, 500, 1000, 2000, 5000, 10_000];
/// The longest text that fits in a time box.
const MAX_TIME_LETTERS: usize = 7;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Button {
    SetHigh,
    SetLow,
    StartSwitching,
    StopSwitching,
    StopAll,
    Help,
    Quit,
}

/// A setting of the selected pin that has a dropdown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    Mode,
    HighTime,
    LowTime,
}

/// Something on the screen that reacts to a click.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    Button(Button),
    /// A GPIO pin on the board, by its GPIO number.
    Pin(u32),
    /// A dropdown arrow. Clicking it opens or closes its menu.
    Dropdown(Field),
    /// A time box. Clicking it lets the user type a time.
    TimeBox(Field),
    /// An entry in the open menu, by its position in the options.
    MenuItem(usize),
}

/// Where a target was drawn. The view returns one for everything clickable.
#[derive(Debug, Clone, Copy)]
pub struct ClickArea {
    pub area: Rect,
    pub target: Target,
}

/// What the user chose for one pin in the panel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PinSettings {
    /// Only used to set up a pin, because a pin keeps its mode afterwards.
    pub mode: String,
    pub high_time: Duration,
    pub low_time: Duration,
}

impl Default for PinSettings {
    fn default() -> Self {
        PinSettings {
            mode: "output".to_string(),
            high_time: Duration::from_millis(500),
            low_time: Duration::from_millis(500),
        }
    }
}

/// A time the user is typing, in seconds.
#[derive(Debug)]
pub struct TimeEdit {
    pub field: Field,
    pub text: String,
}

/// What the user has selected, opened and typed in the panel.
#[derive(Debug, Default)]
pub struct Controls {
    pub selected_pin: Option<u32>,
    pub open_menu: Option<Field>,
    pub time_edit: Option<TimeEdit>,
    /// Settings the user changed, by GPIO number.
    pub settings: HashMap<u32, PinSettings>,
}

impl Controls {
    /// The settings of the selected pin, or the defaults.
    pub fn settings(&self) -> PinSettings {
        self.selected_pin
            .and_then(|number| self.settings.get(&number))
            .cloned()
            .unwrap_or_default()
    }

    fn change_settings(&mut self, change: impl FnOnce(&mut PinSettings)) {
        if let Some(number) = self.selected_pin {
            change(self.settings.entry(number).or_default());
        }
    }

    fn set_time(&mut self, field: Field, time: Duration) {
        self.change_settings(|settings| match field {
            Field::HighTime => settings.high_time = time,
            Field::LowTime => settings.low_time = time,
            Field::Mode => {}
        });
    }

    // Saves the typed time. An empty box keeps the old time.
    fn finish_time_edit(&mut self) -> Result<(), String> {
        if let Some(edit) = self.time_edit.take()
            && !edit.text.is_empty()
        {
            self.set_time(edit.field, parse_seconds(&edit.text)?);
        }
        Ok(())
    }
}

/// Lists the choices in a dropdown.
pub fn field_options(field: Field) -> Vec<String> {
    match field {
        Field::Mode => vec!["output".to_string(), "input".to_string()],
        Field::HighTime | Field::LowTime => PRESET_TIMES_MS
            .into_iter()
            .map(|time| seconds_text(Duration::from_millis(time)))
            .collect(),
    }
}

/// Writes a time in seconds, such as `0.5`.
pub fn seconds_text(time: Duration) -> String {
    time.as_secs_f64().to_string()
}

fn parse_seconds(text: &str) -> Result<Duration, String> {
    let limits = || {
        format!(
            "'{text}' is not a time from {} to {} seconds",
            seconds_text(MIN_BLINK_TIME),
            seconds_text(MAX_BLINK_TIME)
        )
    };
    let seconds: f64 = text.parse().map_err(|_| limits())?;
    let time = Duration::try_from_secs_f64(seconds).map_err(|_| limits())?;
    if time < MIN_BLINK_TIME || time > MAX_BLINK_TIME {
        return Err(limits());
    }
    Ok(time)
}

/// Applies a click, using the areas from the last drawn frame.
pub fn handle_click(
    controls: &mut Controls,
    areas: &[ClickArea],
    pins: &[VirtualPin],
    position: Position,
) -> Outcome {
    // Clicking anywhere finishes typing a time, just like pressing Enter.
    if let Err(message) = controls.finish_time_edit() {
        return Outcome::ShowError(message);
    }
    let open_menu = controls.open_menu.take();

    match target_at(areas, position) {
        Some(Target::Button(button)) => return press_button(controls, button, pins),
        Some(Target::Pin(number)) => controls.selected_pin = Some(number),
        Some(Target::Dropdown(field)) if open_menu != Some(field) => {
            controls.open_menu = Some(field);
        }
        Some(Target::TimeBox(field)) => {
            controls.time_edit = Some(TimeEdit {
                field,
                text: String::new(),
            });
        }
        Some(Target::MenuItem(index)) => {
            if let Some(field) = open_menu {
                choose_item(controls, field, index);
            }
        }
        // The menu was already closed above.
        Some(Target::Dropdown(_)) | None => {}
    }
    Outcome::Nothing
}

// Later areas are drawn on top of earlier ones, so the last match wins.
fn target_at(areas: &[ClickArea], position: Position) -> Option<Target> {
    areas
        .iter()
        .rev()
        .find(|click_area| click_area.area.contains(position))
        .map(|click_area| click_area.target)
}

fn choose_item(controls: &mut Controls, field: Field, index: usize) {
    match field {
        Field::Mode => {
            if let Some(mode) = field_options(field).into_iter().nth(index) {
                controls.change_settings(|settings| settings.mode = mode);
            }
        }
        Field::HighTime | Field::LowTime => {
            if let Some(time) = PRESET_TIMES_MS.get(index) {
                controls.set_time(field, Duration::from_millis(*time));
            }
        }
    }
}

fn press_button(controls: &Controls, button: Button, pins: &[VirtualPin]) -> Outcome {
    match button {
        Button::StopAll => return Outcome::Submit(vec!["stop".to_string()]),
        Button::Help => return Outcome::Submit(vec!["help".to_string()]),
        Button::Quit => return Outcome::Quit,
        _ => {}
    }

    // The other buttons act on the selected pin.
    let Some(number) = controls.selected_pin else {
        return Outcome::Nothing;
    };
    let settings = controls.settings();
    let action = match button {
        Button::SetHigh => format!("set {number} high"),
        Button::SetLow => format!("set {number} low"),
        Button::StartSwitching => format!(
            "blink {number} {} {}",
            settings.high_time.as_millis(),
            settings.low_time.as_millis()
        ),
        _ => format!("blink {number} off"),
    };

    let mut lines = Vec::new();
    // Set the pin up first if this is the first time it is used.
    if pins.iter().all(|pin| pin.number != number) {
        lines.push(format!("register {number} {}", settings.mode));
    }
    lines.push(action);
    Outcome::Submit(lines)
}

/// Gives a key press to the panel while it is in use.
///
/// Returns `None` when the panel does not want the key, so that it goes to
/// the command line instead.
pub fn handle_panel_key(controls: &mut Controls, key: KeyEvent) -> Option<Outcome> {
    if key.modifiers.contains(KeyModifiers::CONTROL) {
        return None;
    }
    if key.code == KeyCode::Esc && controls.open_menu.take().is_some() {
        return Some(Outcome::Nothing);
    }

    let edit = controls.time_edit.as_mut()?;
    match key.code {
        KeyCode::Char(letter) => {
            let is_allowed = letter.is_ascii_digit() || letter == '.';
            if is_allowed && edit.text.len() < MAX_TIME_LETTERS {
                edit.text.push(letter);
            }
        }
        KeyCode::Backspace => {
            edit.text.pop();
        }
        KeyCode::Esc => controls.time_edit = None,
        KeyCode::Enter => {
            if let Err(message) = controls.finish_time_edit() {
                return Some(Outcome::ShowError(message));
            }
        }
        _ => {}
    }
    Some(Outcome::Nothing)
}

#[cfg(test)]
mod test;
