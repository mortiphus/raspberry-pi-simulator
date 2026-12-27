//! Turns a line typed in the terminal into a `Command`.

use std::path::PathBuf;
use std::time::Duration;

use crate::blink::BlinkTiming;
use crate::gpio::{PinLevel, PinMode};
use crate::sequence::{SequenceStep, SignalSequence};

/// Faster blinking than this would not be visible on the dashboard.
pub const MIN_BLINK_TIME: Duration = Duration::from_millis(50);
pub const MAX_BLINK_TIME: Duration = Duration::from_secs(24 * 60 * 60);

/// One thing the user can ask the simulator to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Help,
    Quit,
    List,
    Register {
        number: u32,
        mode: PinMode,
        level: PinLevel,
    },
    Set {
        number: u32,
        level: PinLevel,
    },
    /// Plays the sequence once and waits until it finishes.
    Run(SignalSequence),
    /// Plays the sequence again and again in the background.
    Repeat(SignalSequence),
    /// Switches a pin high and low until it is stopped.
    Blink {
        number: u32,
        timing: BlinkTiming,
    },
    /// Stops one pin from blinking.
    BlinkOff {
        number: u32,
    },
    /// Stops a sequence started with `repeat`, and every blinking pin.
    Stop,
    /// Shows the current settings.
    ShowSettings,
    /// Chooses the folder that pin files are written to.
    SetFolder(PathBuf),
    /// Stops writing pin files.
    FolderOff,
}

/// Reads one line. Returns `Ok(None)` for a blank line, and an error message
/// that is ready to show the user when the line is not a valid command.
pub fn parse_command(line: &str) -> Result<Option<Command>, String> {
    let mut words = line.split_whitespace();
    let Some(name) = words.next() else {
        return Ok(None);
    };
    let args: Vec<&str> = words.collect();

    let command = match name {
        "help" => Command::Help,
        "quit" | "exit" => Command::Quit,
        "list" => Command::List,
        "stop" => Command::Stop,
        "register" => parse_register(&args)?,
        "set" => parse_set(&args)?,
        "settings" => parse_settings(&args)?,
        "blink" => parse_blink(&args)?,
        "run" => Command::Run(parse_sequence(&args)?),
        "repeat" => Command::Repeat(parse_sequence(&args)?),
        other => return Err(format!("unknown command '{other}', try 'help'")),
    };
    Ok(Some(command))
}

// register <pin> <input|output> [low|high]
fn parse_register(args: &[&str]) -> Result<Command, String> {
    let usage = "usage: register <pin> <input|output> [low|high]";
    if args.len() < 2 || args.len() > 3 {
        return Err(usage.to_string());
    }
    let number = parse_number(args[0])?;
    let mode = parse_mode(args[1])?;
    // A pin starts low unless the user says otherwise.
    let level = match args.get(2) {
        Some(text) => parse_level(text)?,
        None => PinLevel::Low,
    };
    Ok(Command::Register {
        number,
        mode,
        level,
    })
}

// set <pin> <low|high>
fn parse_set(args: &[&str]) -> Result<Command, String> {
    if args.len() != 2 {
        return Err("usage: set <pin> <low|high>".to_string());
    }
    let number = parse_number(args[0])?;
    let level = parse_level(args[1])?;
    Ok(Command::Set { number, level })
}

// settings, settings folder <path>, or settings folder off
fn parse_settings(args: &[&str]) -> Result<Command, String> {
    match args {
        [] => Ok(Command::ShowSettings),
        ["folder", "off"] => Ok(Command::FolderOff),
        // A path may contain spaces, so every word after `folder` is kept.
        ["folder", path @ ..] if !path.is_empty() => {
            Ok(Command::SetFolder(PathBuf::from(path.join(" "))))
        }
        _ => Err("usage: settings, settings folder <path>, settings folder off".to_string()),
    }
}

// blink <pin> <high ms> <low ms>, or blink <pin> off
fn parse_blink(args: &[&str]) -> Result<Command, String> {
    match args {
        [number, "off"] => Ok(Command::BlinkOff {
            number: parse_number(number)?,
        }),
        [number, high_time, low_time] => Ok(Command::Blink {
            number: parse_number(number)?,
            timing: BlinkTiming {
                high_time: parse_blink_time(high_time)?,
                low_time: parse_blink_time(low_time)?,
            },
        }),
        _ => Err("usage: blink <pin> <high ms> <low ms>, or blink <pin> off".to_string()),
    }
}

fn parse_blink_time(text: &str) -> Result<Duration, String> {
    let allowed = MIN_BLINK_TIME..=MAX_BLINK_TIME;
    text.parse()
        .ok()
        .map(Duration::from_millis)
        .filter(|time| allowed.contains(time))
        .ok_or_else(|| {
            format!(
                "'{text}' is not a time from {} to {} ms",
                MIN_BLINK_TIME.as_millis(),
                MAX_BLINK_TIME.as_millis()
            )
        })
}

// Each step looks like `17=high:500`: pin, level, then the wait in
// milliseconds before the next step. The wait is optional and defaults to 0.
fn parse_sequence(args: &[&str]) -> Result<SignalSequence, String> {
    if args.is_empty() {
        return Err("usage: run|repeat <pin>=<low|high>[:<ms>] ...".to_string());
    }
    let steps = args
        .iter()
        .map(|text| parse_step(text))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(SignalSequence { steps })
}

fn parse_step(text: &str) -> Result<SequenceStep, String> {
    let bad_step = || format!("bad step '{text}', expected <pin>=<low|high>[:<ms>]");

    let (pin_text, rest) = text.split_once('=').ok_or_else(bad_step)?;
    let (level_text, delay_text) = match rest.split_once(':') {
        Some((level, delay)) => (level, Some(delay)),
        None => (rest, None),
    };

    let delay_ms = match delay_text {
        Some(delay) => delay.parse::<u64>().map_err(|_| bad_step())?,
        None => 0,
    };

    Ok(SequenceStep {
        pin_number: parse_number(pin_text)?,
        level: parse_level(level_text)?,
        delay_after: Duration::from_millis(delay_ms),
    })
}

fn parse_number(text: &str) -> Result<u32, String> {
    text.parse()
        .map_err(|_| format!("'{text}' is not a valid pin number"))
}

fn parse_mode(text: &str) -> Result<PinMode, String> {
    match text {
        "input" | "in" => Ok(PinMode::Input),
        "output" | "out" => Ok(PinMode::Output),
        _ => Err(format!("'{text}' is not a mode, use input or output")),
    }
}

fn parse_level(text: &str) -> Result<PinLevel, String> {
    match text {
        "low" | "0" => Ok(PinLevel::Low),
        "high" | "1" => Ok(PinLevel::High),
        _ => Err(format!("'{text}' is not a level, use low or high")),
    }
}

#[cfg(test)]
mod test;
