// ABOUTME: Check what a launch opens by itself, and what it says when one fails.
// ABOUTME: Never connect for a device the user did not opt into, took off, or holds.
use super::*;
use crate::{
    rex::restore::{
        Resume,
        tests::{host, key, roster, saved, saved_record},
    },
    sidebar::layout_tests::fixture_window,
};

/// A launch that read the catalog it saved, and the layout the last quit left.
fn launch(
    cx: &mut TestAppContext,
    hosts: Vec<Host>,
    record: Option<restore::Record>,
) -> (Entity<SpaceportWindow>, &mut VisualTestContext) {
    cx.update(|cx| {
        crate::bind_keys(cx);
        crate::rex_feature::install(true, cx);
        let mut devices = record.map_or_else(Devices::default, Devices::with_restore);
        for host in hosts {
            devices.remember(host);
        }
        devices.queue_startup();
        cx.set_global(devices);
    });
    cx.add_window_view(fixture_window)
}

/// The device a launch would have connected, with the roster it verified.
fn connected(cx: &mut App, target: &str) {
    let mut monitor = Monitor::alongside_herdr();
    monitor.device = Some(target.into());
    monitor.publish(roster("studio", "docs"));
    monitor.register(cx);
}

#[test]
fn a_launch_queues_only_the_devices_the_user_opted_into() {
    let mut devices = Devices::with_hosts(vec![
        host("lab", true),
        host("office", false),
        host("studio", true),
    ]);
    devices.queue_startup();
    let queued: Vec<&str> = devices.startup.iter().map(String::as_str).collect();
    assert_eq!(queued, ["lab", "studio"]);
}

/// A readdress turns the saved automatic connection off, because the new
/// address proved it is the same server and not that the person wanted this one
/// opened by itself (`rex::hosts::tests::readdress` pins that write). The launch
/// reads the same one field it always read, so it opens nothing, and the next
/// Connect is where the move is answered.
#[test]
fn a_readdressed_device_is_not_queued_for_the_launch() {
    let mut moved = host("bench", false);
    moved.unconfirmed = true;
    let mut devices = Devices::with_hosts(vec![moved, host("office", true)]);
    devices.queue_startup();
    let queued: Vec<&str> = devices.startup.iter().map(String::as_str).collect();
    assert_eq!(queued, ["office"]);
}

#[gpui::test]
fn rex_turned_off_opens_nothing_at_launch(cx: &mut TestAppContext) {
    let (_view, cx) = launch(cx, vec![host("lab", true)], None);
    cx.update(|_, cx| crate::rex_feature::install(false, cx));
    cx.update(|_window, cx| {
        Devices::start_next(cx);
        assert!(cx.global::<Devices>().pending.is_none());
        // The setting is not an answer about the device, so its place waits.
        assert_eq!(cx.global::<Devices>().startup.len(), 1);
    });
}

#[gpui::test]
fn a_launch_waits_for_a_request_already_in_flight(cx: &mut TestAppContext) {
    let (view, cx) = launch(cx, vec![host("lab", true)], None);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.endpoints[0].connection.target = spaceport_client::ConnectTarget::Local;
            cx.global_mut::<Devices>().pending = Some(Pending::Reconnect(Arc::new(())));
            assert!(!view.open_next_rex(window, cx));
            assert_eq!(
                cx.global::<Devices>().startup.front().map(String::as_str),
                Some("lab")
            );
            assert!(cx.global::<Devices>().error.is_none());
        });
    });
}

#[gpui::test]
fn a_device_the_user_already_opened_is_passed_over(cx: &mut TestAppContext) {
    let (view, cx) = launch(cx, vec![host("lab", true)], None);
    cx.update(|_, cx| connected(cx, "lab"));
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.endpoints[0].connection.target = spaceport_client::ConnectTarget::Local;
            assert!(!view.open_next_rex(window, cx));
        });
    });
    cx.update(|_, cx| {
        // Nothing was left to restore for a device that is already on screen.
        assert!(cx.global::<Devices>().startup.is_empty());
        assert!(cx.global::<Devices>().pending.is_none());
    });
}

#[gpui::test]
fn a_launch_skips_a_window_filling_a_device_form(cx: &mut TestAppContext) {
    cx.update(|cx| {
        crate::bind_keys(cx);
        crate::rex_feature::install(true, cx);
        let mut devices = Devices::default();
        devices.remember(host("lab", true));
        devices.queue_startup();
        cx.set_global(devices);
    });
    let a = cx.add_window(fixture_window);
    let b = cx.add_window(fixture_window);
    for handle in [&a, &b] {
        assert!(
            handle
                .update(cx, |view, _, _| {
                    view.endpoints[0].connection.target = spaceport_client::ConnectTarget::Local
                })
                .is_ok()
        );
    }
    let first = cx.windows().first().map(|handle| handle.window_id());
    let (busy, free) = if Some(a.window_id()) == first {
        (a, b)
    } else {
        (b, a)
    };
    assert!(
        busy.update(cx, |view, window, cx| {
            view.open_device_setup(window, cx);
            view.menu.device_setup.is_some()
        })
        .unwrap_or(false),
        "the first window did not open its device form"
    );
    cx.update(Devices::start_next);
    cx.update(|cx| {
        assert!(
            cx.global::<Devices>().pending.is_some(),
            "a window holding the device form stalled the launch"
        );
        assert!(cx.global::<Devices>().startup.is_empty());
    });
    assert!(
        free.read_with(cx, |view, _| view.menu.device_setup.is_none())
            .unwrap_or(false)
    );
}

