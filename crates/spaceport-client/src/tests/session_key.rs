// ABOUTME: Pins which readings of an agent session a recorded key still names.
// ABOUTME: Proves a reused id, a reboot, a replacement and a new generation go
// ABOUTME: stale while a display-only rename does not.
use super::*;
use crate::session_key::{ConnectionGeneration, Location, Match, Place, SessionKey};

type Key = SessionKey<&'static str, &'static str, &'static str>;

fn generation(started: u64) -> ConnectionGeneration {
    ConnectionGeneration::new(started)
}

/// A pane of one daemon boot on one host, holding one identified conversation.
fn key(
    host: &'static str,
    boot: &'static str,
    pane: &'static str,
    conversation: Option<&'static str>,
) -> Key {
    let location = Location::herdr(host, boot, pane).expect("a named pane");
    SessionKey::new(location, conversation).expect("a pane or a conversation")
}

fn core(host: &'static str, terminal: &'static str, conversation: Option<&'static str>) -> Key {
    SessionKey::new(Location::core(host, terminal), conversation).expect("a terminal")
}

#[test]
fn the_same_pane_id_on_another_host_is_another_session() {
    let laptop = key("laptop", "boot-a", "w1:p1", Some("codex-1"));
    let remote = key("box", "boot-a", "w1:p1", Some("codex-1"));
    assert_eq!(
        laptop.revalidate(generation(1), &remote, generation(1)),
        Match::Stale
    );
}

#[test]
fn a_different_connection_target_cannot_inherit_a_local_pane() {
    let session = |target: ConnectTarget| {
        let location = Location::<_, ()>::herdr(target, "boot", "pane").expect("a named pane");
        SessionKey::new(location, Some("session")).expect("a placed session")
    };
    let recorded = session(ConnectTarget::Local);
    let live = session(ConnectTarget::Socket("/synthetic/other.sock".into()));
    assert_eq!(
        recorded.revalidate(generation(1), &live, generation(1)),
        Match::Stale
    );
}

#[test]
fn a_rebooted_daemon_stales_the_pane_id_it_reused() {
    let before = key("laptop", "boot-a", "w1:p1", Some("codex-1"));
    let after = key("laptop", "boot-b", "w1:p1", Some("codex-1"));
    assert_eq!(
        before.revalidate(generation(1), &after, generation(1)),
        Match::Stale
    );
}

#[test]
fn a_recreated_conversation_keeps_the_terminal_and_not_the_conversation() {
    // The agent restarted in the same live pane. Terminal navigation still
    // reaches that pane, but the old conversation, its drafts and its answers
    // belong to the session that ended.
    let ended = key("laptop", "boot-a", "w1:p1", Some("codex-1"));
    let started = key("laptop", "boot-a", "w1:p1", Some("codex-2"));
    assert_eq!(
        ended.revalidate(generation(1), &started, generation(1)),
        Match::Terminal
    );
}

#[test]
fn a_restarted_connection_stales_every_recording_until_it_is_read_again() {
    let recorded = key("laptop", "boot-a", "w1:p1", Some("codex-1"));
    let live = key("laptop", "boot-a", "w1:p1", Some("codex-1"));
    assert_eq!(
        recorded.revalidate(generation(1), &live, generation(2)),
        Match::Stale
    );
    assert_eq!(
        recorded.revalidate(generation(2), &live, generation(2)),
        Match::Conversation
    );
}

/// One daemon report about a pane: the ids it carries, and the display text
/// that sits beside them.
struct Report {
    pane_id: &'static str,
    title: &'static str,
}

/// The key a caller takes from a report. The title is dropped here, which is
/// the rule: a rename is not a session.
fn key_of(report: &Report) -> Key {
    let Report { pane_id, title } = report;
    let _ = title;
    key("laptop", "boot-a", pane_id, Some("codex-1"))
}

#[test]
fn a_display_only_rename_keeps_the_same_session() {
    let before = Report {
        pane_id: "w1:p1",
        title: "refactoring the parser",
    };
    let after = Report {
        pane_id: "w1:p1",
        title: "waiting for you",
    };
    assert_eq!(
        key_of(&before).revalidate(generation(1), &key_of(&after), generation(1)),
        Match::Conversation
    );
}

