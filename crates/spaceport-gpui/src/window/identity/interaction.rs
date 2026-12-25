// ABOUTME: The pointer's way through the badge: the plate it presses, the release that folds it.
// ABOUTME: Nothing here reaches the pane under the badge: its press and its drag stay its own.

//! A badge hangs over the focused pane's cells, so every pointer gesture that
//! lands on its plate is the badge's and none of it is the pane's (PRD §06,
//! IN-01, T06).
//!
//! - A **left press** on the plate is consumed before the terminal sees it, and
//!   takes the plate's pixels and hit testing off the frame while it is in hand:
//!   a reader who starts under the badge gets Peek first. The press remembers
//!   the shape it was made in, the rung the corner measured then and the owner,
//!   so a release inside that shape asks for the fold and a release anywhere
//!   else, on another destination, over a rung that was remeasured under it, or
//!   after a drag past the slop, asks for nothing. Every release is still the
//!   badge's.
//! - **Motion** while a press is in hand follows it, and motion with no button
//!   down starts, holds or ends the tooltip's dwell over the plate.
//! - A **selection drag** that started outside the badge keeps selecting through
//!   it: the plate is not drawn while one is in flight, which is
//!   [`crate::identity::gesture::Control::covered`]'s answer, and no press of the
//!   badge's is recorded to swallow it.
//!
//! Nothing here reads a preference: the press and the dwell are this window's
//! own state and end with it.

use gpui::{Context, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point};

use super::SpaceportWindow;
use crate::identity::allocator::Owner;
use crate::identity::gesture;
use crate::identity::measure::Rect;

impl SpaceportWindow {
    /// The plate under `position`, with the owner it names, in the window's own
    /// coordinates: what a press hits and what the tooltip speaks about. `None`
    /// while nothing is drawn there.
    pub(crate) fn identity_hit(&self, position: Point<Pixels>) -> Option<(Rect, Owner)> {
        let shown = self.identity.shown.as_ref()?;
        let at = self.identity_point(position);
        gesture::covers(shown.rect, at).then(|| (shown.rect, shown.display.commit.owner.clone()))
    }

    /// The owner of the plate the corner last drew, which is the shape the
    /// release in hand lands on: the press itself takes the badge off the frame,
    /// so the last drawn plate is the one under the pointer (PRD §06).
    fn identity_held(&self, position: Point<Pixels>) -> Option<Owner> {
        let plate = self.identity.plate.as_ref()?;
        let at = self.identity_point(position);
        gesture::covers(plate.rect, at).then(|| plate.display.commit.owner.clone())
    }

    /// `position` in the cells box's own coordinates, which the measure step's
    /// plate is stated in.
    fn identity_point(&self, position: Point<Pixels>) -> (f32, f32) {
        let origin = self.bounds.origin;
        (
            f32::from(position.x - origin.x),
            f32::from(position.y - origin.y),
        )
    }

    /// A left press on the badge's plate, consumed here so that no press reaches
    /// the pane under it. Answers whether the press was the badge's.
    pub(crate) fn identity_mouse_down(
        &mut self,
        event: &MouseDownEvent,
        cx: &mut Context<Self>,
    ) -> bool {
        if event.button != MouseButton::Left {
            return false;
        }
        let Some((plate, owner)) = self.identity_hit(event.position) else {
            return false;
        };
        let Some(ladder) = self.identity.current.as_ref().map(|current| current.rect) else {
            return false;
        };
        self.identity
            .control
            .press(plate, ladder, owner, self.identity_point(event.position));
        cx.notify();
        true
    }

    /// The pointer moved: a press in hand follows it, and the dwell that shows
    /// the one tooltip starts, holds or ends over the plate.
    pub(crate) fn identity_mouse_move(&mut self, event: &MouseMoveEvent, cx: &mut Context<Self>) {
        if self.identity.control.pressed() {
            self.identity
                .control
                .moved(self.identity_point(event.position));
        }
        let over = event.pressed_button.is_none() && self.identity_hit(event.position).is_some();
        // The dwell starts from the clock now, not the last frame's: an idle
        // window that drew no frame for a while must not show the tooltip on
        // the first frame after the pointer enters.
        let now = self.identity_start();
        if self.identity.control.hover(over, now) {
            cx.notify();
        }
    }

    /// A left release: one inside the plate the press was made on folds the
    /// badge's size, and every other release cancels it. Either way the click
    /// was the badge's, and answers whether it was.
    pub(crate) fn identity_mouse_up(
        &mut self,
        event: &MouseUpEvent,
        cx: &mut Context<Self>,
    ) -> bool {
        if !self.identity.control.pressed() || event.button != MouseButton::Left {
            return false;
        }
        let hit = self.identity_held(event.position);
        let ladder = self.identity.current.as_ref().map(|current| current.rect);
        if self
            .identity
            .control
            .released(hit, ladder, self.identity_point(event.position))
        {
            self.toggle_identity_size(cx);
        }
        cx.notify();
        true
    }

    /// Toggle Session Identity Size, from the badge's own click or from the
    /// command palette (IN-02): folds the plate to the tab, or asks for the
    /// plate again from the rung the ladder drew last frame.
    pub(crate) fn toggle_identity_size(&mut self, cx: &mut Context<Self>) {
        self.identity.control.toggle(self.identity.drawn);
        cx.notify();
    }

    /// Whether the pointer rests on the badge's plate, so its pane receives no
    /// hover report for cells the badge covers.
    pub(crate) fn identity_over(&self, position: Point<Pixels>) -> bool {
        self.identity_hit(position).is_some()
    }
}