#[gpui::test]
fn a_launch_with_a_second_window_still_opens_its_device(cx: &mut TestAppContext) {
    let (view, cx) = launch(cx, vec![host("lab", true)], None);
    let other = cx.add_window(fixture_window);
    // Read each window's endpoint as the launch will: no window is leased yet.
    let base: &TestAppContext = cx;
    base.update(|cx| {
        view.update(cx, |view, _| {
            view.endpoints[0].connection.target = spaceport_client::ConnectTarget::Local;
        });
        assert!(
            other
                .update(cx, |view, _, _| {
                    view.endpoints[0].connection.target = spaceport_client::ConnectTarget::Local
                })
                .is_ok()
        );
        Devices::start_next(cx);
        assert!(cx.global::<Devices>().pending.is_some());
        assert!(cx.global::<Devices>().startup.is_empty());
        // The launch connects without claiming a surface in either window.
        assert!(Monitor::try_current(cx).is_none());
    });
}

#[gpui::test]
fn a_launch_takes_the_saved_pane_without_claiming_the_surface_or_the_keys(cx: &mut TestAppContext) {
    let (view, cx) = launch(
        cx,
        vec![host("lab", true)],
        Some(saved_record(vec![saved("lab")])),
    );
    cx.update(|_, cx| connected(cx, "lab"));
    cx.update(|window, cx| {
        let focus = window.focused(cx);
        view.update(cx, |view, cx| {
            assert!(!Monitor::current(cx).visible());
            view.resume_rex_startup(
                "lab",
                Resume::Open {
                    key: key("b"),
                    scroll: 0,
                },
                cx,
            );
            // The surface stays on Herdr and the keys where the user left
            // them, while the device points at the pane the last quit saved.
            assert_eq!(window.focused(cx), focus);
            assert!(!Monitor::current(cx).visible());
            assert_eq!(Monitor::current(cx).selected_pane(), Some(&key("b")));
            assert!(cx.global::<Devices>().input_workers.is_empty());
            assert!(view.rex_pane_key(cx).is_none());
            assert!(view.flash.is_none());
        });
    });
}

#[gpui::test]
fn a_launch_names_a_saved_pane_the_device_no_longer_has(cx: &mut TestAppContext) {
    let (view, cx) = launch(
        cx,
        vec![host("lab", true)],
        Some(saved_record(vec![saved("lab")])),
    );
    cx.update(|_, cx| connected(cx, "lab"));
    cx.update(|window, cx| {
        let focus = window.focused(cx);
        view.update(cx, |view, cx| {
            for (resumed, expected) in [
                (Resume::Missing, fl!("sidebar-rex-restore-missing")),
                (Resume::Replaced, fl!("sidebar-rex-restore-replaced")),
            ] {
                view.resume_rex_startup("lab", resumed, cx);
                assert_eq!(
                    view.flash.as_ref().map(|(flash, _)| flash.text.to_string()),
                    Some(expected)
                );
                // Neither opens a replacement: the device keeps the pane the
                // roster selected for it.
                assert_eq!(Monitor::current(cx).selected_pane(), Some(&key("a")));
            }
            assert_eq!(window.focused(cx), focus);
            assert!(!Monitor::current(cx).visible());
            assert!(cx.global::<Devices>().input_workers.is_empty());
        });
    });
}

#[gpui::test]
fn a_device_that_fails_to_open_at_launch_is_named_in_a_notice(cx: &mut TestAppContext) {
    let (view, cx) = launch(cx, vec![host("lab", true)], None);
    cx.update(|_window, cx| {
        view.update(cx, |view, cx| {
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
            assert_eq!(
                cx.global::<Devices>().error,
                Some(fl!("add-device-rex-failed"))
            );
            // A person's refusal is the picker's to show, not a launch notice.
            view.flash = None;
            view.refuse_rex(
                "lab",
                "Lab",
                Keys::Person,
                Refusal::new(Failure::AuthorizationDenied, fl!("add-device-rex-failed")),
                cx,
            );
            assert!(view.flash.is_none());
        });
    });
}

