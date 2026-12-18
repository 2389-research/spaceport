//! Which drawing a sidebar ambient style asks for, and the frame a study makes
//! there: the sidebar's own three quad scenes, or one of the studies the handoff
//! ported, laid out in the space the rows leave.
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

/// What a style draws behind the sidebar's rows: one of the sidebar's own three
/// quad scenes, or one of the ported studies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scene {
    /// A scene the sidebar has always drawn, from its own quads.
    Quad(Ambient),
    /// A study, in the order-of-draws form the painter takes.
    Study(Study),
}

/// The scene `ambient` draws, or `None` when it draws nothing at all.
pub fn scene(ambient: Ambient) -> Option<Scene> {
    Some(match ambient {
        Ambient::Off => return None,
        Ambient::Starfield | Ambient::Warp | Ambient::Orbit => Scene::Quad(ambient),
        Ambient::Lock => Scene::Study(Study::Alien(0)),
        Ambient::Xenotype => Scene::Study(Study::Alien(1)),
        Ambient::Fold => Scene::Study(Study::Alien(2)),
        Ambient::Rosetta => Scene::Study(Study::Alien(3)),
        Ambient::Intercept => Scene::Study(Study::Alien(4)),
        Ambient::Flux => Scene::Study(Study::Alien(5)),
        Ambient::Sideband => Scene::Study(Study::Alien(6)),
        Ambient::Hypercage => Scene::Study(Study::Alien(7)),
        Ambient::Mind => Scene::Study(Study::Alien(8)),
        Ambient::Strata => Scene::Study(Study::Alien(9)),
        Ambient::Wayfinder => Scene::Study(Study::Exo(0)),
        Ambient::Vigil => Scene::Study(Study::Exo(1)),
        Ambient::Occultation => Scene::Study(Study::Exo(2)),
        Ambient::Parallax => Scene::Study(Study::Exo(3)),
        Ambient::Facsimile => Scene::Study(Study::Exo(4)),
        Ambient::Splice => Scene::Study(Study::Exo(5)),
        Ambient::Colony => Scene::Study(Study::Exo(6)),
        Ambient::Peristalsis => Scene::Study(Study::Exo(7)),
        Ambient::Switchyard => Scene::Study(Study::Exo(8)),
        Ambient::Lexicon => Scene::Study(Study::Exo(9)),
        Ambient::Cymatics => Scene::Study(Study::Exo(10)),
        Ambient::Hive => Scene::Study(Study::Exo(11)),
        Ambient::Shipwright => Scene::Study(Study::Exo(12)),
        Ambient::Bridge => Scene::Study(Study::Exo(13)),
        Ambient::Knot => Scene::Study(Study::Exo(14)),
        Ambient::Cleavage => Scene::Study(Study::Exo(15)),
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
