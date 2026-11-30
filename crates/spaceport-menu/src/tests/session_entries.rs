//! The list under an unfolded device: this machine's sessions, marked with the
//! one the window is on, the session a saved device attaches to leading the ones
//! its host reported, and the note that explains a list that is empty, still
//! arriving or could not be read at all.

use crate::sessions::{self, Entry, Machine, Row, SavedDevice, Scan, Spec, Words};
use spaceport_client::{LocalSession, RemoteSession, SessionState};
use std::path::Path;

fn words() -> Words {
    Words {
        running: "running".to_owned(),
        stopped: "stopped".to_owned(),
        scanning: "checking".to_owned(),
        no_sessions: "no local sessions".to_owned(),
        stopped_note: "a stopped session starts on selection".to_owned(),
        no_device_sessions: "no sessions on this device".to_owned(),
        disabled: "this device is off".to_owned(),
    }
}

fn local(name: &str, running: bool, socket: &str) -> LocalSession {
    LocalSession {
        name: name.to_owned(),
        state: if running {
            SessionState::Running
        } else {
            SessionState::Stopped
        },
        socket: socket.into(),
    }
}

fn spec(entry: &Entry) -> &Spec {
    match entry {
        Entry::Row { spec, .. } => spec,
        _ => panic!("{entry:?} is a note, not a row"),
    }
}

fn labels(entries: &[Entry]) -> Vec<&str> {
    entries
        .iter()
        .filter_map(|entry| entry.row())
        .map(|row| match row {
            Row::Local(name) | Row::Device { session: name, .. } => name.as_str(),
            Row::Add(_) => "add",
        })
        .collect()
}

/// The note an entry is, or `None` for a row.
fn note(entry: &Entry) -> Option<(&str, &str)> {
    match entry {
        Entry::Muted { selector, text } => Some((selector, text)),
        Entry::Error(text) => Some(("sessions-error", text)),
        Entry::Row { .. } => None,
    }
}

fn saved(scan: &Scan, attached: bool, enabled: bool) -> SavedDevice<'_> {
    SavedDevice {
        id: "ssh:build",
        session: "default",
        enabled,
        attached,
        state: "connected",
        connected: true,
        scan: Some(scan),
    }
}

fn listed(names: &[(&str, bool)]) -> Scan {
    Scan::Listed(
        names
            .iter()
            .map(|(name, running)| RemoteSession {
                name: (*name).to_owned(),
                running: *running,
            })
            .collect(),
    )
}

#[test]
fn this_machine_lists_its_sessions_in_the_order_they_were_scanned() {
    let sessions = [
        local("default", true, "/sessions/default"),
        local("work", false, "/sessions/work"),
    ];
    let entries = sessions::this_machine(
        &Machine {
            sessions: &sessions,
            scanning: false,
            current: None,
        },
        &words(),
    );
    assert_eq!(labels(&entries), ["default", "work"]);
    let rows: Vec<&Spec> = entries
        .iter()
        .filter(|entry| entry.row().is_some())
        .map(spec)
        .collect();
    assert_eq!(rows[0].detail, "running");
    assert_eq!(rows[1].detail, "stopped");
    assert!(rows.iter().all(|row| row.enabled && !row.checked));
    assert_eq!(
        rows[1].label, "work",
        "a row paints the session it attaches to"
    );
}

#[test]
fn this_machine_marks_the_session_the_window_is_on_by_its_socket() {
    let sessions = [
        local("default", true, "/sessions/default"),
        local("work", true, "/sessions/work"),
    ];
    let entries = sessions::this_machine(
        &Machine {
            sessions: &sessions,
            scanning: false,
            current: Some(Path::new("/sessions/work")),
        },
        &words(),
    );
    let marked: Vec<&str> = entries
        .iter()
        .filter(|entry| spec(entry).checked)
        .map(|entry| spec(entry).label.as_str())
        .collect();
    assert_eq!(
        marked,
        ["work"],
        "one session is the window's, named by its socket rather than its place"
    );
}

