// ABOUTME: Check that a quick failure can arm the next attempt, and one window defers it.
// ABOUTME: Keep a busy picker or a second window from cancelling a device's retry.
use super::*;
use spaceport_control_protocol::protocol::rex::{Failure, MAX_RECOVERY};

#[test]
fn a_quick_failure_can_arm_the_next_attempt() {
    let mut monitor = Monitor::default();
    monitor.publish(crate::rex::tests::sample());
    monitor.fail(Failure::Unreachable);
    assert!(monitor.session.schedule_mut().take_arm());
    monitor.attempting();
    // The opening failed before the supervisor's next tick.
    monitor.fail(Failure::Unreachable);
    assert!(monitor.session.schedule().waiting());
    assert!(monitor.session.schedule_mut().take_arm());
}

#[gpui::test]
fn a_second_window_does_not_defer_a_saved_devices_retry(cx: &mut gpui::TestAppContext) {
    use crate::{rex::restore::tests::host, sidebar::layout_tests::fixture_window};
    cx.update(|cx| {
        crate::rex_feature::install(true, cx);
        cx.set_global(RexDevices::with_hosts(vec![host("lab", true)]));
    });
    let first = cx.add_window(fixture_window);
    let second = cx.add_window(fixture_window);
    for handle in [&first, &second] {
        assert!(
            handle
                .update(cx, |view, _, _| {
                    view.endpoints[0].connection.target = spaceport_client::ConnectTarget::Local
                })
                .is_ok()
        );
    }
    cx.update(|cx| {
        let mut monitor = Monitor {
            device: Some("lab".into()),
            ..Monitor::default()
        };
        monitor.publish(crate::rex::tests::sample());
        monitor.fail(Failure::Unreachable);
        monitor.session.schedule_mut().recheck(Instant::now());
        monitor.register(cx);
        let mut clock = SleepClock::now();
        let mut network = spaceport_endpoint::network_changes();
        // No window holds the surface yet, so the first window takes the retry
        // instead of deferring it for the window beside it.
        assert!(!step(Some("lab"), &mut clock, &mut network, cx));
        assert!(!Monitor::current(cx).session.schedule().waiting());
    });
}

/// A window that closed while another device was in front still gives back
/// its hold on the device behind it, so the device's retry is never blocked
/// by a dead window.
#[gpui::test]
fn a_closed_window_releases_its_hold_on_a_device_behind_the_front_one(
    cx: &mut gpui::TestAppContext,
) {
    use crate::{rex::restore::tests::host, sidebar::layout_tests::fixture_window};
    cx.update(|cx| {
        crate::rex_feature::install(true, cx);
        cx.set_global(RexDevices::with_hosts(vec![host("lab", true)]));
    });
    let holder = cx.add_window(fixture_window);
    let other = cx.add_window(fixture_window);
    let holder_window = holder
        .read_with(cx, |view, _| view.window_id)
        .unwrap_or_else(|_| panic!("the holder window closed"));
    assert!(
        other
            .update(cx, |view, _, _| {
                view.endpoints[0].connection.target = spaceport_client::ConnectTarget::Local
            })
            .is_ok()
    );
    cx.update(|cx| {
        let mut lab = Monitor::alongside_herdr();
        lab.device = Some("lab".into());
        lab.publish(crate::rex::tests::sample());
        lab.view = crate::rex::View::Rex;
        lab.take_surface(holder_window);
        lab.register(cx);
        let mut office = Monitor::alongside_herdr();
        office.device = Some("office".into());
        office.publish(crate::rex::tests::sample());
        office.view = crate::rex::View::Rex;
        office.register(cx);
        assert!(Monitor::foreground(Some("office"), cx));
        // The device behind the front one is lost while its holder stays open.
        let Some(lab) = Monitor::find_mut(Some("lab"), cx) else {
            panic!("the lab device left the fleet");
        };
        lab.fail(Failure::Unreachable);
    });
    // While the holder is open, another window leaves the retry to it.
    let refused = other
        .update(cx, |view, window, cx| view.recover_rex("lab", window, cx))
        .unwrap_or(true);
    assert!(!refused, "the other window took the held device");
    // The holder closes while another device is in front.
    cx.update(|cx| {
        assert!(
            holder
                .update(cx, |_, window, _| window.remove_window())
                .is_ok()
        );
    });
    cx.run_until_parked();
    cx.update(|cx| {
        assert_eq!(Monitor::current(cx).device.as_deref(), Some("office"));
        assert!(
            Monitor::find(Some("lab"), cx)
                .is_some_and(|monitor| !monitor.holds(holder_window) && !monitor.drawn_by_any()),
            "the closed window kept its hold on the device behind the front one"
        );
    });
    let recovered = other
        .update(cx, |view, window, cx| view.recover_rex("lab", window, cx))
        .unwrap_or(false);
    assert!(
        recovered,
        "the retry stayed blocked after its holder closed"
    );
}

