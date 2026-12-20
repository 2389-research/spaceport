//! Which drawing a sidebar ambient style asks for, and the frame a scene makes
//! there: one of the studies the handoff ported, the blocked beacon, which reads
//! the fleet's blocked count, the fleet garden, which draws a creature for
//! every agent, or the fleet weather, which lays one node per counted agent on
//! a fixed lattice. All four are laid out in the space the rows leave.
//!
//! Nothing here reads the clock or the window: the caller passes the loop's
//! seconds, the panel's size, the runs its rows occupy and the fleet, and the
//! same arguments always give the same frame.

use super::{
    alien, beacon, draw::Frame, duty_cycle, exo, far_reach, fleet, fleet::Fleet, garden, nearfield,
    night_shift,
};
use spaceport_settings::Ambient;

/// The control the app draws every study at: the handoff's neutral setting, so
/// a study shows the figure it was drawn to show rather than one end of a
/// gesture that only the review app offers.
const CONTROL: f32 = 0.5;

/// A study in one of the families the handoffs ported, indexed in its
/// family's own order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Study {
    /// The alien ten: Phase Lock, Xenotype, Fold Engine, Rosetta, Intercept,
    /// Flux Stack, Sideband, Hypercage, Mind Map and Strata.
    Alien(usize),
    /// The Duty Cycle's ten: Branchia, Detent, Caduceus, Dunnage, Sounding,
    /// Muster, Brood, Selvage, Umbra and Assay. Seven are ported; the three the
    /// Night Shift supersedes have no figure here.
    DutyCycle(usize),
    /// The Exo Array's sixteen: Wayfinder, Vigil, Occultation, Parallax,
    /// Facsimile, Splice, Colony, Peristalsis, Switchyard, Lexicon, Cymatics,
    /// Vector Hive, Shipwright, Flux Bridge, Knot Lab and Cleavage.
    Exo(usize),
    /// The Far Reach's twenty: the five Habitats studies first — Pelagia,
    /// Tempest, Snowpack, Roost and Fenlight — then the five Workshop ones —
    /// Hotwork, Brocade, Grist, Rinse and Resonance — the five Commons ones —
    /// Carillon, Stacks, Bunting, Stillwater and Concourse — and the Exterior
    /// ones as their slice lands. Unlike the other two families, every one of
    /// them is drawn from the fleet's census.
    FarReach(usize),
    /// The Night Shift's ten: Rainfall, Nightline, Shoal, Dunnage, Landfall,
    /// Muster, Brood, Dispatch, Orchard and Galley. Each draws the fleet rather
    /// than an instrument of its own.
    NightShift(usize),
    /// The Nearfield's ten: Keel, Sounder, Cantor, Flashover, Transfer, Chit,
    /// Pinion, Caldera, Cascade and Ward. Each is a machine aboard a ship that
    /// works the fleet's census into its own figure, so they read the fleet as
    /// the Night Shift's do. All ten are ported.
    Nearfield(usize),
}

/// What one ambient style draws: a study the handoff ported, the blocked
/// beacon, the fleet garden, or the fleet weather. The last three are the
/// scenes that are not studies: their figures are the fleet's own state rather
/// than an instrument the handoff drew, so they read the fleet where a study
/// takes its index.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scene {
    /// One of the ported study families.
    Study(Study),
    /// One lamp in the gap, lit only while an agent is blocked.
    Beacon,
    /// One creature for each agent, living in the gap and taking the pointer.
    Garden,
    /// One node for each counted agent on a fixed lattice in the gap: working
    /// ones stream, blocked ones pulse, idle ones drift and done ones fade.
    Weather,
}

impl Scene {
    /// Whether the scene draws from the fleet at all: the three scenes that are
    /// the fleet's own state, and the Far Reach's, Night Shift's and Nearfield's
    /// studies, whose figures are drawn from the census. An Alien, Exo or Duty
    /// Cycle study's figure is the loop's, so a window drawing one reads no
    /// snapshot for it.
    pub fn reads_fleet(self) -> bool {
        matches!(
            self,
            Self::Beacon
                | Self::Garden
                | Self::Weather
                | Self::Study(Study::FarReach(_))
                | Self::Study(Study::NightShift(_))
                | Self::Study(Study::Nearfield(_))
        )
    }

