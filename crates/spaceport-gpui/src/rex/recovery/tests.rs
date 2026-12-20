// ABOUTME: Check that a quick failure can arm the next attempt, and one window defers it.
// ABOUTME: Keep a busy picker or a second window from cancelling a device's retry.
use super::*;
use spaceport_control_protocol::protocol::rex::Failure;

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
