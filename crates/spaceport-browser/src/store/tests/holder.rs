// ABOUTME: Checks which tab of a workspace holds a herdr-core pane's terminal.
// ABOUTME: Covers a moved pane, a mirror beside it, two homes, and another workspace.
use super::*;
use spaceport_panes::{Axis, Panes};

fn id(name: &str) -> TerminalId {
    TerminalId::try_from(name.to_owned()).unwrap()
}

fn open_in(
    store: &mut Store,
    scope: &Scope,
    workspace: &str,
    panes: Panes,
    observe: bool,
) -> TabId {
    store
        .open(
            scope.clone(),
            workspace,
            Some(Location::CoreTerminal {
                panes,
                observe,
                name: None,
            }),
            None,
        )
        .unwrap()
}

fn open(store: &mut Store, scope: &Scope, panes: Panes, observe: bool) -> TabId {
    open_in(store, scope, "w", panes, observe)
}

/// The two tabs a herdr-core pane moves between: a split tab, and a tab
/// holding one terminal of its own.
fn two_tabs(store: &mut Store, scope: &Scope) -> (TabId, TabId) {
    let mut split = Panes::single(id("t1"));
    split.split(&id("t1"), Axis::Row, id("t2")).unwrap();
    let from = open(store, scope, split, false);
    let to = open(store, scope, Panes::single(id("t3")), false);
    (from, to)
}

/// The tab the store holds as the home of `terminal`, listed under `under`.
fn holder(store: &Store, under: TabId, terminal: &str) -> Option<TabId> {
    store.holder(store.get(under).unwrap(), &id(terminal))
}

#[test]
fn a_pane_is_held_by_the_tab_that_drives_it() {
    let scope = Scope::endpoint("local");
    let mut store = Store::default();
    let (from, to) = two_tabs(&mut store, &scope);
    assert_eq!(holder(&store, from, "t1"), Some(from));
    assert_eq!(holder(&store, from, "t3"), Some(to));
    assert_eq!(
        holder(&store, from, "gone"),
        None,
        "no tab holds a terminal that is nowhere"
    );
}

#[test]
fn a_moved_pane_is_held_by_the_tab_it_moved_into() {
    let scope = Scope::endpoint("local");
    let mut store = Store::default();
    let (from, to) = two_tabs(&mut store, &scope);
    // As the window's move edits both trees: it lands, then leaves.
    store
        .edit_panes(to, |panes| panes.split(&id("t3"), Axis::Row, id("t1")))
        .unwrap()
        .unwrap();
    store
        .edit_panes(from, |panes| panes.remove(&id("t1")))
        .unwrap();
    assert_eq!(holder(&store, from, "t1"), Some(to));
    assert_eq!(
        holder(&store, from, "t2"),
        Some(from),
        "the pane it left behind stays where it was"
    );
}

#[test]
fn a_mirror_watching_a_pane_is_not_a_second_home() {
    let scope = Scope::endpoint("local");
    let mut store = Store::default();
    let (from, _) = two_tabs(&mut store, &scope);
    let mirror = open(&mut store, &scope, Panes::single(id("t1")), true);
    assert!(store.get(mirror).is_some());
    assert_eq!(
        holder(&store, from, "t1"),
        Some(from),
        "the mirror only watches the pane the driving tab holds"
    );
}

#[test]
fn a_pane_two_driving_tabs_hold_has_no_one_holder() {
    let scope = Scope::endpoint("local");
    let mut store = Store::default();
    let (from, _) = two_tabs(&mut store, &scope);
    open(&mut store, &scope, Panes::single(id("t1")), false);
    assert_eq!(
        holder(&store, from, "t1"),
        None,
        "two homes are refused rather than chosen between"
    );
}

#[test]
fn a_pane_is_only_held_by_a_tab_of_its_own_workspace() {
    let local = Scope::endpoint("local");
    let mut store = Store::default();
    let (from, _) = two_tabs(&mut store, &local);
    let elsewhere = open_in(&mut store, &local, "w2", Panes::single(id("t9")), false);
    assert_eq!(
        holder(&store, from, "t9"),
        None,
        "another workspace's tab is not one this strip shows"
    );
    assert_eq!(holder(&store, elsewhere, "t9"), Some(elsewhere));
    assert_eq!(holder(&store, from, "t1"), Some(from));
}

#[test]
fn a_pane_is_only_held_by_a_tab_of_its_own_daemon() {
    let local = Scope::endpoint("local");
    let remote = Scope::endpoint("ssh:box");
    let mut store = Store::default();
    let (from, _) = two_tabs(&mut store, &local);
    let other = open(&mut store, &remote, Panes::single(id("t9")), false);
    assert_eq!(
        holder(&store, from, "t9"),
        None,
        "another daemon's tab of the same workspace is not this one's"
    );
    assert_eq!(holder(&store, other, "t9"), Some(other));
}

#[test]
fn a_closed_tabs_pane_is_held_by_no_tab() {
    let scope = Scope::endpoint("local");
    let mut store = Store::default();
    let (from, to) = two_tabs(&mut store, &scope);
    store.close(from).unwrap();
    assert_eq!(holder(&store, to, "t2"), None);
}
