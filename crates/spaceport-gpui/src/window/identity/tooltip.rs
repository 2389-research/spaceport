// ABOUTME: The badge's one tooltip: the facts of the identity it draws, once the pointer rests.
// ABOUTME: One box with no hover expansion, dismissed on pointer exit, Escape and activation.

//! PRD §06's one tooltip. After the pointer has rested on the badge for its
//! 450 ms dwell the window says what the plate is, in full, in one box:
//! the safe label ID-01 resolved, the host, the tab, the code ID-02 allocated,
//! the agent's own status word and what a click does. Nothing here expands the
//! badge, and nothing is said beside it: the plate's own parts stay as measured.
//!
//! Every fact comes from the [`Commit`] the frame drew and the snapshot that
//! frame read, so the tooltip cannot name a destination the badge is not
//! showing, and every word is either the window's localized one or the daemon's
//! bounded status label. The box stands
//! below the plate while the cells leave room for it and above it otherwise,
//! keeps inside them either way, and is the pointer's only: the window's own
//! [`SpaceportWindow::identity_clock`] ends the dwell, and Escape dismisses it
//! without the key reaching the pane.

use gpui::{prelude::*, *};
use std::time::Instant;

use super::SpaceportWindow;
use super::wording;
use crate::identity::measure::Placement;

/// How far the tooltip stands off the plate it speaks about.
const GAP: f32 = 8.;

/// The width its lines wrap inside.
const WIDTH: f32 = 260.;

/// The padding inside its plate.
const PADDING: f32 = 8.;

/// The height one line of its text is laid out at, above the interface size.
const LINE: f32 = 6.;

impl SpaceportWindow {
    /// The one tooltip the badge shows, or `None` while the pointer is
    /// elsewhere, before its dwell is up, or after Escape or an activation
    /// dismissed it.
    pub(super) fn identity_tooltip(&self, placement: &Placement, now: Instant) -> Option<Div> {
        if !self.identity.control.tip(now) {
            return None;
        }
        let status = wording::focused_status(self);
        let lines = wording::tooltip_lines(placement, status.as_deref());
        let plate = placement.rect;
        let size = self.bounds.size;
        let window_width = f32::from(size.width);
        let height = f32::from(size.height);
        // A plate at the physical upper right aligns the box's right edge with
        // its own, and the box keeps inside the cells it hangs over: on a cells
        // box narrower than the box it shrinks to fit rather than spilling past
        // the right edge.
        let box_width = WIDTH.min((window_width - 2. * GAP).max(0.));
        let left = (plate.right - box_width)
            .min((window_width - box_width - GAP).max(GAP))
            .max(GAP);
        let below = plate.bottom + GAP;
        let rows = lines.len() as f32 * (self.config.ui.size + LINE) + 2. * PADDING;
        let fits_below = below + rows <= height - GAP;
        Some(
            div()
                .debug_selector(|| "identity-tooltip".into())
                .absolute()
                .left(px(left))
                .map(|box_| {
                    if fits_below {
                        box_.top(px(below))
                    } else {
                        box_.bottom(px(height - plate.top + GAP))
                    }
                })
                .w(px(box_width))
                .p(px(PADDING))
                .flex()
                .flex_col()
                .gap(px(2.))
                .rounded(px(crate::config::corners::CONTROL))
                .border_1()
                .border_color(rgb(self.theme.active))
                .bg(rgb(self.theme.surface))
                .text_size(px(self.config.ui.size))
                .text_color(rgb(self.theme.foreground))
                .whitespace_normal()
                .children(lines.into_iter().enumerate().map(|(index, line)| {
                    div()
                        .debug_selector(move || format!("identity-tip-line-{index}"))
                        .flex_none()
                        .when(index == 0, |line| line.font_weight(FontWeight::SEMIBOLD))
                        .child(crate::sidebar::label_text(&line))
                })),
        )
    }
}
