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
fn a_second_window_defers_the_retry_instead_of_cancelling_it(cx: &mut gpui::TestAppContext) {
    use crate::{rex::restore::tests::host, sidebar::layout_tests::fixture_window};
    cx.add_window(fixture_window);
    cx.add_window(fixture_window);
    cx.update(|cx| {
        crate::rex_feature::install(true, cx);
        cx.set_global(RexDevices::with_hosts(vec![host("lab", true)]));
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
        assert!(step(Some("lab"), &mut clock, &mut network, cx));
        assert!(Monitor::current(cx).session.schedule().waiting());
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
