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
    assert_eq!(out, ["no sequence is repeating"]);
}

#[tokio::test]
async fn quit_ends_the_session() {
    let (mut session, _lines) = new_session();
    assert!(!session.execute(Command::Quit).await);
}
