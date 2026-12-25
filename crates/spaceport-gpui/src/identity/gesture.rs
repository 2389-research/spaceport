// ABOUTME: B4's gestures over the badge: the click that folds it, Peek, the timed reveal and the tooltip.
// ABOUTME: A value over the pointer, the clock and the rung drawn: it holds no window and no preference.

//! What a reader can do to the badge without a keystroke reaching the pane it
//! covers (PRD §06, IN-01, IN-02).
//!
//! - A **primary press** on the plate toggles the size on release inside the
//!   same visible shape and owner. A press that leaves the plate, moves past
//!   [`SLOP`], comes back on another owner, or finds a different rung measured
//!   under it asks for nothing, and a click that asks for nothing is still the
//!   badge's, never the pane's: the caller consumes it. The shape a press was
//!   made in is the shape it is judged against, so a corner whose plate is
//!   travelling (MT-01) shrinks or grows around the pointer without swallowing
//!   the reader's second toggle, while a resize that remeasures the rung under
//!   the press still cancels its click.
//! - **Peek** is a hold from key-down to key-up. A key repeat finds the hold
//!   already on and changes nothing, and blur, a dialog, a destination change
//!   and a close all [stand the hold down](Control::stand_down).
//! - **Hide** takes the badge off the screen until the reader asks for it back,
//!   and the **timed reveal** covers the pane's text for [`REVEAL`] and then
//!   puts the badge back on its own.
//! - The **tooltip** is due once the pointer has rested on the plate for
//!   [`DWELL`]. Leaving the plate, Escape and an activation all dismiss it, and
//!   it does not come back while the pointer stays.
//! - [`Fold`] is IN-02: an explicit fold outlives the session changes of the
//!   window it was made in, an expansion the room cannot allow keeps the
//!   request and the compact tab, and a second activation cancels the request.
//!
//! Every clock here is the caller's `now` and every rectangle is logical
//! pixels: nothing in this file reads a window, a preference or the wall clock,
//! so a test advances time by handing over a later instant.

use std::time::{Duration, Instant};

use super::allocator::Owner;
use super::display::Density;
use super::measure::Rect;

/// How far the pointer may travel and still count as a click rather than a
/// drag: the press slop a link keeps before its own press becomes a drag.
pub(crate) const SLOP: f32 = 4.;

/// How long the pointer rests on the badge before its one tooltip appears
/// (PRD §06).
pub(crate) const DWELL: Duration = Duration::from_millis(450);

/// How long Reveal Covered Text keeps the badge off the pane (PRD §06).
pub(crate) const REVEAL: Duration = Duration::from_secs(5);

/// A primary press on the badge: the plate and the owner it landed on, where it
/// landed, and whether the pointer has left either since.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Press {
    /// Where the press landed, in the plate's own coordinates.
    at: (f32, f32),
    /// Whether the pointer has left the plate or moved past [`SLOP`]: a drag,
    /// which asks for nothing.
    dragged: bool,
    /// The rung the ladder had measured when the press landed: a resize or a
    /// change of destination measures another, and the release asks for nothing.
    ladder: Rect,
    /// The owner the plate named when it was pressed.
    owner: Owner,
    /// The plate that was drawn when it was pressed: the shape the release has
    /// to land in.
    plate: Rect,
}

impl Press {
    /// Whether releasing at `at` over `hit` activates: the release lands in the
    /// shape the press was made in, on the same owner, over the rung the ladder
    /// measured then, with no drag between.
    fn activates(&self, hit: Option<Owner>, ladder: Option<Rect>, at: (f32, f32)) -> bool {
        !self.dragged
            && covers(self.plate, at)
            && ladder == Some(self.ladder)
            && hit.is_some_and(|owner| owner == self.owner)
    }

    /// Follows the pointer: leaving the plate or moving past the slop makes the
    /// press a drag, and a drag never comes back.
    fn moved(&mut self, at: (f32, f32)) {
        let (x, y) = (at.0 - self.at.0, at.1 - self.at.1);
        self.dragged |= !covers(self.plate, at) || x * x + y * y > SLOP * SLOP;
    }
}

/// Whether `rect` covers `at`.
pub(crate) fn covers(rect: Rect, at: (f32, f32)) -> bool {
    rect.left <= at.0 && at.0 < rect.right && rect.top <= at.1 && at.1 < rect.bottom
}

/// IN-02's fold as one window keeps it: the rung the reader asked for, and an
/// expansion the room has not allowed yet.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Fold {
    /// The expansion asked for while the pane was too small to draw it, which a
    /// second activation cancels.
    pending: Option<Pending>,
    /// The largest rung the corner may draw: `None` follows the starting size
    /// the preference names (PF-01).
    size: Option<Density>,
}

/// An expansion the room has not allowed yet, and what the reader had before
/// asking for it.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Pending {
    /// The size to go back to when the reader cancels the request.
    restore: Option<Density>,
    /// Whether the window has already said that the pane must grow.
    told: bool,
    /// The rung that was asked for.
    want: Density,
}

