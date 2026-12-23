// ABOUTME: Record the fleet a New Workspace is judged against, before it is sent.
// ABOUTME: Settle a lost reply only on one new workspace, never on a name or a count.
use super::*;
use crate::rex::tests::spaces::{rex_device, workspace_roster, workspace_sample};
use spaceport_rex_runtime::operation::Settled;

/// One fixture session, copied out so a test can give it another identity.
fn session_of(
    roster: &spaceport_rex_client::Roster,
    index: usize,
) -> spaceport_rex_client::Session {
    let Ok(value) = serde_json::to_value(&roster.sessions[index]) else {
        panic!("the fixture session serializes")
    };
    let Ok(session) = serde_json::from_value(value) else {
        panic!("the fixture session decodes")
    };
    session
}

/// The roster Rex answers with after a lost reply: the two fixture sessions and
/// one more, cut down to `blocks` of its own.
fn roster_with(id: &str, blocks: usize) -> spaceport_rex_client::Roster {
    let mut roster = workspace_roster();
    let mut session = session_of(&roster, 0);
    session.session_id = id.into();
    session.blocks.truncate(blocks);
    roster.sessions.push(session);
    roster
}

#[test]
fn a_request_records_its_device_identity_and_fleet_before_it_is_sent() {
    let mut monitor = rex_device();
    monitor.publish(workspace_sample());
    let Some(request) = monitor.reserve_workspace(crate::rex::tests::surface(), None) else {
        panic!("no request")
    };
    assert_eq!(request.ticket.intent().target(), "-fixture");
    assert!(
        monitor
            .session
            .identity()
            .is_some_and(|pin| Arc::ptr_eq(&pin, request.ticket.intent().pin()))
    );
    // The sessions the window already lists cannot become this creation.
    assert!(matches!(
        request.ticket.intent().settle(&workspace_roster()),
        Settled::Unsettled
    ));
    assert!(matches!(
        request.ticket.intent().settle(&roster_with("u", 1)),
        Settled::Created(key) if key.0.as_ref() == "u" && key.1.as_ref() == "a"
    ));
}

#[test]
fn a_device_that_has_observed_nothing_records_no_request() {
    let mut monitor = rex_device();
    monitor.observation = None;
    assert!(
        monitor
            .reserve_workspace(crate::rex::tests::surface(), None)
            .is_none()
    );
}