#[test]
fn an_empty_list_says_whether_a_scan_is_still_out() {
    let empty = || Machine {
        sessions: &[],
        scanning: true,
        current: None,
    };
    let scanning = sessions::this_machine(&empty(), &words());
    assert_eq!(
        note(&scanning[0]),
        Some(("sessions-empty", "checking")),
        "a scan still out says the list may be about to change"
    );
    let scanned = sessions::this_machine(
        &Machine {
            scanning: false,
            ..empty()
        },
        &words(),
    );
    assert_eq!(
        note(&scanned[0]),
        Some(("sessions-empty", "no local sessions"))
    );
}

#[test]
fn a_stopped_session_is_listed_under_the_note_that_explains_it() {
    let sessions = [
        local("default", true, "/sessions/default"),
        local("work", false, "/sessions/work"),
    ];
    let entries = sessions::this_machine(
        &Machine {
            sessions: &sessions,
            scanning: false,
            current: None,
        },
        &words(),
    );
    assert_eq!(
        note(&entries[0]),
        Some(("sessions-stopped", "a stopped session starts on selection")),
        "selecting a stopped session starts its daemon, so the note says so"
    );
    assert_eq!(note(&entries[1]), None, "then the sessions follow in order");

    let running = sessions::this_machine(
        &Machine {
            sessions: &sessions[..1],
            scanning: false,
            current: None,
        },
        &words(),
    );
    assert_eq!(
        note(&running[0]),
        None,
        "nothing stopped, so nothing to explain"
    );
}

#[test]
fn the_session_a_device_attaches_to_leads_its_list() {
    let scan = listed(&[("work", true), ("default", true), ("scratch", false)]);
    let entries = sessions::saved_device(&saved(&scan, true, true), &words());
    assert_eq!(
        labels(&entries),
        ["default", "work", "scratch"],
        "the attached session leads, the rest in the order the host listed them"
    );
    assert_eq!(spec(&entries[0]).detail, "running");
    assert_eq!(spec(&entries[2]).detail, "stopped");
    assert!(
        spec(&entries[0]).checked,
        "the window is on the device, so its own session is marked"
    );
    assert!(
        entries
            .iter()
            .filter_map(Entry::row)
            .all(|row| matches!(row, Row::Device { id, .. } if id == "ssh:build")),
        "every row keeps the device's endpoint id rather than its index"
    );
    assert!(entries.iter().all(|entry| spec(entry).enabled));
}

#[test]
fn a_session_the_host_no_longer_lists_is_offered_all_the_same() {
    let scan = listed(&[("work", true)]);
    let entries = sessions::saved_device(&saved(&scan, false, true), &words());
    assert_eq!(labels(&entries), ["default", "work"]);
    assert_eq!(
        spec(&entries[0]).detail,
        "connected",
        "the session it attaches to says how the device itself is doing"
    );
    assert!(spec(&entries[0]).online, "the device is connected");
    assert!(
        !spec(&entries[0]).checked,
        "the window is not on the device"
    );
}

#[test]
fn a_device_list_says_why_it_is_empty_late_or_unreadable() {
    let empty = listed(&[]);
    let failed = Scan::Failed("the host did not answer".to_owned());
    let cases: [(Option<&Scan>, bool, &str); 4] = [
        (Some(&empty), true, "no sessions on this device"),
        (Some(&failed), true, "the host did not answer"),
        (None, false, "this device is off"),
        (None, true, "checking"),
    ];
    for (scan, enabled, said) in cases {
        let device = SavedDevice {
            scan,
            ..saved(&empty, true, enabled)
        };
        let entries = sessions::saved_device(&device, &words());
        assert_eq!(
            labels(&entries),
            ["default"],
            "the attached session stands in for a list that is empty or late"
        );
        assert_eq!(
            note(&entries[1]),
            Some(("sessions-device-note-ssh:build", said)),
            "the note names the device it explains"
        );
        assert!(
            spec(&entries[0]).checked,
            "the window is on the device, so its session is still marked"
        );
    }
}

#[test]
fn a_disabled_device_offers_its_rows_without_claiming_them() {
    let scan = listed(&[("default", true), ("work", true)]);
    let entries = sessions::saved_device(&saved(&scan, false, false), &words());
    assert_eq!(labels(&entries), ["default", "work"]);
    assert!(
        entries.iter().all(|entry| !spec(entry).enabled),
        "a device that is not dialled cannot be chosen"
    );
}
