// ABOUTME: Which programs Rex expects to resume after a restart, and why not.
// ABOUTME: Keep the saved command and its paths out of every type that crosses a boundary.
use serde::{Deserialize, Serialize};

/// The most records one terminal's reply may name before the reply is refused
/// as oversized, and the longest program name one record may keep.
pub const MAX_RECORDS: usize = 8;
pub const MAX_PROGRAM_CHARS: usize = 128;

/// What Rex says about one terminal's saved resume record. Closed, so every
/// surface words the same three answers and none promises more than Rex did.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case", deny_unknown_fields)]
pub enum Resume {
    /// A saved record is chosen and trusted. Rex would restore it after a
    /// restart — expected, not promised.
    Expected { program: String },
    /// A saved record exists, and Rex would not restore it. Rex may still
    /// restore the program through a detection rule.
    Shell { program: String, reason: Reason },
    /// No record, or the read failed. A program can also resume through a
    /// detection rule without reporting, so this never says it will not.
    Unknown { gap: Gap },
}

/// Why Rex would not restore a terminal's saved record, in the reasons this
/// client knows. [`Self::Unknown`] is a reason Rex gave that Spaceport does
/// not recognise yet: the record is still not restored, only unnamed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Reason {
    /// The rule that saved the record no longer trusts it.
    Untrusted,
    /// Another saved record is the one Rex would run.
    NotChosen,
    /// No rule matches this pane any more.
    RuleGone,
    /// The saved command changed after it was saved.
    Changed,
    /// A reason this Spaceport does not recognise yet.
    Unknown,
}

/// Why Spaceport has no state for a terminal, which is never a claim that the
/// program will not resume.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Gap {
    /// Rex answered and holds no saved record for this terminal.
    NoRecord,
    /// Spaceport could not read this terminal's record.
    ReadFailed,
    /// The server has no `program_resume_records` method.
    NoMethod,
}

/// Which of the three answers a [`Resume`] is, without its program or reason:
/// what a summary counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Expected,
    Shell,
    Unknown,
}

impl Resume {
    pub fn state(&self) -> State {
        match self {
            Self::Expected { .. } => State::Expected,
            Self::Shell { .. } => State::Shell,
            Self::Unknown { .. } => State::Unknown,
        }
    }
}

/// One terminal of the workspace a read covered.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Terminal {
    pub block_id: String,
    /// The terminal's own label from the roster, as safe text. Absent when the
    /// roster no longer lists the block.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    pub resume: Resume,
}

/// What Rex says about the selected workspace's terminals. One report, read
/// once: the pane details page and `spaceport rex doctor` both word it, so
/// the two cannot disagree.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Report {
    /// The workspace the read covered, as Rex names it.
    pub session_id: String,
    /// The workspace's label, as safe text.
    pub label: String,
    pub terminals: Vec<Terminal>,
}

/// How many terminals of one report are in each of the three states.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    pub expected: usize,
    pub shell: usize,
    pub unknown: usize,
}

impl Report {
    pub fn counts(&self) -> Counts {
        let mut counts = Counts::default();
        for terminal in &self.terminals {
            match terminal.resume.state() {
                State::Expected => counts.expected += 1,
                State::Shell => counts.shell += 1,
                State::Unknown => counts.unknown += 1,
            }
        }
        counts
    }
}

/// Whether a program name a record names may be kept: non-empty, bounded, and
/// free of control characters, so no surface prints escapes a peer chose.
pub fn valid_program(name: &str) -> bool {
    !name.trim().is_empty()
        && name.chars().count() <= MAX_PROGRAM_CHARS
        && !name.chars().any(char::is_control)
}
