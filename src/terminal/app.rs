//! Runs the terminal: reads commands, applies them, and prints the results.

use std::io::Write;
use std::sync::{Arc, Mutex};

use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::sync::{mpsc, watch};
use tokio::task::JoinHandle;

use crate::gpio::{GpioController, VirtualPin};
use crate::handler::handle_client_message;
use crate::protocol::ClientMessage;
use crate::sequence::{PinEdgeEvent, SignalSequence, repeat_sequence, run_sequence};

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
}

impl Session {
    pub fn new(output: mpsc::UnboundedSender<String>) -> Self {
        Session {
            controller: Arc::new(Mutex::new(GpioController::default())),
            output,
            repeating: None,
        }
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
            Command::Set { number, level } => self.send_to_handler(ClientMessage::SetPinLevel {
                id: NO_ID.to_string(),
                number,
                level,
            }),
            Command::Run(sequence) => self.run_once(sequence).await,
            Command::Repeat(sequence) => self.start_repeating(sequence),
            Command::Stop => self.stop_command(),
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

    fn stop_command(&mut self) {
        if self.is_repeating() {
            self.stop_repeating();
            self.print("sequence stopped");
        } else {
            self.print("no sequence is repeating");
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

    let mut session = Session::new(output);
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
