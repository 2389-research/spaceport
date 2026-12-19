//! What the About box's ten modules decode to, and what anything else says
//! instead.
//!
//! The modules are the kit's own, and two things beside them say what they
//! should sound like: the kit's `spec/score.json`, with a loop length and four
//! periods a row for each of the ten, and `reference.json`, made by running the
//! kit's player under node (`reference.mjs`). Both are compiled in and parsed
//! here rather than transcribed, so a table cannot drift from the file it came
//! from.

#![allow(clippy::unwrap_used)]

use super::*;

mod reference;
mod reject;
mod spec;

/// The ten modules the box ships, which the crate's fixtures list once.
pub(crate) fn bundled() -> [(&'static str, &'static [u8]); 10] {
    crate::tests::bundled()
}

/// The title a module writes in its first twenty bytes, which is the name the
/// kit's spec gives the same track.
fn title(bytes: &[u8]) -> String {
    let written = bytes.len().min(20);
    let end = bytes[..written]
        .iter()
        .position(|byte| *byte == 0)
        .unwrap_or(written);
    String::from_utf8_lossy(&bytes[..end]).into_owned()
}