    /// Whether the scene paints anything at all for `fleet`: a ported study
    /// always does, the garden and the weather whenever they have their floor
    /// to wash the panel with, and the beacon only while an agent is blocked.
    /// [`crate::ambient::draws`] answers the other question — whether a style
    /// asks for a layer in the first place.
    pub fn paints(self, fleet: &Fleet) -> bool {
        match self {
            Self::Study(_) | Self::Garden | Self::Weather => true,
            Self::Beacon => fleet.blocked() > 0,
        }
    }
}

/// The scene `ambient` draws, or `None` when it draws nothing at all.
pub fn scene(ambient: Ambient) -> Option<Scene> {
    Some(match ambient {
        Ambient::Off => return None,
        Ambient::Beacon => Scene::Beacon,
        Ambient::Garden => Scene::Garden,
        Ambient::Weather => Scene::Weather,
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
        Ambient::Branchia => Scene::Study(Study::DutyCycle(0)),
        Ambient::Detent => Scene::Study(Study::DutyCycle(1)),
        Ambient::Caduceus => Scene::Study(Study::DutyCycle(2)),
        Ambient::Sounding => Scene::Study(Study::DutyCycle(4)),
        Ambient::Selvage => Scene::Study(Study::DutyCycle(7)),
        Ambient::Umbra => Scene::Study(Study::DutyCycle(8)),
        Ambient::Assay => Scene::Study(Study::DutyCycle(9)),
        Ambient::Pelagia => Scene::Study(Study::FarReach(0)),
        Ambient::Tempest => Scene::Study(Study::FarReach(1)),
        Ambient::Snowpack => Scene::Study(Study::FarReach(2)),
        Ambient::Roost => Scene::Study(Study::FarReach(3)),
        Ambient::Fenlight => Scene::Study(Study::FarReach(4)),
        Ambient::Hotwork => Scene::Study(Study::FarReach(5)),
        Ambient::Brocade => Scene::Study(Study::FarReach(6)),
        Ambient::Grist => Scene::Study(Study::FarReach(7)),
        Ambient::Rinse => Scene::Study(Study::FarReach(8)),
        Ambient::Resonance => Scene::Study(Study::FarReach(9)),
        Ambient::Carillon => Scene::Study(Study::FarReach(10)),
        Ambient::Stacks => Scene::Study(Study::FarReach(11)),
        Ambient::Bunting => Scene::Study(Study::FarReach(12)),
        Ambient::Stillwater => Scene::Study(Study::FarReach(13)),
        Ambient::Concourse => Scene::Study(Study::FarReach(14)),
        Ambient::Regatta => Scene::Study(Study::FarReach(15)),
        Ambient::Buoyancy => Scene::Study(Study::FarReach(16)),
        Ambient::Seine => Scene::Study(Study::FarReach(17)),
        Ambient::Auger => Scene::Study(Study::FarReach(18)),
        Ambient::Pennon => Scene::Study(Study::FarReach(19)),
        Ambient::Rainfall => Scene::Study(Study::NightShift(0)),
        Ambient::Nightline => Scene::Study(Study::NightShift(1)),
        Ambient::Shoal => Scene::Study(Study::NightShift(2)),
        Ambient::Dunnage => Scene::Study(Study::NightShift(3)),
        Ambient::Landfall => Scene::Study(Study::NightShift(4)),
        Ambient::Muster => Scene::Study(Study::NightShift(5)),
        Ambient::Brood => Scene::Study(Study::NightShift(6)),
        Ambient::Dispatch => Scene::Study(Study::NightShift(7)),
        Ambient::Orchard => Scene::Study(Study::NightShift(8)),
        Ambient::Galley => Scene::Study(Study::NightShift(9)),
        Ambient::Keel => Scene::Study(Study::Nearfield(0)),
        Ambient::Sounder => Scene::Study(Study::Nearfield(1)),
        Ambient::Cantor => Scene::Study(Study::Nearfield(2)),
        Ambient::Flashover => Scene::Study(Study::Nearfield(3)),
        Ambient::Transfer => Scene::Study(Study::Nearfield(4)),
        Ambient::Chit => Scene::Study(Study::Nearfield(5)),
        Ambient::Pinion => Scene::Study(Study::Nearfield(6)),
        Ambient::Caldera => Scene::Study(Study::Nearfield(7)),
        Ambient::Cascade => Scene::Study(Study::Nearfield(8)),
        Ambient::Ward => Scene::Study(Study::Nearfield(9)),
    })
}

