use super::*;

#[test]
fn colors_and_resets_leave_adjacent_text_intact() {
    let mut state = ConfigDiagnostic::default();
    state.sync(Some(
        "é\x1b[1;38;5;196mbad\x1b[0m\x1b[48:2::1:2:3m鍵\x1b[m!\n\u{9b}31mkey\u{9b}0m",
    ));
    assert_eq!(shown(&state), Some(vec!["ébad鍵!".into(), "key".into()]));
}

#[test]
fn literal_brackets_and_incomplete_or_other_controls_keep_their_printable_text() {
    let mut state = ConfigDiagnostic::default();
    state.sync(Some(
        "[31m \x1b[2K \x1b[3x missing \x1b[31\nmore\x1b[0m\x1b[",
    ));
    assert_eq!(
        shown(&state),
        Some(vec!["[31m [2K [3x missing [31".into(), "more[".into()])
    );
}

#[test]
fn styling_counts_toward_the_scan_but_not_the_display_limits() {
    let mut state = ConfigDiagnostic::default();
    let style = "\x1b[0m";
    let text = format!("{}hidden", style.repeat(MAX_CHARS / style.len()));
    state.sync(Some(&text));
    assert_eq!(shown(&state), None);

    let long = "x".repeat(MAX_LINE_CHARS);
    let text = format!("{style}\n{style}{long}extra\n2\n3\n4\n5");
    state.sync(Some(&text));
    let lines = shown(&state).unwrap();
    assert_eq!(lines.len(), MAX_LINES);
    assert_eq!(lines[0], long);
}

#[test]
fn a_style_change_still_counts_as_new_daemon_text_after_dismissal() {
    let mut state = ConfigDiagnostic::default();
    state.sync(Some("\x1b[31mbad"));
    let lines = state.visible().unwrap().clone();
    assert!(state.dismiss(&lines));
    state.sync(Some("\x1b[32mbad"));
    assert_eq!(state.visible(), Some(&lines));
}
