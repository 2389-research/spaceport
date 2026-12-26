// ABOUTME: Open a saved Rex device's panel from the picker and refuse changes there.
// ABOUTME: Nothing here writes: a change the panel refuses must leave the saved record alone.
use super::*;
use crate::menu::Page;
use crate::rex::restore::tests::{saved, saved_record};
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

/// Scrolls the picker's list to its end, where the saved devices stand. The
/// rows name the server version they answered with, so a device that has
/// answered sits below the fold of a short window until the list is scrolled
/// to it, as it does in the window.
fn scroll_to_devices(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) {
    view.update_in(cx, |view, _, cx| {
        let end = view.menu.devices_scroll.max_offset();
        view.menu.devices_scroll.set_offset(point(px(0.), -end.y));
        cx.notify();
    });
    cx.update(|window, cx| crate::sidebar::layout_tests::full_draw(window, cx).clear(cx));
}

#[gpui::test]
fn the_manage_row_opens_the_panel_and_escape_returns_to_the_picker(cx: &mut TestAppContext) {
    let (view, cx) = picker(&[("lab", "Lab")], cx);
    let Some(row) = cx.debug_bounds("rex-manage-0") else {
        panic!("no manage row for the saved device")
    };
    cx.simulate_click(row.center(), Modifiers::default());
    view.read_with(cx, |view, _| {
        let Some(manage) = view.menu.rex_device.as_ref() else {
            panic!("the manage row opened no panel")
        };
        // The label and the identity it never changes are both there.
        assert_eq!(manage.label, "Lab");
        assert_eq!(manage.target, "lab");
        assert!(!manage.writing && !manage.forgetting());
    });
    // The panel paints the name, the enable switch, the automatic switch, the
    // order and its two ways out.
    cx.update(|window, cx| crate::sidebar::layout_tests::full_draw(window, cx).clear(cx));
    for selector in [
        "rex-device-label",
        "rex-device-enabled",
        "rex-device-automatic",
        "rex-device-up",
        "rex-device-down",
        "rex-device-forget",
        "rex-device-submit",
    ] {
        assert!(cx.debug_bounds(selector).is_some(), "{selector}");
    }
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    view.read_with(cx, |view, cx| {
        assert!(view.menu.rex_device.is_none(), "the panel stayed open");
        assert_eq!(view.menu.page, Some(Page::Devices), "the picker closed");
        assert_eq!(cx.global::<Devices>().hosts.len(), 1);
    });
}

#[gpui::test]
fn a_name_another_saved_device_holds_is_refused_without_writing(cx: &mut TestAppContext) {
    let (view, cx) = picker(&[("lab", "Lab"), ("office", "Office")], cx);
    let Some(row) = cx.debug_bounds("rex-manage-0") else {
        panic!("no manage row for the saved device")
    };
    cx.simulate_click(row.center(), Modifiers::default());
    cx.simulate_input("Office");
    cx.run_until_parked();
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    view.read_with(cx, |view, cx| {
        let Some(manage) = view.menu.rex_device.as_ref() else {
            panic!("the panel closed on a refused name")
        };
        assert_eq!(
            manage.error.as_deref(),
            Some(fl!("add-device-rex-label-taken").as_str())
        );
        // The saved name is the one the record still holds, and no write was
        // started for the refused one.
        assert_eq!(manage.label, "Lab");
        assert!(!manage.writing);
        let saved = cx.global::<Devices>().hosts.clone();
        assert_eq!(saved[0].label, "Lab");
    });
}

#[gpui::test]
fn an_unusable_name_is_refused_in_the_panel(cx: &mut TestAppContext) {
    let (view, cx) = picker(&[("lab", "Lab")], cx);
    let Some(row) = cx.debug_bounds("rex-manage-0") else {
        panic!("no manage row for the saved device")
    };
    cx.simulate_click(row.center(), Modifiers::default());
    view.update(cx, |view, cx| {
        let Some(manage) = view.menu.rex_device.as_ref() else {
            panic!("the manage row opened no panel")
        };
        // A control character is not a name any saved device can hold.
        manage
            .input
            .update(cx, |input, cx| input.set_text_selected("bench\u{7}", cx));
    });
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    view.read_with(cx, |view, _| {
        let Some(manage) = view.menu.rex_device.as_ref() else {
            panic!("the panel closed on an unusable name")
        };
        assert_eq!(
            manage.error.as_deref(),
            Some(fl!("add-device-rex-label-invalid").as_str())
        );
        assert_eq!(manage.label, "Lab");
        assert!(!manage.writing);
    });
}

