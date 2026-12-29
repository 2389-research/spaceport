// ABOUTME: PRD §17's QA-20 contract at the harness level: the assignment row and the continuity row.
// ABOUTME: Every treatment's twenty forms, and every parameter of an owner across a save and a restore.

//! QA-20 asks two things of a treatment that a harness can answer without a
//! window: that its twenty forms are twenty distinct designs, and that an
//! owner's identity survives everything that happens to a workspace around it.
//!
//! The assignment row runs the twenty dyes of this window's own allocations
//! through all 75 treatments: `P`, `D`, `F` and `C` are read per treatment and
//! every `(F, C)` pair occurs exactly once. Two unequal owners forced to share
//! `H` are the second half: the probe, not the hash, keeps them apart.
//!
//! The continuity row saves, reverses the list, restores, reconnects, renames,
//! renumbers a tab, pauses and adds and removes owners, and compares every
//! owner's key, slot, code and composition before and after. A theme is not an
//! input this model has, so a theme change cannot reach any of it.

use std::collections::BTreeSet;

use super::*;

use allocator::{Assignment, Owner, SavedRecord};
use display::{Density, Role};
use harness::Harness;
use permutation::{Inputs, TREATMENTS};
use spaceport_client::protocol::AgentStatus;
use spaceport_settings::Treatment;
use state::State;

/// What QA-20 compares for one owner across the whole sequence: the key its
/// pane names, the slot and the code ID-01's records gave it, and the
/// composition of the list it draws. A rename moves the words, never these.
#[derive(Debug, PartialEq)]
struct Identity {
    /// The host word its label reads.
    host: String,
    /// The owner its pane names.
    owner: Owner,
    /// The roles of the folded tab's parts, in painting order.
    roles: Vec<Role>,
    /// The accepted slot, whose art is the mark.
    slot: Option<Assignment>,
    /// The code ID-02 allocated it.
    suffix: Option<String>,
}

/// The identity the corner draws for `owner` now, with its pane the only thing
/// the window points at.
fn identity(window: &mut Harness, owner: &Owner) -> Identity {
    window.focus(owner);
    window.present(owner);
    let commit = window
        .commit_for(owner)
        .expect("a listed owner has an identity");
    let placed = window
        .placement(Density::Tab)
        .expect("the pane leaves 800 px of room");
    Identity {
        host: commit.label.host,
        owner: commit.owner,
        roles: placed.display.line.iter().map(|part| part.role).collect(),
        slot: commit.slot,
        suffix: commit.suffix,
    }
}

/// QA-20's assignment row: all 75 treatments give this window's twenty dyes
/// twenty distinct `(F, C)` pairs, with `P`, `D`, `F` and `C` read per
/// treatment; and two unequal IDs forced to share `H` are separated by the
/// probe.
#[test]
fn qa20_every_treatment_assigns_twenty_distinct_forms() {
    let mut window = Harness::new();
    // Twenty agent panes of one host and tab: twenty owners, twenty slots.
    let listed: Vec<usize> = (0..20)
        .map(|index| {
            window.add_herdr1(
                "tinyboi",
                "tinyboi",
                "agent-tubes",
                &format!("p{index}"),
                "t0",
            )
        })
        .collect();
    let commits = window.resolve(&listed);

    // Twenty accepted slots keep twenty dyes and twenty signs apart (PRD H-04).
    let dyes: BTreeSet<u8> = commits
        .iter()
        .filter_map(|commit| commit.slot.map(|slot| slot.dye))
        .collect();
    assert_eq!(dyes.len(), 20, "twenty owners take twenty dyes");

    for number in 1..=TREATMENTS {
        let treatment = Treatment::new(number).expect("a published treatment");
        let permutation = permutation::permutation(treatment);

        // P is a permutation of five, so it covers every form exactly once.
        let mut sorted = permutation;
        sorted.sort_unstable();
        assert_eq!(sorted, [0, 1, 2, 3, 4], "treatment {number:02}");

        let mut pairs = BTreeSet::new();
        let mut details = BTreeSet::new();
        for commit in &commits {
            let assignment = commit.slot.expect("twenty owners each accept a slot");
            let inputs = Inputs::of(&commit.owner.scope, &commit.owner.id, treatment, assignment);
            assert_eq!(inputs.dye, assignment.dye);
            assert_eq!(inputs.form, permutation[usize::from(assignment.dye % 5)]);
            assert_eq!(inputs.cut, (assignment.dye / 5 + assignment.dye % 5) % 4);
            assert_eq!(inputs.index, inputs.form + 5 * inputs.cut);
            assert_eq!(
                inputs.detail,
                hash::detail_seed(&commit.owner.scope, &commit.owner.id, number),
                "treatment {number:02} reads D per owner"
            );
            assert!(
                pairs.insert((inputs.form, inputs.cut)),
                "treatment {number:02} repeats an (F, C) pair"
            );
            assert!(
                details.insert(inputs.detail),
                "treatment {number:02} repeats a D"
            );
        }
        assert_eq!(pairs.len(), 20, "treatment {number:02} covers the table");
        assert_eq!(details.len(), 20, "treatment {number:02} seeds each owner");
    }

    // Two unequal IDs forced to share H: the probe, not the hash, keeps them
    // apart (PRD H-02).
    let shared = 2_563_757_760;
    let left = Owner::new("spaceport-demo", "twin-left");
    let right = Owner::new("spaceport-demo", "twin-right");
    let left_slot = window
        .accept_with_hash(&left, shared)
        .expect("the probe visits every slot");
    let right_slot = window
        .accept_with_hash(&right, shared)
        .expect("the probe visits every slot");
    // The probe separates them on the contract the allocator keeps: one slot
    // and one sign each. Past twenty held dyes the dye guard is off, so the dye
    // is not a separation the allocator owes two twins.
    assert_ne!(left_slot.slot, right_slot.slot);
    assert_ne!(left_slot.sign, right_slot.sign);
}

