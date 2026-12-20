// ABOUTME: LY-01's ladder, LY-02's restore hysteresis and LY-03's yield to work.
// ABOUTME: A value over the room, the corner and the clock: it decides a rung, and draws nothing.

//! Which rung the corner draws, given the room the pane leaves, the surface that
//! may hold the corner and the clock LY-02 states (PRD LY-01, LY-02, LY-03).
//!
//! The ladder, largest first: the expanded plate, then the folded tab, then
//! nothing. [`Fit::observe`] takes the room [`measure`] already measures at each
//! rung, so the ladder decides nothing about text: it asks whether the expanded
//! plate fits, and whether it fits with LY-02's 12 px of spare width beside it.
//!
//! Two rungs of LY-01's four are rungs of *geometry* in this build and the other
//! two are not. **Full** is the expanded plate. **Minimum** is the folded tab's
//! narrow end: the same rung already tightens to 112 × 32 and answers nothing
//! below that, so it needs no geometry of its own. **Condensed** is the one
//! genuine gap: it asks for reduced decorative space, then optional status
//! prose, then title length, within the expanded plate's own limits, and this
//! build's expanded plate already elides its project line to the column its mark
//! leaves ([`measure`]). It carries no status prose at all yet, so there is
//! nothing for Condensed's second step to drop, and inventing a third geometry
//! before that prose exists would be a shape with no content. The ladder
//! therefore steps Full → Tab → nothing, which is what LY-02's three published
//! sizes select; the gap is recorded here rather than hidden.
//!
//! A fold is immediate and a restore is slow (LY-02): a rung that no longer fits
//! is left on the frame it stops fitting, and a larger rung comes back only
//! after it has fitted with the spare width for the whole [`RESTORE`] window.
//! The window is a value, not a timer: `now` comes in from the caller, so a
//! model test advances it and nothing here waits on a wall clock.
//!
//! A surface that holds the corner leaves the identity one rung, at the same
//! anchor (LY-03): the tab the obstacles still leave, or nothing. Nothing here
//! moves to another corner, and the caller's obstacles are the surface's own
//! box, so a tab never lands on the thing it yields to.
//!
//! A manual fold is this window's alone and outranks the ladder (LY-02, PF-02):
//! it lowers the top rung and no rung of the ladder can raise it, and it is
//! never read from or written to a preference.
//!
//! An inactive window keeps its badge static: it still draws the rung that fits,
//! and a larger one waits until the reader looks at the window again.

use std::time::{Duration, Instant};

use super::display::{Density, Role};
use super::measure::{self, Inputs as Room, Placement, Rect};
use super::state::{Commit, Corner};

/// How long a larger rung must fit before the corner restores it (PRD LY-02).
pub(crate) const RESTORE: Duration = Duration::from_millis(150);

/// The spare width a larger rung must leave beside itself before it is restored
/// (PRD LY-02).
pub(crate) const SPARE: f32 = 12.;

/// Everything one frame of the ladder reads. The caller states the room, the
/// surface that may hold the corner, the size the reader asked for and the
/// clock; nothing here reads a window.
#[derive(Clone, Copy)]
pub(crate) struct Inputs<'a> {
    /// Whether the window is the one the reader is looking at. An inactive
    /// window keeps a static badge and restores nothing.
    pub(crate) active: bool,
    /// The advance of a run of text at a size in its role's face, as
    /// [`measure::Inputs`] takes it.
    pub(crate) advance: &'a dyn Fn(Role, &str, f32) -> f32,
    /// Which surface holds the corner now (LY-03).
    pub(crate) corner: Corner,
    /// A manual fold for this window only: the largest rung it may draw. `None`
    /// follows the preference's starting size.
    pub(crate) manual: Option<Density>,
    /// The reader asked for an expansion the ladder has not drawn yet (IN-02):
    /// it is honored on the frame it fits, while a fold the ladder makes later
    /// still waits out LY-02's restore window.
    pub(crate) requested: bool,
    /// The clock the restore window is measured on.
    pub(crate) now: Instant,
    /// The rectangles the corner's other surfaces hold inside the pane.
    pub(crate) obstacles: &'a [Rect],
    /// Whether the interface reads right to left.
    pub(crate) rtl: bool,
    /// The preference's starting size (PRD PF-01), subject to fit.
    pub(crate) start: Density,
    /// The size every part of the list is shaped at.
    pub(crate) text_size: f32,
    /// The pane's usable content bounds: what the window's chrome leaves.
    pub(crate) usable: Rect,
}

