//! Runs the terminal: reads commands, applies them, and prints the results.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::sync::{mpsc, watch};
use tokio::task::JoinHandle;

use crate::blink::{BlinkTiming, Blinkers};
use crate::gpio::{GpioController, VirtualPin};
use crate::handler::handle_client_message;
use crate::pin_files::PinFileWriter;
use crate::protocol::ClientMessage;
use crate::sequence::{PinEdgeEvent, SignalSequence, repeat_sequence, run_sequence};
use crate::settings::{SETTINGS_FILE, Settings};

use super::command::{Command, parse_command};
use super::format::{HELP_TEXT, format_message, format_sequence_error};

/// The handler echoes this id back. The terminal has no use for it.
const NO_ID: &str = "";

/// A sequence that keeps looping until the user stops it.
struct RepeatingSequence {
    stop: watch::Sender<bool>,
    task: JoinHandle<()>,
}

/// One terminal session: its pins, and where its output lines go.
///
/// Output goes through a channel so that a background sequence can report
/// edges while the user is typing, and so tests can read what was printed.
pub struct Session {
    controller: Arc<Mutex<GpioController>>,
    output: mpsc::UnboundedSender<String>,
    repeating: Option<RepeatingSequence>,
    blinkers: Blinkers,
    settings: Settings,
    /// Where settings are saved. `None` keeps them in memory only.
    settings_file: Option<PathBuf>,
    pin_writer: Option<PinFileWriter>,
}

impl Session {
    pub fn new(output: mpsc::UnboundedSender<String>) -> Self {
        Session {
            controller: Arc::new(Mutex::new(GpioController::default())),
            output,
            repeating: None,
            blinkers: Blinkers::default(),
            settings: Settings::default(),
            settings_file: None,
            pin_writer: None,
        }
    }

    /// Like `new`, but remembers settings in a file between runs.
    pub fn with_settings_file(output: mpsc::UnboundedSender<String>, path: &Path) -> Self {
        let mut session = Session::new(output);
        match Settings::load(path) {
            Ok(settings) => session.settings = settings,
            Err(message) => session.print(&format!("error: {message}")),
        }
        session.settings_file = Some(path.to_path_buf());
        session.restart_pin_writer();
        session
    }

    /// Carries out one command. Returns `false` when the user wants to quit.
    pub async fn execute(&mut self, command: Command) -> bool {
        match command {
            Command::Help => self.print(HELP_TEXT),
            Command::Quit => {
                self.stop_repeating();
                return false;
            }
            Command::List => self.send_to_handler(ClientMessage::ListPins {
                id: NO_ID.to_string(),
            }),
            Command::Register {
                number,
                mode,
                level,
            } => self.send_to_handler(ClientMessage::RegisterPin {
                id: NO_ID.to_string(),
                number,
                mode,
                initial_level: level,
            }),
            Command::Set { number, level } => {
                // Otherwise the pin would switch away from this level again.
                self.blinkers.stop(number);
                self.send_to_handler(ClientMessage::SetPinLevel {
                    id: NO_ID.to_string(),
                    number,
                    level,
                })
            }
            Command::Blink { number, timing } => self.start_blinking(number, timing),
            Command::BlinkOff { number } => self.stop_blinking(number),
            Command::Run(sequence) => self.run_once(sequence).await,
            Command::Repeat(sequence) => self.start_repeating(sequence),
            Command::Stop => self.stop_command(),
            Command::ShowSettings => self.show_settings(),
            Command::SetFolder(folder) => self.set_folder(Some(folder)),
            Command::FolderOff => self.set_folder(None),
        }
        true
    }

    /// Stops a background sequence, if one is running. Safe to call twice.
    pub fn stop_repeating(&mut self) {
        if let Some(repeating) = self.repeating.take() {
            // The task may already have ended, in which case nobody listens.
            let _ = repeating.stop.send(true);
        }
    }

    fn print(&self, text: &str) {
        // The receiver only closes when the session is shutting down.
        let _ = self.output.send(text.to_string());
    }

    // Applies a message to the pins, then prints the reply and any event.
    fn send_to_handler(&self, message: ClientMessage) {
        let handled = match self.controller.lock() {
            Ok(mut controller) => handle_client_message(&mut controller, message),
            Err(_) => return self.print("error: the pin controller is unavailable"),
        };
        self.print(&format_message(&handled.reply));
        if let Some(event) = handled.event {
            self.print(&format_message(&event));
        }
    }

    async fn run_once(&self, sequence: SignalSequence) {
        play_once(&self.controller, &self.output, &sequence).await;
    }

    /// Plays a sequence once in the background, so the caller keeps going.
    /// The full-screen dashboard uses this to stay responsive.
    pub fn spawn_run(&self, sequence: SignalSequence) {
        let controller = Arc::clone(&self.controller);
        let output = self.output.clone();
        tokio::spawn(async move {
            play_once(&controller, &output, &sequence).await;
        });
    }

    /// Returns a copy of every pin, sorted by pin number.
    pub fn pins(&self) -> Vec<VirtualPin> {
        let Ok(controller) = self.controller.lock() else {
            return Vec::new();
        };
        let mut pins: Vec<VirtualPin> = controller.get_pins().copied().collect();
        pins.sort_by_key(|pin| pin.number);
        pins
    }

