//! Runs the full-screen dashboard: draws the screen and reacts to keys and clicks.

use std::path::Path;
use std::time::Duration;

use ratatui::crossterm::event::{
    self, DisableMouseCapture, EnableMouseCapture, Event, KeyEventKind, MouseButton, MouseEventKind,
};
use ratatui::crossterm::execute;
use ratatui::layout::Position;
use tokio::sync::mpsc;

use crate::settings::SETTINGS_FILE;

use super::app::Session;
use super::command::{Command, parse_command};
use super::controls::{Controls, handle_click, handle_panel_key};
use super::input::{InputLine, Outcome, handle_key};
use super::view::{ViewState, draw};

/// The log keeps this many lines. Older ones are dropped.
const MAX_LOG_LINES: usize = 500;

/// How often the screen redraws when nothing else happens. This is twice as
/// fast as the fastest blinking pin, so every switch can be seen.
const REDRAW_EVERY: Duration = Duration::from_millis(25);

/// Runs the dashboard until the user quits. Restores the terminal on exit.
pub async fn run() -> std::io::Result<()> {
    // `init` also makes a crash restore the terminal before printing.
    let mut terminal = ratatui::init();
    let result = run_with_mouse(&mut terminal).await;
    ratatui::restore();
    result
}

async fn run_with_mouse(terminal: &mut ratatui::DefaultTerminal) -> std::io::Result<()> {
    execute!(std::io::stdout(), EnableMouseCapture)?;
    let _mouse_capture = MouseCapture;
    event_loop(terminal).await
}

/// Gives the mouse back to the terminal when dropped, even after a crash.
/// Otherwise every later click would print stray characters in the shell.
struct MouseCapture;

impl Drop for MouseCapture {
    fn drop(&mut self) {
        // Nothing useful can be done if the terminal is already gone.
        let _ = execute!(std::io::stdout(), DisableMouseCapture);
    }
}

async fn event_loop(terminal: &mut ratatui::DefaultTerminal) -> std::io::Result<()> {
    let (output, mut session_lines) = mpsc::unbounded_channel();
    let mut session = Session::with_settings_file(output, Path::new(SETTINGS_FILE));
    let mut events = read_events_in_background();
    let mut input = InputLine::default();
    let mut controls = Controls::default();
    let mut click_areas = Vec::new();
    let mut log = vec!["Click a pin, or type 'help' for commands.".to_string()];
    let mut redraw = tokio::time::interval(REDRAW_EVERY);

    loop {
        let pins = session.pins();
        let state = ViewState {
            pins: &pins,
            log: &log,
            input: &input,
            controls: &controls,
            is_repeating: session.is_repeating(),
            is_blinking: controls
                .selected_pin
                .is_some_and(|number| session.is_blinking(number)),
        };
        terminal.draw(|frame| click_areas = draw(frame, &state))?;

        tokio::select! {
            event = events.recv() => {
                // The reader thread only stops if the terminal fails.
                let Some(event) = event else { break };
                let outcome = match event {
                    // The panel gets the key first, in case a time is being typed.
                    Event::Key(key) => handle_panel_key(&mut controls, key)
                        .unwrap_or_else(|| handle_key(&mut input, key)),
                    Event::Mouse(mouse) => {
                        let position = Position::new(mouse.column, mouse.row);
                        handle_click(&mut controls, &click_areas, &pins, position)
                    }
                    _ => Outcome::Nothing,
                };
                match outcome {
                    Outcome::Quit => break,
                    Outcome::Submit(lines) => {
                        if !run_lines(&mut session, &lines, &mut log).await {
                            break;
                        }
                    }
                    Outcome::ShowError(message) => {
                        log_line(&mut log, format!("error: {message}"));
                    }
                    Outcome::Nothing => {}
                }
            }
            Some(text) = session_lines.recv() => add_text(&mut log, &text),
            _ = redraw.tick() => {}
        }
    }

    session.stop_repeating();
    Ok(())
}

// Runs lines in order. Returns `false` when the user asked to quit.
async fn run_lines(session: &mut Session, lines: &[String], log: &mut Vec<String>) -> bool {
    for line in lines {
        log_line(log, format!("> {line}"));
        if !run_line(session, line, log).await {
            return false;
        }
    }
    true
}

// Runs one line. Returns `false` when the user asked to quit.
async fn run_line(session: &mut Session, line: &str, log: &mut Vec<String>) -> bool {
    match parse_command(line) {
        Ok(Some(Command::Run(sequence))) => session.spawn_run(sequence),
        Ok(Some(command)) => return session.execute(command).await,
        Ok(None) => {}
        Err(message) => log_line(log, format!("error: {message}")),
    }
    true
}

// Splits multi-line text, such as the help, into one log entry per line.
fn add_text(log: &mut Vec<String>, text: &str) {
    for line in text.lines() {
        log_line(log, line.to_string());
    }
}

fn log_line(log: &mut Vec<String>, line: String) {
    log.push(line);
    if log.len() > MAX_LOG_LINES {
        log.remove(0);
    }
}

// Reading events blocks, so it gets its own thread and sends them over a channel.
fn read_events_in_background() -> mpsc::UnboundedReceiver<Event> {
    let (sender, receiver) = mpsc::unbounded_channel();
    std::thread::spawn(move || {
        // Stop when the dashboard has gone away and nobody reads the events.
        while !sender.is_closed() {
            // Waking up regularly lets the loop notice a closed channel.
            let ready = event::poll(Duration::from_millis(200)).unwrap_or(false);
            if !ready {
                continue;
            }
            if let Ok(event) = event::read()
                && is_wanted(&event)
                && sender.send(event).is_err()
            {
                break;
            }
        }
    });
    receiver
}

// Keeps key presses and finished left clicks. Acting when the button is
// released means that quitting leaves no half-finished click behind.
fn is_wanted(event: &Event) -> bool {
    match event {
        Event::Key(key) => key.kind == KeyEventKind::Press,
        Event::Mouse(mouse) => mouse.kind == MouseEventKind::Up(MouseButton::Left),
        _ => false,
    }
}
