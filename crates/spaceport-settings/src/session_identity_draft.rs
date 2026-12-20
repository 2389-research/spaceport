//! A live edit of a session's identity appearance: the values a hover or an
//! arrow is previewing, the one document write that confirms them, and the
//! committed values a refused write rolls back to (PRD PF-02).
//!
//! A preview is never a write. The page draws [`SessionIdentityDraft::shown`],
//! and the file keeps the committed values until a confirm lands, so Escape,
//! losing focus or closing the page costs nothing. A confirm writes only the
//! keys whose value differs from the file's, in one document, through the
//! writer that refuses to break a file that loads: a refusal leaves the file as
//! it was, so the page draws the committed values again while the caller keeps
//! the values it asked for and can offer a retry.
//!
//! Nothing here turns the feature on by itself: `enabled` is written only when a
//! control asked for it and a confirm landed, and a profile with no
//! `[session_identity]` table shows the shipped default, off.

use crate::edit::{NewTable, set, spelled, table_at};
use crate::session_identity::{ColorMode, Motion, SessionIdentity, StartingSize, Tint, Treatment};
use crate::{Config, Error, Result};
use std::{fs, io::ErrorKind, path::Path};
use toml_edit::DocumentMut;

/// What one control asked for, which previews the key it belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SessionIdentityChange {
    ColorMode(ColorMode),
    /// The Show identity switch.
    Show(bool),
    Motion(Motion),
    StartingSize(StartingSize),
    Tint(Tint),
    Treatment(Treatment),
}

impl SessionIdentityChange {
    /// Applies this change to `values`.
    fn apply(self, values: &mut SessionIdentity) {
        match self {
            Self::ColorMode(mode) => values.color_mode = mode,
            Self::Show(enabled) => values.enabled = enabled,
            Self::Motion(motion) => values.motion = motion,
            Self::StartingSize(size) => values.starting_size = size,
            Self::Tint(tint) => values.tint = tint,
            Self::Treatment(treatment) => values.treatment = treatment,
        }
    }
}

/// One `[session_identity]` key, in the order the file lists them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Key {
    ColorMode,
    Enabled,
    Motion,
    StartingSize,
    Tint,
    Treatment,
}

impl Key {
    const ALL: [Self; 6] = [
        Self::ColorMode,
        Self::Enabled,
        Self::Motion,
        Self::StartingSize,
        Self::Tint,
        Self::Treatment,
    ];

    /// The dotted key the file names.
    const fn dotted(self) -> &'static str {
        match self {
            Self::ColorMode => "session_identity.color_mode",
            Self::Enabled => "session_identity.enabled",
            Self::Motion => "session_identity.motion",
            Self::StartingSize => "session_identity.starting_size",
            Self::Tint => "session_identity.tint",
            Self::Treatment => "session_identity.treatment",
        }
    }

    /// The key inside the `[session_identity]` table.
    fn bare(self) -> &'static str {
        self.dotted().trim_start_matches("session_identity.")
    }

    /// The key's value in `values`, spelled as the parser reads it back.
    fn value(self, values: &SessionIdentity) -> Result<toml_edit::Value> {
        Ok(match self {
            Self::ColorMode => spelled(values.color_mode)?,
            Self::Enabled => values.enabled.into(),
            Self::Motion => spelled(values.motion)?,
            Self::StartingSize => spelled(values.starting_size)?,
            Self::Tint => spelled(values.tint)?,
            // The file stores the stable ID, not a name.
            Self::Treatment => i64::from(values.treatment.id()).into(),
        })
    }

    fn differs(self, before: &SessionIdentity, after: &SessionIdentity) -> bool {
        match self {
            Self::ColorMode => before.color_mode != after.color_mode,
            Self::Enabled => before.enabled != after.enabled,
            Self::Motion => before.motion != after.motion,
            Self::StartingSize => before.starting_size != after.starting_size,
            Self::Tint => before.tint != after.tint,
            Self::Treatment => before.treatment != after.treatment,
        }
    }
}

/// What the Session identity page shows until a confirm lands.
///
/// The draft holds values only; the write is [`save`], which the window runs
/// off the UI thread. A refused write leaves the file as it was, so the page
/// draws [`SessionIdentityDraft::committed`] again and keeps the values it
/// asked for to write again.
#[derive(Clone, Debug, PartialEq)]
pub struct SessionIdentityDraft {
    /// The values the file holds.
    committed: SessionIdentity,
    /// The values a hover or an arrow is previewing: drawn, never written.
    preview: Option<SessionIdentity>,
}

impl SessionIdentityDraft {
    pub fn of(committed: SessionIdentity) -> Self {
        Self {
            committed,
            preview: None,
        }
    }

    /// The values the file holds.
    pub fn committed(&self) -> SessionIdentity {
        self.committed
    }

    /// The values to draw: the preview while one is showing, else the file's.
    pub fn shown(&self) -> SessionIdentity {
        self.preview.unwrap_or(self.committed)
    }

    /// Draws `change` without writing it. Returns whether any key now differs
    /// from the file's.
    pub fn preview(&mut self, change: SessionIdentityChange) -> bool {
        let mut values = self.shown();
        change.apply(&mut values);
        self.preview = (values != self.committed).then_some(values);
        self.preview.is_some()
    }

    /// Whether an appearance other than the file's is showing.
    pub fn previewing(&self) -> bool {
        self.preview.is_some()
    }

    /// Escape, focus loss or a dismissal: the file's appearance comes back and
    /// nothing is written.
    pub fn revert(&mut self) {
        self.preview = None;
    }

    /// Takes the file's place with the values `save` just wrote, which a reload
    /// reads back the same way. It takes all six keys, not a touched set as
    /// `sidebar_draft` does: the write is a diff against these committed
    /// values, and a reload re-derives the draft from the file if it changed.
    pub fn saved(&mut self, values: SessionIdentity) {
        self.committed = values;
        self.preview = None;
    }
}

/// Writes the keys `wanted` changes from `committed`, and only those, in one
/// document, through the writer that refuses to break a file that loads. A
/// refusal leaves the file untouched, so the caller can ask the person whether
/// to try again with the same values.
pub fn save(path: &Path, committed: &SessionIdentity, wanted: &SessionIdentity) -> Result<()> {
    let edits = Key::ALL
        .into_iter()
        .filter(|key| key.differs(committed, wanted))
        .map(|key| Ok((key.bare(), key.value(wanted)?)))
        .collect::<Result<Vec<_>>>()?;
    if edits.is_empty() {
        return Ok(());
    }
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == ErrorKind::NotFound => String::new(),
        Err(error) => return Err(error.into()),
    };
    let mut document = text.parse::<DocumentMut>()?;
    {
        let table = table_at(
            document.as_table_mut(),
            &["session_identity"],
            NewTable::Headed,
        )
        .map_err(|_| Error::KeyNotTable {
            key: "session_identity".to_owned(),
        })?;
        for (key, value) in edits {
            set(table, key, value);
        }
    }
    // The writer checks the whole document loads before it replaces the file,
    // so a colour or a value the app would refuse never reaches the disk.
    Config::write_unless_broken(path, &text, &document.to_string())
}
