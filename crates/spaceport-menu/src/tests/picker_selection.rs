//! Where the device picker's keys stop, how far one steps, and which list child
//! a line is brought into view by: the unfolded device's sessions share the
//! block they open in, so a session is found by its row inside that block.

use crate::picker::{self, Folding, Line, Reveal};
use crate::sessions::{Entry, Row, Spec};
use spaceport_motion::{ENTER, LEAVE};
use std::time::Instant;

fn session(name: &str) -> Entry {
    Entry::Row {
        row: Row::Local(name.to_owned()),
        spec: Spec {
            label: name.to_owned(),
            detail: "running".to_owned(),
            online: true,
            checked: false,
            enabled: true,
        },
    }
}

fn note(text: &str) -> Entry {
    Entry::Muted {
        selector: "sessions-empty".to_owned(),
        text: text.to_owned(),
    }
}

/// Two devices, the first unfolded to a row, a note and a row, and Add Device
/// offered.
fn opened() -> Vec<Line> {
    picker::lines(
        2,
        Some(0),
        &[session("default"), note("one more"), session("work")],
        true,
    )
}

#[test]
fn the_lines_are_the_devices_with_the_unfolded_ones_sessions_under_it() {
    assert_eq!(
        opened(),
        [
            Line::All,
            Line::Device(0),
            Line::Session(session("default")),
            Line::Session(note("one more")),
            Line::Session(session("work")),
            Line::Device(1),
            Line::AddDevice,
        ],
        "only the unfolded device shows sessions, and under its own row"
    );
}

#[test]
fn a_folded_device_lists_its_devices_alone() {
    assert_eq!(
        picker::lines(2, None, &[session("default")], true),
        [Line::All, Line::Device(0), Line::Device(1), Line::AddDevice],
        "no device standing unfolded, none of their sessions are listed"
    );
}

#[test]
fn add_device_is_listed_only_when_the_window_offers_one() {
    assert!(!picker::lines(1, None, &[], false).contains(&Line::AddDevice));
    assert!(picker::lines(1, None, &[], true).contains(&Line::AddDevice));
}

#[test]
fn a_line_is_the_device_row_the_window_chooses_it_by() {
    // All Devices, each device, then Add Device, which is what the window
    // takes as the row of that name.
    assert_eq!(picker::row(&Line::All, 2), Some(0));
    assert_eq!(picker::row(&Line::Device(0), 2), Some(1));
    assert_eq!(picker::row(&Line::Device(1), 2), Some(2));
    assert_eq!(picker::row(&Line::AddDevice, 2), Some(3));
    assert_eq!(
        picker::row(&Line::Session(session("work")), 2),
        None,
        "a session is chosen on its device's terms, not as a device"
    );
}

#[test]
fn the_keys_step_one_line_and_wrap_at_either_end() {
    // With nothing selected, the first step down lands on the first line.
    let mut selected = None;
    let mut walked = Vec::new();
    for _ in 0..4 {
        selected = picker::stepped(selected, 3, false);
        walked.push(selected);
    }
    assert_eq!(
        walked,
        [Some(0), Some(1), Some(2), Some(0)],
        "down walks the lines and then wraps"
    );
    assert_eq!(picker::stepped(Some(2), 3, false), Some(0), "down wraps");
    assert_eq!(picker::stepped(Some(0), 3, true), Some(2), "up wraps");
    assert_eq!(picker::stepped(Some(1), 3, true), Some(0));
    assert_eq!(
        picker::stepped(None, 3, true),
        Some(2),
        "up with nothing selected starts last"
    );
}

#[test]
fn a_selection_past_the_lists_end_steps_from_the_last_line() {
    // A row may have gone since the keys last moved, leaving the ordinal past
    // the list's end: the next step counts from the last line, so down wraps
    // to the first and up goes to the one before it.
    assert_eq!(picker::stepped(Some(9), 3, false), Some(0));
    assert_eq!(picker::stepped(Some(9), 3, true), Some(1));
    assert_eq!(
        picker::stepped(Some(0), 0, false),
        None,
        "with nothing to stop on, nothing is selected"
    );
}

#[test]
fn the_ordinal_counts_only_the_lines_the_keys_stop_on() {
    let lines = opened();
    let work = picker::ordinal(
        &lines,
        |line| matches!(line, Line::Session(Entry::Row { row: Row::Local(name), .. }) if name == "work"),
    );
    assert_eq!(work, Some(3), "the note above it is walked past");
    assert_eq!(
        picker::ordinal(&lines, |line| matches!(line, Line::Device(1))),
        Some(4)
    );
    assert_eq!(picker::ordinal(&lines, |_| false), None);
}

#[test]
fn the_sessions_open_at_one_child_of_the_list_past_its_heading() {
    let lines = opened();
    assert_eq!(
        picker::session_block(&lines),
        Some(3),
        "the block is one child"
    );
    assert_eq!(
        picker::session_block(&picker::lines(2, None, &[], true)),
        None
    );
}

#[test]
fn a_session_is_revealed_by_its_row_inside_the_block() {
    let lines = opened();
    let child = |ordinal| picker::reveal(&lines, ordinal);
    assert_eq!(child(0).map(|reveal| reveal.child), Some(1), "All Devices");
    assert_eq!(
        child(1).map(|reveal| reveal.child),
        Some(2),
        "the first device"
    );
    for (ordinal, row) in [(2, 0), (3, 2)] {
        assert_eq!(
            child(ordinal),
            Some(Reveal {
                child: 3,
                session: Some(row),
            }),
            "a session shares the block, found by its row"
        );
    }
    assert_eq!(
        child(4).map(|reveal| reveal.child),
        Some(4),
        "the device below the block counts it once"
    );
    assert_eq!(child(5).map(|reveal| reveal.child), Some(5));
    assert_eq!(child(6), None, "there is no line past the last");
}

#[test]
fn a_fold_closes_its_sessions_from_however_open_they_were() {
    let now = Instant::now();
    let open = Folding::closing("ssh:build".to_owned(), Some(now - ENTER * 2), now, 0., 120.);
    assert_eq!(open.from, 1.);
    assert_eq!(open.height, 120.);
    assert_eq!(open.shown(now), Some(1.), "nothing has closed yet");

    // A fold that interrupts an opening closes from where it had got to.
    let halfway = Folding::closing("ssh:build".to_owned(), Some(now - ENTER / 2), now, 0., 120.);
    let opened = spaceport_motion::progress(now - ENTER / 2, now, ENTER).unwrap_or_default();
    assert!((halfway.from - opened).abs() < 0.001, "{}", halfway.from);
    assert!(
        (halfway.height - 120. * opened).abs() < 0.001,
        "{}",
        halfway.height
    );
    assert_eq!(halfway.shown(now + LEAVE), None, "gone once LEAVE passes");
}

#[test]
fn a_fold_without_a_recorded_opening_starts_from_all_of_them() {
    let now = Instant::now();
    let folding = Folding::closing("local".to_owned(), None, now, 0., 40.);
    assert_eq!(folding.from, 1.);
    assert_eq!(folding.height, 40.);
    assert_eq!(
        Folding::closing("local".to_owned(), None, now, 0.5, 40.).from,
        1.,
        "with no opening to watch, they were all open"
    );
}
