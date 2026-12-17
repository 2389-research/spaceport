// ABOUTME: Check the saved device's address is a separate step that refuses before it dials.
// ABOUTME: Nothing here reaches a server: every refusal is answered in the panel first.
use super::*;
// The panel's own steps: `super::*` also brings the Add Device form's `Step`.
use super::super::manage::Step;
use crate::menu::Page;
use crate::sidebar::layout_tests::fixture_window;
use std::prelude::v1::test;

/// The identity every saved device in these tests holds. Nothing here dials
/// it: an SSH device's pin names its listener, and `Host::new` checks only
/// that form.
fn identity() -> Vec<u8> {
    serde_json::json!({
        "account":"alex","api_revision":31,"endpoint":"unix:///run/user/1000/rex/server.sock",
        "host_id":"machine","instance_id":"fixture","rex_version":"1.0.1",
        "principal":{"uid":1000,"gid":10,"kind":"peer","transport":"unix"}
    })
    .to_string()
    .into_bytes()
}

/// A window on the Devices picker with `devices` saved, as `(target, label)`.
fn picker<'a>(
    devices: &[(&str, &str)],
    cx: &'a mut TestAppContext,
) -> (Entity<SpaceportWindow>, &'a mut VisualTestContext) {
    cx.update(|cx| {
        crate::bind_keys(cx);
        crate::rex_feature::install(true, cx);
        cx.set_global(Devices::default());
        cx.set_global(crate::menu::devices::RexDevices::default());
        for (target, label) in devices {
            let Ok(host) = Host::new(target, label, &identity()) else {
                panic!("invalid fixture identity")
            };
            cx.global_mut::<Devices>().remember(host);
        }
    });
    let (view, cx) = cx.add_window_view(fixture_window);
    cx.simulate_resize(size(px(900.), px(760.)));
    view.update_in(cx, |view, window, cx| {
        view.endpoints[0].connection.target = spaceport_client::ConnectTarget::Local;
        view.command(crate::Command::Sessions, window, cx);
        assert_eq!(view.menu.page, Some(Page::Devices));
    });
    cx.update(|window, cx| crate::sidebar::layout_tests::full_draw(window, cx).clear(cx));
    (view, cx)
}

/// The first saved device's panel, with the address step open and the field
/// holding `typed`.
fn address_step(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext, typed: &str) {
    let Some(row) = cx.debug_bounds("rex-manage-0") else {
        panic!("no manage row for the saved device")
    };
    cx.simulate_click(row.center(), Modifiers::default());
    let Some(change) = cx.debug_bounds("rex-device-address") else {
        panic!("the panel offers no way to change the address")
    };
    cx.simulate_click(change.center(), Modifiers::default());
    cx.update(|window, cx| crate::sidebar::layout_tests::full_draw(window, cx).clear(cx));
    let typed = typed.to_owned();
    view.update(cx, |view, cx| {
        let Some(manage) = view.menu.rex_device.as_ref() else {
            panic!("the address step closed the panel")
        };
        assert_eq!(manage.step, Step::Address);
        manage
            .address
            .update(cx, |input, cx| input.set_text_selected(&typed, cx));
    });
}

#[gpui::test]
fn the_address_step_shows_the_saved_address_and_the_check(cx: &mut TestAppContext) {
    let (view, cx) = picker(&[("lab", "Lab")], cx);
    let Some(row) = cx.debug_bounds("rex-manage-0") else {
        panic!("no manage row for the saved device")
    };
    cx.simulate_click(row.center(), Modifiers::default());
    let Some(change) = cx.debug_bounds("rex-device-address") else {
        panic!("the panel offers no way to change the address")
    };
    cx.simulate_click(change.center(), Modifiers::default());
    cx.update(|window, cx| crate::sidebar::layout_tests::full_draw(window, cx).clear(cx));
    view.read_with(cx, |view, cx| {
        let Some(manage) = view.menu.rex_device.as_ref() else {
            panic!("changing the address closed the panel")
        };
        assert_eq!(manage.step, Step::Address);
        // The field starts on the address the record holds, so a change is
        // not typed from an empty box.
        assert_eq!(manage.address.read(cx).text(), "lab");
        assert!(!manage.writing, "opening the step dialed something");
    });
    for selector in ["rex-device-address-field", "rex-device-address-note"] {
        assert!(cx.debug_bounds(selector).is_some(), "{selector}");
    }
}

#[gpui::test]
fn the_saved_address_is_nothing_to_check_and_steps_back(cx: &mut TestAppContext) {
    let (view, cx) = picker(&[("lab", "Lab")], cx);
    address_step(&view, cx, "lab");
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    view.read_with(cx, |view, cx| {
        let Some(manage) = view.menu.rex_device.as_ref() else {
            panic!("an unchanged address closed the panel")
        };
        assert_eq!(manage.step, Step::Manage);
        assert!(manage.error.is_none());
        assert!(!manage.writing, "an unchanged address was checked");
        assert_eq!(cx.global::<Devices>().hosts[0].target, "lab");
    });
}

#[gpui::test]
fn an_address_another_saved_device_holds_is_refused_before_the_check(cx: &mut TestAppContext) {
    let (view, cx) = picker(&[("lab", "Lab"), ("office", "Office")], cx);
    address_step(&view, cx, "office");
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    view.read_with(cx, |view, cx| {
        let Some(manage) = view.menu.rex_device.as_ref() else {
            panic!("a refused address closed the panel")
        };
        assert_eq!(
            manage.error.as_deref(),
            Some(fl!("add-device-rex-address-taken").as_str())
        );
        // The step stays open on the refused address, and the check that would
        // have dialed it never started.
        assert_eq!(manage.step, Step::Address);
        assert!(!manage.writing);
        assert_eq!(cx.global::<Devices>().hosts[0].target, "lab");
        assert_eq!(cx.global::<Devices>().hosts[1].target, "office");
    });
}

#[gpui::test]
fn an_unusable_address_is_refused_in_the_panel(cx: &mut TestAppContext) {
    let (view, cx) = picker(&[("lab", "Lab")], cx);
    address_step(&view, cx, "not an address\u{7}");
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    view.read_with(cx, |view, cx| {
        let Some(manage) = view.menu.rex_device.as_ref() else {
            panic!("a refused address closed the panel")
        };
        assert_eq!(
            manage.error.as_deref(),
            Some(fl!("add-device-rex-invalid").as_str())
        );
        assert_eq!(manage.step, Step::Address);
        assert!(!manage.writing);
        assert_eq!(cx.global::<Devices>().hosts[0].target, "lab");
    });
}

#[gpui::test]
fn escape_leaves_the_address_step_without_changing_anything(cx: &mut TestAppContext) {
    let (view, cx) = picker(&[("lab", "Lab")], cx);
    address_step(&view, cx, "bench");
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    view.read_with(cx, |view, cx| {
        let Some(manage) = view.menu.rex_device.as_ref() else {
            panic!("the address step's escape closed the panel")
        };
        assert_eq!(manage.step, Step::Manage);
        assert!(manage.error.is_none());
        assert_eq!(cx.global::<Devices>().hosts[0].target, "lab");
    });
    // The panel still goes back to the picker from its own step.
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    view.read_with(cx, |view, cx| {
        assert!(view.menu.rex_device.is_none());
        assert_eq!(cx.global::<Devices>().hosts[0].target, "lab");
    });
}
