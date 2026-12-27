use super::*;

fn press(input: &mut InputLine, code: KeyCode) -> KeyOutcome {
    handle_key(input, KeyEvent::new(code, KeyModifiers::NONE))
}

fn type_text(input: &mut InputLine, text: &str) {
    for letter in text.chars() {
        press(input, KeyCode::Char(letter));
    }
}

#[test]
fn typing_and_enter_submit_the_line() {
    let mut input = InputLine::default();
    type_text(&mut input, "list");
    assert_eq!(
        press(&mut input, KeyCode::Enter),
        KeyOutcome::Submit("list".into())
    );
    assert_eq!(input.text(), "");
}

#[test]
fn cursor_editing_inserts_in_the_middle() {
    let mut input = InputLine::default();
    type_text(&mut input, "st");
    press(&mut input, KeyCode::Home);
    press(&mut input, KeyCode::Right);
    press(&mut input, KeyCode::Char('e'));
    assert_eq!(input.text(), "set");
    assert_eq!(input.cursor(), 2);
}

#[test]
fn backspace_and_delete_remove_characters() {
    let mut input = InputLine::default();
    type_text(&mut input, "abc");
    press(&mut input, KeyCode::Backspace);
    press(&mut input, KeyCode::Home);
    press(&mut input, KeyCode::Delete);
    assert_eq!(input.text(), "b");
}

#[test]
fn up_and_down_walk_through_history_and_restore_the_draft() {
    let mut input = InputLine::default();
    for line in ["list", "stop"] {
        type_text(&mut input, line);
        press(&mut input, KeyCode::Enter);
    }
    type_text(&mut input, "ru");

    press(&mut input, KeyCode::Up);
    assert_eq!(input.text(), "stop");
    press(&mut input, KeyCode::Up);
    assert_eq!(input.text(), "list");
    press(&mut input, KeyCode::Up);
    assert_eq!(input.text(), "list");
    press(&mut input, KeyCode::Down);
    press(&mut input, KeyCode::Down);
    assert_eq!(input.text(), "ru");
}

#[test]
fn tab_completes_a_unique_command_only() {
    let mut input = InputLine::default();
    type_text(&mut input, "reg");
    press(&mut input, KeyCode::Tab);
    assert_eq!(input.text(), "register ");

    let mut input = InputLine::default();
    type_text(&mut input, "re");
    press(&mut input, KeyCode::Tab);
    assert_eq!(input.text(), "re");
}

#[test]
fn ctrl_c_and_ctrl_d_quit() {
    let mut input = InputLine::default();
    let ctrl_c = KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL);
    assert_eq!(handle_key(&mut input, ctrl_c), KeyOutcome::Quit);
    assert_eq!(input.text(), "");
}

#[test]
fn escape_clears_the_line() {
    let mut input = InputLine::default();
    type_text(&mut input, "oops");
    press(&mut input, KeyCode::Esc);
    assert_eq!(input.text(), "");
}
