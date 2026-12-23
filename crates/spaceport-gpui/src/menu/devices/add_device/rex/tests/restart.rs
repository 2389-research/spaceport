// ABOUTME: Check what a launch does with the layout the last quit saved.
// ABOUTME: Open the saved pane read-only, and say so when it is gone or replaced.
use super::*;
use crate::{
    rex::restore::{
        Resume,
        tests::{host, key, roster, saved, saved_record},
    },
    sidebar::layout_tests::fixture_window,
};

/// A launch that read the layout one device saved.
fn window(cx: &mut TestAppContext) -> (Entity<SpaceportWindow>, &mut VisualTestContext) {
    cx.update(|cx| {
        crate::bind_keys(cx);
        crate::rex_feature::install(true, cx);
        cx.set_global(Devices::with_restore(saved_record(vec![saved("lab")])));
        let mut monitor = Monitor::default();
        monitor.device = Some("lab".into());
        monitor.publish(roster("studio", "docs"));
        monitor.register(cx);
    });
    cx.add_window_view(fixture_window)
}

#[gpui::test]
fn the_saved_pane_returns_on_screen_without_an_input_stream(cx: &mut TestAppContext) {
    let (view, cx) = window(cx);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            let resumed = cx.global::<Devices>().resume("lab", cx);
            assert_eq!(
                resumed,
                Resume::Open {
                    key: key("b"),
                    scroll: 0
                }
            );
            // A launch has no pane of its own, so the answer decides what shows.
            view.finish_rex_reconnect(
                Landing {
                    keys: Keys::Person,
                    moved_to: None,
                    resumed,
                    restore: None,
                    shown: None,
                    target: "lab".into(),
                },
                false,
                true,
                window,
                cx,
            );
            assert_eq!(view.rex_pane_key(cx), Some(key("b")));
            // Restoring a layout never opens a write-enabled stream.
            assert!(cx.global::<Devices>().input_workers.is_empty());
            assert!(Monitor::current(cx).input_view().is_none());
            assert!(view.flash.is_none());
        });
    });
}

#[gpui::test]
fn a_window_showing_herdr_keeps_the_keyboard_when_the_layout_lands(cx: &mut TestAppContext) {
    let (view, cx) = window(cx);
    cx.update(|window, cx| {
        let focus = window.focused(cx);
        view.update(cx, |view, cx| {
            view.finish_rex_reconnect(
                Landing {
                    keys: Keys::Person,
                    moved_to: None,
                    resumed: Resume::Open {
                        key: key("b"),
                        scroll: 0,
                    },
                    restore: None,
                    shown: None,
                    target: "lab".into(),
                },
                false,
                // The window is on Herdr, so the device has no surface to
                // restore a pane onto and nothing may take the keys from it.
                false,
                window,
                cx,
            );
            assert_eq!(window.focused(cx), focus);
            assert!(view.flash.is_none());
            assert!(cx.global::<Devices>().input_workers.is_empty());
        });
    });
}

#[gpui::test]
fn a_pane_the_device_no_longer_has_is_named_and_nothing_opens(cx: &mut TestAppContext) {
    let (view, cx) = window(cx);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.finish_rex_reconnect(
                Landing {
                    keys: Keys::Person,
                    moved_to: None,
                    resumed: Resume::Missing,
                    restore: None,
                    shown: None,
                    target: "lab".into(),
                },
                false,
                true,
                window,
                cx,
            );
            assert_eq!(view.rex_pane_key(cx), None);
            assert_eq!(
                view.flash.as_ref().map(|(flash, _)| flash.text.to_string()),
                Some(fl!("sidebar-rex-restore-missing"))
            );
        });
    });
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.finish_rex_reconnect(
                Landing {
                    keys: Keys::Person,
                    moved_to: None,
                    resumed: Resume::Replaced,
                    restore: None,
                    shown: None,
                    target: "lab".into(),
                },
                false,
                true,
                window,
                cx,
            );
            assert_eq!(view.rex_pane_key(cx), None);
            assert_eq!(
                view.flash.as_ref().map(|(flash, _)| flash.text.to_string()),
                Some(fl!("sidebar-rex-restore-replaced"))
            );
        });
    });
}

/// A restart where every automatic device is unreachable restores nothing,
/// keeps the saved record exactly as the last quit left it, and never marks a
/// device connected.
#[gpui::test]
fn an_unreachable_launch_restores_nothing_and_keeps_the_saved_record(cx: &mut TestAppContext) {
    let record = saved_record(vec![saved("lab"), saved("office")]);
    let mut office = host("office", true);
    office.label = "Office".into();
    cx.update(|cx| {
        crate::bind_keys(cx);
        crate::rex_feature::install(true, cx);
        let mut devices = Devices::with_restore(record.clone());
        devices.remember(host("lab", true));
        devices.remember(office);
        devices.queue_startup();
        cx.set_global(devices);
    });
    let (view, cx) = cx.add_window_view(fixture_window);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.endpoints[0].connection.target = spaceport_client::ConnectTarget::Local;
            // Both opted-in devices are asked for in catalog order, and both
            // fail to answer.
            assert!(view.open_next_rex(window, cx));
            cx.global_mut::<Devices>().pending = None;
            view.refuse_rex(
                "lab",
                "Lab",
                Keys::Startup,
                Refusal::new(Failure::Unreachable, fl!("add-device-rex-failed")),
                cx,
            );
            assert_eq!(
                view.flash.as_ref().map(|(flash, _)| flash.text.to_string()),
                Some(fl!("add-device-rex-startup-failed", device = "Lab"))
            );
            view.continue_rex_startup(window, cx);
            assert!(
                cx.global::<Devices>().pending.is_some(),
                "the launch stopped at the first unreachable device"
            );
            cx.global_mut::<Devices>().pending = None;
            view.refuse_rex(
                "office",
                "Office",
                Keys::Startup,
                Refusal::new(Failure::Unreachable, fl!("add-device-rex-failed")),
                cx,
            );
            assert_eq!(
                view.flash.as_ref().map(|(flash, _)| flash.text.to_string()),
                Some(fl!("add-device-rex-startup-failed", device = "Office"))
            );
            view.continue_rex_startup(window, cx);
            // Nothing was restored: no device record, no pane on screen,
            // nothing in flight, and the failure is what the person sees.
            assert!(
                !view.open_next_rex(window, cx),
                "the launch asked again for a device it already tried"
            );
            assert!(Monitor::try_current(cx).is_none());
            assert!(Monitor::find(Some("lab"), cx).is_none());
            assert!(Monitor::find(Some("office"), cx).is_none());
            assert!(view.rex_pane_key(cx).is_none());
            assert!(cx.global::<Devices>().pending.is_none());
            assert_eq!(
                cx.global::<Devices>().error,
                Some(fl!("add-device-rex-failed"))
            );
            // The saved record is kept as the last quit left it, and neither
            // device was marked connected.
            assert_eq!(cx.global::<Devices>().restore.as_ref(), Some(&record));
            let devices = cx.global::<Devices>();
            let targets: Vec<&str> = devices.hosts.iter().map(|h| h.target.as_str()).collect();
            assert_eq!(targets, ["lab", "office"]);
        });
    });
    // The launch wrote nothing to the catalog, so `rex devices list` still
    // answers from the disk record rather than from the window: no catalog
    // write was started.
    assert!(!cx.update(|_, cx| { cx.global_mut::<Devices>().answer_catalog_write(Ok(vec![])) }));
}
