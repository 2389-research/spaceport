//! Which drawing a sidebar ambient style asks for, and the frame a study makes
//! there: one of the studies the handoff ported, laid out in the space the rows
//! leave.
//!
//! Nothing here reads the clock or the window: the caller passes the loop's
//! seconds, the panel's size and the runs its rows occupy, and the same
//! arguments always give the same frame.

use super::{alien, draw::Frame, exo};
use spaceport_settings::Ambient;

/// The control the app draws every study at: the handoff's neutral setting, so
/// a study shows the figure it was drawn to show rather than one end of a
/// gesture that only the review app offers.
const CONTROL: f32 = 0.5;

/// A study in one of the two families the handoff ported, indexed in its
/// family's own order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Study {
    /// The alien ten: Phase Lock, Xenotype, Fold Engine, Rosetta, Intercept,
    /// Flux Stack, Sideband, Hypercage, Mind Map and Strata.
    Alien(usize),
    /// The Exo Array's sixteen: Wayfinder, Vigil, Occultation, Parallax,
    /// Facsimile, Splice, Colony, Peristalsis, Switchyard, Lexicon, Cymatics,
    /// Vector Hive, Shipwright, Flux Bridge, Knot Lab and Cleavage.
    Exo(usize),
}

/// The study `ambient` draws, or `None` when it draws nothing at all.
pub fn scene(ambient: Ambient) -> Option<Study> {
    Some(match ambient {
        Ambient::Off => return None,
        Ambient::Lock => Study::Alien(0),
        Ambient::Xenotype => Study::Alien(1),
        Ambient::Fold => Study::Alien(2),
        Ambient::Rosetta => Study::Alien(3),
        Ambient::Intercept => Study::Alien(4),
        Ambient::Flux => Study::Alien(5),
        Ambient::Sideband => Study::Alien(6),
        Ambient::Hypercage => Study::Alien(7),
        Ambient::Mind => Study::Alien(8),
        Ambient::Strata => Study::Alien(9),
        Ambient::Wayfinder => Study::Exo(0),
        Ambient::Vigil => Study::Exo(1),
        Ambient::Occultation => Study::Exo(2),
        Ambient::Parallax => Study::Exo(3),
        Ambient::Facsimile => Study::Exo(4),
        Ambient::Splice => Study::Exo(5),
        Ambient::Colony => Study::Exo(6),
        Ambient::Peristalsis => Study::Exo(7),
        Ambient::Switchyard => Study::Exo(8),
        Ambient::Lexicon => Study::Exo(9),
        Ambient::Cymatics => Study::Exo(10),
        Ambient::Hive => Study::Exo(11),
        Ambient::Shipwright => Study::Exo(12),
        Ambient::Bridge => Study::Exo(13),
        Ambient::Knot => Study::Exo(14),
        Ambient::Cleavage => Study::Exo(15),
    })
}

/// The frame `study` makes in a `width` by `height` panel, `seconds` into the
/// loop, with the runs of it the sidebar's rows occupy left clear.
pub fn frame(study: Study, width: f32, height: f32, seconds: f32, bands: &[(f32, f32)]) -> Frame {
    frame_retaining(study, width, height, seconds, bands, None)
}

/// The same frame, keeping `retained` — the gap the ambient layer last drew a
/// figure in, in panel pixels — while it is still in contention with the
/// roomiest run the rows leave.
pub fn frame_retaining(
    study: Study,
    width: f32,
    height: f32,
    seconds: f32,
    bands: &[(f32, f32)],
    retained: Option<(f32, f32)>,
) -> Frame {
    match study {
        Study::Alien(i) => {
            alien::frame_retaining(i, width, height, seconds, bands, CONTROL, false, retained)
        }
        Study::Exo(i) => {
            exo::frame_retaining(i, width, height, seconds, bands, CONTROL, false, retained)
        }
    }
}

#[cfg(test)]
mod tests;
