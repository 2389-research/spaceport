// ABOUTME: Pins ID-03's decision: the five states, what each one paints, and what may animate.
// ABOUTME: Every case is the model alone, driven by the data one frame of the window holds.
use super::*;

use allocator::Owner;
use label::Label;
use spaceport_client::protocol::AgentStatus;
use spaceport_endpoint::LOCAL;
use spaceport_settings::Treatment;
use state::{Art, Claim, Commit, Connection, Corner, FrameProof, Shown, Signals, State, claim};

/// The owner of the Core terminal at `address` on this machine's daemon.
fn pane(address: &str) -> Owner {
    owner::core(LOCAL, "w0", address).owner().clone()
}

/// The identity the window prepared for `owner`, whose headline is `headline`:
/// every part of the mark belonging to that one owner.
fn prepared(owner: &Owner, headline: &str) -> Commit {
    let slot = allocator::Assignment::of(0);
    Commit {
        art: Art::of(owner, slot, Treatment::CALLSIGN),
        label: Label {
            compact: "SC".to_owned(),
            headline: headline.to_owned(),
            host: "tinyboi".to_owned(),
            tab: Some(1),
            unnamed: false,
        },
        owner: owner.clone(),
        slot,
        suffix: None,
    }
}

/// A frame of `boot` that proves it draws `owner`'s pane.
fn proof<'a>(boot: &'a str, owner: &'a Owner) -> FrameProof<'a> {
    FrameProof {
        boot_id: boot,
        owner,
    }
}

/// A connection that is up, on `boot`.
fn up(boot: &str) -> Connection<'_> {
    Connection {
        boot_id: Some(boot),
        connected: true,
        stale: false,
    }
}

/// The data one frame of the window holds, for `requested` with `proof` on
/// screen: a free corner, the switch on, a working agent and nothing prepared.
fn signals<'a>(requested: Option<&'a Owner>, proof: Option<FrameProof<'a>>) -> Signals<'a> {
    Signals {
        active: true,
        agent: Some(AgentStatus::Working),
        bound: None,
        connection: up("boot"),
        corner: Corner::Free,
        enabled: true,
        prepared: None,
        proof,
        requested,
        settled: false,
        reduce_motion: false,
    }
}

/// The headline the corner would paint, and `None` for every tab that names no
/// pane: `Switching…`, `Disconnected` and "Session unknown" carry no name.
fn headline<'a>(claim: &Claim<'a>) -> Option<&'a str> {
    match claim.shown {
        Shown::Committed(commit) => Some(commit.label.headline.as_str()),
        _ => None,
    }
}

#[test]
fn t03_a_switch_stays_pending_until_the_newest_owner_is_proven() {
    let (a, b, c) = (pane("t7"), pane("t8"), pane("t9"));
    let (art_a, art_b, art_c) = (
        prepared(&a, "Sidebar"),
        prepared(&b, "Docs"),
        prepared(&c, "Review"),
    );

    // A is the destination and its own frame is up: the corner is bound to it.
    let mut on_a = signals(Some(&a), Some(proof("boot", &a)));
    on_a.bound = Some(&a);
    on_a.prepared = Some(&art_a);
    let bound_a = claim(&on_a);
    assert_eq!(bound_a.state, State::Bound);
    assert_eq!(headline(&bound_a), Some("Sidebar"));

    // Focus moves to B while A's picture is still the presented frame.
    let mut want_b = signals(Some(&b), Some(proof("boot", &a)));
    want_b.bound = Some(&a);
    want_b.prepared = Some(&art_a);
    let pending_b = claim(&want_b);
    assert_eq!(pending_b.state, State::Pending);
    assert_eq!(pending_b.shown, Shown::Switching);
    assert_eq!(headline(&pending_b), None, "no old and no requested name");
    assert!(!pending_b.animates);

    // Focus moves on to C before B's frame ever arrives, and B's art lands
    // afterwards: the retired owner reaches neither tap.
    let mut want_c = signals(Some(&c), Some(proof("boot", &a)));
    want_c.bound = Some(&a);
    want_c.prepared = Some(&art_b);
    let late_b = claim(&want_c);
    assert_eq!(late_b.state, State::Pending);
    assert_eq!(late_b.shown, Shown::Switching);
    assert_eq!(headline(&late_b), None, "B's label is on neither A nor C");
    assert!(
        !late_b.animates,
        "a retired owner cannot animate the corner"
    );

    // C's own frame arrives, and the corner commits C whole.
    let mut on_c = signals(Some(&c), Some(proof("boot", &c)));
    on_c.prepared = Some(&art_c);
    let bound_c = claim(&on_c);
    assert_eq!(bound_c.state, State::Bound);
    assert_eq!(bound_c.shown, Shown::Committed(&art_c));
    assert_eq!(headline(&bound_c), Some("Review"));
}