#[gpui::test]
fn an_unchanged_name_closes_the_panel_and_writes_nothing(cx: &mut TestAppContext) {
    let (view, cx) = picker(&[("lab", "Lab")], cx);
    let Some(row) = cx.debug_bounds("rex-manage-0") else {
        panic!("no manage row for the saved device")
    };
    cx.simulate_click(row.center(), Modifiers::default());
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    view.read_with(cx, |view, cx| {
        assert!(view.menu.rex_device.is_none());
        assert_eq!(view.menu.page, Some(Page::Devices));
        assert_eq!(cx.global::<Devices>().hosts[0].label, "Lab");
    });
}

#[gpui::test]
fn forgetting_asks_first_and_cancelling_keeps_the_device(cx: &mut TestAppContext) {
    let (view, cx) = picker(&[("lab", "Lab")], cx);
    let Some(row) = cx.debug_bounds("rex-manage-0") else {
        panic!("no manage row for the saved device")
    };
    cx.simulate_click(row.center(), Modifiers::default());
    let Some(forget) = cx.debug_bounds("rex-device-forget") else {
        panic!("the panel offers no way to forget the device")
    };
    cx.simulate_click(forget.center(), Modifiers::default());
    cx.update(|window, cx| crate::sidebar::layout_tests::full_draw(window, cx).clear(cx));
    view.read_with(cx, |view, _| {
        let Some(manage) = view.menu.rex_device.as_ref() else {
            panic!("forgetting closed the panel without confirming")
        };
        assert!(manage.forgetting());
        assert!(!manage.writing, "asking wrote the catalog");
    });
    // The confirmation names what it removes and what it leaves running.
    assert!(
        cx.debug_bounds("rex-device-forget-note").is_some(),
        "the confirmation says nothing about what it removes"
    );
    // Escape goes back to the device, not out of the picker, so a confirmed
    // removal is never one keystroke away from a Connect.
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    view.read_with(cx, |view, cx| {
        assert!(
            view.menu
                .rex_device
                .as_ref()
                .is_some_and(|manage| !manage.forgetting())
        );
        assert_eq!(cx.global::<Devices>().hosts.len(), 1);
    });
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    view.read_with(cx, |view, cx| {
        assert!(view.menu.rex_device.is_none());
        assert_eq!(cx.global::<Devices>().hosts.len(), 1);
        assert_eq!(cx.global::<Devices>().hosts[0].target, "lab");
    });
}

#[gpui::test]
fn managing_a_connected_device_leaves_it_connected(cx: &mut TestAppContext) {
    let (view, cx) = picker(&[("lab", "Lab")], cx);
    cx.update(|_, cx| {
        let mut monitor = Monitor::alongside_herdr();
        monitor.device = Some("lab".into());
        monitor.publish(crate::rex::tests::sample());
        monitor.register(cx);
    });
    cx.update(|window, cx| crate::sidebar::layout_tests::full_draw(window, cx).clear(cx));
    let Some(row) = cx.debug_bounds("rex-manage-0") else {
        panic!("a connected device offers no panel")
    };
    cx.simulate_click(row.center(), Modifiers::default());
    view.read_with(cx, |view, cx| {
        let Some(manage) = view.menu.rex_device.as_ref() else {
            panic!("the manage row opened no panel")
        };
        assert_eq!(manage.target, "lab");
        // Managing a device is not a connection action: the pane it is shown
        // in keeps running while its name, order or automatic connection
        // changes.
        assert!(Monitor::find(Some("lab"), cx).is_some());
    });
}

/// Two catalog writes for one device can answer out of order. The window keeps
/// the list the newest one wrote, so a late answer never puts back a name, an
/// address or a pending question the newer write already replaced.
#[gpui::test]
fn a_late_answer_from_an_older_write_keeps_the_newest_list(cx: &mut TestAppContext) {
    let (view, cx) = picker(&[("lab", "Lab"), ("office", "Office")], cx);
    let (older, newer) = cx.update(|_, cx| {
        let devices = cx.global_mut::<Devices>();
        (devices.begin_catalog_write(), devices.begin_catalog_write())
    });
    let saved = cx.read(|cx| cx.global::<Devices>().hosts.clone());
    // The newer write answers first, with the device forgotten.
    let newest = vec![saved[0].clone()];
    view.update_in(cx, |view, window, cx| {
        view.rex_device_written(
            "office",
            super::super::manage::Change::Forget,
            newer,
            Ok(newest.clone()),
            window,
            cx,
        );
        assert_eq!(cx.global::<Devices>().hosts.len(), 1);
    });
    // The older write resumes last, still naming the device it forgot.
    view.update_in(cx, |view, window, cx| {
        view.rex_device_written(
            "office",
            super::super::manage::Change::Forget,
            older,
            Ok(saved.clone()),
            window,
            cx,
        );
        assert_eq!(
            cx.global::<Devices>().hosts.len(),
            1,
            "a late answer from an older write replaced the newest list"
        );
        assert!(cx.global::<Devices>().hosts[0].target == "lab");
    });
}

