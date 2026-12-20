// ABOUTME: Keep what one epoch began from carrying into the next one.
// ABOUTME: A lost channel revokes a pending request instead of replaying it.
use super::*;

#[test]
fn a_lost_epoch_revokes_its_request_and_the_reconnect_starts_clean() {
    let mut monitor = Monitor::default();
    monitor.publish(sample());
    let Some(ticket) = monitor
        .session
        .begin(spaceport_rex_runtime::operation::Intent::record(
            "-fixture".into(),
            spaces::workspace_pin(),
            std::iter::empty(),
        ))
    else {
        panic!("a live device holds one request")
    };
    monitor.fail(Failure::Unreachable);
    // The epoch that asked for the workspace is gone, so its ticket is dead:
    // the request cannot send, and the window cannot follow a receipt into
    // another epoch.
    assert!(ticket.cancelled());
    assert!(monitor.operation().ticket().is_none());
    assert_eq!(monitor.session.health(), Health::Stale);
    // A reconnect verifies its own state and starts with no pending request,
    // so no action is replayed into it.
    monitor.publish(sample());
    assert_eq!(monitor.session.health(), Health::Live);
    assert!(monitor.operation().ticket().is_none());
    assert_eq!(
        monitor.recovery.back().map(|record| record.outcome),
        Some(RecoveryOutcome::Connected)
    );
}