#[test]
fn each_of_the_five_states_is_reachable() {
    let a = pane("t7");
    let b = pane("t8");
    let art = prepared(&a, "Sidebar");

    let mut off = signals(Some(&a), None);
    off.enabled = false;
    assert_eq!(claim(&off).state, State::Absent);

    let waiting = signals(Some(&a), None);
    assert_eq!(claim(&waiting).state, State::Pending);

    let mut on_a = signals(Some(&a), Some(proof("boot", &a)));
    on_a.prepared = Some(&art);
    assert_eq!(claim(&on_a).state, State::Bound);

    let mut lost = signals(Some(&a), Some(proof("boot", &a)));
    lost.connection.connected = false;
    assert_eq!(claim(&lost).state, State::Held);

    let mut settled = signals(Some(&b), Some(proof("boot", &a)));
    settled.settled = true;
    assert_eq!(claim(&settled).state, State::Unresolved);
}

#[test]
fn absent_claims_nothing_and_schedules_no_artwork() {
    let a = pane("t7");
    // The switch is off, however much the window has prepared.
    let mut off = signals(Some(&a), Some(proof("boot", &a)));
    off.enabled = false;
    let art = prepared(&a, "Sidebar");
    off.prepared = Some(&art);
    let absent = claim(&off);
    assert_eq!(absent.state, State::Absent);
    assert_eq!(absent.shown, Shown::Nothing);
    assert!(!absent.animates);

    // No eligible owner: a parked group and an unsupported view arrive here as
    // no owner does, and the frame on screen names nobody.
    let mut parked = signals(None, Some(proof("boot", &a)));
    parked.agent = None;
    let parked_claim = claim(&parked);
    assert_eq!(parked_claim.state, State::Absent);
    assert_eq!(parked_claim.shown, Shown::Nothing);
}

#[test]
fn a_lost_owner_invalidates_the_binding_immediately() {
    let a = pane("t7");
    let art = prepared(&a, "Sidebar");
    let mut bound = signals(Some(&a), Some(proof("boot", &a)));
    bound.bound = Some(&a);
    bound.prepared = Some(&art);
    assert_eq!(claim(&bound).state, State::Bound);

    // The agent left: no eligible owner, so the mark goes at once and the
    // artwork prepared for it goes with it.
    let mut gone = bound.clone();
    gone.requested = None;
    gone.agent = None;
    let absent = claim(&gone);
    assert_eq!(absent.state, State::Absent);
    assert_eq!(absent.shown, Shown::Nothing);
}

#[test]
fn a_proven_pane_waits_for_its_identity_rather_than_giving_up() {
    let a = pane("t7");
    // The frame proves the pane the window asked for, and the label and art are
    // still being prepared: that is a wait, not an unknown session.
    let mut preparing = signals(Some(&a), Some(proof("boot", &a)));
    preparing.settled = true;
    let waiting = claim(&preparing);
    assert_eq!(waiting.state, State::Pending);
    assert_eq!(waiting.shown, Shown::Switching);
}

