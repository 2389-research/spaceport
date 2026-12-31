//! The ambient layer's empty space as the ambient gallery's click target: a
//! click on the gap the rows leave opens the gallery, and the pointer shows it
//! can over that box and nowhere else.
//!
//! The target is the same `sidebar-ambient-gap` box the garden takes the
//! pointer with: the box the frame is cut to, which exists only while the
//! layer draws a figure in a gap. A style that is off mounts no layer, a
//! panel whose rows fill it draws no figure, and a frame with nothing above
//! its floor is boxed nothing at all, so all of those offer no target.
//!
//! Nothing here claims a hitbox or makes an accessibility node: the listeners
//! are the window's own, registered in the capture phase as the garden's
//! playfield registers them, and none of them stops an event. A row therefore
//! keeps every click outside the gap exactly as it does with the style off,
//! and the layer adds no node to the accessibility tree for any style.
//!
//! A click is a press and a release within [`SLOP`] pixels of it, both inside
//! the gap, and — for the garden — neither on a creature, whose click is its
//! row's own. The garden's ripple still plays for the same click: the scene's
//! touch and the gallery's opening do not exclude each other.

use super::draw::Clip;
use super::garden::Playfield;
use super::momentum::Momentum;
use gpui::{
    App, Bounds, CursorStyle, DispatchPhase, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, Pixels, Point, Window, point, px,
};
use std::{cell::Cell, rc::Rc};

/// How near the release has to land to the press for the pair to be a click,
/// in pixels: a press that wandered further is a drag, and a drag opens
/// nothing.
const SLOP: f32 = 6.;

/// The view draws again when the pointer enters or leaves the gap, so the
/// cursor affordance follows it even on a held frame.
type Moved = dyn Fn(&mut App);
/// What a click on the gap runs: opening the ambient gallery.
type Opened = dyn Fn(&mut Window, &mut App);
/// Whether a surface over the panel — an open menu or gallery — owns the
/// press, in which case the click is left to it.
type Covered = dyn Fn(&mut App) -> bool;

/// The gap box as the ambient gallery's click target. Every clone reads and
/// writes the same state.
#[derive(Clone)]
pub struct GapTarget {
    /// Where the pointer is inside the gap box, or `None` while it is anywhere
    /// else: what the cursor affordance follows.
    at: Rc<Cell<Option<(f32, f32)>>>,
    /// Where the press landed inside the gap box, or `None` while no press is
    /// held there: a release pairs with the press only when both landed in
    /// the gap, clear of every garden creature.
    press: Rc<Cell<Option<(f32, f32)>>>,
    /// The cursor the last painted gap offered the window, or `None` while no
    /// affordance was shown.
    cursor: Rc<Cell<Option<CursorStyle>>>,
    moved: Rc<Moved>,
    opened: Rc<Opened>,
    covered: Rc<Covered>,
}

impl GapTarget {
    /// A target that reports through `moved`, opens the gallery through
    /// `opened`, and leaves the press to an overlay while `covered`.
    pub fn new(
        moved: impl Fn(&mut App) + 'static,
        opened: impl Fn(&mut Window, &mut App) + 'static,
        covered: impl Fn(&mut App) -> bool + 'static,
    ) -> Self {
        Self {
            at: Rc::new(Cell::new(None)),
            press: Rc::new(Cell::new(None)),
            cursor: Rc::new(Cell::new(None)),
            moved: Rc::new(moved),
            opened: Rc::new(opened),
            covered: Rc::new(covered),
        }
    }

    /// Whether the pointer is inside the gap box the last frame watched.
    pub fn hovered(&self) -> bool {
        self.at.get().is_some()
    }

    /// Whether a surface over the panel — an open menu or gallery — owns a
    /// press right now, the question the gap's own click check asks. The
    /// weather's press watch reads the same rule, so a press a surface took
    /// does not ripple the field behind it.
    pub fn covered(&self) -> Rc<dyn Fn(&mut App) -> bool> {
        self.covered.clone()
    }

    /// The cursor affordance the last painted gap offered, or `None` while it
    /// offered none.
    pub fn cursor(&self) -> Option<CursorStyle> {
        self.cursor.get()
    }

