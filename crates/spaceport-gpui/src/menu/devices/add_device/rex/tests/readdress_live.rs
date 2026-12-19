// ABOUTME: A successful readdress does not orphan a connection opened under the old address.
// ABOUTME: The write reconciles the live monitor the way Forget already does (#1210).
use super::super::manage::{Change, Step};
use super::*;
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

/// A window on the Devices picker with `devices` saved, as `(target, label)`,
/// and one live monitor per device in the list: the connection a readdress
/// has to reconcile.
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
            let mut monitor = Monitor::alongside_herdr();
            monitor.device = Some((*target).into());
            monitor.publish(crate::rex::tests::sample());
            monitor.register(cx);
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

/// Answers a readdress of `target` to `address` the write path answers with:
/// the saved list a successful catalog write returns.
fn saved_after_readdress(target: &str, address: &str, cx: &App) -> Vec<Host> {
    let devices = cx
        .try_global::<Devices>()
        .unwrap_or_else(|| panic!("the fixture holds a device catalog"))
        .hosts
        .clone();
    devices
        .into_iter()
        .map(|host| {
            if host.target == target {
                let mut moved = host;
                moved.target = address.to_owned();
                moved
            } else {
                host
            }
        })
        .collect()
}

/// Opens the first saved device's manage panel, as the user does.
fn manage_panel(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) {
    let Some(row) = cx.debug_bounds("rex-manage-0") else {
        panic!("no manage row for the saved device")
    };
    cx.simulate_click(row.center(), Modifiers::default());
    view.read_with(cx, |view, _| {
        assert!(
            view.menu.rex_device.is_some(),
            "the manage row opened no panel"
        );
    });
}

#[gpui::test]
fn a_readdress_of_a_connected_device_ends_that_connection(cx: &mut TestAppContext) {
    let (view, cx) = picker(&[("lab", "Lab")], cx);
    cx.update(|_, cx| {
        assert!(
            Monitor::find(Some("lab"), cx).is_some(),
            "the fixture connected the device"
        )
    });
    manage_panel(&view, cx);
    view.update_in(cx, |view, window, cx| {
        let saved = saved_after_readdress("lab", "bench", cx);
        let write = cx.global_mut::<Devices>().begin_catalog_write();
        view.rex_device_written(
            "lab",
            Change::Readdress {
                address: "bench".into(),
            },
            write,
            Ok(saved),
            window,
            cx,
        );
    });
    cx.run_until_parked();
    view.read_with(cx, |view, cx| {
        // The saved row moved, so the panel follows it to the new address.
        let Some(manage) = view.menu.rex_device.as_ref() else {
            panic!("a successful readdress closed the panel")
        };
        assert_eq!(manage.target, "bench");
        assert_eq!(manage.step, Step::Manage);
        assert_eq!(cx.global::<Devices>().hosts[0].target, "bench");
        // The old address names nothing any more, so the monitor that was
        // keyed by it must be gone: not a zombie the picker cannot find,
        // reconnect cannot re-arm, and quit cannot record.
        assert!(
            Monitor::find(Some("lab"), cx).is_none(),
            "the connection opened under the old address outlived the readdress"
        );
        assert!(
            Monitor::find(Some("bench"), cx).is_none(),
            "the readdress opened nothing new: the device connects again from its row"
        );
    });
}

#[gpui::test]
fn a_readdress_of_a_background_device_ends_it_too(cx: &mut TestAppContext) {
    let (view, cx) = picker(&[("lab", "Lab"), ("office", "Office")], cx);
    cx.update(|_, cx| {
        // Two live devices. `register` makes the first monitor the window's
        // own and pushes later ones to the background list, so `lab` holds
        // the window and `office` sits in the background — the same state a
        // user switching windows leaves behind.
        assert!(Monitor::find(Some("lab"), cx).is_some());
        assert!(Monitor::find(Some("office"), cx).is_some());
        assert_eq!(cx.global::<Monitor>().device.as_deref(), Some("lab"));
    });
    view.update_in(cx, |view, window, cx| {
        let saved = saved_after_readdress("office", "bench", cx);
        let write = cx.global_mut::<Devices>().begin_catalog_write();
        view.rex_device_written(
            "office",
            Change::Readdress {
                address: "bench".into(),
            },
            write,
            Ok(saved),
            window,
            cx,
        );
    });
    cx.run_until_parked();
    view.read_with(cx, |_, cx| {
        assert_eq!(cx.global::<Devices>().hosts[1].target, "bench");
        assert_eq!(cx.global::<Monitor>().device.as_deref(), Some("lab"));
        assert!(
            Monitor::find(Some("office"), cx).is_none(),
            "a background connection keyed by the old address survived the readdress"
        );
        assert!(
            Monitor::find(Some("lab"), cx).is_some(),
            "the readdress touched only the device it named"
        );
    });
}

