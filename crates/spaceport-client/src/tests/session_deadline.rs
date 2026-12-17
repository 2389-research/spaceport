// ABOUTME: Checks which request the connection's deadline names as it fires.
// ABOUTME: Covers the pipelined activation that waits beside an unacknowledged focus.
use super::*;
use crate::session::Barrier;

fn pending(id: &str, started: Instant) -> Pending {
    Pending {
        id: id.into(),
        method: Method::PaneFocus,
        bytes: Vec::new(),
        started,
    }
}

#[test]
fn the_deadline_names_the_request_due_first_whichever_slot_holds_it() {
    let mut session = Session::new(true, false);
    assert!(session.timed_out().is_none(), "a session waits on nothing");

    let focus = Instant::now();
    let activation = focus + Duration::from_millis(1);
    session.pending = Some(pending("gpui-1", focus));
    assert_eq!(
        session.timed_out().map(|pending| pending.id.as_str()),
        Some("gpui-1")
    );

    // The activation was sent behind the focus request, so only the barrier
    // holds it; the earlier focus request still owns the deadline.
    let activation = pending("gpui-2", activation);
    session.barrier = Some(Barrier::new(activation, Vec::new()));
    assert_eq!(
        session.timed_out().map(|pending| pending.id.as_str()),
        Some("gpui-1")
    );

    // Once the focus answer leaves the slot, the held activation is what fires.
    session.pending = None;
    assert_eq!(
        session.timed_out().map(|pending| pending.id.as_str()),
        Some("gpui-2")
    );
}
