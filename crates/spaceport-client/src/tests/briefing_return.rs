// ABOUTME: Pins what a returned visit keeps and what a replaced session takes away.
// ABOUTME: Proves a kept draft names its own conversation rather than the row beside it.
use super::*;
use crate::briefing_return::{ListAnchor, Restored, VisitReturn};
use crate::session_key::{ConnectionGeneration, Location, Match, SessionKey};

type Key = SessionKey<&'static str, &'static str, &'static str>;
type Visit = VisitReturn<&'static str, &'static str, &'static str>;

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

#[test]
fn an_unchanged_conversation_comes_back_with_everything_it_kept() {
    let read = pane("laptop", "boot-a", "w1:p1", "codex-1");
    let live = [pane("laptop", "boot-a", "w2:p4", "claude-1"), read.clone()];
    let restored = visit(read, 3).restore(&live, generation(1));
    assert_eq!(restored.agreement, Match::Conversation);
    assert_eq!(restored.session, Some(1));
    assert_eq!(restored.selection, Some(1));
    assert_eq!(
        restored.anchor.map(|a| (*a.row(), a.offset())),
        Some((1, 3))
    );
    assert_eq!(restored.draft, Some(1));
}

#[test]
fn a_restarted_connection_keeps_nothing() {
    let read = pane("laptop", "boot-a", "w1:p1", "codex-1");
    let live = [read.clone()];
    let restored = visit(read, 3).restore(&live, generation(2));
    assert_eq!(restored.agreement, Match::Stale);
    assert_eq!(restored.session, None);
    assert_eq!(restored.selection, None);
    assert_eq!(restored.anchor, None);
    assert_eq!(restored.draft, None);
}

#[test]
fn a_new_conversation_in_the_same_pane_keeps_only_the_place() {
    let was = pane("laptop", "boot-a", "w1:p1", "codex-1");
    let live = [pane("laptop", "boot-a", "w1:p1", "codex-2")];
    let restored = visit(was, 2).restore(&live, generation(1));
    assert_eq!(restored.agreement, Match::Terminal);
    assert_eq!(restored.session, Some(0));
    assert_eq!(restored.selection, None);
    assert_eq!(restored.anchor, None);
    assert_eq!(restored.draft, None);
}

#[test]
fn a_pane_whose_conversation_is_no_longer_identified_keeps_only_the_place() {
    let was = pane("laptop", "boot-a", "w1:p1", "codex-1");
    let live = [observed("laptop", "boot-a", "w1:p1", None)];
    let restored = visit(was, 2).restore(&live, generation(1));
    assert_eq!(restored.agreement, Match::Terminal);
    assert_eq!(restored.selection, None);
    assert_eq!(restored.draft, None);
}

#[test]
fn the_same_pane_id_on_another_host_keeps_nothing() {
    let was = pane("laptop", "boot-a", "w1:p1", "codex-1");
    let live = [pane("box", "boot-a", "w1:p1", "codex-1")];
    let restored = visit(was, 1).restore(&live, generation(1));
    assert_eq!(restored.agreement, Match::Stale);
    assert_eq!(restored.session, None);
    assert_eq!(restored.selection, None);
    assert_eq!(restored.draft, None);
}

#[test]
fn a_rebooted_daemon_that_reused_the_pane_keeps_nothing() {
    let was = pane("laptop", "boot-a", "w1:p1", "codex-1");
    let live = [pane("laptop", "boot-b", "w1:p1", "codex-1")];
    let restored = visit(was, 1).restore(&live, generation(1));
    assert_eq!(restored.agreement, Match::Stale);
    assert_eq!(restored.draft, None);
}

#[test]
fn a_conversation_that_moved_to_another_pane_keeps_nothing() {
    let was = pane("laptop", "boot-a", "w1:p1", "codex-1");
    let live = [pane("laptop", "boot-a", "w2:p4", "codex-1")];
    let restored = visit(was, 1).restore(&live, generation(1));
    assert_eq!(restored.agreement, Match::Stale);
    assert_eq!(restored.selection, None);
    assert_eq!(restored.draft, None);
}

#[test]
fn an_unchanged_conversation_without_a_pane_returns_and_has_no_terminal() {
    let read = unplaced("laptop", "codex-1");
    let live = [read.clone()];
    let restored = visit(read, 0).restore(&live, generation(1));
    assert_eq!(restored.agreement, Match::Conversation);
    assert_eq!(restored.session, Some(0));
    assert_eq!(restored.selection, Some(0));
    assert_eq!(restored.anchor.map(|anchor| anchor.offset()), Some(0));
    assert_eq!(restored.draft, Some(0));
    let row = &live[restored.session.expect("the same conversation")];
    assert_eq!(row.location().place(), None);
}

