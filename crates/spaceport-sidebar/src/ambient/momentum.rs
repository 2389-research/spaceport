//! Scenes with mass: what a hand on the empty gap does to the styles that can be
//! thrown. Flashover and Xenotype turn on their own axis and the fleet garden's
//! air blows, and each runs on after the hand lets go until friction stops it.
//!
//! [`Momentum`] is what the ambient view keeps between frames, as it keeps the
//! garden's playfield. The layer moves it on by the time since the last frame and
//! hands the scene a snapshot — a [`Whirl`] or an [`Air`] — so a frame is still a
//! pure function of what it is given. At rest it runs no step at all.
//!
//! The listeners are the window's own, in the capture phase: they claim no hitbox,
//! make no accessibility node and stop no event. A hand that threw or caught a
//! scene says so through [`Momentum::played`], and the gap then opens no gallery.
//!
//! Under reduced motion a turning scene follows the hand and goes back when the
//! hand leaves it; nothing runs on, and the garden's air stays still.

mod air;
mod body;
mod hand;

pub use air::{Air, Leaf};
pub use body::{Mote, Whirl};
pub use hand::Momentum;

use spaceport_settings::Ambient;

/// How a scene takes a hand, each from 1 to 10.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Feel {
    weight: f32,
    friction: f32,
    /// How softly its loose parts hang on it.
    loose: f32,
}

/// The scenes a hand can throw.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Flashover: heavy, so it takes a few shoves.
    Towers,
    /// Xenotype: light, with wings and tendrils that swing on without it.
    Specimen,
    /// The garden, whose air the hand drags along.
    Garden,
}

impl Kind {
    /// What a hand does to `ambient`, or `None` for a style it cannot throw.
    pub fn of(ambient: Ambient) -> Option<Self> {
        match ambient {
            Ambient::Flashover => Some(Self::Towers),
            Ambient::Xenotype => Some(Self::Specimen),
            Ambient::Garden => Some(Self::Garden),
            _ => None,
        }
    }

    fn feel(self) -> Feel {
        let (weight, friction, loose) = match self {
            Self::Towers => (9.5, 3., 4.),
            Self::Specimen => (2., 5., 6.),
            Self::Garden => (2., 2., 6.),
        };
        Feel {
            weight,
            friction,
            loose,
        }
    }
}

/// A hand on the scene for one step, measured from the middle of the gap: in the
/// stage's units for a scene that turns, and in panel pixels for the garden.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Hand {
    /// Where it took hold.
    from: (f32, f32),
    at: (f32, f32),
    /// How far it moved in this step.
    moved: (f32, f32),
}