/// QA-20's continuity row: save, reverse the list, restore, reconnect, rename,
/// reorder tabs, pause, remove an owner and add another, and the same owner's
/// parameters are the ones it had. A theme is not an input this model holds, so
/// there is nothing for a theme change to move.
#[test]
fn qa20_continuity_keeps_every_surviving_owners_parameters() {
    let mut window = Harness::new();
    let left = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p0", "t0");
    let right = window.add_herdr1("tinyboi", "tinyboi", "agent-tubes", "p1", "t0");
    let (left_owner, right_owner) = (window.owner(left), window.owner(right));

    let before = identity(&mut window, &left_owner);
    let words = window
        .shown()
        .expect("the window prepared the owner it points at");
    assert!(before.suffix.is_some(), "an alike label holds a code");

    // Save, reverse the list and restore: the map comes back as it was written.
    let saved = window.save();
    let reversed: Vec<SavedRecord> = saved.iter().rev().cloned().collect();
    window
        .restore(&reversed)
        .expect("a saved map restores in any order");
    assert_eq!(window.save(), saved, "the records come back canonical");

    // Reconnect on another boot and let the agent go idle: nothing the corner
    // draws moves, the words included.
    window.connect("boot-2");
    window.agent = Some(AgentStatus::Idle);
    assert_eq!(identity(&mut window, &left_owner), before);
    assert_eq!(window.shown().as_deref(), Some(words.as_str()));
    let paused = window.claim();
    assert_eq!(paused.state, State::Bound);
    assert!(!paused.animates, "an idle agent animates nothing");

    // A rename and a renumbered tab move the words and nothing else: the mark,
    // the code and the composition are the ones the owner already held.
    window.rename(left, "agent-tubes nightlies");
    window.renumber("t0", 2);
    assert_eq!(identity(&mut window, &left_owner), before);
    let renamed = window
        .shown()
        .expect("the window prepared the owner it points at");
    assert!(renamed.contains("agent-tubes nightlies"), "{renamed:?}");
    assert!(renamed.contains("#2"), "{renamed:?}");

    // Remove one owner and add another: the survivor keeps the slot and the
    // code it held, and the added owner takes a slot of its own (PRD H-06).
    let survivor = identity(&mut window, &left_owner);
    assert!(window.remove(right));
    let added = window.add_core("local", "local", "t42", "Deploy");
    let added_owner = window.owner(added);
    assert_ne!(added_owner, left_owner);
    assert_ne!(added_owner, right_owner);
    let listed = window.all();
    let resolved = window.resolve(&listed);
    assert!(
        resolved
            .iter()
            .any(|commit| commit.owner == added_owner && commit.slot.is_some()),
        "the added owner accepts a slot"
    );
    assert_eq!(
        identity(&mut window, &left_owner),
        survivor,
        "the survivor is untouched"
    );
}
