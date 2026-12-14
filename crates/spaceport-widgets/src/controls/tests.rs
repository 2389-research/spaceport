//! The controls draw where a caller puts them, and the switch keeps the
//! shared mark's scale and the row's height.

use super::*;
use core::prelude::v1::test;
use spaceport_settings::Theme;
use std::{cell::Cell, rc::Rc};

/// What the controls report, as the caller that owns the clicks records it.
#[derive(Default)]
struct Harness {
    flipped: Rc<Cell<u8>>,
    labelled: Rc<Cell<u8>>,
    pressed: Rc<Cell<u8>>,
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::default();
        let pressed = self.pressed.clone();
        let flipped = self.flipped.clone();
        let labelled = self.labelled.clone();
        div()
            .size_full()
            .child(
                button(&theme, "controls-button", "Reload", true)
                    .on_click(move |_, _, _| pressed.set(pressed.get() + 1)),
            )
            .child(button(&theme, "controls-button-off", "Reload", false))
            .child(
                switch_track(&theme, "controls-switch", true, true)
                    .on_click(move |_, _, _| flipped.set(flipped.get() + 1)),
            )
            .child(switch_track(&theme, "controls-switch-off", false, false))
            .child(
                switch_row(&theme, "controls-row", "Copy on select", true, true)
                    .on_click(move |_, _, _| labelled.set(labelled.get() + 1)),
            )
    }
}

fn bounds(cx: &mut VisualTestContext, selector: &'static str) -> Bounds<Pixels> {
    cx.debug_bounds(selector)
        .unwrap_or_else(|| panic!("missing control: {selector}"))
}

/// Refresh and draw one frame of the harness.
fn draw(cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
    });
}

#[gpui::test]
fn a_button_draws_its_label_and_answers_its_caller(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|_, _| Harness::default());
    draw(cx);
    draw(cx);

    let enabled = bounds(cx, "controls-button");
    let disabled = bounds(cx, "controls-button-off");
    assert!(enabled.size.width > px(0.), "{enabled:?}");
    // The enabled flag changes the paint, not the room the same label takes.
    assert_eq!(enabled.size, disabled.size);

    let pressed = view.read_with(cx, |harness, _| harness.pressed.get());
    cx.simulate_click(enabled.center(), Default::default());
    cx.run_until_parked();
    assert_eq!(
        view.read_with(cx, |harness, _| harness.pressed.get()),
        pressed + 1
    );
}

#[gpui::test]
fn the_switch_track_is_the_shared_switch_at_the_row_scale(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|_, _| Harness::default());
    draw(cx);
    draw(cx);

    // `toggles::switch` at 20 px high: about 1.64 times as wide, in both states.
    let on = bounds(cx, "controls-switch");
    assert_eq!((on.size.width, on.size.height), (px(33.), px(20.)));
    let off = bounds(cx, "controls-switch-off");
    assert_eq!((off.size.width, off.size.height), (px(33.), px(20.)));

    cx.simulate_click(on.center(), Default::default());
    cx.run_until_parked();
    assert_eq!(view.read_with(cx, |harness, _| harness.flipped.get()), 1);
}

#[gpui::test]
fn a_switch_row_keeps_the_row_height_and_puts_the_switch_at_its_end(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|_, _| Harness::default());
    draw(cx);
    draw(cx);

    let row = bounds(cx, "controls-row");
    assert!(row.size.height >= px(ROW_HEIGHT), "{row:?}");
    let track = bounds(cx, "controls-row-toggle");
    assert!(
        track.right() <= row.right() && track.right() > row.center().x,
        "{track:?} in {row:?}"
    );

    // The whole row is the switch, not only its track.
    cx.simulate_click(row.center(), Default::default());
    cx.run_until_parked();
    assert_eq!(view.read_with(cx, |harness, _| harness.labelled.get()), 1);
}