#[gpui::test]
fn a_rename_of_a_connected_device_keeps_its_connection(cx: &mut TestAppContext) {
    let (view, cx) = picker(&[("lab", "Lab")], cx);
    cx.update(|_, cx| assert!(Monitor::find(Some("lab"), cx).is_some()));
    manage_panel(&view, cx);
    view.update_in(cx, |view, window, cx| {
        // A rename keeps the address: only the label moves.
        let saved = cx
            .global::<Devices>()
            .hosts
            .iter()
            .map(|host| {
                let mut renamed = host.clone();
                renamed.label = "Renamed".into();
                renamed
            })
            .collect::<Vec<_>>();
        let write = cx.global_mut::<Devices>().begin_catalog_write();
        view.rex_device_written("lab", Change::Edit, write, Ok(saved), window, cx);
    });
    cx.run_until_parked();
    view.read_with(cx, |view, cx| {
        assert_eq!(
            view.menu.rex_device.as_ref().map(|m| m.label.as_str()),
            Some("Renamed")
        );
        assert!(
            Monitor::find(Some("lab"), cx).is_some(),
            "a rename of a connected device ended its connection"
        );
    });
}

#[gpui::test]
fn a_readdress_moves_the_devices_saved_pane_to_the_new_address(cx: &mut TestAppContext) {
    let (view, cx) = picker(&[("lab", "Lab")], cx);
    cx.update(|_, cx| {
        // The quit before the readdress saved this device's pane under the
        // address it answered at then, plus an entry already sitting at the
        // address the device is moving to (the same server, by the address
        // step's proof).
        let saved = |target: &str| restore::Saved {
            pane: "p".into(),
            pane_label: "P".into(),
            scroll: 0,
            tab: "t".into(),
            target: target.to_owned(),
            workspace: "w".into(),
            workspace_label: "W".into(),
        };
        cx.global_mut::<Devices>().restore = Some(restore::Record {
            devices: vec![saved("lab"), saved("bench")],
            saved_at: 0,
            schema: "test".to_owned(),
        });
    });
    manage_panel(&view, cx);
    view.update_in(cx, |view, window, cx| {
        let saved_list = saved_after_readdress("lab", "bench", cx);
        let write = cx.global_mut::<Devices>().begin_catalog_write();
        view.rex_device_written(
            "lab",
            Change::Readdress {
                address: "bench".into(),
            },
            write,
            Ok(saved_list),
            window,
            cx,
        );
    });
    cx.run_until_parked();
    view.read_with(cx, |_, cx| {
        let record = cx
            .global::<Devices>()
            .restore
            .as_ref()
            .unwrap_or_else(|| panic!("the record survives the readdress"));
        assert_eq!(
            record.saved("bench").map(|saved| saved.pane.as_str()),
            Some("p"),
            "the device's pane follows it to the new address"
        );
        assert!(
            record.saved("lab").is_none(),
            "nothing stays behind under the address the catalog no longer names"
        );
    });
}

#[gpui::test]
fn a_readdress_of_an_unconnected_device_leaves_nothing_to_end(cx: &mut TestAppContext) {
    let (view, cx) = picker(&[("lab", "Lab")], cx);
    manage_panel(&view, cx);
    cx.update(|_, cx| {
        // The device is saved but was never connected.
        cx.remove_global::<Monitor>();
        cx.global_mut::<crate::menu::devices::RexDevices>()
            .background
            .clear();
    });
    view.update_in(cx, |view, window, cx| {
        let saved = saved_after_readdress("lab", "bench", cx);
        let write = cx.global_mut::<Devices>().begin_catalog_write();
        view.rex_device_written(
            "lab",
            Change::Readdress {
                address: "bench".into(),
            },
            write,
            Ok(saved),
            window,
            cx,
        );
    });
    cx.run_until_parked();
    view.read_with(cx, |view, cx| {
        let Some(manage) = view.menu.rex_device.as_ref() else {
            panic!("a successful readdress closed the panel")
        };
        assert_eq!(manage.target, "bench");
        assert_eq!(cx.global::<Devices>().hosts[0].target, "bench");
    });
}