#[test]
fn an_unidentified_conversation_never_authorizes_a_recorded_one() {
    let recorded = key("laptop", "boot-a", "w1:p1", Some("codex-1"));
    let lost = key("laptop", "boot-a", "w1:p1", None);
    assert_eq!(
        recorded.revalidate(generation(1), &lost, generation(1)),
        Match::Terminal,
        "one side never identified the conversation"
    );
    let unknown = key("laptop", "boot-a", "w1:p1", None);
    assert_eq!(
        unknown.revalidate(generation(1), &lost, generation(1)),
        Match::Terminal,
        "two absent conversations say only that the place agrees"
    );
}

#[test]
fn two_panes_observing_one_conversation_are_two_sessions() {
    let left = key("laptop", "boot-a", "w1:p1", Some("codex-1"));
    let right = key("laptop", "boot-a", "w1:p2", Some("codex-1"));
    assert_eq!(left.conversation(), right.conversation());
    assert_ne!(left, right, "each pane is its own key");
    assert_eq!(
        left.revalidate(generation(1), &right, generation(1)),
        Match::Stale
    );
}

#[test]
fn a_conversation_without_a_pane_is_named_by_its_host_and_conversation() {
    let recorded: Key = SessionKey::new(Location::unplaced("laptop"), Some("codex-1"))
        .expect("a conversation names a session");
    let live: Key = SessionKey::new(Location::unplaced("laptop"), Some("codex-1"))
        .expect("a conversation names a session");
    assert_eq!(recorded.location().place(), None);
    assert_eq!(
        recorded.revalidate(generation(4), &live, generation(4)),
        Match::Conversation
    );
    let elsewhere: Key = SessionKey::new(Location::unplaced("box"), Some("codex-1"))
        .expect("a conversation names a session");
    assert_eq!(
        recorded.revalidate(generation(4), &elsewhere, generation(4)),
        Match::Stale
    );
}

#[test]
fn a_replaced_unplaced_conversation_has_no_terminal_to_fall_back_to() {
    let recorded: Key = SessionKey::new(Location::unplaced("laptop"), Some("codex-1"))
        .expect("a conversation names a session");
    let replacement: Key = SessionKey::new(Location::unplaced("laptop"), Some("codex-2"))
        .expect("a conversation names a session");
    assert_eq!(
        recorded.revalidate(generation(4), &replacement, generation(4)),
        Match::Stale
    );
}

#[test]
fn a_host_alone_names_no_session() {
    let empty: Option<Key> = SessionKey::new(Location::unplaced("laptop"), None);
    assert_eq!(empty, None);
}

#[test]
fn an_empty_boot_or_pane_names_nothing() {
    assert_eq!(Location::<&str, &str>::herdr("laptop", "", "w1:p1"), None);
    assert_eq!(Location::<&str, &str>::herdr("laptop", "boot-a", ""), None);
}

#[test]
fn a_core_terminal_keeps_its_key_across_a_tab_move() {
    // A Core terminal's place has no tab, so moving it between tabs cannot
    // change which session it is. The caller still proves the current store
    // holds the terminal.
    let recorded = core("laptop", "t7", Some("program-1"));
    let moved = core("laptop", "t7", Some("program-1"));
    assert_eq!(
        recorded.revalidate(generation(1), &moved, generation(1)),
        Match::Conversation
    );
}

#[test]
fn a_core_terminal_id_on_another_host_is_another_session() {
    let here = core("laptop", "t7", Some("program-1"));
    let there = core("box", "t7", Some("program-1"));
    assert_eq!(
        here.revalidate(generation(1), &there, generation(1)),
        Match::Stale
    );
}

#[test]
fn a_core_terminal_without_a_known_conversation_is_terminal_only() {
    // herdr-core reports a run state, not an agent kind, so a terminal a
    // caller cannot tie to a provider session is only a place.
    let recorded = core("laptop", "t7", Some("program-1"));
    let relabelled = core("laptop", "t7", None);
    assert_eq!(
        recorded.revalidate(generation(1), &relabelled, generation(1)),
        Match::Terminal
    );
}

#[test]
fn a_core_terminal_place_carries_the_callers_own_id() {
    let location = Location::core("laptop", "t7");
    assert_eq!(*location.host(), "laptop");
    assert_eq!(location.place(), Some(&Place::Core("t7")));
}
