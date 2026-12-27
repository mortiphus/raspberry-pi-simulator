//! Runs the full-screen dashboard: draws the screen and reacts to keys.

use std::time::Duration;

use ratatui::crossterm::event::{self, Event, KeyEventKind};
use tokio::sync::mpsc;

use super::app::Session;
use super::command::{Command, parse_command};
use super::input::{InputLine, KeyOutcome, handle_key};
use super::view::{ViewState, draw};

/// The log keeps this many lines. Older ones are dropped.
const MAX_LOG_LINES: usize = 500;

/// How often the screen redraws when nothing else happens, so that pin
/// changes made by a background sequence show up.
const REDRAW_EVERY: Duration = Duration::from_millis(100);

/// Runs the dashboard until the user quits. Restores the terminal on exit.
pub async fn run() -> std::io::Result<()> {
    // `init` also makes a crash restore the terminal before printing.
    let mut terminal = ratatui::init();
    let result = event_loop(&mut terminal).await;
    ratatui::restore();
    result
}

async fn event_loop(terminal: &mut ratatui::DefaultTerminal) -> std::io::Result<()> {
    let (output, mut session_lines) = mpsc::unbounded_channel();
    let mut session = Session::new(output);
    let mut key_events = read_keys_in_background();
    let mut input = InputLine::default();
    let mut log = vec!["Type 'help' for commands.".to_string()];
    let mut redraw = tokio::time::interval(REDRAW_EVERY);

    loop {
        let pins = session.pins();
        let state = ViewState {
            pins: &pins,
            log: &log,
            input: &input,
            is_repeating: session.is_repeating(),
        };
        terminal.draw(|frame| draw(frame, &state))?;

        tokio::select! {
            key = key_events.recv() => {
                // The reader thread only stops if the terminal fails.
                let Some(key) = key else { break };
                match handle_key(&mut input, key) {
                    KeyOutcome::Quit => break,
                    KeyOutcome::Submit(line) => {
                        log_line(&mut log, format!("> {line}"));
                        if !run_line(&mut session, &line, &mut log).await {
                            break;
                        }
                    }
                    KeyOutcome::Nothing => {}
                }
            }
            Some(text) = session_lines.recv() => add_text(&mut log, &text),
            _ = redraw.tick() => {}
        }
    }

    session.stop_repeating();
    Ok(())
}

// Runs one typed line. Returns `false` when the user asked to quit.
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

// Reading keys blocks, so it gets its own thread and sends keys over a channel.
fn read_keys_in_background() -> mpsc::UnboundedReceiver<event::KeyEvent> {
    let (sender, receiver) = mpsc::unbounded_channel();
    std::thread::spawn(move || {
        // Stop when the dashboard has gone away and nobody reads the keys.
        while !sender.is_closed() {
            // Waking up regularly lets the loop notice a closed channel.
            let ready = event::poll(Duration::from_millis(200)).unwrap_or(false);
            if !ready {
                continue;
            }
            // Ignore key releases, which some terminals report as well.
            if let Ok(Event::Key(key)) = event::read()
                && key.kind == KeyEventKind::Press
                && sender.send(key).is_err()
            {
                break;
            }
        }
    });
    receiver
}
