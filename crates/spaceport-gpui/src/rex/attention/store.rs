//! The file the inbox is kept in: one bounded JSON document, read once at
//! startup and replaced whole by the save worker.

use super::{
    Error, Gap, Inbox, Item, MAX_GAPS, MAX_ID_CHARS, MAX_ITEMS, MAX_READINGS, MAX_TEXT_CHARS,
    Reading, SCHEMA,
};
use serde::{Deserialize, Serialize};
use std::path::Path;

/// The file, inside the app's state directory.
pub(super) const FILE: &str = "rex-attention.json";

/// The most bytes the file may take: every event, gap and reading at its
/// longest, plus the document around them. A larger file is refused whole,
/// never truncated into records nobody wrote.
pub(super) const MAX_FILE_BYTES: u64 = (MAX_ITEMS
    * (5 * MAX_ID_CHARS * 4 + 3 * MAX_TEXT_CHARS * 4 + 512)
    + MAX_GAPS * (MAX_ID_CHARS * 4 + 64)
    + MAX_READINGS * (2 * MAX_ID_CHARS * 4 + 64)
    + 64) as u64;

/// The inbox as it is saved: the schema it declares, its events, its gaps and
/// the last reading each verified device answered as. The schema stays v1:
/// every new field defaults, so an older build still reads the file (and drops
/// what it does not know on its next write) instead of refusing it whole.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub(super) struct Saved {
    schema: String,
    #[serde(default)]
    items: Vec<Item>,
    #[serde(default)]
    gaps: Vec<Gap>,
    #[serde(default)]
    readings: Vec<Reading>,
}

impl Saved {
    pub(super) fn of(inbox: &Inbox) -> Self {
        Self {
            schema: SCHEMA.into(),
            items: inbox.items().to_vec(),
            gaps: inbox.gaps().to_vec(),
            readings: inbox.readings().to_vec(),
        }
    }

    /// The events, gaps and readings this document holds.
    pub(super) fn into_inbox(self) -> Inbox {
        Inbox {
            items: self.items,
            gaps: self.gaps,
            readings: self.readings,
        }
    }
}

/// Reads the saved inbox, or nothing when the file does not exist yet.
pub(super) fn read(path: &Path) -> Result<Saved, Error> {
    match spaceport_state_file::read(path, MAX_FILE_BYTES)? {
        Some(bytes) => parse(&bytes),
        None => Ok(Saved::default()),
    }
}

/// The events, gaps and readings a saved document holds, refusing one this app
/// cannot use whole: another schema, too many records, or a record with text,
/// a timestamp or an ID no report could have carried.
fn parse(bytes: &[u8]) -> Result<Saved, Error> {
    let saved: Saved = serde_json::from_slice(bytes)?;
    if saved.schema != SCHEMA
        || saved.items.len() > MAX_ITEMS
        || saved.gaps.len() > MAX_GAPS
        || saved.readings.len() > MAX_READINGS
        || !saved.items.iter().all(Item::valid)
        || !saved.gaps.iter().all(Gap::valid)
        || !saved.readings.iter().all(Reading::valid)
    {
        return Err(Error::Invalid);
    }
    Ok(saved)
}
