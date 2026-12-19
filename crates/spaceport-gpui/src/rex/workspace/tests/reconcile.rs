// ABOUTME: Record the fleet a New Workspace is judged against, before it is sent.
// ABOUTME: Settle a lost reply only on one new workspace, never on a name or a count.
use super::*;
use crate::rex::tests::spaces::{rex_device, workspace_roster, workspace_sample};

/// The identity the fixture device answers as.
fn pin() -> Arc<Pin> {
    let Ok(pin) = Pin::decode(workspace_sample().roster.to_string().as_bytes()) else {
        panic!("invalid fixture identity")
    };
    Arc::new(pin)
}

/// An intent recorded against the two sessions the fixture fleet holds.
fn recorded(sessions: &[&str]) -> Intent {
    Intent::record(
        "-fixture".into(),
        pin(),
        sessions.iter().map(|id| Arc::from(*id)),
    )
}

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
    let Some(request) = monitor.reserve_workspace(None) else {
        panic!("no request")
    };
    assert_eq!(request.intent.target, "-fixture");
    assert!(
        monitor
            .session
            .identity()
            .is_some_and(|pin| Arc::ptr_eq(&pin, &request.intent.pin))
    );
    // The sessions the window already lists cannot become this creation.
    assert!(matches!(
        request.intent.settle(&workspace_roster()),
        Settled::Unsettled
    ));
    assert!(matches!(
        request.intent.settle(&roster_with("u", 1)),
        Settled::Created(key) if key.0.as_ref() == "u" && key.1.as_ref() == "a"
    ));
}

#[test]
fn a_device_that_has_observed_nothing_records_no_request() {
    let mut monitor = rex_device();
    monitor.observation = None;
    assert!(monitor.reserve_workspace(None).is_none());
}

#[test]
fn one_new_workspace_with_one_terminal_settles_a_lost_reply() {
    let intent = recorded(&["s", "t"]);
    let Settled::Created(key) = intent.settle(&roster_with("u", 1)) else {
        panic!("one new workspace was not taken as the creation")
    };
    assert_eq!(key, ("u".into(), "a".into()));
}

#[test]
fn a_fleet_without_a_new_workspace_settles_nothing() {
    // The request may still be running, and Rex has no idempotency token, so
    // absence never becomes a refusal.
    let intent = recorded(&["s", "t"]);
    assert!(matches!(
        intent.settle(&workspace_roster()),
        Settled::Unsettled
    ));
    // A workspace the fleet already listed is never this creation, however
    // much it looks like one.
    let mut listed = roster_with("u", 1);
    listed.sessions.retain(|session| session.session_id == "u");
    assert!(matches!(
        recorded(&["u"]).settle(&listed),
        Settled::Unsettled
    ));
}

#[test]
fn two_new_workspaces_settle_nothing() {
    let intent = recorded(&["s", "t"]);
    let mut roster = roster_with("u", 1);
    let mut other = session_of(&roster, 1);
    other.session_id = "v".into();
    roster.sessions.push(other);
    // Another client's creation cannot be told from this window's.
    assert!(matches!(intent.settle(&roster), Settled::Unsettled));
}

#[test]
fn a_new_workspace_without_one_terminal_to_open_is_named_instead_of_confirmed() {
    let intent = recorded(&["s", "t"]);
    // The workspace is real, so it is named for review: nothing in it proves
    // it is this request's, and a second request would make another.
    for blocks in [0, 2] {
        assert!(
            matches!(
                intent.settle(&roster_with("u", blocks)),
                Settled::Unconfirmed(session) if session.as_ref() == "u"
            ),
            "{blocks} terminals were taken as one creation"
        );
    }
}
