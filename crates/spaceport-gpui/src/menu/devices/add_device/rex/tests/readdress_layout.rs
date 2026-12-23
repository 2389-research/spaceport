// ABOUTME: Check a confirmed Connect to a readdressed device applies its moved saved layout.
// ABOUTME: Keep the layout restore to moved records, and keep unattended dialing off.
use super::*;
use crate::{
    rex::restore::tests::{host, key, roster, saved, saved_record},
    sidebar::layout_tests::fixture_window,
};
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

/// A saved device whose address moved and whose question the person answered:
/// the next Connect dials without asking, and automatic stays off.
fn readdressed(target: &str, label: &str) -> Host {
    let Ok(mut host) = Host::new(target, label, &identity()) else {
        panic!("invalid fixture identity")
    };
    host.decision = Some("move-1".into());
    host.unconfirmed = false;
    host
}

/// A window holding `host` and `record`, with `before` devices already in the
/// fleet and `target` connected behind them as a fresh connect installs it.
fn window<'a>(
    before: &[&str],
    host: Host,
    record: restore::Record,
    target: &str,
    cx: &'a mut TestAppContext,
) -> (Entity<SpaceportWindow>, &'a mut VisualTestContext) {
    cx.update(|cx| {
        crate::bind_keys(cx);
        crate::rex_feature::install(true, cx);
        cx.set_global(Devices::with_saved(vec![host], record));
        for device in before.iter().chain(std::iter::once(&target)) {
            let mut monitor = Monitor::alongside_herdr();
            monitor.device = Some((*device).into());
            monitor.publish(roster("studio", "docs"));
            monitor.register(cx);
        }
    });
    cx.add_window_view(fixture_window)
}

#[gpui::test]
fn a_confirmed_connect_applies_the_moved_saved_layout(cx: &mut TestAppContext) {
    let (view, cx) = window(
        &["lab"],
        readdressed("bench", "Lab"),
        saved_record(vec![saved("bench")]),
        "bench",
        cx,
    );
    cx.update(|window, cx| {
        let focus = window.focused(cx);
        assert_eq!(
            Monitor::current(cx).device.as_deref(),
            Some("lab"),
            "the fixture did not put another device in front"
        );
        view.update(cx, |view, cx| {
            // The roster this connection verified still holds the pane the
            // record moved to the new address.
            let resumed = cx.global::<Devices>().resume("bench", cx);
            assert_eq!(
                resumed,
                Resume::Open {
                    key: key("b"),
                    scroll: 0
                }
            );
            // A first connection has no old monitor behind it: the landing
            // itself has to apply the moved layout.
            view.finish_rex_reconnect(
                Landing {
                    keys: Keys::Person,
                    moved_to: Some("bench".into()),
                    resumed,
                    restore: None,
                    shown: None,
                    target: "bench".into(),
                },
                false,
                false,
                window,
                cx,
            );
            assert_eq!(Monitor::current(cx).device.as_deref(), Some("bench"));
            assert_eq!(view.rex_pane_key(cx), Some(key("b")));
            assert!(Monitor::current(cx).visible());
            assert_eq!(Monitor::current(cx).selected_pane(), Some(&key("b")));
            // The restored pane is read-only and takes no keys.
            assert!(cx.global::<Devices>().input_workers.is_empty());
            assert!(Monitor::current(cx).input_view().is_none());
            assert_eq!(window.focused(cx), focus);
            assert!(view.flash.is_none());
        });
    });
    cx.update(|_, cx| {
        let host = &cx.global::<Devices>().hosts[0];
        assert!(
            !host.automatic,
            "the confirmed Connect reinstated unattended dialing"
        );
        assert!(!host.unconfirmed);
        assert!(host.moved());
        // The launch still opens nothing by itself.
        let mut devices = Devices::with_hosts(cx.global::<Devices>().hosts.clone());
        devices.queue_startup();
        assert!(devices.startup.is_empty());
    });
}

/// No move touched this record, so the first manual Connect keeps today's
/// landing: nothing is applied and the device stays behind the one on screen.
#[gpui::test]
fn a_first_connect_of_an_unmoved_device_leaves_the_layout_alone(cx: &mut TestAppContext) {
    let (view, cx) = window(
        &[],
        host("bench", false),
        saved_record(vec![saved("bench")]),
        "bench",
        cx,
    );
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            let resumed = cx.global::<Devices>().resume("bench", cx);
            assert_eq!(
                resumed,
                Resume::Open {
                    key: key("b"),
                    scroll: 0
                }
            );
            view.finish_rex_reconnect(
                Landing {
                    keys: Keys::Person,
                    moved_to: None,
                    resumed,
                    restore: None,
                    shown: None,
                    target: "bench".into(),
                },
                false,
                false,
                window,
                cx,
            );
            assert!(view.rex_pane_key(cx).is_none());
            assert!(!Monitor::current(cx).visible());
            assert_eq!(Monitor::current(cx).selected_pane(), Some(&key("a")));
        });
    });
}

/// A moved layout the device no longer has is named with the wording the
/// restore already uses, and a device behind the one on screen stays behind.
#[gpui::test]
fn a_moved_layout_the_device_lost_is_named_without_stealing_the_surface(cx: &mut TestAppContext) {
    let (view, cx) = window(
        &["lab"],
        readdressed("bench", "Lab"),
        saved_record(vec![saved("bench")]),
        "bench",
        cx,
    );
    cx.update(|window, cx| {
        let focus = window.focused(cx);
        view.update(cx, |view, cx| {
            view.finish_rex_reconnect(
                Landing {
                    keys: Keys::Person,
                    moved_to: Some("bench".into()),
                    resumed: Resume::Missing,
                    restore: None,
                    shown: None,
                    target: "bench".into(),
                },
                false,
                false,
                window,
                cx,
            );
            assert_eq!(
                view.flash.as_ref().map(|(flash, _)| flash.text.to_string()),
                Some(fl!("sidebar-rex-restore-missing"))
            );
            assert_eq!(Monitor::current(cx).device.as_deref(), Some("lab"));
            assert!(Monitor::find(Some("bench"), cx).is_some_and(|m| !m.visible()));
            assert!(cx.global::<Devices>().input_workers.is_empty());
            assert_eq!(window.focused(cx), focus);
        });
    });
}
