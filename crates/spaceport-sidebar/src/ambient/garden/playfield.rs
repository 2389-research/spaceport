//! What the garden keeps between frames to take the pointer: where the pointer
//! last was over its playfield, the creature a press is held on and the place
//! the press landed, the click the last release left the garden settling, and
//! the creatures the last frame drew, so a click can name the agent under it.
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
//! hover highlights the creature under it and a click on one reports the pair of
//! ids the row's own click opens. A click is a press and a release in the same
//! place: a press that lets go on the creature it began on opens that agent's
//! row, and a press that stayed put where it landed is the garden's own too, so
//! the frames after it nudge the creature it landed on or ripple where it landed
//! clear of every creature. A press in empty gap that wanders is a drag, and a
//! drag leaves neither.

use super::{Glyph, Input, Touch, near, picked};
use crate::ambient::{draw::Clip, momentum::Momentum};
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
/// a held frame still answers the pointer, and a press and a release on one
/// creature report the agent whose row a click selects.
type Moved = dyn Fn(&mut App);
type Picked = dyn Fn(&str, &str, &mut Window, &mut App);

/// The click a release that landed on `place` leaves the garden, at `since`
/// seconds of the loop: the creature the place picks is nudged, and a
/// place clear of every creature ripples instead.
pub(super) fn touch_of(glyphs: &[Glyph], place: (f32, f32), since: f32) -> Touch {
    match picked(glyphs, place) {
        Some(index) => Touch::Nudge {
            pane: glyphs[index].pane.clone(),
            since,
        },
        None => Touch::Ripple { place, since },
    }
}

/// The playfield one ambient layer takes the pointer with: its last place, its
/// press and release edges, the click it is settling, and the creatures the last
/// frame drew. Every clone reads and writes the same state.
#[derive(Clone)]
pub struct Playfield {
    /// Where the pointer was over the playfield, in panel pixels, or `None`
    /// while it is anywhere else.
    at: Rc<Cell<Option<(f32, f32)>>>,
    /// Where the press landed, in panel pixels: the press edge. `None` while no
    /// press is held inside the gap, so a release cannot pair with one that
    /// landed on a row.
    press: Rc<Cell<Option<(f32, f32)>>>,
    /// The creatures as they were drawn when the press landed. The release is read
    /// against them, since a creature may jump away while the button is down.
    pressed: Rc<RefCell<Rc<[Glyph]>>>,
    /// Where the last release landed, in panel pixels: the release edge.
    release: Rc<Cell<Option<(f32, f32)>>>,
    /// The click the frames after it draw, or `None` while nothing has landed:
    /// one click at a time, and a later one replaces it.
    touch: Rc<RefCell<Option<Touch>>>,
    /// The loop's second the last painted frame was drawn at, which a click is
    /// stamped with: the listener takes no clock of its own.
    now: Rc<Cell<f32>>,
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
            press: Rc::new(Cell::new(None)),
            pressed: Rc::new(RefCell::new(Rc::from(Vec::new()))),
            release: Rc::new(Cell::new(None)),
            touch: Rc::new(RefCell::new(None)),
            now: Rc::new(Cell::new(0.)),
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

    /// Where the press landed, in panel pixels, or `None` while no press is held
    /// inside the gap: the press edge a click-anywhere scene reads.
    pub fn pressed_at(&self) -> Option<(f32, f32)> {
        self.press.get()
    }

    /// Where the last release landed, in panel pixels, or `None` when it landed
    /// outside the gap: the release edge a click-anywhere scene reads.
    pub fn released_at(&self) -> Option<(f32, f32)> {
        self.release.get()
    }

    /// The click the frames after it still draw, or `None` while nothing has
    /// landed: whether any of it is left at a given second is the frame's own
    /// question ([`Touch::left`]).
    pub fn touch(&self) -> Option<Touch> {
        self.touch.borrow().clone()
    }

    /// Drops the click once it has settled at `seconds`. The frames after a
    /// click draw it and the frame past its second finds none of it left, so
    /// dropping it here is what keeps the loop — which repeats every twelve
    /// seconds — from drawing the same click a second time.
    pub fn settle(&self, seconds: f32) {
        let spent = self
            .touch
            .borrow()
            .as_ref()
            .is_some_and(|touch| touch.left(seconds) <= 0.);
        if spent {
            self.touch.borrow_mut().take();
        }
    }