impl Fold {
    /// The rung the ladder reads as its top.
    pub(crate) fn size(self) -> Option<Density> {
        self.size
    }

    /// Whether an expansion the reader asked for has not been drawn yet.
    pub(crate) fn requested(&self) -> bool {
        self.pending.is_some()
    }

    /// A press on the badge, or Toggle Session Identity Size, from the rung the
    /// corner draws now. Answers the rung the reader asked for.
    pub(crate) fn toggle(&mut self, drawn: Option<Density>) -> Option<Density> {
        if let Some(pending) = self.pending.take() {
            // A second activation cancels the request it made: the corner goes
            // back to the size the reader had before asking, so the explanation
            // stops with it (IN-02).
            self.size = pending.restore;
            return self.size;
        }
        let want = match drawn {
            Some(Density::Expanded) => Density::Tab,
            _ => Density::Expanded,
        };
        let restore = self.size;
        self.size = Some(want);
        if want == Density::Expanded {
            // Whether the plate fits is the ladder's answer on the next frame,
            // so an expansion stays pending until then.
            self.pending = Some(Pending {
                restore,
                told: false,
                want,
            });
        }
        self.size
    }

    /// The rung the ladder drew this frame. An expansion that fits ends the
    /// request; one the room still folds to the tab answers `true` once, which
    /// is the window's cue to say that the pane must grow.
    pub(crate) fn observe(&mut self, drawn: Option<Density>) -> bool {
        let Some(pending) = &mut self.pending else {
            return false;
        };
        if drawn == Some(pending.want) {
            self.pending = None;
            return false;
        }
        if pending.told {
            return false;
        }
        pending.told = true;
        true
    }
}

/// Everything the badge's gestures hold: Hide, Peek, the timed reveal, the press
/// in hand, the tooltip's dwell and the fold.
#[derive(Debug, Default)]
pub(crate) struct Control {
    /// When the pointer came to rest on the plate, while it rests there.
    dwell: Option<Instant>,
    /// Whether the tooltip was dismissed since the pointer arrived, so Escape
    /// and an activation keep it away until the pointer leaves and returns.
    dismissed: bool,
    /// This window's fold (IN-02).
    fold: Fold,
    /// Hide Session Identity, until Show Session Identity.
    hidden: bool,
    /// Peek's hold, from key-down to key-up.
    peek: bool,
    /// The key whose hold is keeping Peek on, when a bound chord began it:
    /// that key's release is the only key-up that ends it. `None` means the
    /// palette began the hold, which any key-up may release.
    hold_key: Option<String>,
    /// The primary press in hand, if one is.
    press: Option<Press>,
    /// When the timed reveal ends, while one runs.
    reveal: Option<Instant>,
}

impl Control {
    /// Whether the badge is off the screen this frame without the corner having
    /// changed what it decided: Hide, Peek, the timed reveal, a press in hand or
    /// a selection drag through it (PRD §06).
    pub(crate) fn covered(&self, dragging: bool) -> bool {
        self.hidden || self.peek || self.reveal.is_some() || self.press.is_some() || dragging
    }

    /// Dismisses the tooltip until the pointer leaves the plate and returns.
    pub(crate) fn dismiss_tip(&mut self) {
        self.dismissed = true;
    }

    /// Hides the badge until [`Control::show`]. The fold and the size asked for
    /// are kept: this is the window's own state, never a preference.
    pub(crate) fn hide(&mut self) {
        self.hidden = true;
    }

    /// Whether Hide Session Identity is holding the badge back.
    #[cfg(test)]
    pub(crate) fn hidden(&self) -> bool {
        self.hidden
    }

    /// Peek's key-down. A key repeat finds the hold already on and changes
    /// nothing, which is how a repeat is ignored.
    pub(crate) fn hold(&mut self) {
        self.peek = true;
    }

    /// Records the key whose chord began a hold Peek just took, so that the
    /// release that ends it is that key's and not the next key the reader
    /// lets go of.
    pub(crate) fn set_hold_key(&mut self, key: String) {
        if self.peek {
            self.hold_key = Some(key);
        }
    }

    /// The pointer over the plate or away from it, as one mouse move says.
    /// Answers whether the tooltip's dwell started or ended, which is what
    /// changes on screen.
    pub(crate) fn hover(&mut self, over: bool, now: Instant) -> bool {
        match (over, self.dwell) {
            // Still there: the dwell it began with stands.
            (true, Some(_)) => false,
            (true, None) => {
                self.dwell = Some(now);
                self.dismissed = false;
                true
            }
            (false, None) => false,
            (false, Some(_)) => {
                self.dwell = None;
                self.dismissed = false;
                true
            }
        }
    }

    /// The pointer moved while a press is in hand.
    pub(crate) fn moved(&mut self, at: (f32, f32)) {
        if let Some(press) = &mut self.press {
            press.moved(at);
        }
    }

