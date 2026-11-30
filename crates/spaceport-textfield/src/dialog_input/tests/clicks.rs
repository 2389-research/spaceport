use super::*;

/// A dialog's draft is one line, so a double-click selects the name it holds
/// and one keystroke replaces it. Presses after that keep it selected.
#[test]
fn a_double_click_selects_the_whole_draft() {
    let mut input = DialogInput::new("my space".into());
    input.click(3, 1, false);
    assert_eq!(input.selection(), 3..3);
    input.click(3, 2, false);
    assert_eq!(input.selection(), 0..8);
    assert!(!input.reversed());
    input.click(0, 3, false);
    assert_eq!(input.selection(), 0..8);
}

/// The platform counts from one again after a pause, so the pair after it
/// reads as a fresh double-click over whatever the single press left.
#[test]
fn a_second_double_click_selects_the_whole_draft_again() {
    let mut input = DialogInput::new("my space".into());
    input.click(2, 2, false);
    assert_eq!(input.selection(), 0..8);
    input.click(5, 1, false);
    assert_eq!(input.selection(), 5..5);
    input.click(5, 2, false);
    assert_eq!(input.selection(), 0..8);
}

#[test]
fn a_single_click_with_shift_extends_the_selection() {
    let mut input = DialogInput::new("my space".into());
    input.click(5, 1, false);
    input.click(2, 1, true);
    assert_eq!(input.selection(), 2..5);
    assert!(input.reversed());
}
