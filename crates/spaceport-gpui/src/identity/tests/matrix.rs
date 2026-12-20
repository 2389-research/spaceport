// ABOUTME: The PRD §23 rows T01–T04, driven end to end by the two-backend harness.
// ABOUTME: Each row is what a harness can prove of it; the captures need a recorded manual run.

//! The §23 native acceptance matrix's first four rows, on the synthetic window:
//! no daemon, no host, no window and no painter, so each row runs in CI. What
//! the harness cannot prove is the pixels and the real daemon — those rows'
//! captures are a recorded manual run — so each test says which half of its row
//! it holds.

use std::collections::BTreeMap;

use super::*;

use allocator::{Assignment, Owner};
use display::{Density, Role};
use harness::{Harness, part};
use state::{Corner, Shown, State};

/// The code each owner holds, by owner, for the panes `listed` resolves.
fn codes(window: &mut Harness, listed: &[usize]) -> BTreeMap<Owner, Option<String>> {
    window
        .resolve(listed)
        .into_iter()
        .map(|commit| (commit.owner, commit.suffix))
        .collect()
}

/// T01: alternate `tinyboi` and `indigo` on `agent-tubes` #1. Each pane's own
/// frame shows its host, its title and its mark in both sizes, and the outgoing
/// title is on screen nowhere while the switch waits.
#[test]
fn t01_alternating_two_hosts_shows_each_panes_own_identity() {
    let mut window = Harness::new();
    let panes = [
        (
            window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p0", "t0"),
            "tinyboi",
        ),
        (
            window.add_herdr1("indigo", "indigo", "agent-tubes", "p1", "t0"),
            "indigo",
        ),
    ];
    let owners: Vec<Owner> = panes
        .iter()
        .map(|&(index, _)| window.owner(index))
        .collect();
    let others: Vec<&str> = panes.iter().map(|&(_, host)| host).collect();
    let mut marks: Vec<Option<Assignment>> = Vec::new();

    // Two rounds over the two destinations, as an operator alternates them.
    for _ in 0..2 {
        for (index, &(_, host)) in panes.iter().enumerate() {
            let others: Vec<&str> = others
                .iter()
                .copied()
                .filter(|other| *other != host)
                .collect();
            marks.push(switch_to(&mut window, &owners[index], host, &others));
        }
    }

    // The two panes hold two marks, and alternating moves neither.
    assert!(marks.iter().all(Option::is_some));
    assert_ne!(marks[0], marks[1], "two hosts never share one form");
    assert_eq!(marks[0], marks[2], "tinyboi keeps its mark");
    assert_eq!(marks[1], marks[3], "indigo keeps its mark");
}

/// Alternates the corner onto `owner` on `host`, answering the mark it commits:
/// the wait is neutral, the proven frame names that host and title in both
/// sizes, and none of the `others` reads on screen.
fn switch_to(
    window: &mut Harness,
    owner: &Owner,
    host: &str,
    others: &[&str],
) -> Option<Assignment> {
    // The window points at the pane and nothing has proven it yet: the tab is
    // neutral and carries neither the outgoing nor this name.
    window.focus(owner);
    let pending = window.claim();
    assert_eq!(pending.state, State::Pending);
    assert_eq!(pending.shown, Shown::Switching);
    assert!(!pending.animates);

    // The first frame that proves the pane commits it whole.
    window.present(owner);
    let bound = window.claim();
    assert_eq!(bound.state, State::Bound);
    let Shown::Committed(commit) = bound.shown else {
        panic!("a proven pane commits its identity");
    };
    assert_eq!(&commit.owner, owner);
    assert_eq!(commit.label.host, host);
    assert_eq!(commit.label.headline, "agent-tubes");
    assert_eq!(commit.label.tab, Some(1));
    assert_eq!(commit.suffix, None, "two hosts already read apart");
    let mark = commit.slot;

    // Both sizes name the same pane: the expanded plate draws the whole title
    // above the host and its number, and the folded tab leads with the initials.
    let initials = label::compact("agent-tubes", None);
    let expanded = window
        .placement(Density::Expanded)
        .expect("the pane leaves 800 px");
    assert_eq!(expanded.display.density, Density::Expanded);
    assert_eq!(expanded.display.project.as_deref(), Some("agent-tubes"));
    assert_eq!(part(&expanded, Role::Host), Some(host));
    assert_eq!(part(&expanded, Role::Ordinal), Some("#1"));
    assert_eq!(part(&expanded, Role::Initials), None);

    let tab = window
        .placement(Density::Tab)
        .expect("the pane leaves 800 px");
    assert_eq!(tab.display.density, Density::Tab);
    assert_eq!(tab.display.project, None);
    assert_eq!(part(&tab, Role::Initials), Some(initials.as_str()));
    assert_eq!(part(&tab, Role::Host), Some(host));
    assert_eq!(part(&tab, Role::Ordinal), Some("#1"));

    // No stale title: the text a reader sees is this pane's, whole.
    let shown = window
        .shown()
        .expect("the committed identity is the prepared one");
    assert_eq!(shown, format!("{host} agent-tubes #1"));
    for other in others {
        assert!(!shown.contains(other), "{shown:?} names {other}");
    }
    mark
}

