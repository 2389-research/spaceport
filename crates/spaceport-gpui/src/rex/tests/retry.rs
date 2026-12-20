// ABOUTME: Check that a lost device waits on its own retry curve, and stops on a trust question.
// ABOUTME: Keep the last verified roster standing while the app tries again.
use super::*;

#[test]
fn a_lost_roster_waits_on_the_curve_and_a_verified_one_clears_it() {
    let mut monitor = Monitor {
        device: Some("lab".into()),
        ..Monitor::default()
    };
    monitor.publish(sample());
    assert!(!monitor.session.schedule().waiting());
    monitor.fail(Failure::Unreachable);
    // The earlier roster stands, so the loss is a stale roster and is retried.
    assert_eq!(monitor.session.health(), Health::Stale);
    assert!(monitor.session.schedule().waiting());
    assert_eq!(monitor.session.schedule().review(), None);
    monitor.publish(sample());
    assert!(!monitor.session.schedule().waiting());
}

#[test]
fn a_device_whose_trust_changed_is_left_for_a_person() {
    for failure in [Failure::ChangedIdentity, Failure::AuthorizationDenied] {
        let mut monitor = Monitor {
            device: Some("lab".into()),
            ..Monitor::default()
        };
        monitor.publish(sample());
        monitor.fail(failure);
        // The last verified roster stands, so its pane keeps showing it and the
        // connect it offers is the user's decision.
        assert_eq!(monitor.session.health(), Health::Stale);
        assert!(monitor.device.is_some());
        assert_eq!(monitor.session.schedule().review(), Some(failure));
        assert!(
            !monitor.session.schedule().waiting(),
            "{failure:?} must never be retried by the app"
        );
        // A device that never answered is denied with nothing standing.
        let mut unopened = Monitor {
            device: Some("lab".into()),
            ..Monitor::default()
        };
        unopened.fail(failure);
        assert_eq!(unopened.session.health(), Health::Denied);
        assert!(!unopened.session.schedule().waiting());
        assert_eq!(unopened.session.schedule().review(), None);
    }
}

#[test]
fn a_device_that_never_answered_is_left_to_the_picker() {
    let mut monitor = Monitor {
        device: Some("lab".into()),
        ..Monitor::default()
    };
    monitor.fail(Failure::Unreachable);
    assert_eq!(monitor.session.health(), Health::Error);
    // Nothing stood, so there is no epoch for the app to recover by itself.
    assert!(!monitor.session.schedule().waiting());
}
