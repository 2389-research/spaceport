//! The boundary's words: it says what the program says, and it says nothing
//! the program does not.

use super::*;

#[core::prelude::v1::test]
fn the_boundary_names_no_count_because_the_program_reports_none() {
    let note = history_note();
    assert!(!note.trim().is_empty(), "the boundary says something");
    assert!(
        !note.contains(|character: char| character.is_ascii_digit()),
        "a count this window cannot know would be a lie: {note}"
    );
    assert_eq!(note.lines().count(), 1, "the boundary is one line: {note}");
}
