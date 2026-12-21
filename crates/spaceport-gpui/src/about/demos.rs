//! The About box's demo pool: one demo name a launch, kept in the window for as
//! long as the box is open so a redraw never changes it under the person reading.
//!
//! `SPACEPORT_ABOUT_DEMO` pins one of them by name for QA and tests; the pick
//! itself is [`super::pick`]'s, which resolves that pin against both this pool
//! and the ten scenes of [`super::catalog`]. The pool used to own a painted
//! stage apiece ([`super::effects`]); that stage and the legacy route that
//! showed it are gone, so the pool now names the demos and leaves the margin
//! the plain credits stand at.

use super::effects::ramp;
use crate::config::Theme;
use crate::contrast::ink;
use std::ffi::OsStr;

/// The variable that pins the demo, for QA and tests.
pub(super) const PIN: &str = "SPACEPORT_ABOUT_DEMO";

// keep-sorted start
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Demo {
    CopperBars,
    Plasma,
    Rotozoom,
    SineScroller,
    Starfield,
}
// keep-sorted end

/// Every demo the pool offers, in the order the pick walks them.
pub(super) const POOL: [Demo; 5] = [
    Demo::CopperBars,
    Demo::Plasma,
    Demo::Rotozoom,
    Demo::SineScroller,
    Demo::Starfield,
];

impl Demo {
    /// The demo `name` names, as [`PIN`] spells it.
    pub(super) fn named(name: &str) -> Option<Self> {
        let name = name.trim().to_ascii_lowercase();
        POOL.into_iter().find(|demo| demo.name() == name)
    }

    /// The name [`PIN`] gives this demo.
    pub(super) fn name(self) -> &'static str {
        match self {
            Self::CopperBars => "copper",
            Self::Plasma => "plasma",
            Self::Rotozoom => "rotozoom",
            Self::SineScroller => "scroller",
            Self::Starfield => "starfield",
        }
    }
}

/// The demo this launch shows: the one [`PIN`] names, and otherwise one of
/// the pool picked from `entropy`.
pub(super) fn choose_with(pinned: Option<&OsStr>, entropy: u64) -> Demo {
    pinned
        .and_then(OsStr::to_str)
        .and_then(Demo::named)
        .unwrap_or_else(|| POOL[(entropy % POOL.len() as u64) as usize])
}

/// The colours the plain credits draw with, taken from the window's theme so
/// they keep the contrast they have anywhere else. The legacy stage the demo
/// painted under them is gone, but the palette it had is the one the credits and
/// the mark were tested against, so the stage's span is computed from the
/// theme's bright slots alone: a fixed ink that reads over whatever shows behind
/// the box.
#[derive(Clone, Copy, Debug)]
pub(super) struct Ink {
    /// The darkest and the lightest colour the stage can show: everything the
    /// credits and the mark have to clear.
    pub(super) stage: [u32; 2],
    /// The ink the credits' dim rows are drawn in: the theme's muted, moved
    /// until it clears [`Contrast::mark_ratio`] against [`stage`].
    ///
    /// [`Contrast::mark_ratio`]: crate::contrast::Contrast::mark_ratio
    /// [`stage`]: Ink::stage
    pub(super) credits: u32,
    /// The ink the body of the credits is drawn in — the publisher row — moved
    /// off [`stage`](Ink::stage) the same way.
    pub(super) body: u32,
}

/// The share of a layer that shows over the ground, whichever ground it is: the
/// veil the stage's span is measured at.
const VEIL: f32 = 0.5;
/// How much further from its own grey a layer's colour is driven, so the stops
/// arrive saturated as the veil leaves them.
const SATURATION: f32 = 1.6;

impl Ink {
    pub(super) fn of(theme: &Theme) -> Self {
        let ground = theme.background;
        let layer = |colour: u32| ramp::saturate(colour, SATURATION);
        let field = [
            layer(theme.palette[12]),
            layer(theme.palette[14]),
            layer(theme.palette[13]),
        ];
        let copper = [
            ramp::mix(ground, theme.palette[9], 0.35),
            layer(theme.palette[9]),
            layer(theme.palette[11]),
        ];
        let tile = [
            ramp::mix(ground, theme.palette[12], 0.3),
            layer(theme.palette[12]),
            layer(theme.palette[14]),
        ];
        let stage = ramp::span(ground, VEIL, &[&field, &copper, &tile]);
        let asked = theme.contrast.mark_ratio();
        Self {
            stage,
            credits: ink(theme.muted, &stage, asked),
            body: ink(theme.foreground, &stage, asked),
        }
    }
}
