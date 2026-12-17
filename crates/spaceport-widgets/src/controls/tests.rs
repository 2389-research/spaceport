//! The controls draw where a caller puts them, and the switch keeps the
//! shared mark's scale and the row's height. The button's caller decides
//! whether a press does anything. Each checkbox row exposes its checked
//! state and the role supplied by the dialog or menu.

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
    ticked: Rc<Cell<u8>>,
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::default();
        let pressed = self.pressed.clone();
        let flipped = self.flipped.clone();
        let labelled = self.labelled.clone();
        let ticked = self.ticked.clone();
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
                switch_row(
                    &theme,
                    px(12.),
                    "controls-row",
                    "Copy on select",
                    true,
                    true,
                )
                .on_click(move |_, _, _| labelled.set(labelled.get() + 1)),
            )
            .child(
                checkbox_row(
                    &theme,
                    div()
                        .id("controls-checkbox")
                        .debug_selector(|| "controls-checkbox".into()),
                    "Do not ask again",
                    true,
                    16.,
                    Role::CheckBox,
                )
                .child("Do not ask again")
                .on_click(move |_, _, _| ticked.set(ticked.get() + 1)),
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

/// The switch row words its label at the size its caller asks for: the widget
/// keeps no size of its own, so a page drawing at a larger UI size says so.
#[gpui::test]
fn a_switch_row_draws_its_label_at_the_caller_s_size(cx: &mut TestAppContext) {
    struct Sized;

    impl Render for Sized {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let theme = Theme::default();
            div()
                .size_full()
                .child(switch_row(
                    &theme,
                    px(12.),
                    "row-default",
                    "Copy on select",
                    true,
                    true,
                ))
                .child(switch_row(
                    &theme,
                    px(20.),
                    "row-larger",
                    "Copy on select",
                    true,
                    true,
                ))
        }
    }

    let (_, cx) = cx.add_window_view(|_, _| Sized);
    draw(cx);
    draw(cx);
    let default = f32::from(bounds(cx, "row-default-label").size.height);
    let larger = f32::from(bounds(cx, "row-larger-label").size.height);
    assert!(
        larger > default * 1.4,
        "the label draws at {larger} px, from {default} px"
    );
}

/// One button whose caller words it once and attaches its handler only while it
/// is enabled, as the settings pages do.
#[derive(Default)]
struct GatedButton {
    enabled: bool,
    presses: Rc<Cell<u8>>,
}

impl Render for GatedButton {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::default();
        let enabled = self.enabled;
        let presses = self.presses.clone();
        div().size_full().child(
            button(&theme, "gated-button", "Save", enabled).when(enabled, |button| {
                button.on_click(move |_, _, _| presses.set(presses.get() + 1))
            }),
        )
    }
}

#[gpui::test]
fn a_disabled_button_answers_no_click(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|_, _| GatedButton::default());
    draw(cx);
    draw(cx);

    // The disabled flag is an announcement; the caller's missing handler is
    // what leaves the press with nothing to run.
    let off = bounds(cx, "gated-button");
    cx.simulate_click(off.center(), Default::default());
    cx.run_until_parked();
    assert_eq!(view.read_with(cx, |gate, _| gate.presses.get()), 0);

    view.update(cx, |gate, cx| {
        gate.enabled = true;
        cx.notify();
    });
    cx.run_until_parked();
    draw(cx);
    draw(cx);
    // Enabling the button changes the paint and the handler, not its room.
    let on = bounds(cx, "gated-button");
    assert_eq!(on.size, off.size);
    cx.simulate_click(on.center(), Default::default());
    cx.run_until_parked();
    assert_eq!(view.read_with(cx, |gate, _| gate.presses.get()), 1);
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

#[test]
fn a_checkbox_row_announces_its_name_and_checked_state_with_the_role_it_is_given() {
    use gpui::{
        Element, IntoElement,
        accesskit::{Node, Toggled},
    };
    let theme = Theme::default();
    for (checked, toggled) in [(true, Toggled::True), (false, Toggled::False)] {
        let element = checkbox_row(
            &theme,
            div().id("controls-checkbox"),
            "Do not ask again",
            checked,
            16.,
            Role::CheckBox,
        )
        .into_element();
        let role = element
            .a11y_role()
            .unwrap_or_else(|| panic!("the checkbox row has a role"));
        let mut node = Node::new(role);
        element.write_a11y_info(&mut node);
        assert_eq!(node.role(), Role::CheckBox);
        assert_eq!(node.label(), Some("Do not ask again"));
        assert_eq!(node.toggled(), Some(toggled));
    }

    // A menu keeps the menu item's role, so the same row is not read out as a
    // dialog's checkbox.
    let element = checkbox_row(
        &theme,
        div().id("controls-menu-checkbox"),
        "Mute device",
        true,
        16.,
        Role::MenuItemCheckBox,
    )
    .into_element();
    let role = element
        .a11y_role()
        .unwrap_or_else(|| panic!("the checkbox row has a role"));
    let mut node = Node::new(role);
    element.write_a11y_info(&mut node);
    assert_eq!(node.role(), Role::MenuItemCheckBox);
    assert_eq!(node.toggled(), Some(Toggled::True));
}

#[gpui::test]
fn a_checkbox_row_is_one_whole_row_target_around_the_mark(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|_, _| Harness::default());
    draw(cx);
    draw(cx);

    // Room for the mark, and the click is the caller's, taken anywhere in the
    // row rather than only on the mark.
    let row = bounds(cx, "controls-checkbox");
    assert!(row.size.height >= px(16.), "{row:?}");
    cx.simulate_click(row.center(), Default::default());
    cx.run_until_parked();
    assert_eq!(view.read_with(cx, |harness, _| harness.ticked.get()), 1);
}