#[test]
fn another_surfaces_corner_suppresses_switching() {
    let a = pane("t7");
    for corner in [
        Corner::Composition,
        Corner::Find,
        Corner::Popup,
        Corner::Reconnect,
        Corner::SearchHit,
    ] {
        let mut pending = signals(Some(&a), None);
        pending.corner = corner;
        let suppressed = claim(&pending);
        assert_eq!(suppressed.state, State::Pending);
        assert_eq!(
            suppressed.shown,
            Shown::Nothing,
            "{corner:?} owns the corner"
        );
    }
}

#[test]
fn a_metadata_only_change_stays_bound_and_updates_the_text_in_place() {
    let a = pane("t7");
    let before = prepared(&a, "Fix the sidebar");
    let mut bound = signals(Some(&a), Some(proof("boot", &a)));
    bound.bound = Some(&a);
    bound.prepared = Some(&before);
    assert_eq!(claim(&bound).state, State::Bound);

    // The title changed and nothing else: the same owner, the same frame.
    let after = prepared(&a, "Fix the sidebar and its tab");
    let mut redrawn = bound.clone();
    redrawn.prepared = Some(&after);
    redrawn.settled = true;
    let claim_now = claim(&redrawn);
    assert_eq!(
        claim_now.state,
        State::Bound,
        "a terminal redraw never flashes Switching…"
    );
    assert_eq!(claim_now.shown, Shown::Committed(&after));
    assert_eq!(headline(&claim_now), Some("Fix the sidebar and its tab"));
}

#[test]
fn held_defers_to_the_reconnect_surface() {
    let a = pane("t7");
    let art = prepared(&a, "Sidebar");
    let mut lost = signals(Some(&a), Some(proof("boot", &a)));
    lost.bound = Some(&a);
    lost.prepared = Some(&art);
    lost.connection.connected = false;

    lost.corner = Corner::Reconnect;
    let deferring = claim(&lost);
    assert_eq!(deferring.state, State::Held);
    assert_eq!(deferring.shown, Shown::Nothing);

    // With no recovery UI the corner shows a static tab that names no
    // destination and leads nowhere.
    lost.corner = Corner::Free;
    let standing_in = claim(&lost);
    assert_eq!(standing_in.state, State::Held);
    assert_eq!(standing_in.shown, Shown::Disconnected);
    assert_eq!(headline(&standing_in), None);
    assert!(!standing_in.animates);
}

#[test]
fn a_corner_that_never_had_a_picture_shows_no_disconnected_tab() {
    let a = pane("t7");
    let mut lost = signals(Some(&a), None);
    lost.connection.connected = false;
    let nothing_to_freeze = claim(&lost);
    assert_eq!(nothing_to_freeze.state, State::Held);
    assert_eq!(nothing_to_freeze.shown, Shown::Nothing);
}

#[test]
fn t04_a_drop_while_working_freezes_the_mark_and_stops_its_effects() {
    let a = pane("t7");
    let art = prepared(&a, "Sidebar");
    let mut working = signals(Some(&a), Some(proof("boot", &a)));
    working.agent = Some(AgentStatus::Working);
    working.bound = Some(&a);
    working.prepared = Some(&art);
    assert!(claim(&working).animates);

    let mut dropped = working.clone();
    dropped.connection.connected = false;
    let held = claim(&dropped);
    assert_eq!(held.state, State::Held);
    assert_eq!(held.shown, Shown::Disconnected);
    assert!(!held.animates, "a held corner stops every effect");
}