/// A record the catalog changed after the queue was filled — a readdress while
/// the launch waited, or a device the person switched off — is skipped rather
/// than refused, so it does not keep its place and hold the devices behind it.
/// A refusal that is only about this moment keeps its place, which
/// `a_launch_waits_for_a_request_already_in_flight` pins.
#[gpui::test]
fn a_launch_moves_on_past_a_record_it_may_no_longer_open(cx: &mut TestAppContext) {
    let mut devices = Devices::with_hosts(vec![
        host("lab", true),
        host("studio", true),
        host("office", true),
    ]);
    devices.queue_startup();
    // Between the queue and the launch: lab was readdressed and studio was
    // turned off, and the queue still names both of them.
    devices.hosts[0].unconfirmed = true;
    devices.hosts[0].automatic = false;
    devices.hosts[1].automatic = false;
    let queued: Vec<&str> = devices.startup.iter().map(String::as_str).collect();
    assert_eq!(queued, ["lab", "studio", "office"]);
    cx.update(|cx| {
        crate::bind_keys(cx);
        crate::rex_feature::install(true, cx);
        cx.set_global(devices);
    });
    let (view, cx) = cx.add_window_view(fixture_window);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.endpoints[0].connection.target = spaceport_client::ConnectTarget::Local;
            assert!(view.open_next_rex(window, cx));
            // lab and studio left the queue without opening: no question was
            // raised for the readdressed record, and office is the device whose
            // connect the launch began.
            assert!(cx.global::<Devices>().startup.is_empty());
            assert!(cx.global::<Devices>().pending.is_some());
            assert!(view.menu.rex_device.is_none());
            assert!(cx.global::<Devices>().error.is_none());
            // The record itself is untouched: skipping it is not answering it.
            assert!(cx.global::<Devices>().hosts[0].unconfirmed);
        });
    });
}

/// Acceptance bullet 3 of #1060: "restore available devices independently".
/// Three opted-in devices in one launch, the middle one unreachable: the first
/// and last still restore the panes the last quit saved, the refused one is
/// named in a notice, and the queue drains without retrying it on its own.
#[gpui::test]
fn an_unreachable_middle_device_never_stalls_the_other_restores(cx: &mut TestAppContext) {
    let mut office = host("office", true);
    office.label = "Office".into();
    let (view, cx) = launch(
        cx,
        vec![host("lab", true), office, host("bench", true)],
        Some(saved_record(vec![
            saved("lab"),
            saved("office"),
            saved("bench"),
        ])),
    );
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.endpoints[0].connection.target = spaceport_client::ConnectTarget::Local;
            // 1. lab opens first and restores the pane the last quit saved.
            assert!(view.open_next_rex(window, cx));
            cx.global_mut::<Devices>().pending = None;
            connected(cx, "lab");
            let lab = cx.global::<Devices>().resume("lab", cx);
            assert_eq!(
                lab,
                Resume::Open {
                    key: key("b"),
                    scroll: 0
                }
            );
            view.resume_rex_startup("lab", lab, cx);
            assert_eq!(
                Monitor::find(Some("lab"), cx).and_then(Monitor::selected_pane),
                Some(&key("b"))
            );
            assert!(view.flash.is_none());
            // 2. The middle device is unreachable: named in a notice, and the
            //    queue moves on rather than retrying it.
            view.continue_rex_startup(window, cx);
            assert!(
                cx.global::<Devices>().pending.is_some(),
                "the launch did not ask for the middle device"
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
            assert_eq!(
                cx.global::<Devices>().error,
                Some(fl!("add-device-rex-failed"))
            );
            // 3. bench opens last and restores its own saved pane.
            view.continue_rex_startup(window, cx);
            assert!(
                cx.global::<Devices>().pending.is_some(),
                "the refused device stalled the queue behind it"
            );
            cx.global_mut::<Devices>().pending = None;
            connected(cx, "bench");
            let bench = cx.global::<Devices>().resume("bench", cx);
            assert_eq!(
                bench,
                Resume::Open {
                    key: key("b"),
                    scroll: 0
                }
            );
            view.resume_rex_startup("bench", bench, cx);
            assert_eq!(
                Monitor::find(Some("bench"), cx).and_then(Monitor::selected_pane),
                Some(&key("b"))
            );
            // The refusal notice for office stays the one on screen, and the
            // launch has nothing left to open: the queue is drained, nothing
            // is in flight, and restore itself does not ask for office again.
            assert_eq!(
                view.flash.as_ref().map(|(flash, _)| flash.text.to_string()),
                Some(fl!("add-device-rex-startup-failed", device = "Office"))
            );
            assert!(cx.global::<Devices>().startup.is_empty());
            assert!(cx.global::<Devices>().pending.is_none());
            assert!(!view.open_next_rex(window, cx));
            assert!(cx.global::<Devices>().startup.is_empty());
        });
    });
    cx.run_until_parked();
    cx.update(|_, cx| {
        assert!(cx.global::<Devices>().pending.is_none());
        assert!(cx.global::<Devices>().startup.is_empty());
    });
}
