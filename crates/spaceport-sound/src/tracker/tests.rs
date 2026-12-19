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

/// The ten modules the box ships, under the kit's own file names.
fn bundled() -> [(&'static str, &'static [u8]); 10] {
    [
        (
            "01.mod",
            include_bytes!("../../../../assets/about/music/01.mod"),
        ),
        (
            "02.mod",
            include_bytes!("../../../../assets/about/music/02.mod"),
        ),
        (
            "03.mod",
            include_bytes!("../../../../assets/about/music/03.mod"),
        ),
        (
            "04.mod",
            include_bytes!("../../../../assets/about/music/04.mod"),
        ),
        (
            "05.mod",
            include_bytes!("../../../../assets/about/music/05.mod"),
        ),
        (
            "06.mod",
            include_bytes!("../../../../assets/about/music/06.mod"),
        ),
        (
            "07.mod",
            include_bytes!("../../../../assets/about/music/07.mod"),
        ),
        (
            "08.mod",
            include_bytes!("../../../../assets/about/music/08.mod"),
        ),
        (
            "09.mod",
            include_bytes!("../../../../assets/about/music/09.mod"),
        ),
        (
            "10.mod",
            include_bytes!("../../../../assets/about/music/10.mod"),
        ),
    ]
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
