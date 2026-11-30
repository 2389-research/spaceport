//! The rows under an unfolded device in the device picker: a selectable row
//! with what it paints, a note that explains the list, the device and host
//! a session is managed through, and the list each device's sessions are built
//! from — this machine's, marked with the one the window is on, and a saved
//! device's, whose attached session leads it. The app words every one of them
//! and does the scanning, so a row here names no sentence.

use spaceport_client::{LocalSession, RemoteHost, RemoteSession};
use std::path::Path;

/// A line under an unfolded device, in the order it is painted. Only a row can
/// be selected, so navigation walks the `Row` entries and skips notes.
#[derive(Clone, Debug, PartialEq)]
pub enum Entry {
    /// A muted note, carrying the selector diagnostics and tests look for.
    Muted {
        selector: String,
        text: String,
    },
    Error(String),
    /// A selectable line, carrying what it paints: a row resolved again at
    /// paint time could describe a session its own scan has already replaced.
    Row {
        row: Row,
        spec: Spec,
    },
}

impl Entry {
    /// The row this line chooses, for the ones that choose.
    pub fn row(&self) -> Option<&Row> {
        match self {
            Self::Row { row, .. } => Some(row),
            _ => None,
        }
    }
}

/// What a row attaches to. A device keeps its endpoint id rather than an index,
/// so a catalog change between paint and click cannot pick the wrong one, and it
/// names the session itself, because a device has many.
#[derive(Clone, Debug, PartialEq)]
pub enum Row {
    Local(String),
    Device { id: String, session: String },
    Add(Target),
}

/// What one row paints. Both kinds share one shape so they cannot drift apart.
#[derive(Clone, Debug, PartialEq)]
pub struct Spec {
    pub label: String,
    pub detail: String,
    /// Running locally, or connected remotely.
    pub online: bool,
    pub checked: bool,
    pub enabled: bool,
}

/// What a session is managed through: this machine, or a device and the host
/// it reaches. A picker form captures that, never a mutable row ordinal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    Local,
    Device { id: String, host: RemoteHost },
}

/// What the last probe of one saved device found.
#[derive(Clone, Debug, PartialEq)]
pub enum Scan {
    /// The sessions that host reported.
    Listed(Vec<RemoteSession>),
    /// Why they could not be listed, in the window's words.
    Failed(String),
}

/// This machine's named sessions, as a local scan found them.
#[derive(Clone, Copy, Debug)]
pub struct Machine<'a> {
    /// The sessions the last scan found.
    pub sessions: &'a [LocalSession],
    /// Whether a scan is out, so the list it shows may be about to change.
    pub scanning: bool,
    /// The socket of the session this window is on, if it is one of them.
    pub current: Option<&'a Path>,
}

/// A saved device, unfolded to the sessions its own host reports.
#[derive(Clone, Copy, Debug)]
pub struct SavedDevice<'a> {
    /// The device's endpoint id, which its notes and rows name.
    pub id: &'a str,
    /// The session the device attaches to, which leads its list.
    pub session: &'a str,
    /// Whether the device may be dialled at all.
    pub enabled: bool,
    /// Whether this window is on the device.
    pub attached: bool,
    /// The device's own state, in the window's words.
    pub state: &'a str,
    /// Whether that state is connected.
    pub connected: bool,
    /// What its host last said, or `None` while it is still being asked.
    pub scan: Option<&'a Scan>,
}

/// The words a device's list is built from: what a session's state says of
/// itself, and what an empty, arriving, unreadable or undialled list says.
/// Nothing here writes a sentence, so the window supplies every one of them.
pub struct Words {
    /// What a running session says of itself.
    pub running: String,
    /// What a stopped session says of itself.
    pub stopped: String,
    /// Said while a scan is still out.
    pub scanning: String,
    /// Said of this machine's empty list.
    pub no_sessions: String,
    /// Said of the stopped sessions a list still offers.
    pub stopped_note: String,
    /// Said of a device whose own host reports no sessions.
    pub no_device_sessions: String,
    /// Said of a device that is not dialled.
    pub disabled: String,
}