/// What one frame decided.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Decision {
    /// Where the corner draws the identity, or `None` where it draws nothing:
    /// the folded tab did not fit either, so the overlay is hidden until the
    /// pane has room.
    pub(crate) placement: Option<Placement>,
    /// A larger rung fits with the spare width and has not fitted long enough
    /// yet, so the corner is waiting out [`RESTORE`]. The caller asks for the
    /// frame that ends the wait; nothing else does.
    pub(crate) restoring: bool,
}

impl Decision {
    /// The rung the corner draws, `None` where it draws nothing.
    pub(crate) fn density(&self) -> Option<Density> {
        self.placement
            .as_ref()
            .map(|placement| placement.display.density)
    }
}

/// The corner's fold across frames: the rung it drew last, and since when a
/// larger one has fitted.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Fit {
    /// Since when a larger rung has fitted with the spare width, while one has.
    since: Option<Instant>,
    /// The rung drawn last frame, `None` when nothing was drawn or nothing has
    /// been observed yet.
    rung: Option<Density>,
}

impl Fit {
    /// Clears the restore wait so the next observation takes what fits at
    /// once: AX-02's reduced motion swaps immediately, with no waiting frames.
    pub(crate) fn snap(&mut self) {
        self.rung = None;
        self.since = None;
    }

    /// What the corner draws for `commit` in the room `inputs` describes.
    ///
    /// A surface that holds the corner leaves one rung, at the same anchor;
    /// a manual fold lowers the top rung; otherwise the ladder tries the top
    /// rung and then the tab. Only a corner that has already folded waits for
    /// the restore window: a first frame, or one whose pane held no badge at
    /// all, has no fold to recover from and takes what fits.
    pub(crate) fn observe(&mut self, commit: &Commit, inputs: &Inputs<'_>) -> Decision {
        if inputs.corner != Corner::Free {
            self.since = None;
            let placement = self.at(commit, inputs, Density::Tab);
            self.rung = placement
                .as_ref()
                .map(|placement| placement.display.density);
            return Decision {
                placement,
                restoring: false,
            };
        }
        let mut restoring = false;
        let top = inputs.manual.unwrap_or(inputs.start);
        let larger = match top {
            Density::Expanded => self.expanded(commit, inputs, &mut restoring),
            Density::Tab => None,
        };
        let placement = larger.or_else(|| self.at(commit, inputs, Density::Tab));
        self.rung = placement
            .as_ref()
            .map(|placement| placement.display.density);
        Decision {
            placement,
            restoring,
        }
    }

    /// The expanded plate when the corner may draw it now: the rung it already
    /// draws while it still fits, or one that has fitted with the spare width
    /// for the whole restore window. A rung that does not fit clears the clock,
    /// which is what makes a fold immediate.
    fn expanded(
        &mut self,
        commit: &Commit,
        inputs: &Inputs<'_>,
        restoring: &mut bool,
    ) -> Option<Placement> {
        let Some(placement) = self.at(commit, inputs, Density::Expanded) else {
            self.since = None;
            return None;
        };
        if self.rung.is_some_and(|rung| rung == Density::Expanded) || self.rung.is_none() {
            self.since = None;
            return Some(placement);
        }
        // A plate the reader asked for and the ladder has not drawn yet is not
        // the ladder restoring one: in the window the reader is looking at it
        // is honored on the frame it fits, while LY-02's restore window stays
        // for a fit-driven fold afterwards (IN-02, and a manual tab still
        // wins).
        if inputs.requested && inputs.manual == Some(Density::Expanded) && inputs.active {
            self.since = None;
            return Some(placement);
        }
        // A larger rung that fits without the spare width, or in a window the
        // reader is not looking at, is not restored: LY-02 asks for both, and an
        // inactive window keeps a static badge.
        if !self.spare(inputs, &placement) || !inputs.active {
            self.since = None;
            return None;
        }
        let since = *self.since.get_or_insert(inputs.now);
        if inputs.now.saturating_duration_since(since) < RESTORE {
            *restoring = true;
            return None;
        }
        self.since = None;
        Some(placement)
    }

    /// Whether `placement` leaves LY-02's spare width beside itself in the room
    /// the corner has: the plate sits against the anchor's right edge, so the
    /// spare is whatever the room has over the plate's width.
    fn spare(&self, inputs: &Inputs<'_>, placement: &Placement) -> bool {
        let free = measure::room(inputs.usable, inputs.obstacles);
        free.width() - placement.rect.width() >= SPARE
    }

    /// `commit` placed at exactly `density`, or `None` when that rung does not
    /// fit the room.
    fn at(&self, commit: &Commit, inputs: &Inputs<'_>, density: Density) -> Option<Placement> {
        measure::fit(
            commit,
            &Room {
                advance: inputs.advance,
                obstacles: inputs.obstacles,
                rtl: inputs.rtl,
                start: density,
                text_size: inputs.text_size,
                usable: inputs.usable,
            },
            density,
        )
    }
}