/// T02: split one host and tab, give both panes identical names and reorder
/// them. Distinct codes survive reordering, resizing and filtering, and each
/// code stays on the pane whose key earned it. Folding is a view change ID-02
/// cannot see — a folded group is still a reachable pane — and its drawn tab
/// stays with the manual capture of the native acceptance matrix.
#[test]
fn t02_identical_names_keep_their_own_codes_through_every_layout_change() {
    let mut window = Harness::new();
    let left = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p0", "t0");
    let right = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p1", "t0");
    let (left_owner, right_owner) = (window.owner(left), window.owner(right));
    assert_ne!(left_owner, right_owner, "two splits are two owners");

    // Both labels read alike, so each takes its own code.
    let resolved = codes(&mut window, &[left, right]);
    let left_code = resolved[&left_owner]
        .clone()
        .expect("an alike label takes a code");
    let right_code = resolved[&right_owner]
        .clone()
        .expect("an alike label takes a code");
    assert_ne!(left_code, right_code);
    for code in [&left_code, &right_code] {
        // Two characters is the floor; a shared prefix would extend it.
        assert!(code.chars().count() >= collision::SHORTEST, "{code:?}");
    }

    // Reordering the splits leaves the codes with the panes that earned them.
    assert_eq!(codes(&mut window, &[right, left]), resolved);

    // A resize fits the same code onto either plate, and a pane too narrow for
    // the host still draws the code.
    window.focus(&left_owner);
    window.present(&left_owner);
    for size in [Density::Expanded, Density::Tab] {
        let placed = window.placement(size).expect("the pane leaves 800 px");
        assert_eq!(
            part(&placed, Role::Code),
            Some(left_code.as_str()),
            "{size:?}"
        );
        assert_eq!(part(&placed, Role::Ordinal), Some("#1"));
    }
    window.usable = measure::Rect::new(0., 0., 130., 600.);
    let narrow = window
        .placement(Density::Tab)
        .expect("a 130 px pane holds a tab");
    let elided = part(&narrow, Role::Host).expect("a fragment of the host still fits");
    assert!(elided.contains(spaceport_truncate::ELLIPSIS), "{elided:?}");
    assert!(
        elided.starts_with("tin") && elided.ends_with("oi"),
        "both ends of the host survive: {elided:?}"
    );
    assert_eq!(part(&narrow, Role::Code), Some(left_code.as_str()));

    // Filtering the list to one pane still draws that pane's own code: the
    // window keeps comparing every reachable pane, so the hidden pane holds its
    // code and the drawn one does not move. Resolving the whole set again hands
    // back the same two codes.
    let filtered = codes(&mut window, &[left]);
    assert_eq!(filtered[&left_owner], Some(left_code.clone()));
    assert_eq!(part(&narrow, Role::Code), Some(left_code.as_str()));
    assert_eq!(codes(&mut window, &[left, right]), resolved);

    // A pane that leaves the reachable set takes nothing off the survivor: the
    // code stays until the pane that earned it is gone.
    assert!(window.remove(right));
    let alone = codes(&mut window, &[left]);
    assert_eq!(alone[&left_owner], Some(left_code.clone()));
    assert!(!alone.contains_key(&right_owner));

    // The same records name the same two panes again, so each code comes back
    // exactly as it was and no press reaches the wrong split.
    let again = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p1", "t0");
    assert_eq!(
        window.owner(again),
        right_owner,
        "a key reads records, not place"
    );
    assert_eq!(window.owner(left), left_owner);
    assert_eq!(codes(&mut window, &[left, again]), resolved);
}