#[gpui::test]
fn a_readdress_whose_panel_closed_leaves_the_catalog_moved(cx: &mut TestAppContext) {
    let (view, cx) = picker(&[("lab", "Lab")], cx);
    view.update_in(cx, |view, window, cx| {
        // The panel closed while the write ran: no reconcile of the panel,
        // but the write's answer and the connection's end still land.
        view.menu.rex_device = None;
        let saved = saved_after_readdress("lab", "bench", cx);
        let write = cx.global_mut::<Devices>().begin_catalog_write();
        view.rex_device_written(
            "lab",
            Change::Readdress {
                address: "bench".into(),
            },
            write,
            Ok(saved),
            window,
            cx,
        );
    });
    cx.run_until_parked();
    view.read_with(cx, |_, cx| {
        assert_eq!(cx.global::<Devices>().hosts[0].target, "bench");
        assert!(
            Monitor::find(Some("lab"), cx).is_none(),
            "a closed panel does not leave the old connection running"
        );
    });
}

#[gpui::test]
fn a_refused_readdress_leaves_the_live_connection_alone(cx: &mut TestAppContext) {
    let (view, cx) = picker(&[("lab", "Lab")], cx);
    manage_panel(&view, cx);
    view.update_in(cx, |view, window, cx| {
        let write = cx.global_mut::<Devices>().begin_catalog_write();
        view.rex_device_written(
            "lab",
            Change::Readdress {
                address: "bench".into(),
            },
            write,
            Err(hosts::Error::Identity),
            window,
            cx,
        );
    });
    cx.run_until_parked();
    view.read_with(cx, |view, cx| {
        assert_eq!(cx.global::<Devices>().hosts[0].target, "lab");
        assert!(
            Monitor::find(Some("lab"), cx).is_some(),
            "a refused readdress changed nothing: the connection keeps running"
        );
        assert!(
            view.menu
                .rex_device
                .as_ref()
                .is_some_and(|manage| manage.error.is_some()),
            "the refusal is shown, not swallowed"
        );
    });
}

#[gpui::test]
fn connecting_to_a_readdressed_address_while_a_connection_is_live_is_refused_in_the_panel(
    cx: &mut TestAppContext,
) {
    // The old address and the new address both have a live monitor: the
    // duplicate the duplicate guard would miss, caught in the panel first.
    let (view, cx) = picker(&[("lab", "Lab")], cx);
    cx.update(|_, cx| {
        // The picker's monitor holds "lab"; file the new address as live in
        // the background list, as a connection opened from another window is.
        let mut monitor = Monitor::alongside_herdr();
        monitor.device = Some("bench".into());
        monitor.publish(crate::rex::tests::sample());
        monitor.register(cx);
    });
    cx.update(|window, cx| crate::sidebar::layout_tests::full_draw(window, cx).clear(cx));
    let Some(row) = cx.debug_bounds("rex-manage-0") else {
        panic!("no manage row for the saved device")
    };
    cx.simulate_click(row.center(), Modifiers::default());
    let Some(change) = cx.debug_bounds("rex-device-address") else {
        panic!("the panel offers no way to change the address")
    };
    cx.simulate_click(change.center(), Modifiers::default());
    cx.update(|window, cx| crate::sidebar::layout_tests::full_draw(window, cx).clear(cx));
    view.update_in(cx, |view, _window, cx| {
        let Some(manage) = view.menu.rex_device.as_ref() else {
            panic!("the address step closed the panel")
        };
        assert_eq!(manage.step, Step::Address);
        manage
            .address
            .update(cx, |input, cx| input.set_text_selected("bench", cx));
    });
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    view.read_with(cx, |view, cx| {
        let Some(manage) = view.menu.rex_device.as_ref() else {
            panic!("a refused address closed the panel")
        };
        assert_eq!(
            manage.error.as_deref(),
            Some(fl!("add-device-rex-address-connected").as_str())
        );
        assert_eq!(manage.step, Step::Address);
        assert!(!manage.writing, "the refused address was never checked");
        // Nothing moved and nothing ended.
        assert_eq!(cx.global::<Devices>().hosts[0].target, "lab");
        assert!(Monitor::find(Some("lab"), cx).is_some());
        assert!(Monitor::find(Some("bench"), cx).is_some());
    });
}
