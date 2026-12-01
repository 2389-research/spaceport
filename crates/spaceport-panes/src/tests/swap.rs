//! Trading the places of two panes: the layout keeps its shape and only the
//! terminals in it move.

use super::*;

/// t1 | (t2 over (t3 over t4)), with a share at each split that is not a
/// half, so a swap that rebuilt the tree rather than trading the leaves
/// would show.
fn four() -> Panes {
    let mut panes = Panes::single(id("t1"));
    panes.split(&id("t1"), Axis::Row, id("t2")).unwrap();
    panes.set_share(&[], Share::from(300));
    panes.split(&id("t2"), Axis::Column, id("t3")).unwrap();
    panes.set_share(&[true], Share::from(400));
    panes.split(&id("t3"), Axis::Column, id("t4")).unwrap();
    panes.set_share(&[true, true], Share::from(600));
    panes
}

/// Each pane's place: its name and the part of the tab it takes, in the
/// order the tree holds them.
fn places(panes: &Panes) -> Vec<(String, Rect)> {
    panes
        .rects()
        .into_iter()
        .map(|(pane, rect)| (pane.to_string(), rect))
        .collect()
}

#[test]
fn swap_trades_two_panes_places_and_keeps_every_share() {
    for (a, b) in [("t1", "t4"), ("t2", "t3"), ("t1", "t2"), ("t3", "t4")] {
        let mut panes = four();
        let before = places(&panes);
        assert_ne!(before[0].1.width, before[1].1.width, "an uneven split");
        assert!(panes.swap(&id(a), &id(b)), "{a} and {b}");
        let traded = (before.iter())
            .map(|(pane, rect)| {
                let pane = match pane.as_str() {
                    name if name == a => b.to_owned(),
                    name if name == b => a.to_owned(),
                    _ => pane.clone(),
                };
                (pane, *rect)
            })
            .collect::<Vec<_>>();
        // Both subtrees keep their parts, and the two identities trade.
        assert_eq!(places(&panes), traded, "{a} and {b}");
    }
}

#[test]
fn swap_refuses_the_same_pane_and_one_that_is_not_there() {
    let mut panes = four();
    let before = panes.clone();
    assert!(!panes.swap(&id("t1"), &id("t1")));
    assert!(!panes.swap(&id("t1"), &id("t9")));
    assert!(!panes.swap(&id("t9"), &id("t1")));
    assert_eq!(panes, before);
}

#[test]
fn a_watch_only_tabs_single_pane_has_nothing_to_trade() {
    // A mirror tab shows one pane of the terminal it watches, so there is
    // no second place for a swap to put it.
    let mut panes = Panes::single(id("t1"));
    assert!(!panes.swap(&id("t1"), &id("t2")));
    assert_eq!(panes, Panes::single(id("t1")));
}