    /// The rung the ladder drew this frame (IN-02).
    pub(crate) fn observe(&mut self, drawn: Option<Density>) -> bool {
        self.fold.observe(drawn)
    }

    /// Whether Peek is holding the badge off the screen.
    #[cfg(test)]
    pub(crate) fn peeking(&self) -> bool {
        self.peek
    }

    /// A primary press on `plate`, the shape the badge draws, over the rung
    /// `ladder` the corner measured, under `owner`, at `at`.
    pub(crate) fn press(&mut self, plate: Rect, ladder: Rect, owner: Owner, at: (f32, f32)) {
        self.press = Some(Press {
            at,
            dragged: false,
            ladder,
            owner,
            plate,
        });
    }

    /// Whether a primary press is in hand, so a move belongs to it.
    pub(crate) fn pressed(&self) -> bool {
        self.press.is_some()
    }

    /// Peek's key-up, and the end a cancelled hold takes too.
    pub(crate) fn release_hold(&mut self) {
        self.peek = false;
        self.hold_key = None;
    }

    /// A key-up while Peek may be held: ends the hold only when `key` is the
    /// one that began it, or when the palette began it and no key owns it.
    /// Answers whether the hold ended.
    pub(crate) fn release_hold_key(&mut self, key: &str) -> bool {
        if !self.peek {
            return false;
        }
        if self.hold_key.as_deref().is_some_and(|held| held != key) {
            return false;
        }
        self.release_hold();
        true
    }

    /// The pointer released at `at` over `hit`, the owner of the plate on
    /// screen, and `ladder`, the rung the corner measures now. Answers whether
    /// the release lands in the shape the press was made in and on the same
    /// owner, which is the one case that toggles; every other release drops the
    /// press and asks for nothing.
    pub(crate) fn released(
        &mut self,
        hit: Option<Owner>,
        ladder: Option<Rect>,
        at: (f32, f32),
    ) -> bool {
        let Some(press) = self.press.take() else {
            return false;
        };
        let activates = press.activates(hit, ladder, at);
        if activates {
            // An activation dismisses the tooltip it was read from.
            self.dismiss_tip();
        }
        activates
    }

    /// Starts the timed reveal at `now`: the badge covers the pane's text for
    /// [`REVEAL`] and comes back on its own.
    pub(crate) fn reveal(&mut self, now: Instant) {
        self.reveal = Some(now + REVEAL);
    }

    /// Whether a timed reveal is running.
    #[cfg(test)]
    pub(crate) fn revealing(&self) -> bool {
        self.reveal.is_some()
    }

    /// Show Session Identity: the badge comes back where it was asked to be.
    pub(crate) fn show(&mut self) {
        self.hidden = false;
    }

    /// The rung the fold asks the ladder for.
    pub(crate) fn size(&self) -> Option<Density> {
        self.fold.size()
    }

    /// Whether the reader's expansion request is still waiting to be drawn.
    pub(crate) fn requesting(&self) -> bool {
        self.fold.requested()
    }

    /// Every gesture that belongs to the reader's attention ends: blur, a
    /// dialog, a destination change and a close each stand them down. The fold
    /// outlives them all, because the reader asked for it (IN-02). Answers
    /// whether anything was standing, so a window nobody is looking at does not
    /// repaint for it every frame.
    pub(crate) fn stand_down(&mut self) -> bool {
        let standing = self.peek || self.press.is_some() || self.dwell.is_some();
        self.peek = false;
        self.hold_key = None;
        self.press = None;
        self.dwell = None;
        self.dismissed = false;
        standing
    }

    /// Advances the clock: a reveal that has run out ends. Answers whether the
    /// badge came back, so the window repaints what it covered.
    pub(crate) fn tick(&mut self, now: Instant) -> bool {
        let ended = self.reveal.is_some_and(|end| now >= end);
        if ended {
            self.reveal = None;
        }
        ended
    }

    /// Whether the tooltip is due at `now`: the badge is uncovered and the
    /// pointer has rested on the plate for [`DWELL`] since it arrived.
    pub(crate) fn tip(&self, now: Instant) -> bool {
        !self.covered(false)
            && !self.dismissed
            && self
                .dwell
                .is_some_and(|since| now.saturating_duration_since(since) >= DWELL)
    }

    /// A press on the badge, or Toggle Session Identity Size (IN-02).
    pub(crate) fn toggle(&mut self, drawn: Option<Density>) -> Option<Density> {
        self.fold.toggle(drawn)
    }

    /// Whether a clock is still counting for this window: a reveal running or a
    /// tooltip not yet due. The window keeps frames coming while one is.
    pub(crate) fn waiting(&self, now: Instant) -> bool {
        self.reveal.is_some()
            || self.dwell.is_some_and(|since| {
                !self.dismissed
                    && !self.covered(false)
                    && now.saturating_duration_since(since) < DWELL
            })
    }
}
