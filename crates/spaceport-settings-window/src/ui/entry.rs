//! The catalogued row: the one builder that reads a `spaceport_settings`
//! catalog [`Entry`], so the id, title and description search matches are the
//! ones the row draws. It hands them to the shared [`Row`] layout and states
//! nothing itself.
use super::layout::{Row, data_row};
use crate::look::SettingsLook;
use spaceport_i18n::message;
use spaceport_settings::catalog::Entry;

/// A catalogued row: its id, title and description are its entry's, the
/// ones search matches, so a page states none of them itself.
pub fn row<'a>(look: SettingsLook<'a>, entry: &Entry) -> Row<'a> {
    let row = data_row(look, entry.id, message(entry.title, &[]));
    if entry.description.is_empty() {
        row
    } else {
        row.description(message(entry.description, &[]))
    }
}
