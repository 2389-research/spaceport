//! The mirroring rules a row follows in a right-to-left language, keyed on a
//! `bool` rather than on the process's locale: a crate cannot read the shown
//! language, so the app passes `right_to_left` in as an input like the rest.
//!
//! The rules themselves are `spaceport-icons::direction`, which is where the
//! icon and glyph tables sit beside the artwork they name; a control and a row
//! both read them from there, so neither crate has to depend on the other. This
//! path stays, so a row painter names the side the way it always has.

pub use spaceport_icons::direction::*;

#[cfg(test)]
mod tests;