/// A device the panel switched off has no automatic retry.
#[gpui::test]
fn a_disabled_host_is_not_reopened_by_its_retry(cx: &mut gpui::TestAppContext) {
    use crate::{rex::restore::tests::host, sidebar::layout_tests::fixture_window};
    cx.update(|cx| {
        crate::rex_feature::install(true, cx);
        let mut disabled = host("lab", true);
        disabled.enabled = false;
        cx.set_global(RexDevices::with_hosts(vec![disabled]));
    });
    let window = cx.add_window(fixture_window);
    assert!(
        window
            .update(cx, |view, _, _| {
                view.endpoints[0].connection.target = spaceport_client::ConnectTarget::Local
            })
            .is_ok()
    );
    cx.update(|cx| {
        let mut monitor = Monitor {
            device: Some("lab".into()),
            ..Monitor::default()
        };
        monitor.publish(crate::rex::tests::sample());
        monitor.fail(Failure::Unreachable);
        monitor.session.schedule_mut().recheck(Instant::now());
        monitor.register(cx);
        let mut clock = SleepClock::now();
        let mut network = spaceport_endpoint::network_changes();
        assert!(!step(Some("lab"), &mut clock, &mut network, cx));
        // The disabled host was never opened: the attempt never began, so the
        // schedule still waits for a person to turn the device back on.
        assert!(Monitor::current(cx).session.schedule().waiting());
    });
}

/// A retry never claims a surface beside one a window already holds: the
/// window holding the device takes it, and another window leaves it there.
#[gpui::test]
fn a_retry_lands_in_the_window_holding_the_devices_surface(cx: &mut gpui::TestAppContext) {
    use crate::{rex::restore::tests::host, sidebar::layout_tests::fixture_window};
    cx.update(|cx| {
        crate::rex_feature::install(true, cx);
        cx.set_global(RexDevices::with_hosts(vec![host("lab", true)]));
    });
    let first = cx.add_window(fixture_window);
    let second = cx.add_window(fixture_window);
    let second_window = second
        .read_with(cx, |view, _| view.window_id)
        .unwrap_or_else(|_| panic!("the second window closed"));
    for handle in [&first, &second] {
        assert!(
            handle
                .update(cx, |view, _, _| {
                    view.endpoints[0].connection.target = spaceport_client::ConnectTarget::Local
                })
                .is_ok()
        );
    }
    cx.update(|cx| {
        let mut monitor = Monitor {
            device: Some("lab".into()),
            ..Monitor::default()
        };
        monitor.publish(crate::rex::tests::sample());
        monitor.take_surface(second_window);
        monitor.fail(Failure::Unreachable);
        monitor.session.schedule_mut().recheck(Instant::now());
        monitor.register(cx);
    });
    // The window beside the surface does not take the retry from its holder.
    let refused = first
        .update(cx, |view, window, cx| view.recover_rex("lab", window, cx))
        .unwrap_or(true);
    assert!(!refused, "the window beside the surface took the retry");
    cx.update(|cx| {
        assert!(Monitor::current(cx).session.schedule().waiting());
        let mut clock = SleepClock::now();
        let mut network = spaceport_endpoint::network_changes();
        assert!(!step(Some("lab"), &mut clock, &mut network, cx));
        assert!(!Monitor::current(cx).session.schedule().waiting());
    });
}

#[gpui::test]
fn repeated_failures_do_not_grow_the_window(cx: &mut gpui::TestAppContext) {
    use crate::{rex::restore::tests::host, sidebar::layout_tests::fixture_window};
    cx.add_window(fixture_window);
    cx.update(|cx| {
        crate::rex_feature::install(true, cx);
        cx.set_global(RexDevices::with_hosts(vec![host("lab", true)]));
        let mut monitor = Monitor {
            device: Some("lab".into()),
            ..Monitor::default()
        };
        monitor.publish(crate::rex::tests::sample());
        monitor.register(cx);
        for cycle in 0..64u32 {
            // The retry the last loss armed begins, verifies a roster and loses
            // its device again, which is the cycle a repeated failure makes.
            Monitor::current_mut(cx).attempting();
            Monitor::current_mut(cx).publish(crate::rex::tests::sample());
            Monitor::current_mut(cx).fail(Failure::Unreachable);
            {
                let monitor = Monitor::current(cx);
                assert_eq!(
                    monitor.task_count(),
                    0,
                    "cycle {cycle} kept a task for a connection that ended"
                );
                assert!(
                    monitor.session.schedule().waiting(),
                    "cycle {cycle} armed no retry"
                );
                assert!(
                    monitor.recovery.len() <= MAX_RECOVERY,
                    "cycle {cycle} reports more than {MAX_RECOVERY} recoveries"
                );
            }
            // The one supervisor task that waits on the retry is the only task
            // a lost device may hold, however many times it is lost.
            arm(Some("lab".into()), cx);
            let monitor = Monitor::current(cx);
            assert_eq!(
                monitor.task_count(),
                1,
                "cycle {cycle} held more than the one waiting retry"
            );
            assert!(
                monitor.session.schedule().waiting(),
                "cycle {cycle} lost the wait its task was armed for"
            );
        }
        let monitor = Monitor::current(cx);
        assert_eq!(
            monitor.recovery.len(),
            MAX_RECOVERY,
            "a long recovery reports its newest recoveries and never a growing list"
        );
    });
}
