use super::*;

fn parse(line: &str) -> Command {
    parse_command(line).unwrap().unwrap()
}

#[test]
fn blank_line_is_not_a_command() {
    assert_eq!(parse_command("   ").unwrap(), None);
}

#[test]
fn parses_simple_commands() {
    assert_eq!(parse("help"), Command::Help);
    assert_eq!(parse("exit"), Command::Quit);
    assert_eq!(parse("list"), Command::List);
    assert_eq!(parse("stop"), Command::Stop);
}

#[test]
fn register_defaults_to_low() {
    assert_eq!(
        parse("register 17 output"),
        Command::Register {
            number: 17,
            mode: PinMode::Output,
            level: PinLevel::Low,
        }
    );
}

#[test]
fn register_accepts_initial_level() {
    assert_eq!(
        parse("register 4 in high"),
        Command::Register {
            number: 4,
            mode: PinMode::Input,
            level: PinLevel::High,
        }
    );
}

#[test]
fn set_parses_pin_and_level() {
    assert_eq!(
        parse("set 17 1"),
        Command::Set {
            number: 17,
            level: PinLevel::High,
        }
    );
}

#[test]
fn run_parses_steps_with_and_without_delay() {
    let Command::Run(sequence) = parse("run 17=high:500 17=low") else {
        panic!("expected a run command");
    };
    assert_eq!(sequence.steps.len(), 2);
    assert_eq!(sequence.steps[0].delay_after, Duration::from_millis(500));
    assert_eq!(sequence.steps[1].level, PinLevel::Low);
    assert_eq!(sequence.steps[1].delay_after, Duration::ZERO);
}

#[test]
fn repeat_parses_like_run() {
    assert!(matches!(parse("repeat 17=high:10"), Command::Repeat(_)));
}

#[test]
fn bad_input_returns_a_message() {
    assert!(parse_command("dance").is_err());
    assert!(parse_command("register 17").is_err());
    assert!(parse_command("register abc output").is_err());
    assert!(parse_command("set 17 medium").is_err());
    assert!(parse_command("run").is_err());
    assert!(parse_command("run 17high").is_err());
    assert!(parse_command("run 17=high:soon").is_err());
}

#[test]
fn blink_parses_times_and_off() {
    assert_eq!(
        parse("blink 17 500 1000"),
        Command::Blink {
            number: 17,
            timing: BlinkTiming {
                high_time: Duration::from_millis(500),
                low_time: Duration::from_secs(1),
            },
        }
    );
    assert_eq!(parse("blink 17 off"), Command::BlinkOff { number: 17 });
}

#[test]
fn blink_rejects_missing_or_extreme_times() {
    assert!(parse_command("blink 17").is_err());
    assert!(parse_command("blink 17 500").is_err());
    assert!(parse_command("blink 17 500 0").is_err());
    assert!(parse_command("blink 17 500 86400001").is_err());
}

#[test]
fn settings_commands_parse() {
    assert_eq!(parse_command("settings"), Ok(Some(Command::ShowSettings)));
    assert_eq!(
        parse_command("settings folder off"),
        Ok(Some(Command::FolderOff))
    );
    assert_eq!(
        parse_command("settings folder C:\\my pins"),
        Ok(Some(Command::SetFolder(PathBuf::from("C:\\my pins"))))
    );
}

#[test]
fn settings_folder_needs_a_path() {
    assert!(parse_command("settings folder").is_err());
    assert!(parse_command("settings colour red").is_err());
}