/// Forget a device whose retry is waiting: the write drops its record, its
/// armed retry and everything the run held for it (no roster, no workspace
/// receipt, no pending receipt), drops its layout from the run's restore
/// record, and reports the removal once.
#[gpui::test]
fn forgetting_a_retrying_device_cancels_its_retry_and_leaves_nothing_behind(
    cx: &mut TestAppContext,
) {
    let (view, cx) = picker(&[("lab", "Lab")], cx);
    cx.update(|_, cx| {
        // The layout a previous quit saved, held by this run: the device's own
        // entry and another device's that must stay.
        cx.global_mut::<Devices>().restore =
            Some(saved_record(vec![saved("lab"), saved("office")]));
    });
    cx.update(|_, cx| {
        // The device verified a roster and lost its connection; the recovery
        // curve armed the retry waiting on its schedule.
        let mut monitor = Monitor::alongside_herdr();
        monitor.device = Some("lab".into());
        monitor.publish(crate::rex::tests::sample());
        monitor.fail(Failure::Unreachable);
        assert!(monitor.session.schedule().waiting());
        monitor.register(cx);
        crate::rex::recovery::arm(Some("lab".into()), cx);
        assert_eq!(
            Monitor::find(Some("lab"), cx).map(Monitor::task_count),
            Some(1),
            "the fixture did not arm the retry"
        );
    });
    cx.update(|window, cx| crate::sidebar::layout_tests::full_draw(window, cx).clear(cx));
    scroll_to_devices(&view, cx);
    let Some(row) = cx.debug_bounds("rex-manage-0") else {
        panic!("no manage row for the saved device")
    };
    cx.simulate_click(row.center(), Modifiers::default());
    let Some(forget) = cx.debug_bounds("rex-device-forget") else {
        panic!("the panel offers no way to forget the device")
    };
    cx.simulate_click(forget.center(), Modifiers::default());
    cx.update(|window, cx| crate::sidebar::layout_tests::full_draw(window, cx).clear(cx));
    let Some(submit) = cx.debug_bounds("rex-device-submit") else {
        panic!("the confirmation offers no way to forget the device")
    };
    cx.simulate_click(submit.center(), Modifiers::default());
    view.read_with(cx, |view, _| {
        assert!(
            view.menu
                .rex_device
                .as_ref()
                .is_some_and(|manage| manage.writing),
            "the confirmation started no write"
        );
    });
    // The catalog job answers with the list it wrote: the device is gone.
    assert!(cx.update(|_, cx| cx.global_mut::<Devices>().answer_catalog_write(Ok(vec![]))));
    cx.run_until_parked();
    view.read_with(cx, |view, cx| {
        assert!(
            view.menu.rex_device.is_none(),
            "the panel stayed open after the removal was reported"
        );
        let devices = cx.global::<Devices>();
        assert!(
            devices.hosts.is_empty(),
            "the forgotten device stayed in the saved list"
        );
        assert_eq!(devices.error, None, "the removal reported a failure");
        assert!(
            devices.pending.is_none(),
            "the forgotten device left a request behind"
        );
        // No monitor: no roster, no workspace receipt, and the retry task
        // that watched its schedule was dropped with it.
        assert!(Monitor::find(Some("lab"), cx).is_none());
        assert!(!Monitor::present(cx));
        // The run's restore record drops the forgotten device and keeps the
        // other one.
        assert_eq!(
            devices
                .restore
                .as_ref()
                .map(|record| record.devices.clone()),
            Some(vec![saved("office")])
        );
    });
}

