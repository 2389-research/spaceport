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
//!   At the full cadence it asks for one frame on the executor every mark
//!   interval — no faster than `MARK_MAX_FPS` — and at the reduced one after
//!   that interval through `motion::duration`, so Slow Animations stretches it,
//!   so the travel is drawn twenty times a second rather than at whatever the
//!   display offers. A frame that arrives late skips the ticks it missed,
//!   because the shape is a function of the clock.
//! - **A spinning plate is timed the same way.** Orrery's satellite, Silk's
//!   ribbon and Sprite's creature ask for the corner's frames through the same
//!   cadence — at PRD §21's linework rate while the load is light (twenty a
//!   second) — and shed their motion under the same load, so they never
//!   repaint at the display's own rate. Sprite's folded tab draws no motion,
//!   so only its expanded plate asks.

use std::time::Duration;

use gpui::{Context, Window};
use spaceport_settings::Treatment;

use super::SpaceportWindow;
use crate::identity::degrade::{FRAMES, Level, SPIN_FRAMES};
use crate::identity::display::{Density, Style};
use crate::identity::handoff;
use crate::identity::measure::{Placement, Rect};
use crate::identity::orrery::{self, Sphere};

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
        self.spinning = false;
        self.load.settle();
    }
}

impl SpaceportWindow {
    /// Whether the plate's own art runs this frame: Orrery's satellite and
    /// Silk's ribbon move for a working agent in the active window when the
    /// plate has a dyed slot to draw them from, and Sprite's creature, Pennant's
    /// sheen, Punchcard's read head, Relief's ring, Departures' lamps,
    /// Waterfall's playhead, Truss's pitch, Rose Window's facets, Cassette's
    /// teeth, Broadside's white wedge, Confetti's motif, Afterimage's checker
    /// field, Interchange's marker, Flyback's sweep hand, Contact Sheet's
    /// glint, Patchbay's chasing lamps, Phase Portrait's moving point,
    /// Herbarium's sprig, Breakwater's foreground sea, Bower's medallions,
    /// Gold Seam's diagonal glint, Fair Isle's bright stitch, Cut & Paste's
    /// underline, Palace's chasing bulbs, Raster Rush's scrolling grid lines
    /// and glint, WindowShade's activity light, Workbench's busy wheel, Tracker's
    /// three-bar meter, Pinstripe's barber pole, Professional's signal bars,
    /// Photon's activity bars, Workplace's pointer, Inspector's status light,
    /// Ready's block cursor, Border Load's loading border, Green Desk's drive
    /// light, Filer's scroll thumb and One Bit's watch hand do so only on the
    /// expanded plate, their folded tabs drawing no motion.
    /// They ask for the corner's frames as a travel does (ID-05, MT-02,
    /// PRD §28–§35, §38–§40, §43–§54, §55, §57, §58, §60). Ex Libris holds its
    /// engraving still and Gridline its livery: neither asks for frames
    /// (PRD §36, §37).
    pub(crate) fn identity_spinning(
        &self,
        treatment: Treatment,
        density: Density,
        art: bool,
        covered: bool,
    ) -> bool {
        let moves = match Style::of(treatment) {
            Style::Orrery | Style::Silk => true,
            Style::Sprite
            | Style::Pennant
            | Style::Punchcard
            | Style::Relief
            | Style::Departures
            | Style::Waterfall
            | Style::Truss
            | Style::RoseWindow
            | Style::Cassette
            | Style::Primary
            | Style::International
            | Style::Broadside
            | Style::Confetti
            | Style::Afterimage
            | Style::Interchange
            | Style::Flyback
            | Style::ContactSheet
            | Style::Patchbay
            | Style::PhasePortrait
            | Style::Herbarium
            | Style::Breakwater
            | Style::Bower
            | Style::GoldSeam
            | Style::FairIsle
            | Style::Float
            | Style::CutPaste
            | Style::Palace
            | Style::TwoPass
            | Style::RasterRush
            | Style::WindowShade
            | Style::NetworkNeighbor
            | Style::Tracker
            | Style::Pinstripe
            | Style::Professional
            | Style::Workbench
            | Style::Workplace
            | Style::Photon
            | Style::Inspector
            | Style::Ready
            | Style::BorderLoad
            | Style::GreenDesk
            | Style::Filer
            | Style::OneBit => density == Density::Expanded,
            Style::Callsign | Style::Waybill | Style::ExLibris | Style::Gridline => false,
        };
        self.identity.animates && !covered && art && moves
    }

