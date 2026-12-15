// ABOUTME: Checks which terminals a closed herdr-core tab leaves to end.
// ABOUTME: Covers a driven tab, a mirror, a terminal another tab types into, and
// ABOUTME: one two closing tabs share.
use super::*;
use spaceport_panes::{Axis, Panes};
use std::time::Instant;

fn id(name: &str) -> TerminalId {
    TerminalId::try_from(name.to_owned()).unwrap()
}

fn key() -> CoreGroupKey {
    CoreGroupKey::new("local", None, "spaceport", Uuid::from_u128(71)).unwrap()
}

fn finish(store: &mut Store) -> Vec<TerminalId> {
    let now = Instant::now();
    let mut ended = Vec::new();
    while let Some((terminal, done)) = store.claim_ending("local", now) {
        ended.push(terminal);
        done.send(()).unwrap();
    }
    store.poll_endings(now);
    ended
}

fn open(store: &mut Store, panes: Panes, observe: bool) -> TabId {
    store
        .open_core(
            &key(),
            Some(Location::CoreTerminal {
                panes,
                observe,
                name: None,
            }),
        )
        .unwrap()
}

#[test]
fn closing_a_terminal_tab_ends_its_terminals_and_cannot_be_reopened() {
    let mut store = Store::default();
    let mut panes = Panes::single(id("t1"));
    panes.split(&id("t1"), Axis::Row, id("t2")).unwrap();
    let tab = open(&mut store, panes, false);
    assert!(!store.has_ending());
    store.close(tab).unwrap();
    assert_eq!(finish(&mut store), [id("t1"), id("t2")]);
    assert!(!store.has_ending(), "taken once");
    // An ended terminal has nothing to come back to.
    assert!(
        store
            .peek_closed(&key().parts().0, &key().parts().1)
            .is_none()
    );
}

#[test]
fn closing_a_mirror_only_stops_watching() {
    let mut store = Store::default();
    let typing = open(&mut store, Panes::single(id("t1")), false);
    let mirror = open(&mut store, Panes::single(id("t1")), true);
    assert!(!store.has_ending());
    store.close(mirror).unwrap();
    assert!(!store.has_ending());
    assert!(store.get(typing).is_some());
    // Its twin runs on, and the mirror has no ended terminal to come back to.
    assert!(
        store
            .peek_closed(&key().parts().0, &key().parts().1)
            .is_none()
    );
}

#[test]
fn a_terminal_another_tab_types_into_is_not_ended() {
    let mut store = Store::default();
    let first = open(&mut store, Panes::single(id("t1")), false);
    open(&mut store, Panes::single(id("t1")), false);
    store.close(first).unwrap();
    assert!(finish(&mut store).is_empty());
}

#[test]
fn a_terminal_two_closing_tabs_share_ends_once() {
    let mut store = Store::default();
    let first = open(&mut store, Panes::single(id("t1")), false);
    let second = open(&mut store, Panes::single(id("t1")), false);
    // Both tabs named the one terminal as they closed within a tick.
    store.close(first).unwrap();
    store.close(second).unwrap();
    assert_eq!(finish(&mut store), [id("t1")]);
}

#[test]
fn detaching_a_terminal_tab_ends_nothing() {
    let mut store = Store::default();
    let tab = open(&mut store, Panes::single(id("t1")), false);
    // A tab moving into a window of its own keeps its terminal running.
    assert!(store.detach(tab).is_some());
    assert!(!store.has_ending());
}

#[test]
fn naming_a_tab_keeps_one_bounded_line_and_clearing_removes_it() {
    let mut store = Store::default();
    let tab = open(&mut store, Panes::single(id("t1")), false);
    assert_eq!(store.named(tab, Some(" Build ")), Some(true));
    assert_eq!(
        store
            .get(tab)
            .unwrap()
            .location
            .as_ref()
            .and_then(Location::name),
        Some("Build")
    );
    assert_eq!(store.named(tab, Some("Build")), Some(false), "unchanged");
    // Blank names no tab: what its program titles reads again.
    assert_eq!(store.named(tab, Some("   ")), Some(true));
    assert_eq!(
        store
            .get(tab)
            .unwrap()
            .location
            .as_ref()
            .and_then(Location::name),
        None
    );
}

#[test]
fn a_devices_tab_has_no_name_to_give() {
    let mut store = Store::default();
    let tab = store
        .open(Scope::endpoint("local"), "w", Some(Location::Devices), None)
        .unwrap();
    assert_eq!(store.named(tab, Some("Build")), None);
}
