// ABOUTME: Pins what a desktop return puts back and what a replaced visit takes away.
// ABOUTME: Proves the detail and the unsent text return only with their own row.
#![allow(clippy::expect_used, clippy::unwrap_used)]
use super::*;
use spaceport_client::{
    briefing_return::ListAnchor,
    session_key::{Location, Match},
};

type Key = SessionKey<&'static str, &'static str, &'static str>;
type Visit = VisitReturn<&'static str, &'static str, &'static str>;
type VisitPath = ReturnPath<&'static str, &'static str, &'static str>;

fn generation(started: u64) -> ConnectionGeneration {
    ConnectionGeneration::new(started)
}

/// A pane of one daemon boot on one host, holding one identified conversation.
fn pane(
    host: &'static str,
    boot: &'static str,
    pane: &'static str,
    conversation: &'static str,
) -> Key {
    let location = Location::herdr(host, boot, pane).expect("a named pane");
    SessionKey::new(location, Some(conversation)).expect("a placed conversation")
}

/// A conversation reached on a host with no pane of its own.
fn unplaced(host: &'static str, conversation: &'static str) -> Key {
    SessionKey::new(Location::unplaced(host), Some(conversation)).expect("a conversation")
}

/// The reading the pane id `pane` holds in one daemon boot, with whatever
/// conversation was observed there: `None` is a conversation nobody identified.
fn observed(
    host: &'static str,
    boot: &'static str,
    pane: &'static str,
    conversation: Option<&'static str>,
) -> Key {
    let location = Location::herdr(host, boot, pane).expect("a named pane");
    SessionKey::new(location, conversation).expect("a placed reading")
}

/// A visit that had all three parts, each naming the conversation it read.
fn visit(session: Key, offset: u32) -> Visit {
    VisitReturn::new(session.clone(), generation(1))
        .with_selection(session.clone())
        .with_anchor(ListAnchor::new(session.clone(), offset))
        .with_draft(session)
}

/// A path that has left `visit` for a terminal, its detail `detail` rows down.
fn left(visit: Visit, detail: u32) -> VisitPath {
    let mut path = VisitPath::default();
    path.leave(visit, detail);
    path
}

#[test]
fn an_unchanged_conversation_comes_back_with_everything_it_kept() {
    let read = pane("laptop", "boot-a", "w1:p1", "codex-1");
    let live = [pane("laptop", "boot-a", "w2:p4", "claude-1"), read.clone()];
    let returned = left(visit(read, 3), 6)
        .restore(&live, generation(1))
        .expect("the visit that was left");

    assert_eq!(returned.restored.agreement, Match::Conversation);
    assert_eq!(returned.restored.session, Some(1));
    assert_eq!(returned.restored.selection, Some(1));
    assert_eq!(
        returned
            .restored
            .anchor
            .map(|anchor| (*anchor.row(), anchor.offset())),
        Some((1, 3))
    );
    assert_eq!(returned.restored.draft, Some(1));
    assert_eq!(returned.detail, Some(6));
}

#[test]
fn a_restarted_connection_keeps_nothing() {
    let read = pane("laptop", "boot-a", "w1:p1", "codex-1");
    let live = [read.clone()];
    let returned = left(visit(read, 3), 6)
        .restore(&live, generation(2))
        .expect("the visit that was left");

    assert_eq!(returned.restored.agreement, Match::Stale);
    assert_eq!(returned.restored.session, None);
    assert_eq!(returned.restored.selection, None);
    assert_eq!(returned.restored.anchor, None);
    assert_eq!(
        returned.restored.draft, None,
        "unsent text is never offered to a row of another connection generation"
    );
    assert_eq!(returned.detail, None);
}

#[test]
fn a_new_conversation_in_the_same_pane_keeps_only_the_place() {
    let was = pane("laptop", "boot-a", "w1:p1", "codex-1");
    let live = [pane("laptop", "boot-a", "w1:p1", "codex-2")];
    let returned = left(visit(was, 2), 5)
        .restore(&live, generation(1))
        .expect("the visit that was left");

    assert_eq!(returned.restored.agreement, Match::Terminal);
    assert_eq!(returned.restored.session, Some(0));
    assert_eq!(returned.restored.selection, None);
    assert_eq!(returned.restored.anchor, None);
    assert_eq!(returned.restored.draft, None);
    assert_eq!(
        returned.detail, None,
        "another conversation's detail is read from its own top"
    );
}

