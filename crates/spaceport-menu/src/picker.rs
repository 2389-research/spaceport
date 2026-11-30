//! The device picker's lines: what each line is in paint order, where the keys
//! stop, how far a key steps, what bringing one into view points at, and what
//! each line picks, along with the identity the keys stay on while rows arrive
//! above them and a fold's own manner. Which devices are listed, which one
//! stands unfolded, and how far its sessions are open, stay the window's.

use crate::sessions::{Entry, Row};
use spaceport_motion::{ENTER, LEAVE, duration, progress};
use std::time::Instant;

/// A line of the picker, in paint order.
#[derive(Clone, Debug, PartialEq)]
pub enum Line {
    All,
    /// A device, by its index among the window's devices.
    Device(usize),
    /// A session row or note under the unfolded device.
    Session(Entry),
    AddDevice,
}

impl Line {
    /// Whether the keys may stop here: a note under a device explains it
    /// rather than being something to choose.
    pub fn selectable(&self) -> bool {
        match self {
            Self::Session(entry) => entry.row().is_some(),
            _ => true,
        }
    }
}

/// Every line of the picker, in paint order: All Devices, each of the
/// `devices` in the order the window lists them, the unfolded device's
/// `sessions` beneath it, and Add Device when the window offers one.
pub fn lines(
    devices: usize,
    unfolded: Option<usize>,
    sessions: &[Entry],
    add_device: bool,
) -> Vec<Line> {
    let mut lines = Vec::with_capacity(devices + sessions.len() + 2);
    lines.push(Line::All);
    for index in 0..devices {
        lines.push(Line::Device(index));
        if unfolded == Some(index) {
            lines.extend(sessions.iter().cloned().map(Line::Session));
        }
    }
    if add_device {
        lines.push(Line::AddDevice);
    }
    lines
}

/// The ordinal of the first selectable line among `lines` that `accepts`,
/// counting only the lines the keys stop on.
pub fn ordinal(lines: &[Line], accepts: impl Fn(&Line) -> bool) -> Option<usize> {
    lines
        .iter()
        .filter(|line| line.selectable())
        .position(accepts)
}

/// The ordinal of the session this window is already on, which the keys start
/// on when a device's sessions open.
pub fn checked(lines: &[Line]) -> Option<usize> {
    ordinal(
        lines,
        |line| matches!(line, Line::Session(Entry::Row { spec, .. }) if spec.checked),
    )
}

/// The device the selectable line at `ordinal` sits under, or is, for a key
/// that acts on the device a session belongs to.
pub fn parent_device(lines: &[Line], ordinal: usize) -> Option<usize> {
    lines
        .iter()
        .filter(|line| line.selectable())
        .take(ordinal + 1)
        .filter_map(|line| match line {
            Line::Device(device) => Some(*device),
            _ => None,
        })
        .last()
}

/// The ordinal a key that moves the selection by one line leaves it on, over
/// `count` selectable lines and wrapping at either end. With nothing selected,
/// down starts at the first line and up at the last.
pub fn stepped(selected: Option<usize>, count: usize, up: bool) -> Option<usize> {
    if count == 0 {
        return None;
    }
    Some(match selected {
        Some(ordinal) => (ordinal.min(count - 1) + if up { count - 1 } else { 1 }) % count,
        None if up => count - 1,
        None => 0,
    })
}

/// The index the window's `choose_device` takes for a line: All Devices first,
/// then each of the `devices`, then Add Device.
pub fn row(line: &Line, devices: usize) -> Option<usize> {
    match line {
        Line::All => Some(0),
        Line::Device(index) => Some(index + 1),
        Line::AddDevice => Some(add_device_row(devices)),
        Line::Session(_) => None,
    }
}

/// The row Add Device takes, after All Devices and every device.
pub fn add_device_row(devices: usize) -> usize {
    devices + 1
}

/// Where a line paints, for bringing it into view.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reveal {
    /// The line's index among the list's children. The unfolded device's
    /// sessions are one child, the block they open in.
    pub child: usize,
    /// Which row of that block the line is, when it is one of the sessions.
    pub session: Option<usize>,
}

/// Where the selectable line at `ordinal` paints, or `None` when there is no
/// such line.
pub fn reveal(lines: &[Line], ordinal: usize) -> Option<Reveal> {
    // The heading is the list's first child, and each session line after the
    // first of its block shares the block's own child.
    let mut child = 0;
    let mut in_block = false;
    let mut rows = 0;
    let mut selectable = 0;
    for line in lines {
        let session = matches!(line, Line::Session(_));
        if !(session && in_block) {
            child += 1;
        }
        in_block = session;
        let row = session.then_some(rows);
        rows += usize::from(session);
        if !line.selectable() {
            continue;
        }
        if selectable == ordinal {
            return Some(Reveal {
                child,
                session: row,
            });
        }
        selectable += 1;
    }
    None
}

/// The child the unfolded device's sessions open at, past the heading, or
/// `None` when no device is unfolded.
pub fn session_block(lines: &[Line]) -> Option<usize> {
    lines
        .iter()
        .position(|line| matches!(line, Line::Session(_)))
        .map(|first| first + 1)
}

/// A device's sessions closing after it folded: drawn under its row,
/// shrinking from where they were, until [`LEAVE`] passes.
#[derive(Clone, Debug, PartialEq)]
pub struct Folding {
    pub device: String,
    pub since: Instant,
    /// Their height when they began to close, in pixels.
    pub height: f32,
    /// How open they were then, from 0 to 1.
    pub from: f32,
}

impl Folding {
    /// A device's sessions beginning to close at `now`, from however open they
    /// are: `opened` is when they began to open and `from` how open they were
    /// then, so a fold that interrupts an opening closes from where it had got
    /// to. `height` is all of them open.
    pub fn closing(
        device: String,
        opened: Option<Instant>,
        now: Instant,
        from: f32,
        height: f32,
    ) -> Self {
        let open = opened
            .and_then(|since| progress(since, now, duration(ENTER)))
            .unwrap_or(1.);
        let from = from + (1. - from) * open;
        Self {
            device,
            since: now,
            height: height * from,
            from,
        }
    }

    /// How open they still are at `now`, or `None` once closed.
    pub fn shown(&self, now: Instant) -> Option<f32> {
        progress(self.since, now, duration(LEAVE)).map(|k| self.from * (1. - k))
    }
}

/// What a selectable line is, apart from where it sits: the keys stay on it
/// while rows arrive above it.
#[derive(Debug, PartialEq)]
pub enum Pick {
    All,
    Device(String),
    Session(Row),
    AddDevice,
}

/// What a line picks, given the id of each device the list names: a device is
/// its endpoint id rather than the index it is listed at, so it is still the
/// same line after a catalog change moved it.
pub fn pick<'a>(line: &Line, device: impl FnOnce(usize) -> Option<&'a str>) -> Option<Pick> {
    Some(match line {
        Line::All => Pick::All,
        Line::Device(index) => Pick::Device(device(*index)?.to_owned()),
        Line::Session(Entry::Row { row, .. }) => Pick::Session(row.clone()),
        Line::Session(_) => return None,
        Line::AddDevice => Pick::AddDevice,
    })
}
