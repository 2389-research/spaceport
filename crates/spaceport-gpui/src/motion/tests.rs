//! A disclosure opened or closed under the system's Reduce Motion draws
//! finished at once: GPUI renders its one at-rest frame and asks for no more.

use super::*;
use gpui::{Context, InteractiveElement as _, IntoElement, Render, TestAppContext, Window, px};

/// A window holding one disclosure, unfolded or folded from `since`.
struct Disclosure {
    since: Instant,
    folded: bool,
}

impl Render for Disclosure {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let content = || div().h(px(40.));
        let disclosure = if self.folded {
            fold(content(), "disclosure-fold", px(40.), self.since)
        } else {
            unfold(
                content(),
                "disclosure-unfold",
                Rc::new(Cell::new(px(40.))),
                self.since,
                0.,
            )
        };
        // The host takes the disclosure's height, not the window's.
        div().flex().flex_col().items_start().child(
            div()
                .debug_selector(|| "disclosure-host".into())
                .child(disclosure),
        )
    }
}

/// Under Reduce Motion GPUI draws a motion once and asks for no more frames,
/// so that one frame has to show the disclosure finished: a fold closed and an
/// unfold open.
#[gpui::test]
fn a_disclosure_is_finished_at_once_under_reduced_motion(cx: &mut TestAppContext) {
    for reduced in [false, true] {
        cx.update(|cx| cx.set_reduce_motion(reduced));
        // In the future, so the one frame the test draws sees elapsed zero
        // (the fold has only begun) whatever the host's load.
        let since = now() + std::time::Duration::from_secs(1);
        let (_, cx) = cx.add_window_view(|_, _| Disclosure {
            since,
            folded: true,
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));
        let folded = cx
            .debug_bounds("disclosure-host")
            .map(|bounds| f32::from(bounds.size.height));
        let closed = folded.is_some_and(|height| height == 0.);
        // Without Reduce Motion the fold has only begun.
        assert_eq!(closed, reduced, "fold {folded:?}");

        let (_, cx) = cx.add_window_view(|_, _| Disclosure {
            since,
            folded: false,
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));
        let unfolded = cx
            .debug_bounds("disclosure-host")
            .map(|bounds| f32::from(bounds.size.height));
        // Unit tests see a disclosure open, so the at-rest frame is open too.
        assert_eq!(unfolded, Some(40.), "unfold {unfolded:?}");
    }
}

/// The step seam both self-timed motions share: GPUI's `k == 1` is the
/// at-rest frame, so the motion is over there whatever `since` says; before
/// it the motion's own progress stands.
#[::std::prelude::v1::test]
fn a_self_timed_motion_is_over_at_gpui_last_step() {
    assert_eq!(at_gpui_step(1., Some(0.25)), None);
    assert_eq!(at_gpui_step(1., Some(0.)), None);
    assert_eq!(at_gpui_step(0.5, Some(0.25)), Some(0.25));
    assert_eq!(at_gpui_step(0., Some(1.)), Some(1.));
    assert_eq!(at_gpui_step(0.5, None), None);
    assert_eq!(at_gpui_step(1., None), None);
}