/// Disabling keeps the device in the list and ends everything else: the
/// connection, the armed retry and the layout a restart would open. The same
/// switch brings it back with the record it had.
#[gpui::test]
fn disabling_a_device_keeps_it_saved_and_stops_everything_that_opens_it(cx: &mut TestAppContext) {
    let (view, cx) = picker(&[("lab", "Lab"), ("office", "Office")], cx);
    cx.update(|_, cx| {
        // The layout a previous quit saved, held by this run: the device's own
        // entry and another device's that must stay.
        cx.global_mut::<Devices>().restore =
            Some(saved_record(vec![saved("lab"), saved("office")]));
        // The device is one a launch would open by itself; the switch is what
        // keeps it out of one.
        cx.global_mut::<Devices>().hosts[0].automatic = true;
    });
    cx.update(|_, cx| {
        // The device verified a roster and lost its connection; the recovery
        // curve armed the retry waiting on its schedule.
        let mut monitor = Monitor::alongside_herdr();
        monitor.device = Some("lab".into());
        monitor.publish(crate::rex::tests::sample());
        monitor.fail(Failure::Unreachable);
        assert!(monitor.session.schedule().waiting());
        monitor.register(cx);
        crate::rex::recovery::arm(Some("lab".into()), cx);
        assert_eq!(
            Monitor::find(Some("lab"), cx).map(Monitor::task_count),
            Some(1),
            "the fixture did not arm the retry"
        );
    });
    cx.update(|window, cx| crate::sidebar::layout_tests::full_draw(window, cx).clear(cx));
    scroll_to_devices(&view, cx);
    let Some(row) = cx.debug_bounds("rex-manage-0") else {
        panic!("no manage row for the saved device")
    };
    cx.simulate_click(row.center(), Modifiers::default());
    cx.update(|window, cx| crate::sidebar::layout_tests::full_draw(window, cx).clear(cx));
    let Some(enabled) = cx.debug_bounds("rex-device-enabled") else {
        panic!("the panel offers no way to disable the device")
    };
    cx.simulate_click(enabled.center(), Modifiers::default());
    view.read_with(cx, |view, _| {
        assert!(
            view.menu
                .rex_device
                .as_ref()
                .is_some_and(|manage| manage.writing),
            "the switch started no write"
        );
    });
    // The catalog job answers with the list it wrote: the device is saved and
    // switched off.
    let mut disabled = cx.read(|cx| cx.global::<Devices>().hosts.clone());
    disabled[0].enabled = false;
    assert!(cx.update(|_, cx| {
        cx.global_mut::<Devices>()
            .answer_catalog_write(Ok(disabled))
    }));
    cx.run_until_parked();
    view.read_with(cx, |view, cx| {
        // This is not a removal: the record, the panel and the automatic
        // preference all stay as they were.
        assert!(
            view.menu.rex_device.is_some(),
            "the panel closed on a switch"
        );
        let devices = cx.global::<Devices>();
        assert_eq!(devices.hosts.len(), 2);
        assert!(!devices.hosts[0].enabled);
        assert!(devices.hosts[0].automatic);
        assert_eq!(devices.error, None, "the switch reported a failure");
        // Nothing of the device is open any more: its connection ended through
        // the Disconnect path and the retry task went with it.
        assert!(Monitor::find(Some("lab"), cx).is_none());
        assert!(devices.pending.is_none());
        // The layout this run would restore it from leaves the record too.
        assert_eq!(
            devices
                .restore
                .as_ref()
                .map(|record| record.devices.clone()),
            Some(vec![saved("office")])
        );
    });
    cx.update(|window, cx| crate::sidebar::layout_tests::full_draw(window, cx).clear(cx));
    assert!(
        cx.debug_bounds("rex-device-enabled-note").is_some(),
        "the switch says nothing about what it does"
    );
    // The same switch brings it back, and the answer is the record it had.
    let Some(enabled) = cx.debug_bounds("rex-device-enabled") else {
        panic!("the switch left the panel")
    };
    cx.simulate_click(enabled.center(), Modifiers::default());
    let mut restored = cx.read(|cx| cx.global::<Devices>().hosts.clone());
    assert!(!restored[0].enabled, "the fixture was already enabled");
    restored[0].enabled = true;
    assert!(cx.update(|_, cx| {
        cx.global_mut::<Devices>()
            .answer_catalog_write(Ok(restored))
    }));
    cx.run_until_parked();
    view.read_with(cx, |view, cx| {
        assert!(view.menu.rex_device.is_some());
        let devices = cx.global::<Devices>();
        assert!(devices.hosts[0].enabled);
        assert!(devices.hosts[0].automatic);
        // Switching it back on opens nothing by itself: the launch and the
        // retry curve act on the next start, not on this switch.
        assert!(Monitor::find(Some("lab"), cx).is_none());
    });
}
