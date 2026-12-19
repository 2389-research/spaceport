//! The groups the picker lists a style under, and the group a style's own scene
//! puts it in.
//!
//! A group is named for the family its styles belong to rather than for where
//! they sit in [`Ambient::ALL`], so a style added to the list lands under its own
//! family's heading whatever it is listed next to. A family the picker does not
//! offer yet has a group of its own that [`Section::ALL`] does not list: a
//! heading over no tiles is a heading for nothing.

use spaceport_settings::Ambient;
use spaceport_sidebar::ambient::study::{Scene, Study, scene};

/// A group of [`Ambient::ALL`]: Off alone, the fleet the beacon belongs to, the
/// ten Alien Instruments studies, the sixteen Exo Array ones, the Duty Cycle's
/// seven decorative studies, the Far Reach's twenty fleet scenes, the Night
/// Shift's ten fleet studies or the Nearfield's ten machines at sea.
///
/// The Nearfield has its group and no tile in [`Ambient::ALL`] yet: the family's
/// studies are ported a slice at a time, and the picker lists them with the style
/// that selects them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    Alien,
    DutyCycle,
    Exo,
    FarReach,
    Fleet,
    Nearfield,
    NightShift,
    Off,
}

impl Section {
    /// Every group, in the order the gallery lists them. A family whose styles
    /// the picker does not offer yet is not listed: the gallery names a group to
    /// hold its tiles, and a heading over none of them is a heading for nothing.
    pub const ALL: &[Self] = &[
        Self::Off,
        Self::Fleet,
        Self::Alien,
        Self::Exo,
        Self::DutyCycle,
        Self::FarReach,
        Self::NightShift,
    ];

    /// The message naming the group.
    pub(super) const fn message(self) -> &'static str {
        match self {
            Self::Alien => "settings-ambient-section-alien",
            Self::DutyCycle => "settings-ambient-section-duty-cycle",
            Self::Fleet => "settings-ambient-section-fleet",
            Self::Exo => "settings-ambient-section-exo",
            Self::FarReach => "settings-ambient-section-far-reach",
            Self::Nearfield => "settings-ambient-section-nearfield",
            Self::NightShift => "settings-ambient-section-night-shift",
            Self::Off => "settings-ambient-section-off",
        }
    }
}

/// The group `ambient` is listed under, which is the scene it draws rather
/// than a count of its neighbours in [`Ambient::ALL`]: a style added to the
/// list gets the group its own family names, never the group of whatever it is
/// listed next to.
pub fn section(ambient: Ambient) -> Section {
    match scene(ambient) {
        None => Section::Off,
        Some(Scene::Beacon | Scene::Garden) => Section::Fleet,
        Some(Scene::Study(Study::Alien(_))) => Section::Alien,
        Some(Scene::Study(Study::Exo(_))) => Section::Exo,
        Some(Scene::Study(Study::DutyCycle(_))) => Section::DutyCycle,
        Some(Scene::Study(Study::FarReach(_))) => Section::FarReach,
        Some(Scene::Study(Study::NightShift(_))) => Section::NightShift,
        Some(Scene::Study(Study::Nearfield(_))) => Section::Nearfield,
    }
}
