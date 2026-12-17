//! The file the inbox is kept in: one bounded JSON document, read once at
//! startup and replaced whole by the save worker.

use super::{Error, Inbox, Item, MAX_ID_CHARS, MAX_ITEMS, MAX_TEXT_CHARS, SCHEMA};
use serde::{Deserialize, Serialize};
use std::path::Path;

/// The file, inside the app's state directory.
pub(super) const FILE: &str = "rex-attention.json";

/// The most bytes the file may take: every event at its longest, plus the
/// document around them. A larger file is refused whole, never truncated into
/// events nobody wrote.
pub(super) const MAX_FILE_BYTES: u64 =
    (MAX_ITEMS * (5 * MAX_ID_CHARS * 4 + 3 * MAX_TEXT_CHARS * 4 + 128) + 64) as u64;

/// The inbox as it is saved: the schema it declares, and its events.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub(super) struct Saved {
    schema: String,
    #[serde(default)]
    items: Vec<Item>,
}

impl Saved {
    pub(super) fn of(inbox: &Inbox) -> Self {
        Self {
            schema: SCHEMA.into(),
            items: inbox.items().to_vec(),
        }
    }

    /// The events this document holds.
    pub(super) fn into_inbox(self) -> Inbox {
        Inbox::of(self.items)
    }
}

/// Reads the saved inbox, or nothing when the file does not exist yet.
pub(super) fn read(path: &Path) -> Result<Saved, Error> {
    match spaceport_state_file::read(path, MAX_FILE_BYTES)? {
        Some(bytes) => parse(&bytes),
        None => Ok(Saved::default()),
    }
}

/// The events a saved document holds, refusing one this app cannot use whole:
/// another schema, too many events, or an event with text or an ID no report
/// could have carried.
fn parse(bytes: &[u8]) -> Result<Saved, Error> {
    let saved: Saved = serde_json::from_slice(bytes)?;
    if saved.schema != SCHEMA
        || saved.items.len() > MAX_ITEMS
        || !saved.items.iter().all(Item::valid)
    {
        return Err(Error::Invalid);
    }
    Ok(saved)
}