    /// Remembers the creatures a frame just drew, so the next hover or release
    /// is hit against what is on screen.
    pub fn note(&self, glyphs: Rc<[Glyph]>) {
        *self.glyphs.borrow_mut() = glyphs;
    }

    /// The frame drew `glyphs` and settled its click at `seconds`: keep the
    /// creatures for the pointer, and spend a touch with nothing left to draw.
    pub fn drew(&self, glyphs: Rc<[Glyph]>, seconds: f32) {
        self.note(glyphs);
        self.settle(seconds);
    }

    /// This frame's [`Input`]: where the pointer is and the click it is settling.
    pub fn input(&self) -> Input {
        Input {
            at: self.at(),
            touch: self.touch(),
            air: None,
        }
    }

    /// The creatures the last frame drew, in the order it drew them: what the
    /// pointer is hit against, and what a test drives the pointer onto.
    pub fn noted(&self) -> Rc<[Glyph]> {
        self.glyphs.borrow().clone()
    }

    /// The creature under `point`, in panel pixels, where the last frame drew it.
    pub fn under(&self, point: (f32, f32)) -> Option<Glyph> {
        let glyphs = self.glyphs.borrow();
        picked(&glyphs, point).map(|index| glyphs[index].clone())
    }

    /// Takes the pointer for one frame: `gap` is the box the frame is cut to, in
    /// window pixels, `clip` is the same box in the frame's own pixels, so a
    /// position inside it can be read as a place in the frame, and `seconds` is
    /// the loop's second the frame is drawn at, which a click is stamped with.
    ///
    /// Nothing here stops an event or claims a hitbox: a click over a row is the
    /// row's, exactly as it is with the style off.
    pub fn watch(
        &self,
        gap: Bounds<Pixels>,
        clip: Clip,
        seconds: f32,
        momentum: Option<&Momentum>,
        window: &mut Window,
    ) {
        self.now.set(seconds);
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
            // A press belongs to the creature it lands on and to nothing else,
            // so a drag that began in the gap is not a click on whatever it
            // happens to stop over. Its place is kept whether or not it landed
            // on one, so the release can tell a click from a drag.
            let at = held.panel_point(gap, clip, event.position);
            held.press.set(at);
            *held.pressed.borrow_mut() = held.noted();
        });
        let released = self.clone();
        let hand = momentum.cloned();
        window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
            if phase != DispatchPhase::Capture || event.button != MouseButton::Left {
                return;
            }
            // A drag that comes back to the creature it left was wind, not a click.
            if hand
                .as_ref()
                .is_some_and(|hand| hand.strayed() > super::PITCH)
            {
                released.press.set(None);
            }
            released.let_go(gap, clip, event.position, window, cx);
        });
    }

    /// Ends the press the pointer released at `position`: the press and the
    /// release are the garden's edges, and a click that stayed where it landed
    /// is the click the frames after it draw.
    fn let_go(
        &self,
        gap: Bounds<Pixels>,
        clip: Clip,
        position: Point<Pixels>,
        window: &mut Window,
        cx: &mut App,
    ) {
        // A release ends the press wherever it lands, whether or not it becomes
        // a click, so the edges are the last press and release and nothing
        // outlives its own pair.
        let landed = self.panel_point(gap, clip, position);
        let press = self.press.take();
        self.release.set(landed);
        let Some(landed) = landed else {
            return;
        };
        let glyphs = self.pressed.borrow().clone();
        let under = |point| picked(&glyphs, point);
        // A click is a press and a release on the same creature: a release over
        // a row is the row's, one over another creature is not the press's to
        // take, and one in empty gap opens no row. The same empty-gap click is
        // the ambient gallery's target too, which opens it beside the ripple.
        if let Some(index) = press.and_then(under)
            && under(landed) == Some(index)
        {
            (self.picked)(&glyphs[index].endpoint, &glyphs[index].pane, window, cx);
        }
        // A click stays where it landed. A press that wandered further than a
        // creature is held is a drag, and a drag leaves the garden as it was.
        if !press.is_some_and(|press| near(press, landed)) {
            return;
        }
        // Under reduced motion the scene's clock is held at zero, so a touch
        // stamped on its frame would never age and the held frame would keep
        // the nudge or the ripple forever: leave no touch there. The row a
        // click opens above still opens.
        if cx.reduce_motion() {
            return;
        }
        let touch = touch_of(&glyphs, landed, self.now.get());
        *self.touch.borrow_mut() = Some(touch);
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
