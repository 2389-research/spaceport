// ABOUTME: Keeps each pane's report sequence numbers on disk between runs.
// ABOUTME: Writes a number before its report is sent, so a restart never reuses one.
//! The report sequence numbers for one pane, kept in a file under Spaceport's
//! state directory.
//!
//! Herdr ignores a report whose sequence number is older than the last one it
//! kept from the same source and pane, so a reporter that starts again has to
//! begin above what its predecessor sent, even when the wall clock stepped
//! back in between. Each number is written to the pane's own file before the
//! report carrying it is sent: a crash between the two skips a number, which
//! costs nothing, where reusing one would leave the pane showing a state the
//! agent has already left. The wall clock is only a floor, so numbers stay
//! above the microsecond timestamps that versions before the file sent.
//!
//! All of this runs on the reporter thread, which is the only writer. A state
//! directory that cannot be read or written leaves the number in memory, so
//! reports behave as they did before the file: increasing within this run, and
//! again at risk from a restart. A file that already holds `u64::MAX` stays
//! there: every later report from that pane carries the same number, which
//! Herdr ignores. That is where a corrupt file wedges, not something a working
//! clock arrives at.

use std::{
    fmt::Write as _,
    fs,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

/// The directory of pane files inside Spaceport's state directory.
pub(super) const DIRECTORY: &str = "report-seq";

/// A pane's report sequence numbers: the last one used, and where it is kept
/// for the helper's next run.
pub(super) struct Sequence {
    /// The pane's file; none when the state directory is unknown, which
    /// leaves the number in memory only.
    file: Option<PathBuf>,
    /// The last number given out, from this run or an earlier one.
    last: u64,
    /// The wall clock in microseconds, which a number never falls to.
    clock: Box<dyn Fn() -> u64>,
}

impl Sequence {
    /// The numbers for `pane`, carried on from an earlier run that kept them
    /// in `state`, Spaceport's state directory, or in memory only when that
    /// directory is unknown.
    pub(super) fn for_pane(state: Option<&Path>, pane: &str) -> Self {
        Self::with_clock(state, pane, wall_clock)
    }

    /// The numbers for `pane` as `state` keeps them, from the file an earlier
    /// run left, or from the clock alone when that file is not there or does
    /// not hold a number. Tests pass a clock of their own.
    pub(super) fn with_clock(
        state: Option<&Path>,
        pane: &str,
        clock: impl Fn() -> u64 + 'static,
    ) -> Self {
        let file = state.and_then(|state| pane_file(&state.join(DIRECTORY), pane));
        let last = file.as_deref().and_then(read).unwrap_or(0);
        Self {
            file,
            last,
            clock: Box::new(clock),
        }
    }

    /// The next number, on disk by the time this returns, so a report sent
    /// with it can never be followed by a lower one after a restart.
    pub(super) fn next(&mut self) -> u64 {
        let clock = (self.clock)();
        self.last = self.last.saturating_add(1).max(clock);
        if let Some(file) = &self.file {
            // A refused write leaves the number in memory: the report still
            // goes out, and only the next run's floor is lost.
            let _ = write(file, self.last);
        }
        self.last
    }
}

/// The file that holds `pane`'s last number inside `directory`, or none when
/// `pane` is empty and so names no file.
///
/// A pane id is Herdr's to choose and arrives from this process's
/// environment, so it may carry a path separator, `..`, or anything else a
/// file name may not. Every character other than an ASCII letter, digit, `-`
/// or `_` is written as `%` and two hex digits, which leaves no name able to
/// reach outside `directory`.
pub(super) fn pane_file(directory: &Path, pane: &str) -> Option<PathBuf> {
    if pane.is_empty() {
        return None;
    }
    let mut name = String::with_capacity(pane.len() + 4);
    for byte in pane.bytes() {
        if byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_' {
            name.push(char::from(byte));
        } else {
            let _ = write!(name, "%{byte:02X}");
        }
    }
    name.push_str(".seq");
    Some(directory.join(name))
}

/// The number `file` holds, or none when it is missing or is not a number.
fn read(file: &Path) -> Option<u64> {
    fs::read_to_string(file).ok()?.trim().parse().ok()
}

/// Writes `number` to `file`, replacing its contents together so a reader
/// never sees half a number.
fn write(file: &Path, number: u64) -> std::io::Result<()> {
    if let Some(directory) = file.parent() {
        fs::create_dir_all(directory)?;
    }
    // The replacement stays in the same directory, so the rename is one step.
    // The `.tmp` name is unique among panes because `pane_file` escapes every
    // `.` in a pane id; a future escape table that lets `.` through would make
    // two panes' temporary files collide here.
    let temporary = file.with_extension("tmp");
    fs::write(&temporary, format!("{number}\n"))?;
    fs::rename(temporary, file)
}

/// The wall clock in microseconds, which every number stays above.
fn wall_clock() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| {
            u64::try_from(elapsed.as_micros()).unwrap_or(u64::MAX)
        })
}