/// The frame `scene` makes in a `width` by `height` panel, `seconds` into the
/// loop, with the runs of it the sidebar's rows occupy left clear and the
/// `fleet` the daemon reported.
///
/// The fleet reaches the beacon, which draws its one mark from the count of
/// blocked agents, the garden, which draws a creature for each agent, the
/// weather, which draws a node for each counted agent, and the Far Reach's,
/// Night Shift's and Nearfield's studies, which draw their figures from the
/// census. An Alien, Exo or Duty Cycle study's figure is the loop's and the
/// control's alone.
pub fn frame(
    scene: Scene,
    width: f32,
    height: f32,
    seconds: f32,
    bands: &[(f32, f32)],
    fleet: &Fleet,
) -> Frame {
    frame_retaining(scene, width, height, seconds, bands, fleet, None)
}

/// The same frame, keeping `retained` — the gap the ambient layer last drew a
/// figure in, in panel pixels — while it is still in contention with the
/// roomiest run the rows leave.
pub fn frame_retaining(
    scene: Scene,
    width: f32,
    height: f32,
    seconds: f32,
    bands: &[(f32, f32)],
    fleet: &Fleet,
    retained: Option<(f32, f32)>,
) -> Frame {
    frame_retaining_in(scene, width, height, seconds, bands, fleet, retained, None)
}

/// The same frame in the fixed `lane` gap a locked ambient lane gives, in panel
/// pixels from the panel's top edge, rather than in the roomiest run the rows
/// leave.
#[allow(
    clippy::too_many_arguments,
    reason = "2026-12-18: the frame's seven inputs; the locked lane is the eighth"
)]
pub fn frame_retaining_in(
    scene: Scene,
    width: f32,
    height: f32,
    seconds: f32,
    bands: &[(f32, f32)],
    fleet: &Fleet,
    retained: Option<(f32, f32)>,
    lane: Option<(f32, f32)>,
) -> Frame {
    match scene {
        Scene::Study(Study::Alien(i)) => alien::frame_retaining_in(
            i, width, height, seconds, bands, CONTROL, false, retained, lane,
        ),
        Scene::Study(Study::DutyCycle(i)) => duty_cycle::frame_retaining_in(
            i, width, height, seconds, bands, CONTROL, false, retained, lane,
        ),
        Scene::Study(Study::Exo(i)) => exo::frame_retaining_in(
            i, width, height, seconds, bands, CONTROL, false, retained, lane,
        ),
        Scene::Study(Study::FarReach(i)) => {
            far_reach::frame_retaining_in(i, width, height, seconds, bands, fleet, retained, lane)
        }
        Scene::Study(Study::NightShift(i)) => {
            night_shift::frame_retaining_in(i, width, height, seconds, bands, fleet, retained, lane)
        }
        Scene::Study(Study::Nearfield(i)) => {
            nearfield::frame_retaining_in(i, width, height, seconds, bands, fleet, retained, lane)
        }
        Scene::Beacon => beacon::frame_retaining_in(
            width,
            height,
            seconds,
            bands,
            fleet.blocked(),
            retained,
            lane,
        ),
        Scene::Garden => garden::frame_in(
            fleet,
            width,
            height,
            seconds,
            bands,
            garden::Input::default(),
            retained,
            lane,
        ),
        Scene::Weather => fleet::frame_retaining_in(
            width,
            height,
            seconds,
            bands,
            fleet.counts(),
            retained,
            lane,
        ),
    }
}

#[cfg(test)]
mod tests;
