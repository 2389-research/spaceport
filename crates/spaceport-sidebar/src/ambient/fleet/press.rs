//! The press the fleet weather keeps between frames, and the window's pointer events
//! that make it. It is apart from the scene, which needs no window to be drawn.

use super::{RIPPLE_SETTLE, Ripple};
use gpui::{App, Bounds, DispatchPhase, MouseButton, MouseDownEvent, Pixels, Window};
use std::{cell::Cell, rc::Rc};

/// The fleet weather's pointer: a press anywhere on the panel, in panel pixels,
/// and the loop's second it landed at — one ripple at a time, a later press
/// replacing it. Shared between the ambient layer's pointer watch and the
/// frame, the way the garden's playfield is for that scene.
///
/// The watch is the window's own, in the capture phase: it stops no event, makes
/// no hitbox and adds no accessibility node, so a row under the press keeps its
/// click exactly as it does with the style off.
#[derive(Clone)]
pub struct RippleField {
    pub(super) ripple: Rc<Cell<Option<Ripple>>>,
    /// The loop's second the last painted frame drew at, which a press is
    /// stamped with: the listener takes no clock of its own.
    now: Rc<Cell<f32>>,
    /// The wall instant the press landed at. The loop's own second cannot tell
    /// a full loop from a pause — it wraps — so a painting gap about a loop
    /// long is read against this clock instead and a spent press stays spent.
    pub(super) at: Rc<Cell<Option<std::time::Instant>>>,
}

impl RippleField {
    /// A field nothing has pressed yet.
    pub fn new() -> Self {
        Self {
            ripple: Rc::new(Cell::new(None)),
            now: Rc::new(Cell::new(0.)),
            at: Rc::new(Cell::new(None)),
        }
    }

    /// The ripple the frames after the press still draw, or `None` while nothing
    /// has landed: whether any of it is left at a given second is the frame's
    /// own question ([`Ripple::left`]).
    pub fn ripple(&self) -> Option<Ripple> {
        self.ripple.get()
    }

    /// Drops the ripple once it has settled at `seconds`. The frames after a
    /// press draw it and the frame past its decay finds none of it left, so
    /// dropping it here is what keeps the loop — which repeats every twelve
    /// seconds — from drawing the same press a second time.
    pub fn settle(&self, seconds: f32) {
        let spent = self
            .ripple
            .get()
            .is_some_and(|ripple| ripple.left(seconds) <= 0.);
        // A painting gap that lasts about a loop wraps the loop's second back
        // into the young half, so the press would be drawn once more; the wall
        // it landed at has long passed its decay and drops it instead.
        let stale = self.at.get().is_some_and(|at| at.elapsed() >= self.decay());
        if spent || stale {
            self.ripple.set(None);
            self.at.set(None);
        }
    }

    /// How much wall time one ripple's decay takes: [`RIPPLE_SETTLE`] of the
    /// loop, so QA > Slow Animations stretches it with the loop the flare is
    /// read against.
    fn decay(&self) -> std::time::Duration {
        let loop_wall = crate::ambient::animation().duration.as_secs_f32();
        std::time::Duration::from_secs_f32(loop_wall * RIPPLE_SETTLE / crate::ambient::LOOP)
    }

    /// Takes the pointer for one frame: `panel` is the box of the whole sidebar
    /// panel in window pixels, `seconds` the loop's second the frame is drawn
    /// at, which a press is stamped with, and `covered` says whether a surface
    /// over the panel — an open menu or gallery — owns the press, the same
    /// question the gap's own click check asks before it opens anything. A
    /// press outside `panel`, or one a surface owns, is not the weather's and
    /// records nothing.
    ///
    /// Nothing here stops an event or claims a hitbox: a click on a row is the
    /// row's, exactly as it is with the style off.
    pub fn watch(
        &self,
        panel: Bounds<Pixels>,
        seconds: f32,
        covered: Rc<dyn Fn(&mut App) -> bool>,
        window: &mut Window,
    ) {
        self.now.set(seconds);
        let held = self.clone();
        window.on_mouse_event(move |event: &MouseDownEvent, phase, _, cx| {
            if phase != DispatchPhase::Capture || event.button != MouseButton::Left {
                return;
            }
            if covered(cx) || !panel.contains(&event.position) {
                return;
            }
            let local = event.position - panel.origin;
            held.ripple.set(Some(Ripple {
                place: (f32::from(local.x), f32::from(local.y)),
                since: held.now.get(),
            }));
            held.at.set(Some(std::time::Instant::now()));
        });
    }
}

impl Default for RippleField {
    fn default() -> Self {
        Self::new()
    }
}
