use std::time::Duration;

use super::*;
use crate::terminal::command::parse_command;

fn new_session() -> (Session, mpsc::UnboundedReceiver<String>) {
    let (output, lines) = mpsc::unbounded_channel();
    (Session::new(output), lines)
}

// Parses and runs one line, then returns everything printed so far.
async fn type_line(
    session: &mut Session,
    lines: &mut mpsc::UnboundedReceiver<String>,
    line: &str,
) -> Vec<String> {
    let command = parse_command(line).unwrap().unwrap();
    session.execute(command).await;
    let mut printed = Vec::new();
    while let Ok(text) = lines.try_recv() {
        printed.push(text);
    }
    printed
}

#[tokio::test]
async fn register_set_and_list() {
    let (mut session, mut lines) = new_session();

    let out = type_line(&mut session, &mut lines, "register 17 output").await;
    assert_eq!(out, ["registered pin 17"]);

    let out = type_line(&mut session, &mut lines, "set 17 high").await;
    assert_eq!(out, ["pin 17 set to high", "pin 17: rising edge"]);

    let out = type_line(&mut session, &mut lines, "list").await;
    assert_eq!(out, ["pin 17  output  high"]);
}

#[tokio::test]
async fn registering_twice_prints_an_error() {
    let (mut session, mut lines) = new_session();
    type_line(&mut session, &mut lines, "register 4 input").await;
    let out = type_line(&mut session, &mut lines, "register 4 input").await;
    assert!(out[0].starts_with("error:"));
}

#[tokio::test]
async fn run_reports_each_edge_then_finishes() {
    let (mut session, mut lines) = new_session();
    type_line(&mut session, &mut lines, "register 5 input").await;

    let out = type_line(&mut session, &mut lines, "run 5=high:1 5=low").await;
    assert_eq!(
        out,
        [
            "pin 5: rising edge",
            "pin 5: falling edge",
            "sequence finished"
        ]
    );
}

#[tokio::test]
async fn run_on_an_output_pin_prints_an_error() {
    let (mut session, mut lines) = new_session();
    type_line(&mut session, &mut lines, "register 5 output").await;
    let out = type_line(&mut session, &mut lines, "run 5=high").await;
    assert_eq!(out, ["error: pin 5 is not an input pin"]);
}

#[tokio::test]
async fn repeat_runs_until_stopped() {
    let (mut session, mut lines) = new_session();
    type_line(&mut session, &mut lines, "register 5 input").await;

    let out = type_line(&mut session, &mut lines, "repeat 5=high:5 5=low:5").await;
    assert_eq!(out.len(), 1);

    // Wait for the background task to report at least one edge.
    let first = tokio::time::timeout(Duration::from_secs(2), lines.recv()).await;
    assert!(first.unwrap().unwrap().contains("edge"));

    let out = type_line(&mut session, &mut lines, "stop").await;
    assert_eq!(out.last().unwrap(), "sequence stopped");
}

#[tokio::test]
async fn stop_without_repeat_says_so() {
    let (mut session, mut lines) = new_session();
    let out = type_line(&mut session, &mut lines, "stop").await;
    assert_eq!(out, ["nothing is repeating"]);
}

#[tokio::test]
async fn quit_ends_the_session() {
    let (mut session, _lines) = new_session();
    assert!(!session.execute(Command::Quit).await);
}

#[tokio::test]
async fn blink_needs_a_registered_pin() {
    let (mut session, mut lines) = new_session();
    let out = type_line(&mut session, &mut lines, "blink 17 100 100").await;
    assert_eq!(out, ["error: pin 17 is not registered"]);
    assert!(!session.is_blinking(17));
}

#[tokio::test]
async fn blink_off_set_and_stop_all_end_blinking() {
    let (mut session, mut lines) = new_session();
    type_line(&mut session, &mut lines, "register 17 output").await;

    for ending in ["blink 17 off", "set 17 low", "stop"] {
        type_line(&mut session, &mut lines, "blink 17 100 100").await;
        assert!(session.is_blinking(17));
        type_line(&mut session, &mut lines, ending).await;
        assert!(!session.is_blinking(17), "{ending}");
    }
}

#[tokio::test]
async fn folder_setting_writes_pin_files() {
    let folder = std::env::temp_dir().join(format!("pi-sim-app-{}", std::process::id()));
    let (mut session, mut lines) = new_session();
    type_line(&mut session, &mut lines, "register 17 output").await;

    let command = format!("settings folder {}", folder.display());
    let out = type_line(&mut session, &mut lines, &command).await;
    assert_eq!(out, [format!("pin files folder: {}", folder.display())]);

    type_line(&mut session, &mut lines, "set 17 high").await;
    tokio::time::sleep(Duration::from_millis(100)).await;
    let text = std::fs::read_to_string(folder.join("pin17.txt")).unwrap();
    assert_eq!(text, "1");

    let out = type_line(&mut session, &mut lines, "settings folder off").await;
    assert_eq!(out, ["pin files folder: off"]);
    std::fs::remove_dir_all(&folder).unwrap();
}

#[tokio::test]
async fn folder_setting_is_remembered_between_runs() {
    let file = std::env::temp_dir().join(format!("pi-sim-remember-{}.json", std::process::id()));
    let (output, mut lines) = mpsc::unbounded_channel();
    let mut first = Session::with_settings_file(output, &file);
    type_line(&mut first, &mut lines, "settings folder somewhere").await;

    let (output, mut lines) = mpsc::unbounded_channel();
    let mut second = Session::with_settings_file(output, &file);
    let out = type_line(&mut second, &mut lines, "settings").await;
    assert_eq!(out, ["pin files folder: somewhere"]);
    std::fs::remove_file(&file).unwrap();
}
