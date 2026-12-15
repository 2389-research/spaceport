//! Which session, which reading of the connection, and which provider process
//! a confirmation belongs to.

use super::*;

#[test]
fn the_confirmation_names_the_session_the_reading_and_the_process_it_was_taken_in() {
    let held = confirmation();
    assert_eq!(held.key(), &session("pane-1", Some("c0ffee")));
    assert_eq!(held.generation(), ConnectionGeneration::new(4));
    assert_eq!(held.incarnation(), &Incarnation(9));
    assert_eq!(held.request(), &request());
    assert_eq!(held.action(), &Step::Steer);
    assert_eq!(held.payload(), "go on");
}

#[test]
fn a_request_read_in_another_generation_is_not_bound() {
    let bound = Confirmation::new(
        session("pane-1", Some("c0ffee")),
        ConnectionGeneration::new(5),
        Incarnation(9),
        request(),
        Step::Steer,
        "go on".to_owned(),
        REVISION,
    );
    assert_eq!(bound, None);
}

#[test]
fn a_restarted_connection_ends_the_confirmation() {
    let live = Live {
        generation: ConnectionGeneration::new(5),
        ..Live::agreeing()
    };
    assert_eq!(check(confirmation(), &live, 10), Err(Refusal::Generation));
}

#[test]
fn another_connection_is_named_before_another_session() {
    let live = Live {
        generation: ConnectionGeneration::new(5),
        key: session("pane-2", Some("c0ffee")),
        ..Live::agreeing()
    };
    assert_eq!(check(confirmation(), &live, 10), Err(Refusal::Generation));
}

#[test]
fn another_pane_ends_the_confirmation() {
    let live = Live {
        key: session("pane-2", Some("c0ffee")),
        ..Live::agreeing()
    };
    assert_eq!(
        check(confirmation(), &live, 10),
        Err(Refusal::Session(Match::Stale))
    );
}

#[test]
fn another_host_ends_the_confirmation() {
    let live = Live {
        key: session_on("host-2", "pane-1", Some("c0ffee")),
        ..Live::agreeing()
    };
    assert_eq!(
        check(confirmation(), &live, 10),
        Err(Refusal::Session(Match::Stale))
    );
}

#[test]
fn a_terminal_without_the_conversation_ends_the_confirmation() {
    let live = Live {
        key: session("pane-1", None),
        ..Live::agreeing()
    };
    assert_eq!(
        check(confirmation(), &live, 10),
        Err(Refusal::Session(Match::Terminal))
    );
}

#[test]
fn another_provider_process_ends_the_confirmation() {
    let live = Live {
        incarnation: Incarnation(10),
        ..Live::agreeing()
    };
    assert_eq!(check(confirmation(), &live, 10), Err(Refusal::Incarnation));
}