/// T03: request A → B → C with B delayed. The corner stays neutral until C, B's
/// label reaches neither A nor C, B's late art is discarded, and a retired owner
/// animates nothing.
#[test]
fn t03_a_delayed_destination_never_reaches_the_corner() {
    let mut window = Harness::new();
    let a = window.add_core("local", "local", "t7", "Sidebar");
    let b = window.add_core("local", "local", "t8", "Docs");
    let c = window.add_core("local", "local", "t9", "Review");
    let (a, b, c) = (window.owner(a), window.owner(b), window.owner(c));

    // A is the destination and its own frame is presented: the corner is bound.
    let issued_a = window
        .focus(&a)
        .expect("a focus change requests an identity");
    window.present(&a);
    let on_a = window.claim();
    assert_eq!(on_a.state, State::Bound);
    let Shown::Committed(commit) = on_a.shown else {
        panic!("a proven pane commits its identity");
    };
    assert_eq!(commit.label.headline, "Sidebar");
    assert!(on_a.animates, "A's working agent animates its own mark");

    // Focus moves to B while A's picture is the presented frame, and B's
    // identity is prepared: the tab carries neither name.
    let issued_b = window.focus(&b).expect("B is another owner");
    let pending_b = window.claim();
    assert_eq!(pending_b.state, State::Pending);
    assert_eq!(pending_b.shown, Shown::Switching);
    assert!(!pending_b.animates, "the outgoing owner animates nothing");

    // Focus moves on to C before B's frame ever arrives.
    let issued_c = window.focus(&c).expect("C is another owner");
    assert_eq!(window.claim().shown, Shown::Switching);

    // B's art lands now: the request it answers was issued for a generation and
    // an owner the window has left, so it is discarded, and even applied an
    // identity naming another owner never reaches the corner.
    window.prepare(&b);
    let late_b = window.claim();
    assert_eq!(late_b.state, State::Pending);
    assert_eq!(late_b.shown, Shown::Switching);
    assert!(!late_b.animates, "a retired owner animates nothing");
    assert!(issued_b.is_discarded(&window.current()));
    assert!(
        issued_a.is_discarded(&window.current()),
        "A's lookups are older"
    );
    assert!(!issued_c.is_discarded(&window.current()));
    // The generation itself moved: C's request is the one the window holds and
    // both earlier ones answer generations it has retired.
    assert_eq!(window.current().generation, issued_c.generation);
    assert_ne!(issued_a.generation, window.current().generation);
    assert_ne!(issued_b.generation, window.current().generation);

    // C's own identity is the one the window holds, and C's frame proves it:
    // the corner commits C whole, and B's label is on neither A nor C.
    window.prepare(&c);
    window.present(&c);
    let on_c = window.claim();
    assert_eq!(on_c.state, State::Bound);
    let Shown::Committed(commit) = on_c.shown else {
        panic!("a proven pane commits its identity");
    };
    assert_eq!(commit.owner, c);
    assert_eq!(commit.label.headline, "Review");
    let shown = window.shown().expect("the committed identity is prepared");
    assert!(!shown.contains("Docs"), "{shown:?} names B");
}

/// T04: a drop while working freezes the mark and stops its motion, the
/// reconnect surface keeps the corner, and a replaced terminal arrives under a
/// new boot and a new address, so it gets a new key.
#[test]
fn t04_a_drop_while_working_then_a_replaced_terminal_gets_a_new_key() {
    let mut window = Harness::new();
    let left = window.add_core("local", "local", "t7", "Sidebar");
    let before = window.owner(left);
    window.focus(&before);
    window.present(&before);
    let working = window.claim();
    assert_eq!(working.state, State::Bound);
    assert!(working.animates, "a working agent animates its own mark");

    // The connection drops while the agent is working.
    window.disconnect();
    let held = window.claim();
    assert_eq!(held.state, State::Held);
    assert!(!held.animates, "no false working state on a held corner");

    // The existing reconnect surface keeps the corner, and stays reachable
    // because the identity paints nothing over it; with no recovery UI the
    // corner stands in with a static tab that names no destination.
    window.corner = Corner::Reconnect;
    assert_eq!(window.claim().shown, Shown::Nothing);
    window.corner = Corner::Free;
    let standing_in = window.claim();
    assert_eq!(standing_in.state, State::Held);
    assert_eq!(standing_in.shown, Shown::Disconnected);
    assert!(!standing_in.animates);

    // The connection comes back on another boot. The frame the lost connection
    // presented was built under the old boot, so it proves nothing: even the
    // same proven owner waits for a frame of this connection's own.
    window.connect("boot-2");
    window.focus(&before);
    assert_eq!(
        window.claim().state,
        State::Pending,
        "another boot proves nothing"
    );
    // The key itself is the attachment's, so reconnecting to the same proven
    // owner keeps its key (ID-01): only the proof moved.
    assert_eq!(window.owner(0), before);

    // The pane is replaced: a new terminal at a new address on the same Core
    // endpoint is a new owner, and its own frame binds it.
    let right = window.add_core("local", "local", "t9", "Sidebar");
    let after = window.owner(right);
    assert_ne!(after, before, "a replaced terminal is a new key");
    window.focus(&after);
    assert_eq!(
        window.claim().state,
        State::Pending,
        "no mark before its own frame"
    );
    window.present(&after);
    let bound = window.claim();
    assert_eq!(bound.state, State::Bound);
    let Shown::Committed(commit) = bound.shown else {
        panic!("a proven pane commits its identity");
    };
    assert_eq!(commit.owner, after);

    // What the harness can and cannot prove of the per-backend key-lifetime
    // limit (owner::herdr1's own note, #1369). It proves the client's half: a
    // replaced pane arrives under a new address on a new connection boot, the
    // key follows the address, and a frame from the lost boot never binds. The
    // limit that stands is the wire's: neither record carries a creation
    // generation, so a daemon that reused one address under one boot would give
    // two panes one key, and no harness can see the difference.
}