#[test]
fn t04_reconnecting_with_a_changed_owner_id_binds_a_new_key() {
    let (a, b) = (pane("t7"), pane("t8"));
    let (art_a, art_b) = (prepared(&a, "Sidebar"), prepared(&b, "Docs"));

    let mut before = signals(Some(&a), Some(proof("boot-1", &a)));
    before.bound = Some(&a);
    before.connection = up("boot-1");
    before.prepared = Some(&art_a);
    assert_eq!(claim(&before).state, State::Bound);

    // The new connection has presented no frame yet: the old mark is not a
    // destination, so nothing is named and nothing animates.
    let mut resumed = signals(Some(&b), None);
    resumed.bound = Some(&a);
    resumed.prepared = Some(&art_a);
    resumed.connection = up("boot-2");
    let waiting = claim(&resumed);
    assert_eq!(waiting.state, State::Pending);
    assert_eq!(headline(&waiting), None);
    assert!(
        !waiting.animates,
        "no false working state on the new destination"
    );

    // The new connection presents the new terminal's pane.
    let mut after = signals(Some(&b), Some(proof("boot-2", &b)));
    after.connection = up("boot-2");
    after.prepared = Some(&art_b);
    let bound = claim(&after);
    assert_eq!(bound.state, State::Bound);
    assert_eq!(bound.shown, Shown::Committed(&art_b));
    let Shown::Committed(commit) = bound.shown else {
        panic!("a proven owner commits its identity");
    };
    assert_ne!(commit.owner, a, "the new terminal is a new key");
    assert_eq!(commit.owner, b);
}

#[test]
fn a_late_frame_from_a_lost_connection_never_re_enters_bound() {
    let (a, b) = (pane("t7"), pane("t8"));
    let art = prepared(&a, "Sidebar");

    // The endpoint dropped and kept its picture: stale, even though the socket
    // is back on another boot.
    let mut stale = signals(Some(&a), Some(proof("boot-1", &a)));
    stale.bound = Some(&a);
    stale.prepared = Some(&art);
    stale.connection = Connection {
        boot_id: Some("boot-2"),
        connected: true,
        stale: true,
    };
    assert_eq!(claim(&stale).state, State::Held);

    // A resumed connection accepts a frame the lost one built: it carries
    // another boot than the connection's own, so it proves nothing.
    let mut late = stale.clone();
    late.connection.stale = false;
    assert_eq!(claim(&late).state, State::Pending);

    // And once the projection settles without a frame of this connection's,
    // the corner says it does not know, and borrows no label.
    late.settled = true;
    late.requested = Some(&b);
    let unresolved = claim(&late);
    assert_eq!(unresolved.state, State::Unresolved);
    assert_eq!(unresolved.shown, Shown::Unknown);
    assert_eq!(headline(&unresolved), None);
}

#[test]
fn unresolved_names_no_pane_and_hides_where_no_agent_exists() {
    let (a, b) = (pane("t7"), pane("t8"));
    let art = prepared(&a, "Sidebar");
    let mut known = signals(Some(&b), Some(proof("boot", &a)));
    known.bound = Some(&a);
    known.prepared = Some(&art);
    known.settled = true;
    let unknown = claim(&known);
    assert_eq!(unknown.state, State::Unresolved);
    assert_eq!(unknown.shown, Shown::Unknown);
    assert_eq!(
        headline(&unknown),
        None,
        "the last good label is not borrowed"
    );

    // The destination hosts no agent at all, so there is nothing to say.
    known.agent = None;
    let hidden = claim(&known);
    assert_eq!(hidden.state, State::Unresolved);
    assert_eq!(hidden.shown, Shown::Nothing);
}

#[test]
fn only_a_working_agent_animates() {
    let a = pane("t7");
    let art = prepared(&a, "Sidebar");
    let mut bound = signals(Some(&a), Some(proof("boot", &a)));
    bound.prepared = Some(&art);
    for (status, animates) in [
        (AgentStatus::Working, true),
        (AgentStatus::Blocked, false),
        (AgentStatus::Done, false),
        (AgentStatus::Idle, false),
        (AgentStatus::Unknown, false),
    ] {
        bound.agent = Some(status);
        assert_eq!(claim(&bound).animates, animates, "{status:?}");
    }
}

#[test]
fn an_inactive_window_keeps_a_static_badge() {
    let a = pane("t7");
    let art = prepared(&a, "Sidebar");
    let mut focused = signals(Some(&a), Some(proof("boot", &a)));
    focused.prepared = Some(&art);
    assert!(claim(&focused).animates);

    let mut inactive = focused.clone();
    inactive.active = false;
    let still = claim(&inactive);
    assert_eq!(still.state, State::Bound);
    assert_eq!(still.shown, Shown::Committed(&art));
    assert!(!still.animates);
}
