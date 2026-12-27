//! The line the user is typing: editing, history and tab completion.

use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

/// Words the first part of a line can complete to.
const COMMAND_NAMES: [&str; 9] = [
    "blink", "help", "list", "quit", "register", "repeat", "run", "set", "stop",
];

/// What the dashboard should do after a key press or click.
#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    Nothing,
    /// Run these command lines, typed or made by a click.
    Submit(Vec<String>),
    /// Tell the user what went wrong.
    ShowError(String),
    Quit,
}

/// A line of text with a cursor, plus the lines typed before it.
#[derive(Debug, Default)]
pub struct InputLine {
    chars: Vec<char>,
    /// Cursor position, counted in characters from the start.
    cursor: usize,
    history: Vec<String>,
    /// Which history entry is shown, or `None` while typing a new line.
    history_position: Option<usize>,
    /// The half-typed line, kept while the user browses history.
    draft: String,
}

impl InputLine {
    pub fn text(&self) -> String {
        self.chars.iter().collect()
    }

    pub fn cursor(&self) -> usize {
        self.cursor
    }

    fn set_text(&mut self, text: &str) {
        self.chars = text.chars().collect();
        self.cursor = self.chars.len();
    }

    fn insert(&mut self, letter: char) {
        self.chars.insert(self.cursor, letter);
        self.cursor += 1;
    }

    fn backspace(&mut self) {
        if self.cursor > 0 {
            self.cursor -= 1;
            self.chars.remove(self.cursor);
        }
    }

    fn delete(&mut self) {
        if self.cursor < self.chars.len() {
            self.chars.remove(self.cursor);
        }
    }

    /// Takes the finished line, remembers it, and starts a fresh one.
    fn submit(&mut self) -> String {
        let line = self.text();
        let is_repeat = self.history.last() == Some(&line);
        if !line.trim().is_empty() && !is_repeat {
            self.history.push(line.clone());
        }
        self.chars.clear();
        self.cursor = 0;
        self.history_position = None;
        line
    }

    fn history_up(&mut self) {
        let next = match self.history_position {
            None if self.history.is_empty() => return,
            None => {
                self.draft = self.text();
                self.history.len() - 1
            }
            Some(0) => 0,
            Some(position) => position - 1,
        };
        self.history_position = Some(next);
        let entry = self.history[next].clone();
        self.set_text(&entry);
    }

    fn history_down(&mut self) {
        let Some(position) = self.history_position else {
            return;
        };
        if position + 1 < self.history.len() {
            self.history_position = Some(position + 1);
            let entry = self.history[position + 1].clone();
            self.set_text(&entry);
        } else {
            self.history_position = None;
            let draft = self.draft.clone();
            self.set_text(&draft);
        }
    }

    /// Completes the first word when exactly one command starts with it.
    fn complete(&mut self) {
        let text = self.text();
        if text.contains(char::is_whitespace) {
            return;
        }
        let matches: Vec<&str> = COMMAND_NAMES
            .iter()
            .copied()
            .filter(|name| name.starts_with(&text))
            .collect();
        if let [only] = matches[..] {
            self.set_text(&format!("{only} "));
        }
    }
}

/// Applies one key press to the line.
pub fn handle_key(input: &mut InputLine, key: KeyEvent) -> Outcome {
    let control = key.modifiers.contains(KeyModifiers::CONTROL);
    match key.code {
        KeyCode::Char('c' | 'd') if control => return Outcome::Quit,
        KeyCode::Char(letter) if !control => input.insert(letter),
        KeyCode::Enter => return Outcome::Submit(vec![input.submit()]),
        KeyCode::Backspace => input.backspace(),
        KeyCode::Delete => input.delete(),
        KeyCode::Left => input.cursor = input.cursor.saturating_sub(1),
        KeyCode::Right => input.cursor = (input.cursor + 1).min(input.chars.len()),
        KeyCode::Home => input.cursor = 0,
        KeyCode::End => input.cursor = input.chars.len(),
        KeyCode::Up => input.history_up(),
        KeyCode::Down => input.history_down(),
        KeyCode::Tab => input.complete(),
        KeyCode::Esc => input.set_text(""),
        _ => {}
    }
    Outcome::Nothing
}

#[cfg(test)]
mod test;
