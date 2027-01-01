//! Brief motion for things that come and go in the window chrome: tabs, the
//! notes panel, notes. Each is a function of when it started and the time
//! now, so a frame never depends on the one before it, and a view keeps
//! drawing frames only while something is still moving.
//!
//! The clock they are measured by, and how long each takes, are
//! [`spaceport_motion`]'s, so code below this crate can time a motion too.
use gpui::{
    AnimationElement, AnimationExt, Div, ElementId, IntoElement, ParentElement, Pixels, Styled, div,
};
pub(crate) use spaceport_motion::{
    ENTER, LEAVE, Toggle, duration, is_slow, now, progress, set_slow, ticks,
};
pub(crate) use spaceport_widgets::motion::pop_in;
use std::{cell::Cell, rc::Rc, time::Instant};

mod system;
pub(crate) use system::follow as follow_system;

#[cfg(test)]
mod tests;

/// Layout and scroll tracking must agree on when a disclosure is open.
/// Unit tests show the full content immediately.
pub(crate) fn unfold_progress(since: Instant) -> Option<f32> {
    if cfg!(test) {
        return None;
    }
    progress(since, now(), duration(ENTER))
}

/// The self-timed progress an element may draw at GPUI's step `k`: `None`
/// once GPUI's own animation reports `k == 1` (its at-rest / last frame), so
/// a motion that times itself from `since` still settles instead of freezing
/// mid-way when only that frame is drawn — which is the single frame Reduce
/// Motion draws (ID-05, MT-02).
fn at_gpui_step(k: f32, progress: Option<f32>) -> Option<f32> {
    progress.filter(|_| k < 1.)
}

/// A disclosure opening, such as a device unfolding its sessions: the space
/// grows from nothing to the content's height while the content fades in,
/// so the rows around it move smoothly instead of jumping and then
/// settling. The content lays out at its full height inside a clip;
/// `height` keeps that height from the frame before, which is what the
/// space grows towards (the first frame, still unmeasured, shows nothing).
/// Once open it is the content's own height, so rows added later show at
/// once. `from` is how open it already was, when it reverses a [`fold`]
/// that had not finished.
///
/// How far it has come is a function of `since`, when it began to open, not
/// of when this element first drew: drawn again elsewhere, as the device
/// picker is beneath a dialog, it carries on rather than opening again. The
/// animation only keeps frames coming while it moves. Unit tests see it open.
pub(crate) fn unfold(
    content: impl IntoElement,
    id: impl Into<ElementId>,
    height: Rc<Cell<Pixels>>,
    since: Instant,
    from: f32,
) -> AnimationElement<Div> {
    let measured = height.clone();
    div()
        // In a list of capped height, it keeps its size as rows do.
        .flex_none()
        .flex()
        .flex_col()
        .overflow_hidden()
        .on_children_prepainted(move |bounds, _, _| {
            if let Some(content) = bounds.first() {
                measured.set(content.size.height);
            }
        })
        .child(div().flex_none().child(content))
        .with_animation(
            id,
            gpui::Animation::new(duration(ENTER)),
            // GPUI's own `k` reaching 1 means it asks for no more frames, so
            // the motion has to be over by then: under Reduce Motion that is
            // at once.
            move |element, k| match at_gpui_step(k, unfold_progress(since)) {
                Some(k) => {
                    let shown = from + (1. - from) * k;
                    element.h(height.get() * shown).opacity(shown)
                }
                None => element,
            },
        )
}

/// A disclosure closing, [`unfold`] run backwards: the space shrinks from
/// `height`, how tall it was when it began to close at `since`, to nothing
/// while the content fades out, so the rows below move back up instead of
/// jumping. Like [`unfold`], it follows `since`, not its first frame. Its
/// caller stops drawing it once [`LEAVE`] has passed. Unit tests never draw
/// it, as they see a fold finished at once.
pub(crate) fn fold(
    content: impl IntoElement,
    id: impl Into<ElementId>,
    height: Pixels,
    since: Instant,
) -> AnimationElement<Div> {
    div()
        .flex_none()
        .flex()
        .flex_col()
        .overflow_hidden()
        .child(div().flex_none().child(content))
        .with_animation(
            id,
            gpui::Animation::new(duration(LEAVE)),
            move |element, k| {
                // As in `unfold`, over once GPUI's `k` reaches 1.
                let shown =
                    1. - at_gpui_step(k, progress(since, now(), duration(LEAVE))).unwrap_or(1.);
                element.h(height * shown).opacity(shown)
            },
        )
}