    /// Steps the corner's travel on for the frame being drawn, answering the
    /// plate to paint. `animate` is false where the corner may not move at all:
    /// reduced motion, or a window the reader is not looking at. `owed` is
    /// whether the corner owes its next frame: a covered badge owes none.
    /// `spinning` is whether the plate's own art runs this frame (Orrery's
    /// satellite, Silk's ribbon, Sprite's creature), which asks for frames and
    /// times the load as a travel does.
    pub(super) fn step_identity_handoff(
        &mut self,
        target: &Placement,
        animate: bool,
        owed: bool,
        spinning: bool,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Drawn {
        let now = self.identity.now;
        // A travel in flight, or a spinning plate, is timed here: the time a
        // frame took beyond the wait the corner asked for is the cost MT-02
        // sheds decoration by.
        if (self.identity.handoff.is_some() || spinning)
            && let Some(sample) = self.identity.load.observe(now, self.identity.asked)
        {
            self.identity.trace.note(sample, now);
        }
        let level = self.identity.load.level();
        // The plate keeps asking for its art's frames at the level's cadence
        // even while the level has frozen the motion: those frames are how the
        // governor sees a load that has recovered and reclaims the rungs.
        self.identity.spinning = spinning && owed;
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
        if !moving {
            // The travel has ended: the plate at rest is the destination, and
            // the finished handoff is put away even while the plate's own art
            // spins, so a same-density change never starts one.
            self.identity.handoff = None;
            if !spinning {
                self.identity.load.settle();
            }
        }
        if (moving || spinning) && owed {
            self.ask_for_frame(level, moving, window, cx);
        }
        Drawn {
            clip,
            copy,
            level,
            trail,
        }
    }

    /// Whether the corner has a frame of its own asked for on the executor
    /// (MT-02): a travel at the reduced cadence, or a spinning plate's next
    /// frame.
    #[cfg(test)]
    pub(crate) fn identity_waiting(&self) -> bool {
        self.identity.waiting
    }

    /// The badge's click handler: the keyboard's Enter or Space toggles the
    /// fold (AX-01), while the pointer's press and release are the window's own
    /// gesture, so a pointer click arrives with no work to do.
    pub(super) fn identity_toggle(
        cx: &mut Context<Self>,
    ) -> impl Fn(&gpui::ClickEvent, &mut Window, &mut gpui::App) + 'static {
        cx.listener(
            |this: &mut SpaceportWindow, event: &gpui::ClickEvent, _, cx| {
                if matches!(event, gpui::ClickEvent::Keyboard(_)) {
                    this.toggle_identity_size(cx);
                }
            },
        )
    }

    /// The wait the corner last asked the executor for (MT-02): the cadence
    /// its next frame is due at.
    #[cfg(test)]
    pub(crate) fn identity_asked(&self) -> Duration {
        self.identity.asked
    }

    /// Asks for the corner's next frame, at the cadence `level` allows: one
    /// frame on the executor per interval, no faster than
    /// `spaceport_motion::MARK_MAX_FPS` while a travel moves, at [`SPIN_FRAMES`]
    /// while a plate only spins, and through `motion::duration` once the cadence
    /// is reduced so the window's Slow Animations switch stretches that wait as
    /// it stretches every other motion. The wait it asks for is kept in the
    /// motion clock's own units, which is the clock the governor times a frame
    /// against (MT-02): a wait stretched through `motion::duration` is `wait`
    /// motion seconds, and one the executor times raw spans [`ticks`] of it.
    fn ask_for_frame(
        &mut self,
        level: Level,
        moving: bool,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        // One delayed frame at a time: a window that drew for another reason is
        // not owed a second.
        if self.identity.waiting {
            return;
        }
        self.identity.waiting = true;
        // At the full cadence the wait is the mark cap's own interval — sixty a
        // second, as every repeating mark is capped — and is not stretched with
        // the motion clock: Slow Animations slows the art, not the cadence. A
        // plate that only spins asks at PRD §21's linework rate instead, also
        // raw while the level is at its full cadence. Once the cadence is
        // reduced the wait is the level's own, stretched with everything else,
        // or a slowed travel would draw ten frames for every one the reduced
        // cadence asks for.
        let (delay, asked) = if level.interval() == FRAMES {
            let raw = if moving {
                Duration::from_secs_f32(1. / spaceport_motion::MARK_MAX_FPS)
            } else {
                SPIN_FRAMES
            };
            (raw, crate::motion::ticks(raw))
        } else {
            let wait = if moving {
                level.interval()
            } else {
                SPIN_FRAMES
            };
            (crate::motion::duration(wait), wait)
        };
        self.identity.asked = asked;
        cx.spawn_in(window, async move |this, cx| {
            cx.background_executor().timer(delay).await;
            let _ = this.update(cx, |this, cx| {
                this.identity.waiting = false;
                // A frame nothing owes is not drawn: the frame before it drew
                // the plate at rest.
                if this.identity.handoff.is_some() || this.identity.spinning {
                    cx.notify();
                }
            });
        })
        .detach();
    }
}

/// Has a globe's raster built off the UI thread (MT-02): the orb's canvas
/// paints a flat disc until the raster lands and the window then draws the
/// globe itself. A key already held or being built asks nothing. Shared by the
/// corner and Settings' preview, which paints the same globes in another
/// window.
pub(crate) fn prepare_sphere<V: 'static>(key: Sphere, window: &Window, cx: &mut Context<V>) {
    let painter = window.window_handle().window_id().as_u64();
    let Some(claim) = orrery::claim(painter, key) else {
        return;
    };
    let work = cx.background_executor().spawn(async move {
        orrery::build(painter, key);
        // The claim ends with the build it names, not with the foreground task
        // that waits for it: a dropped task cannot strand the claim.
        drop(claim);
    });
    cx.spawn_in(window, async move |this, cx| {
        let _ = work.await;
        let _ = this.update(cx, |_, cx| cx.notify());
    })
    .detach();
}
