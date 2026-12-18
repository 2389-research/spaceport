//! What the garden keeps between frames to take the pointer: where the pointer
//! last was over its playfield, whether a press is held, and the creatures the
//! last frame drew, so a release can name the agent under it.
//!
//! The state is kept the way the sidebar's own measurement is: in cells a cheap
//! clone shares by handle, because the animation that draws the frame takes an
//! `Fn` and cannot keep it in a captured local, and because the pointer reaches
//! the layer through the window's own listeners rather than as an argument.
//!
//! A listener is registered while the frame paints, and only over the playfield:
//! the box the frame is cut to is the gap the rows left, so everything the
//! pointer does outside it is left to the rows, and nothing here stops an event.
//! The last drawn frame's creatures are hit against the pointer's own place, so a
//! hover highlights the creature under it and a release over one reports the pair
//! of ids the row's own click opens.

use super::{Glyph, away};
use crate::ambient::draw::Clip;
use gpui::{
    App, Bounds, DispatchPhase, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels,
    Point, Window,
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

/// How the garden reports what the pointer did, as its window supplies it: the
/// view draws again when the pointer comes to another creature or leaves one, so
/// a held frame still answers the pointer, and a release on a creature reports
/// the agent whose row a click selects.
type Moved = dyn Fn(&mut App);
type Picked = dyn Fn(&str, &str, &mut Window, &mut App);

/// The playfield one ambient layer takes the pointer with: its last place, its
/// press, and the creatures the last frame drew. Every clone reads and writes the
/// same state.
#[derive(Clone)]
pub struct Playfield {
    /// Where the pointer was over the playfield, in panel pixels, or `None`
    /// while it is anywhere else.
    at: Rc<Cell<Option<(f32, f32)>>>,
    /// Whether a press that began over the playfield is still held.
    pressed: Rc<Cell<bool>>,
    /// The creatures the last frame drew, in the order it drew them.
    glyphs: Rc<RefCell<Rc<[Glyph]>>>,
    moved: Rc<Moved>,
    picked: Rc<Picked>,
}

impl Playfield {
    /// A playfield that reports through `moved` and `picked`.
    pub fn new(
        moved: impl Fn(&mut App) + 'static,
        picked: impl Fn(&str, &str, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            at: Rc::new(Cell::new(None)),
            pressed: Rc::new(Cell::new(false)),
            glyphs: Rc::new(RefCell::new(Rc::from(Vec::new()))),
            moved: Rc::new(moved),
            picked: Rc::new(picked),
        }
    }

    /// Where the pointer was over the playfield, in panel pixels, or `None`
    /// while it is anywhere else.
    pub fn at(&self) -> Option<(f32, f32)> {
        self.at.get()
    }

    /// Remembers the creatures a frame just drew, so the next hover or release
    /// is hit against what is on screen.
    pub fn note(&self, glyphs: Rc<[Glyph]>) {
        *self.glyphs.borrow_mut() = glyphs;
    }

    /// The creatures the last frame drew, in the order it drew them: what the
    /// pointer is hit against, and what a test drives the pointer onto.
    pub fn noted(&self) -> Rc<[Glyph]> {
        self.glyphs.borrow().clone()
    }

    /// The creature under `point`, in panel pixels: the nearest one whose spot
    /// holds it.
    pub fn under(&self, point: (f32, f32)) -> Option<Glyph> {
        self.glyphs
            .borrow()
            .iter()
            .filter(|glyph| glyph.holds(point))
            .min_by(|left, right| away(left.at, point).total_cmp(&away(right.at, point)))
            .cloned()
    }

    /// Takes the pointer for one frame: `gap` is the box the frame is cut to, in
    /// window pixels, and `clip` is the same box in the frame's own pixels, so a
    /// position inside it can be read as a place in the frame.
    ///
    /// Nothing here stops an event or claims a hitbox: a click over a row is the
    /// row's, exactly as it is with the style off.
    pub fn watch(&self, gap: Bounds<Pixels>, clip: Clip, window: &mut Window) {
        let moved = self.clone();
        window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
            if phase != DispatchPhase::Capture {
                return;
            }
            let before = moved.at.get().and_then(|point| moved.under(point));
            let at = moved.panel_point(gap, clip, event.position);
            let after = at.and_then(|point| moved.under(point));
            moved.at.set(at);
            // The frame draws again only when the creature under the pointer
            // changed: a pointer moving about inside one creature's spot has
            // nothing new to show.
            if after.map(|glyph| glyph.pane) != before.map(|glyph| glyph.pane) {
                (moved.moved)(cx);
            }
        });
        let held = self.clone();
        window.on_mouse_event(move |event: &MouseDownEvent, phase, _, _| {
            if phase != DispatchPhase::Capture || event.button != MouseButton::Left {
                return;
            }
            held.pressed
                .set(held.panel_point(gap, clip, event.position).is_some());
        });
        let released = self.clone();
        window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
            if phase != DispatchPhase::Capture || event.button != MouseButton::Left {
                return;
            }
            // A release anywhere ends the press: a gesture that began over the
            // playfield and let go over a row is the row's, not a creature's.
            if !released.pressed.replace(false) {
                return;
            }
            let Some(point) = released.panel_point(gap, clip, event.position) else {
                return;
            };
            if let Some(glyph) = released.under(point) {
                (released.picked)(&glyph.endpoint, &glyph.pane, window, cx);
            }
        });
    }

    /// `position`, in window pixels, as a place in the frame: `None` while it is
    /// outside `gap`.
    fn panel_point(
        &self,
        gap: Bounds<Pixels>,
        clip: Clip,
        position: Point<Pixels>,
    ) -> Option<(f32, f32)> {
        if !gap.contains(&position) {
            return None;
        }
        let local = position - gap.origin;
        Some((f32::from(local.x) + clip.x, f32::from(local.y) + clip.y))
    }
}

impl Default for Playfield {
    /// A playfield that reports nothing, for a frame the pointer cannot reach:
    /// a preview, or a test that pins the garden's shapes.
    fn default() -> Self {
        Self::new(|_| {}, |_, _, _, _| {})
    }
}