    /// Clears the pointer the gap last recorded: a frame with no gap box
    /// registers no listener to see the pointer leave it, so the layer calls
    /// this whenever it draws no box or no layer at all. `hovered` is false
    /// and no cursor is offered until a new move over a box arrives.
    pub fn idle(&self) {
        self.at.set(None);
        self.press.set(None);
        self.cursor.set(None);
    }

    /// Takes the pointer over `gap` for one frame: `gap` is the box in window
    /// pixels, `clip` is the same box in the frame's own pixels so a place in
    /// it can be read as a place in the frame, and `playfield` is the garden's,
    /// whose creatures keep their own clicks. A press that threw or caught the
    /// scene through `momentum` is no click.
    ///
    /// Nothing here stops an event or claims a hitbox: a click over a row is
    /// the row's, exactly as it is with the style off.
    pub fn watch(
        &self,
        gap: Bounds<Pixels>,
        clip: Clip,
        playfield: Option<&Playfield>,
        momentum: Option<&Momentum>,
        window: &mut Window,
    ) {
        let moved = self.clone();
        window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
            if phase != DispatchPhase::Capture {
                return;
            }
            let before = moved.hovered();
            moved.at.set(in_box(gap, event.position));
            if moved.hovered() != before {
                (moved.moved)(cx);
            }
        });
        let pressed = self.clone();
        let garden = playfield.cloned();
        window.on_mouse_event(move |event: &MouseDownEvent, phase, _, cx| {
            if phase != DispatchPhase::Capture || event.button != MouseButton::Left {
                return;
            }
            let press = in_box(gap, event.position)
                .filter(|_| !(pressed.covered)(cx))
                .filter(|_| !on_creature(garden.as_ref(), gap, clip, event.position));
            pressed.press.set(press);
        });
        let released = self.clone();
        let garden = playfield.cloned();
        let hand = momentum.cloned();
        window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
            if phase != DispatchPhase::Capture || event.button != MouseButton::Left {
                return;
            }
            let press = released.press.take();
            let landed = in_box(gap, event.position)
                .filter(|_| !on_creature(garden.as_ref(), gap, clip, event.position));
            if let (Some(press), Some(landed)) = (press, landed)
                && near(press, landed)
                && !hand.as_ref().is_some_and(Momentum::played)
            {
                (released.opened)(window, cx);
            }
        });
    }

    /// Offers the pointer over `gap` for this frame: the pointing hand while
    /// the recorded pointer is still inside the box and no overlay owns the
    /// click, `dragging` while a hand has hold of the scene wherever it has gone,
    /// and nothing anywhere else. Reading the box the frame is drawing
    /// keeps a place an earlier box recorded from showing the hand after the
    /// box moved or reappeared without a new mouse move. Called from the gap's
    /// own paint, so the frame carries the cursor and the layer adds no
    /// hitbox.
    pub fn offer(
        &self,
        gap: Bounds<Pixels>,
        dragging: Option<CursorStyle>,
        cx: &mut App,
        window: &mut Window,
    ) {
        let inside = self
            .at
            .get()
            .is_some_and(|(x, y)| gap.contains(&point(px(x), px(y))));
        let hand = (inside && !(self.covered)(cx)).then_some(CursorStyle::PointingHand);
        let style = dragging.or(hand);
        self.cursor.set(style);
        if let Some(style) = style {
            window.set_window_cursor_style(style);
        }
    }
}

/// `position`, in window pixels, inside `gap` as its two coordinates, or
/// `None` while it is outside the box.
fn in_box(gap: Bounds<Pixels>, position: Point<Pixels>) -> Option<(f32, f32)> {
    gap.contains(&position)
        .then(|| (f32::from(position.x), f32::from(position.y)))
}

/// Whether `position` lands on a garden creature: the playfield reports its
/// creatures in the frame's own pixels, so the window place is read as the
/// same place in the frame.
fn on_creature(
    playfield: Option<&Playfield>,
    gap: Bounds<Pixels>,
    clip: Clip,
    position: Point<Pixels>,
) -> bool {
    let Some(playfield) = playfield else {
        return false;
    };
    let local = position - gap.origin;
    let place = (f32::from(local.x) + clip.x, f32::from(local.y) + clip.y);
    playfield.under(place).is_some()
}

/// Whether `point` landed near enough `place` to be its click.
fn near(place: (f32, f32), point: (f32, f32)) -> bool {
    let (dx, dy) = (point.0 - place.0, point.1 - place.1);
    dx * dx + dy * dy <= SLOP * SLOP
}
