//! What a picker line picks, where the keys stay while rows arrive above them,
//! and the session a device's list opens on.

use crate::picker::{self, Line, Pick};
use crate::sessions::{Entry, Row, Spec};

fn session(name: &str, checked: bool) -> Entry {
    Entry::Row {
        row: Row::Local(name.to_owned()),
        spec: Spec {
            label: name.to_owned(),
            detail: "running".to_owned(),
            online: true,
            checked,
            enabled: true,
        },
    }
}

fn note() -> Entry {
    Entry::Muted {
        selector: "sessions-empty".to_owned(),
        text: "checking".to_owned(),
    }
}

/// Two devices, the first unfolded to a row and a note, and Add Device offered.
fn opened() -> Vec<Line> {
    picker::lines(
        2,
        Some(0),
        &[session("default", false), note(), session("work", true)],
        true,
    )
}

#[test]
fn a_line_picks_a_device_by_its_id_rather_than_its_place() {
    let devices = ["local", "ssh:build"];
    let device = |index: usize| devices.get(index).copied();
    assert_eq!(picker::pick(&Line::All, device), Some(Pick::All));
    assert_eq!(
        picker::pick(&Line::Device(1), device),
        Some(Pick::Device("ssh:build".to_owned())),
        "the id survives a catalog that lists the device elsewhere"
    );
    assert_eq!(
        picker::pick(&Line::Device(2), device),
        None,
        "there is no such device to pick"
    );
    assert_eq!(
        picker::pick(&Line::AddDevice, device),
        Some(Pick::AddDevice)
    );
    assert_eq!(
        picker::pick(&Line::Session(session("work", false)), device),
        Some(Pick::Session(Row::Local("work".to_owned()))),
        "a session is picked as the session itself"
    );
    assert_eq!(
        picker::pick(&Line::Session(note()), device),
        None,
        "a note explains the list rather than being something to pick"
    );
}

#[test]
fn a_session_line_sits_under_the_device_above_it() {
    let lines = opened();
    assert_eq!(
        picker::parent_device(&lines, 0),
        None,
        "All Devices is under no device"
    );
    assert_eq!(
        picker::parent_device(&lines, 1),
        Some(0),
        "a device is its own"
    );
    assert_eq!(
        picker::parent_device(&lines, 2),
        Some(0),
        "a session is under the device it belongs to"
    );
    assert_eq!(
        picker::parent_device(&lines, 3),
        Some(0),
        "and stays under it past a note"
    );
    assert_eq!(
        picker::parent_device(&lines, 4),
        Some(1),
        "the device below the block is the one the keys act on"
    );
}

#[test]
fn the_sessions_open_on_the_row_the_window_is_on() {
    assert_eq!(
        picker::checked(&opened()),
        Some(3),
        "the marked session's own ordinal, past the note above it"
    );
    assert_eq!(
        picker::checked(&picker::lines(1, Some(0), &[session("alpha", false)], true)),
        None,
        "a window on none of them starts with nothing selected"
    );
    assert_eq!(
        picker::checked(&picker::lines(1, None, &[], true)),
        None,
        "no device unfolded, no session to open on"
    );
}
