// ABOUTME: The window's side of MT-01: which plate a frame draws and where the travel is.
// ABOUTME: Steers the handoff model from the plates the ladder measured and the owner it binds.

//! One frame of the corner's travel, from the plates the ladder measured
//! ([`Handoff`]) and the load the corner's own frames have seen
//! ([`Governor`], MT-02).
//!
//! The rules the window keeps here:
//!
//! - **The corner travels on a density change and nothing else.** The plate the
//!   ladder measured is the destination; the plate the last frame drew is where
//!   the travel starts, so a reveal grows out of the tab that was measured rather
//!   than out of a shape the corner never showed.
//! - **A travel that is asked for the opposite size again turns round** from the
//!   clip on screen, so a reader who toggles twice sees no jump.
//! - **A different owner is not a travel.** A destination change ends the travel
//!   and the new binding is drawn at once (MT-01), which is also what ID-03
//!   requires: one session's words never travel onto another's plate.
//! - **Reduced motion, an inactive window and a frozen level draw the
//!   destination**, so nothing moves where the reader or the OS asked it not to.
//! - **The corner asks for its own frames, at the cadence the level allows.**
//!   At the full cadence that is the next frame; at the reduced one it is a
//!   frame on the executor after that interval (through `motion::duration`, so
//!   Slow Animations stretches it), so the travel is drawn twenty times a second
//!   rather than at whatever the display offers. A frame that arrives late skips
//!   the ticks it missed, because the shape is a function of the clock.

use gpui::{Context, Window};

use super::SpaceportWindow;
use crate::identity::degrade::{FRAMES, Level};
use crate::identity::handoff;
use crate::identity::measure::{Placement, Rect};

/// What one frame draws of the corner's travel.
pub(super) struct Drawn {
    /// The shape the plate is cut to.
    pub(super) clip: Rect,
    /// The identity whose words are on the plate.
    pub(super) copy: Placement,
    /// What the corner's frames have cost, and what it has shed for it (MT-02).
    pub(super) level: Level,
    /// The shapes the moving edge has just left, nearest first.
    pub(super) trail: Vec<Rect>,
}

impl Drawn {
    /// The plate as the pointer and the tooltip read it: the words drawn, cut to
    /// the shape on screen, so nothing is hit where nothing is painted.
    pub(super) fn plate(&self) -> Placement {
        Placement {
            display: self.copy.display.clone(),
            mask: self.copy.mask,
            rect: self.clip,
        }
    }
}

impl super::Identity {
    /// Nothing is drawn this frame: no travel runs, and the corner times no
    /// frames until the next one.
    pub(super) fn rest(&mut self) {
        self.handoff = None;
        self.load.settle();
    }
}

impl SpaceportWindow {
    /// Steps the corner's travel on for the frame being drawn, answering the
    /// plate to paint. `animate` is false where the corner may not move at all:
    /// reduced motion, or a window the reader is not looking at. `owed` is
    /// whether the corner owes its next frame: a covered badge owes none.
    pub(super) fn step_identity_handoff(
        &mut self,
        target: &Placement,
        animate: bool,
        owed: bool,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Drawn {
        let now = self.identity.now;
        // A travel in flight is timed here: the gap since the frame before it is
        // the cost MT-02 sheds decoration by.
        if self.identity.handoff.is_some() {
            self.identity.load.observe(now);
        }
        let level = self.identity.load.level();
        self.identity.handoff = handoff::step(
            self.identity.handoff.take(),
            self.identity.plate.as_ref(),
            target,
            animate && level.animates(),
            now,
        );
        let (copy, clip, trail, moving) = match &self.identity.handoff {
            Some(travel) => (
                travel.copy(now).clone(),
                travel.clip(now),
                travel.trail(now, level.trail()),
                travel.moving(now),
            ),
            None => (target.clone(), target.rect, Vec::new(), false),
        };
        if moving && owed {
            self.ask_for_frame(level, window, cx);
        } else if !moving {
            // The travel has ended: the plate at rest is the destination, and
            // the corner stops asking for frames of its own.
            self.identity.handoff = None;
            self.identity.load.settle();
        }
        Drawn {
            clip,
            copy,
            level,
            trail,
        }
    }

    /// Asks for the corner's next frame, at the cadence `level` allows: the next
    /// frame at the full cadence, and a frame on the executor after the reduced
    /// interval once the cadence is reduced, through `motion::duration` so the
    /// window's Slow Animations switch stretches that wait as it stretches every
    /// other motion.
    fn ask_for_frame(&mut self, level: Level, window: &Window, cx: &mut Context<Self>) {
        if level.interval() == FRAMES {
            window.request_animation_frame();
            return;
        }
        // One delayed frame at a time: a window that drew for another reason is
        // not owed a second.
        if self.identity.waiting {
            return;
        }
        self.identity.waiting = true;
        // The wait is stretched with everything else: QA's Slow Animations must
        // reach the cadence too, or a slowed travel would draw ten frames for
        // every one the reduced cadence asks for.
        let delay = crate::motion::duration(level.interval());
        cx.spawn_in(window, async move |this, cx| {
            cx.background_executor().timer(delay).await;
            let _ = this.update(cx, |this, cx| {
                this.identity.waiting = false;
                // A travel that has ended owes nothing: the frame before it drew
                // the plate at rest.
                if this.identity.handoff.is_some() {
                    cx.notify();
                }
            });
        })
        .detach();
    }
}