#[test]
fn a_pane_whose_conversation_is_no_longer_identified_keeps_only_the_place() {
    let was = pane("laptop", "boot-a", "w1:p1", "codex-1");
    let live = [observed("laptop", "boot-a", "w1:p1", None)];
    let returned = left(visit(was, 2), 5)
        .restore(&live, generation(1))
        .expect("the visit that was left");

    assert_eq!(returned.restored.agreement, Match::Terminal);
    assert_eq!(returned.restored.session, Some(0));
    assert_eq!(returned.restored.selection, None);
    assert_eq!(returned.restored.draft, None);
    assert_eq!(returned.detail, None);
}

#[test]
fn a_pane_only_visit_restores_position_but_never_a_draft() {
    let location = Location::herdr("laptop", "boot-a", "w1:p1").expect("a named pane");
    let key = SessionKey::new(location, None::<&'static str>).expect("a placed pane");
    let record = VisitReturn::new(key.clone(), generation(1))
        .with_selection(key.clone())
        .with_anchor(ListAnchor::new(key.clone(), 3))
        .with_draft(key.clone());
    let live = [key];

    let returned = left(record, 2)
        .restore(&live, generation(1))
        .expect("the visit that was left");
    assert_eq!(returned.restored.selection, Some(0));
    assert_eq!(returned.restored.anchor, Some(ListAnchor::new(0, 3)));
    assert_eq!(
        returned.restored.draft, None,
        "a pane alone names no conversation to keep text for"
    );
    assert_eq!(returned.detail, Some(2));
}

#[test]
fn a_conversation_without_a_pane_comes_back_with_its_own_detail() {
    let read = unplaced("laptop", "codex-1");
    let live = [read.clone()];
    let returned = left(visit(read, 0), 4)
        .restore(&live, generation(1))
        .expect("the visit that was left");

    assert_eq!(returned.restored.agreement, Match::Conversation);
    assert_eq!(returned.restored.session, Some(0));
    assert_eq!(returned.restored.selection, Some(0));
    assert_eq!(returned.restored.draft, Some(0));
    assert_eq!(returned.detail, Some(4));
}

#[test]
fn a_detail_offset_comes_back_only_with_the_row_it_belonged_to() {
    let read = pane("laptop", "boot-a", "w1:p1", "codex-1");
    let selected = pane("laptop", "boot-a", "w1:p2", "claude-1");
    let record = VisitReturn::new(read.clone(), generation(1))
        .with_selection(selected.clone())
        .with_anchor(ListAnchor::new(selected, 1))
        .with_draft(read.clone());

    // The selected conversation was replaced in its pane while the visit's own
    // session stayed. Only the session and its draft return.
    let live = [read, pane("laptop", "boot-a", "w1:p2", "claude-2")];
    let returned = left(record, 7)
        .restore(&live, generation(1))
        .expect("the visit that was left");

    assert_eq!(returned.restored.session, Some(0));
    assert_eq!(returned.restored.draft, Some(0));
    assert_eq!(returned.restored.selection, None);
    assert_eq!(returned.restored.anchor, None);
    assert_eq!(
        returned.detail, None,
        "another row's detail is never scrolled to this one's reading position"
    );
}

#[test]
fn a_visit_that_recorded_no_selection_carries_no_detail_offset() {
    let read = pane("laptop", "boot-a", "w1:p1", "codex-1");
    let live = [read.clone()];
    let returned = left(VisitReturn::new(read, generation(1)), 5)
        .restore(&live, generation(1))
        .expect("the visit that was left");

    assert_eq!(returned.restored.session, Some(0));
    assert_eq!(returned.restored.selection, None);
    assert_eq!(
        returned.detail, None,
        "a detail offset needs the selection whose detail it was"
    );
}

#[test]
fn conflicting_rows_never_restore_by_list_order() {
    let key = pane("laptop", "boot", "pane", "old");
    let other = pane("laptop", "boot", "pane", "new");

    for live in [[key.clone(), other], [key.clone(), key.clone()]] {
        let returned = left(visit(key.clone(), 1), 2)
            .restore(&live, generation(1))
            .expect("the visit that was left");
        assert_eq!(returned.restored.session, None);
        assert_eq!(returned.restored.selection, None);
        assert_eq!(returned.restored.anchor, None);
        assert_eq!(returned.detail, None);
    }
}

#[test]
fn an_empty_list_keeps_nothing() {
    let returned = left(visit(pane("laptop", "boot-a", "w1:p1", "codex-1"), 1), 2)
        .restore(&[], generation(1))
        .expect("the visit that was left");

    assert_eq!(
        returned,
        Returned {
            detail: None,
            restored: Restored {
                agreement: Match::Stale,
                anchor: None,
                draft: None,
                selection: None,
                session: None,
            },
        }
    );
}

#[test]
fn nothing_is_put_back_before_a_visit_is_left() {
    let read = pane("laptop", "boot-a", "w1:p1", "codex-1");
    assert_eq!(
        VisitPath::default().restore(&[read], generation(1)),
        None,
        "a return with no visit to restore is not a visit to guess"
    );
}

#[test]
fn a_return_is_answered_once() {
    let read = pane("laptop", "boot-a", "w1:p1", "codex-1");
    let live = [read.clone()];
    let mut path = left(visit(read, 2), 4);

    assert!(path.restore(&live, generation(1)).is_some());
    assert_eq!(
        path.restore(&live, generation(1)),
        None,
        "the record is spent, so its text is never offered to a row twice"
    );
}

#[test]
fn a_later_leave_replaces_the_visit_before_it() {
    let first = pane("laptop", "boot-a", "w1:p1", "codex-1");
    let second = pane("laptop", "boot-a", "w2:p4", "claude-1");
    let mut path = left(visit(first.clone(), 2), 4);
    path.leave(visit(second.clone(), 9), 1);

    let live = [first, second];
    let returned = path
        .restore(&live, generation(1))
        .expect("the visit left last");
    assert_eq!(returned.restored.session, Some(1));
    assert_eq!(
        returned.restored.anchor.map(|anchor| anchor.offset()),
        Some(9)
    );
    assert_eq!(returned.restored.draft, Some(1));
    assert_eq!(returned.detail, Some(1));
}

#[test]
fn a_return_rearms_the_path_for_the_context_left_after_it() {
    let first = pane("laptop", "boot-a", "w1:p1", "codex-1");
    let second = pane("laptop", "boot-a", "w2:p4", "claude-1");
    let live = [first.clone(), second.clone()];
    let mut path = left(visit(first, 2), 4);

    let came_back = path
        .restore(&live, generation(1))
        .expect("the visit left first");
    assert_eq!(came_back.restored.session, Some(0));
    assert_eq!(came_back.detail, Some(4));

    // The person leaves again, after a restart, so the visit records the
    // context it was left in rather than the one the first return spent.
    path.leave(
        VisitReturn::new(second.clone(), generation(2))
            .with_selection(second.clone())
            .with_anchor(ListAnchor::new(second.clone(), 9))
            .with_draft(second),
        1,
    );
    let returned = path
        .restore(&live, generation(2))
        .expect("the visit left after the return");

    assert_eq!(
        returned.restored.agreement,
        Match::Conversation,
        "the rearmed record is read in the new context, never the one the first return spent"
    );
    assert_eq!(returned.restored.session, Some(1));
    assert_eq!(returned.restored.selection, Some(1));
    assert_eq!(
        returned
            .restored
            .anchor
            .map(|anchor| (*anchor.row(), anchor.offset())),
        Some((1, 9))
    );
    assert_eq!(returned.restored.draft, Some(1));
    assert_eq!(
        returned.detail,
        Some(1),
        "the detail is the one left after the return, never the one left before it"
    );
    assert_eq!(
        path.restore(&live, generation(2)),
        None,
        "the second return spends the second visit too"
    );
}

#[test]
fn the_unsent_text_stays_in_the_callers_own_field() {
    let read = pane("laptop", "boot-a", "w1:p1", "codex-1");
    let live = [read.clone()];
    let unsent = String::from("hold the release until the survey lands");

    let returned = left(visit(read, 0), 0)
        .restore(&live, generation(1))
        .expect("the visit that was left");

    assert_eq!(returned.restored.draft, Some(0));
    assert_eq!(
        unsent, "hold the release until the survey lands",
        "the record names a row and holds the text nowhere, so it can neither restore nor replay it"
    );
}