/// The selector the note explaining this machine's empty list paints with.
const EMPTY_NOTE: &str = "sessions-empty";
/// The selector the note about a list's stopped sessions paints with.
const STOPPED_NOTE: &str = "sessions-stopped";

/// This machine's sessions, in paint order: the note that explains an empty
/// list, the note that says a stopped session is still worth choosing, and each
/// session, marked when it is the one `of.current` names. Add Session follows
/// them, worded by the window that offers it.
pub fn this_machine(of: &Machine<'_>, words: &Words) -> Vec<Entry> {
    let mut entries = Vec::with_capacity(of.sessions.len() + 2);
    if of.sessions.is_empty() {
        let text = if of.scanning {
            words.scanning.as_str()
        } else {
            words.no_sessions.as_str()
        };
        entries.push(Entry::Muted {
            selector: EMPTY_NOTE.to_owned(),
            text: text.to_owned(),
        });
    }
    // A stopped session is still worth selecting: it starts its daemon, the
    // same way `herdr --session <name>` does.
    if of.sessions.iter().any(|session| !session.state.running()) {
        entries.push(Entry::Muted {
            selector: STOPPED_NOTE.to_owned(),
            text: words.stopped_note.clone(),
        });
    }
    entries.extend(of.sessions.iter().map(|session| {
        let running = session.state.running();
        Entry::Row {
            row: Row::Local(session.name.clone()),
            spec: Spec {
                label: session.name.clone(),
                detail: state(running, words),
                online: running,
                checked: of.current == Some(session.socket.as_path()),
                enabled: true,
            },
        }
    }));
    entries
}

/// One saved device's sessions, in paint order: the session it attaches to
/// leading the ones its host reported, then the note that explains a list that
/// is empty, still arriving or could not be read. A session its host no longer
/// lists is offered all the same, because a daemon starts a named session on
/// demand.
pub fn saved_device(of: &SavedDevice<'_>, words: &Words) -> Vec<Entry> {
    // The session the device attaches to stands in for a list that is still
    // arriving or could not be read at all, so a host is never unreachable from
    // the picker just because its session list is.
    let attached = || {
        (
            of.session.to_owned(),
            of.state.to_owned(),
            of.connected,
            of.attached,
        )
    };
    let (rows, note) = match of.scan {
        Some(Scan::Listed(sessions)) if !sessions.is_empty() => {
            let mut rows = Vec::with_capacity(sessions.len() + 1);
            if !sessions.iter().any(|session| session.name == of.session) {
                rows.push(attached());
            }
            rows.extend(
                sessions
                    .iter()
                    .filter(|session| session.name == of.session)
                    .chain(sessions.iter().filter(|session| session.name != of.session))
                    .map(|session| {
                        (
                            session.name.clone(),
                            state(session.running, words),
                            session.running,
                            of.attached && session.name == of.session,
                        )
                    }),
            );
            (rows, None)
        }
        Some(Scan::Listed(_)) => (vec![attached()], Some(words.no_device_sessions.as_str())),
        Some(Scan::Failed(error)) => (vec![attached()], Some(error.as_str())),
        // A disabled device is never dialled, so it must not claim to be
        // waiting for an answer that is not coming.
        None if !of.enabled => (vec![attached()], Some(words.disabled.as_str())),
        None => (vec![attached()], Some(words.scanning.as_str())),
    };
    let mut entries = Vec::with_capacity(rows.len() + 1);
    for (name, detail, online, checked) in rows {
        entries.push(Entry::Row {
            row: Row::Device {
                id: of.id.to_owned(),
                session: name.clone(),
            },
            spec: Spec {
                label: name,
                detail,
                online,
                checked,
                enabled: of.enabled,
            },
        });
    }
    if let Some(note) = note {
        entries.push(Entry::Muted {
            selector: format!("sessions-device-note-{}", of.id),
            text: note.to_owned(),
        });
    }
    entries
}

/// What a session's own state says of itself.
fn state(running: bool, words: &Words) -> String {
    if running {
        words.running.clone()
    } else {
        words.stopped.clone()
    }
}