#[test]
fn a_new_conversation_without_a_pane_keeps_nothing() {
    let was = unplaced("laptop", "codex-1");
    let live = [unplaced("laptop", "codex-2")];
    let restored = visit(was, 1).restore(&live, generation(1));
    assert_eq!(restored.agreement, Match::Stale);
    assert_eq!(restored.session, None);
    assert_eq!(restored.draft, None);
}

#[test]
fn a_kept_draft_names_its_own_conversation_not_the_selected_row() {
    let read = pane("laptop", "boot-a", "w1:p1", "codex-1");
    let selected = pane("laptop", "boot-a", "w1:p2", "claude-1");
    let unsent = pane("laptop", "boot-a", "w1:p3", "pi-1");
    let record = VisitReturn::new(read.clone(), generation(1))
        .with_selection(selected.clone())
        .with_draft(unsent.clone());

    let live = [selected.clone(), unsent, read.clone()];
    let restored = record.restore(&live, generation(1));
    assert_eq!(restored.session, Some(2));
    assert_eq!(restored.selection, Some(0));
    assert_eq!(restored.draft, Some(1));

    // The drafted conversation was replaced in its pane. The selected row
    // still returns, and it does not inherit the draft.
    let live = [selected, pane("laptop", "boot-a", "w1:p3", "pi-2"), read];
    let restored = record.restore(&live, generation(1));
    assert_eq!(restored.selection, Some(0));
    assert_eq!(restored.draft, None);
}

#[test]
fn an_anchor_keeps_its_row_and_offset_together() {
    let read = pane("laptop", "boot-a", "w1:p1", "codex-1");
    let top = pane("laptop", "boot-a", "w1:p2", "claude-1");
    let record =
        VisitReturn::new(read.clone(), generation(1)).with_anchor(ListAnchor::new(top.clone(), 5));

    let live = [read.clone(), top];
    let restored = record.restore(&live, generation(1));
    assert_eq!(
        restored.anchor.map(|a| (*a.row(), a.offset())),
        Some((1, 5))
    );

    // The anchored row was replaced: its offset does not move to another row.
    let live = [read, pane("laptop", "boot-a", "w1:p2", "claude-2")];
    let restored = record.restore(&live, generation(1));
    assert_eq!(restored.anchor, None);
    assert_eq!(restored.session, Some(0));
}

#[test]
fn a_pane_only_visit_restores_position_but_never_a_draft() {
    let location = Location::<_, ()>::herdr(ConnectTarget::Local, "boot", "pane").unwrap();
    let key = SessionKey::new(location, None::<&str>).unwrap();
    let record = VisitReturn::new(key.clone(), generation(1))
        .with_selection(key.clone())
        .with_anchor(ListAnchor::new(key.clone(), 3))
        .with_draft(key.clone());
    let restored = record.restore(&[key], generation(1));
    assert_eq!(restored.selection, Some(0));
    assert_eq!(restored.anchor, Some(ListAnchor::new(0, 3)));
    assert_eq!(restored.draft, None);
}

#[test]
fn conflicting_rows_never_restore_by_list_order() {
    let key = pane("laptop", "boot", "pane", "old");
    let other = pane("laptop", "boot", "pane", "new");
    let record = visit(key.clone(), 1);
    for live in [[key.clone(), other], [key.clone(), key]] {
        assert_eq!(
            record.restore(&live, generation(1)),
            record.restore(&[], generation(1))
        );
    }
}

#[test]
fn an_empty_list_keeps_nothing() {
    let restored =
        visit(pane("laptop", "boot-a", "w1:p1", "codex-1"), 1).restore(&[], generation(1));
    assert_eq!(
        restored,
        Restored {
            agreement: Match::Stale,
            anchor: None,
            draft: None,
            selection: None,
            session: None,
        }
    );
}

#[test]
fn a_visit_that_recorded_no_parts_restores_the_session_alone() {
    let read = pane("laptop", "boot-a", "w1:p1", "codex-1");
    let live = [read.clone()];
    let restored = VisitReturn::new(read, generation(1)).restore(&live, generation(1));
    assert_eq!(restored.agreement, Match::Conversation);
    assert_eq!(restored.session, Some(0));
    assert_eq!(restored.selection, None);
    assert_eq!(restored.anchor, None);
    assert_eq!(restored.draft, None);
}

#[test]
fn restoring_answers_the_same_twice_without_consuming_the_record() {
    let read = pane("laptop", "boot-a", "w1:p1", "codex-1");
    let live = [read.clone()];
    let record = visit(read, 2);
    let first = record.restore(&live, generation(1));
    let second = record.restore(&live, generation(1));
    assert_eq!(first, second);
    assert_eq!(record.session(), &live[0]);
    // Nothing advanced: another generation is still a restart.
    assert_eq!(record.restore(&live, generation(2)).agreement, Match::Stale);
}
