// ABOUTME: Pins the roster frame's one reading to the states it must show.
// ABOUTME: Refuses a capture directory the run did not name absolutely.
#![allow(clippy::expect_used, clippy::unwrap_used)]

use super::*;
use crate::smoke::absolute_capture_root;
use std::ffi::OsString;

#[::std::prelude::v1::test]
fn the_frame_draws_a_retained_reading_with_duplicate_titles_and_one_chosen_row() {
    let shot = RosterShot::new().expect("the frame's synthetic reading");
    let List::Read {
        chosen,
        entries,
        link,
        ..
    } = shot.prepared()
    else {
        panic!("the frame draws a reading");
    };
    assert_eq!(link, Link::Retained);
    assert_eq!(chosen, Chosen::Row);
    assert_eq!(entries.len(), ROWS.len());
    let titles = entries
        .iter()
        .map(|entry| name(entry.key()))
        .collect::<Vec<_>>();
    assert_eq!(
        titles
            .iter()
            .filter(|title| title.as_str() == DUPLICATE_TITLE)
            .count(),
        2,
        "{titles:?}"
    );
    assert_eq!(
        entries.iter().filter(|entry| entry.chosen()).count(),
        1,
        "the frame marks exactly one row as the person's"
    );
    let selected = key_of(&shot.roster, SELECTED_PANE).expect("the selected pane's row");
    assert_eq!(
        entries
            .iter()
            .find(|entry| entry.chosen())
            .map(|entry| entry.key()),
        Some(&selected),
        "the chosen row is the session the fixture selected"
    );
}

#[::std::prelude::v1::test]
fn a_capture_directory_must_be_absolute() {
    assert_eq!(
        absolute_capture_root(None).expect("no directory names no capture"),
        None
    );
    assert_eq!(
        absolute_capture_root(Some(OsString::new())).expect("an empty value names no capture"),
        None,
        "an empty value asks for no capture"
    );
    let root = "/tmp/roster-frame";
    assert_eq!(
        absolute_capture_root(Some(root.into())).expect("an absolute directory is used"),
        Some(std::path::PathBuf::from(root))
    );
    let error =
        absolute_capture_root(Some("frames".into())).expect_err("a relative directory is refused");
    assert!(
        error
            .to_string()
            .contains("must name an absolute directory"),
        "{error}"
    );
}