    fn start_repeating(&mut self, sequence: SignalSequence) {
        if self.is_repeating() {
            return self.print("a sequence is already repeating, use 'stop'");
        }
        let (stop, stop_receiver) = watch::channel(false);
        let controller = Arc::clone(&self.controller);
        let output = self.output.clone();

        let task = tokio::spawn(async move {
            let on_edge = edge_printer(output.clone());
            let result = repeat_sequence(&sequence, &controller, stop_receiver, on_edge).await;
            if let Err(error) = result {
                let _ = output.send(format!("error: {}", format_sequence_error(&error)));
            }
        });
        self.repeating = Some(RepeatingSequence { stop, task });
        self.print("repeating sequence started, use 'stop' to end it");
    }

    fn start_blinking(&mut self, number: u32, timing: BlinkTiming) {
        if self.pins().iter().all(|pin| pin.number != number) {
            return self.print(&format!("error: pin {number} is not registered"));
        }
        self.blinkers
            .start(Arc::clone(&self.controller), number, timing);
        self.print(&format!(
            "pin {number} switching: high {} ms, low {} ms",
            timing.high_time.as_millis(),
            timing.low_time.as_millis()
        ));
    }

    fn stop_blinking(&mut self, number: u32) {
        if self.blinkers.stop(number) {
            self.print(&format!("pin {number} stopped switching"));
        } else {
            self.print(&format!("pin {number} is not switching"));
        }
    }

    pub fn is_blinking(&self, number: u32) -> bool {
        self.blinkers.is_blinking(number)
    }

    fn show_settings(&self) {
        match &self.settings.output_folder {
            Some(folder) => self.print(&format!("pin files folder: {}", folder.display())),
            None => self.print("pin files folder: off"),
        }
    }

    // Changes the folder, saves the settings, and restarts the file writer.
    fn set_folder(&mut self, folder: Option<PathBuf>) {
        self.settings.output_folder = folder;
        self.restart_pin_writer();
        if let Some(path) = &self.settings_file {
            if let Err(message) = self.settings.save(path) {
                self.print(&format!("error: {message}"));
            }
        }
        self.show_settings();
    }

    // Dropping the old writer stops it before the new one starts.
    fn restart_pin_writer(&mut self) {
        self.pin_writer = self.settings.output_folder.clone().map(|folder| {
            PinFileWriter::start(Arc::clone(&self.controller), folder, self.output.clone())
        });
    }

    fn stop_command(&mut self) {
        let was_repeating = self.is_repeating();
        self.stop_repeating();
        let was_blinking = self.blinkers.stop_all();

        if was_repeating {
            self.print("sequence stopped");
        }
        if was_blinking {
            self.print("all pins stopped switching");
        }
        if !was_repeating && !was_blinking {
            self.print("nothing is repeating");
        }
    }

    // A repeating sequence that failed has finished, so it no longer counts.
    pub fn is_repeating(&self) -> bool {
        match &self.repeating {
            Some(repeating) => !repeating.task.is_finished(),
            None => false,
        }
    }
}

// Plays a sequence once and reports how it ended.
async fn play_once(
    controller: &Mutex<GpioController>,
    output: &mpsc::UnboundedSender<String>,
    sequence: &SignalSequence,
) {
    let on_edge = edge_printer(output.clone());
    let text = match run_sequence(sequence, controller, on_edge).await {
        Ok(()) => "sequence finished".to_string(),
        Err(error) => format!("error: {}", format_sequence_error(&error)),
    };
    // The receiver only closes when the session is shutting down.
    let _ = output.send(text);
}

/// Builds the callback that prints each edge a sequence causes.
fn edge_printer(output: mpsc::UnboundedSender<String>) -> impl FnMut(PinEdgeEvent) + Send {
    move |event| {
        let message = crate::protocol::ServerMessage::PinEdge {
            number: event.pin_number,
            edge: event.edge,
        };
        let _ = output.send(format_message(&message));
    }
}

/// Runs the plain line-by-line terminal until the user quits or input ends.
pub async fn run_plain() -> std::io::Result<()> {
    let (output, mut lines_to_print) = mpsc::unbounded_channel::<String>();
    let printer = tokio::spawn(async move {
        while let Some(line) = lines_to_print.recv().await {
            println!("{line}");
        }
    });

    let mut session = Session::with_settings_file(output, Path::new(SETTINGS_FILE));
    println!("Raspberry Pi GPIO simulator. Type 'help' for commands.");

    let mut input = BufReader::new(tokio::io::stdin()).lines();
    loop {
        print!("> ");
        std::io::stdout().flush()?;

        // `None` means input ended, for example with Ctrl-D.
        let Some(line) = input.next_line().await? else {
            break;
        };
        match parse_command(&line) {
            Ok(Some(command)) => {
                if !session.execute(command).await {
                    break;
                }
            }
            Ok(None) => {}
            Err(message) => println!("error: {message}"),
        }
    }

    session.stop_repeating();
    // Dropping the session closes the channel, so the printer finishes.
    drop(session);
    let _ = printer.await;
    println!("bye");
    Ok(())
}

#[cfg(test)]
mod test;
