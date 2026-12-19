// ABOUTME: Pins the slot allocator to the PRD's golden fixtures and its collision and capacity rules.
// ABOUTME: Covers probing, restore, save, retirement, mirrors and the simultaneous batch order.
use super::*;

use std::collections::BTreeSet;

use allocator::{Allocator, Assignment, Owner, SavedRecord};
use fixtures::{COLLIDING, COLLIDING_OWNER, FIRST, FIXTURES, SCOPE, owner};

/// The allocator after the 20 fixtures load in row order.
fn loaded() -> Allocator {
    let mut allocator = Allocator::new();
    for index in 0..FIXTURES.len() {
        let got = allocator.allocate(&owner(index));
        assert_eq!(got, Some(expected(index)), "row {:02}", index + 1);
    }
    allocator
}

#[test]
fn the_fixtures_allocate_in_row_order_to_their_published_slots() {
    let allocator = loaded();
    for index in 0..FIXTURES.len() {
        assert_eq!(
            allocator.assignment(&owner(index)),
            Some(expected(index)),
            "row {:02}",
            index + 1
        );
    }
}

/// Every one of the 20 fixtures holds its own slot, sign and form.
#[test]
fn the_twenty_fixtures_take_twenty_distinct_forms() {
    let allocator = loaded();
    let mut slots = BTreeSet::new();
    let mut signs = BTreeSet::new();
    let mut dyes = BTreeSet::new();
    for index in 0..FIXTURES.len() {
        let got = allocator.assignment(&owner(index)).unwrap();
        assert!(
            slots.insert(got.slot),
            "row {:02} repeats a slot",
            index + 1
        );
        assert!(
            signs.insert(got.sign),
            "row {:02} repeats a sign",
            index + 1
        );
        assert!(dyes.insert(got.dye), "row {:02} repeats a form", index + 1);
    }
    assert_eq!(dyes.len(), usize::from(allocator::FORMS));
    assert_eq!(slots.len(), FIXTURES.len());
    assert_eq!(signs.len(), FIXTURES.len());
}

/// An owner already held keeps its slot however often it is asked for.
#[test]
fn allocating_a_known_owner_answers_the_slot_it_holds() {
    let mut allocator = Allocator::new();
    let first = allocator.allocate(&owner(COLLIDING)).unwrap();
    let again = allocator.allocate(&owner(COLLIDING)).unwrap();
    assert_eq!(first, again);
    assert_eq!(allocator.save().len(), 1);
}

/// PRD §12's collision example, step by step: fixture 06 hashes to 3811392363,
/// so its first probe slot is 363, sign 3. Row 05 already holds sign 3 at slot
/// 435, so the probe takes one 197 step to slot 560, sign 8, form 8.
#[test]
fn fixture_six_steps_past_fixture_fives_sign_to_slot_560() {
    let hash = FIXTURES[COLLIDING].hash;
    assert_eq!(hash, 3_811_392_363);
    assert_eq!((hash % u32::from(allocator::SLOTS)) as u16, 363);

    let mut alone = Allocator::new();
    assert_eq!(
        alone.allocate(&owner(COLLIDING)),
        Some(Assignment {
            dye: 3,
            sign: 3,
            slot: 363,
        })
    );

    let mut allocator = Allocator::new();
    assert_eq!(
        allocator.allocate(&owner(COLLIDING_OWNER)),
        Some(expected(COLLIDING_OWNER))
    );
    assert_eq!(
        allocator.allocate(&owner(COLLIDING)),
        Some(expected(COLLIDING))
    );
    assert_eq!(
        allocator.assignment(&owner(COLLIDING)),
        Some(Assignment {
            dye: 8,
            sign: 8,
            slot: 560,
        })
    );
}

/// The probe does not stop at one held candidate: holding both of fixture 06's
/// first two slots pushes it to the third, slot 757, sign 13, form 13.
#[test]
fn fixture_six_skips_two_held_slots_to_slot_757() {
    let mut allocator = Allocator::new();
    let holds_363 = Owner::new(SCOPE, "holds-363");
    let holds_560 = Owner::new(SCOPE, "holds-560");
    assert_eq!(
        allocator.allocate_with_hash(&holds_363, 363),
        Some(Assignment {
            dye: 3,
            sign: 3,
            slot: 363,
        })
    );
    assert_eq!(
        allocator.allocate_with_hash(&holds_560, 560),
        Some(Assignment {
            dye: 8,
            sign: 8,
            slot: 560,
        })
    );
    assert_eq!(
        allocator.allocate(&owner(COLLIDING)),
        Some(Assignment {
            dye: 13,
            sign: 13,
            slot: 757,
        })
    );
}

/// The saved map restores in any order: reversing the records and
/// re-allocating the visible list in reverse returns every owner's slot,
/// fixture 06's collision slot among them (PRD §12, H-06).
#[test]
fn a_saved_map_restored_in_reverse_keeps_every_slot() {
    let live = loaded();
    let mut records = live.save();
    records.reverse();
    let mut restored = Allocator::restore(&records).unwrap();
    for index in (0..FIXTURES.len()).rev() {
        assert_eq!(
            restored.allocate(&owner(index)),
            Some(expected(index)),
            "row {:02}",
            index + 1
        );
    }
    assert_eq!(
        restored.assignment(&owner(COLLIDING)),
        Some(Assignment {
            dye: 8,
            sign: 8,
            slot: 560,
        })
    );
    assert_eq!(restored.save(), live.save());
}

/// A cold rebuild in another order is free to pick other collision winners,
/// but it still separates the 20 owners into 20 distinct forms.
#[test]
fn a_cold_rebuild_in_reverse_still_separates_the_owners() {
    let mut allocator = Allocator::new();
    let mut dyes = BTreeSet::new();
    let mut slots = BTreeSet::new();
    for index in (0..FIXTURES.len()).rev() {
        let got = allocator.allocate(&owner(index)).unwrap();
        assert!(
            slots.insert(got.slot),
            "row {:02} repeats a slot",
            index + 1
        );
        assert!(dyes.insert(got.dye), "row {:02} repeats a form", index + 1);
    }
    assert_eq!(dyes.len(), usize::from(allocator::FORMS));
}

/// A restored record comes back holding its slot with one reference, and the
/// occupied set is counted from the records.
#[test]
fn a_restored_map_holds_one_reference_per_owner() {
    let live = loaded();
    let restored = Allocator::restore(&live.save()).unwrap();
    for index in 0..FIXTURES.len() {
        assert_eq!(restored.assignment(&owner(index)), Some(expected(index)));
        assert_eq!(restored.references(&owner(index)), Some(1));
    }
    let stranger = Owner::new(SCOPE, "not-registered");
    assert_eq!(restored.references(&stranger), None);
}

/// Retiring one owner frees its slot and moves nobody: the survivors keep the
/// slots they had, and the next owner takes a slot no survivor holds.
#[test]
fn a_retirement_frees_one_slot_and_moves_no_survivor() {
    let mut allocator = loaded();
    const RETIRED: usize = 9;
    assert!(allocator.retire(&owner(RETIRED)));
    assert_eq!(allocator.assignment(&owner(RETIRED)), None);
    assert!(!allocator.retire(&owner(RETIRED)));

    let survivors: Vec<(usize, u16)> = FIXTURES
        .iter()
        .enumerate()
        .filter(|(index, _)| *index != RETIRED)
        .map(|(index, fixture)| (index, fixture.slot))
        .collect();
    for (index, slot) in &survivors {
        let got = allocator.assignment(&owner(*index));
        assert_eq!(got, Some(expected(*index)), "survivor {:02}", index + 1);
        assert_eq!(got.unwrap().slot, *slot);
    }

    let fresh = Owner::new(SCOPE, "00000000-0000-5000-8000-000000000000");
    let got = allocator.allocate(&fresh).unwrap();
    for (_, slot) in &survivors {
        assert_ne!(got.slot, *slot);
    }
}

/// Mirror views of one terminal share one allocation: taking and dropping a
/// view never moves the owner, and only a definitive retirement frees the slot.
#[test]
fn mirror_views_share_one_allocation() {
    let mut allocator = loaded();
    let first = allocator.assignment(&owner(COLLIDING)).unwrap();
    assert_eq!(allocator.references(&owner(COLLIDING)), Some(1));

    assert_eq!(allocator.retain(&owner(COLLIDING)), Some(first));
    assert_eq!(allocator.references(&owner(COLLIDING)), Some(2));

    assert!(allocator.release(&owner(COLLIDING)));
    assert_eq!(allocator.references(&owner(COLLIDING)), Some(1));
    assert_eq!(allocator.assignment(&owner(COLLIDING)), Some(first));

    // A detached owner stays reserved: dropping the last reference frees nothing.
    assert!(allocator.release(&owner(COLLIDING)));
    assert_eq!(allocator.references(&owner(COLLIDING)), Some(0));
    assert_eq!(allocator.assignment(&owner(COLLIDING)), Some(first));

    // Releasing a view that is already gone still leaves the slot reserved.
    assert!(allocator.release(&owner(COLLIDING)));
    assert_eq!(allocator.references(&owner(COLLIDING)), Some(0));
    assert_eq!(allocator.assignment(&owner(COLLIDING)), Some(first));

    // Only a definitive retirement frees the slot.
    assert!(allocator.retire(&owner(COLLIDING)));
    assert_eq!(allocator.assignment(&owner(COLLIDING)), None);
    assert_eq!(allocator.references(&owner(COLLIDING)), None);
}

/// An unknown owner has no slot to retain and none to release.
#[test]
fn an_unknown_owner_holds_nothing_to_keep() {
    let mut allocator = Allocator::new();
    let stranger = Owner::new(SCOPE, "not-registered");
    assert_eq!(allocator.retain(&stranger), None);
    assert!(!allocator.release(&stranger));
    assert!(!allocator.retire(&stranger));
    assert_eq!(allocator.assignment(&stranger), None);
    assert_eq!(allocator.references(&stranger), None);
}

/// The test double from QA-20: two unequal owners given one `H`. The probe,
/// not the hash, keeps them apart, and each keeps its own slot afterwards.
#[test]
fn two_unequal_owners_sharing_a_hash_are_kept_apart() {
    let mut allocator = Allocator::new();
    let left = Owner::new(SCOPE, "owner-left");
    let right = Owner::new(SCOPE, "owner-right");
    let shared = 1;

    let left_slot = allocator.allocate_with_hash(&left, shared).unwrap();
    let right_slot = allocator.allocate_with_hash(&right, shared).unwrap();

    assert_eq!(
        left_slot,
        Assignment {
            dye: 1,
            sign: 1,
            slot: 1,
        }
    );
    assert_eq!(
        right_slot,
        Assignment {
            dye: 6,
            sign: 6,
            slot: 198,
        }
    );
    assert_ne!(left_slot.slot, right_slot.slot);
    assert_eq!(allocator.allocate_with_hash(&left, shared), Some(left_slot));
    assert_eq!(
        allocator.allocate_with_hash(&right, shared),
        Some(right_slot)
    );
}

/// Past 20 owners a form repeats, and the repetition is the probe's first
/// survivor: the same one for every client holding the same 20.
#[test]
fn a_twenty_first_owner_repeats_a_form_deterministically() {
    let mut first = loaded();
    let mut second = loaded();
    let fresh = Owner::new(SCOPE, "00000000-0000-5000-8000-000000000000");

    let once = first.allocate(&fresh).unwrap();
    let twice = second.allocate(&fresh).unwrap();

    assert_eq!(once, twice);
    assert_eq!(
        once,
        Assignment {
            dye: 3,
            sign: 23,
            slot: 815,
        }
    );
    let taken: BTreeSet<u8> = FIXTURES.iter().map(|fixture| fixture.dye).collect();
    assert_eq!(taken.len(), usize::from(allocator::FORMS));
    assert!(taken.contains(&once.dye), "the form repeats one in use");
}

/// All 1,536 slots can be held; the 1,537th owner gets no slot and keeps no
/// record, and the owners already held still answer theirs (PRD H-06).
#[test]
fn a_full_workspace_holds_every_slot_and_answers_none() {
    let mut allocator = Allocator::new();
    let mut slots = BTreeSet::new();
    for hash in 0..u32::from(allocator::SLOTS) {
        let holder = Owner::new("spaceport-fill", &format!("owner-{hash:04}"));
        let got = allocator.allocate_with_hash(&holder, hash).unwrap();
        assert!(slots.insert(got.slot), "two owners took one slot");
    }
    assert_eq!(slots.len(), usize::from(allocator::SLOTS));

    let extra = Owner::new("spaceport-fill", "owner-extra");
    assert_eq!(allocator.allocate_with_hash(&extra, 7), None);
    assert_eq!(allocator.assignment(&extra), None);
    assert_eq!(allocator.save().len(), usize::from(allocator::SLOTS));

    for hash in [0u32, 100, 1535] {
        let holder = Owner::new("spaceport-fill", &format!("owner-{hash:04}"));
        assert!(allocator.assignment(&holder).is_some());
    }
}

/// A batch that arrived together carries no timestamps, so it registers in
/// canonical key order: every client picks the same collision winner, and the
/// answers still come back in the order the batch was given.
#[test]
fn a_simultaneous_batch_registers_in_canonical_key_order() {
    let batch = [owner(COLLIDING), owner(COLLIDING_OWNER)];
    let mut allocator = Allocator::new();
    let answers = allocator.allocate_simultaneous(&batch);

    // Canonical key bytes order row 05 ("1c3d…") before row 06 ("98f0…").
    assert_eq!(batch[0].id, FIXTURES[COLLIDING].id);
    assert_eq!(answers[0], Some(expected(COLLIDING)));
    assert_eq!(answers[1], Some(expected(COLLIDING_OWNER)));

    let mut canonical = batch.to_vec();
    canonical.sort();
    let mut sequential = Allocator::new();
    for one in &canonical {
        sequential.allocate(one);
    }
    assert_eq!(allocator.save(), sequential.save());
}

/// One saved record, in the shapes a restore must refuse.
fn saved(scope: &str, id: &str, slot: u16) -> SavedRecord {
    SavedRecord {
        id: id.to_owned(),
        scheme: allocator::SCHEME_VERSION,
        scope: scope.to_owned(),
        slot,
    }
}

#[test]
fn a_map_from_another_scheme_is_refused() {
    let mut record = saved(SCOPE, FIXTURES[FIRST].id, FIXTURES[FIRST].slot);
    record.scheme = allocator::SCHEME_VERSION + 1;
    assert_eq!(
        Allocator::restore(&[record]).unwrap_err(),
        error::Error::Scheme {
            found: allocator::SCHEME_VERSION + 1,
            wanted: allocator::SCHEME_VERSION,
        }
    );
}

#[test]
fn a_slot_past_the_last_bookkeeping_slot_is_refused() {
    let record = saved(SCOPE, FIXTURES[FIRST].id, allocator::SLOTS);
    assert_eq!(
        Allocator::restore(&[record]).unwrap_err(),
        error::Error::Slot {
            slot: allocator::SLOTS,
            slots: allocator::SLOTS,
        }
    );
}

#[test]
fn two_records_naming_one_slot_are_refused() {
    let records = [
        saved(SCOPE, FIXTURES[FIRST].id, FIXTURES[FIRST].slot),
        saved(SCOPE, FIXTURES[FIRST + 1].id, FIXTURES[FIRST].slot),
    ];
    assert_eq!(
        Allocator::restore(&records).unwrap_err(),
        error::Error::Taken {
            slot: FIXTURES[FIRST].slot,
        }
    );
}

#[test]
fn one_owner_in_two_saved_records_is_refused() {
    let records = [
        saved(SCOPE, FIXTURES[FIRST].id, FIXTURES[FIRST].slot),
        saved(SCOPE, FIXTURES[FIRST].id, FIXTURES[FIRST + 1].slot),
    ];
    assert_eq!(
        Allocator::restore(&records).unwrap_err(),
        error::Error::Duplicate {
            id: FIXTURES[FIRST].id.to_owned(),
            scope: SCOPE.to_owned(),
        }
    );
}

/// A saved map is authoritative: two records that share a sign but hold
/// different slots restore as written, since only a shared slot or a repeated
/// owner is a map the allocator cannot represent.
#[test]
fn a_saved_map_keeps_two_owners_that_share_a_sign() {
    let records = [
        saved(SCOPE, "owner-three", 3),
        saved(SCOPE, "owner-twenty-seven", 27),
    ];
    let allocator = Allocator::restore(&records).unwrap();
    let left = allocator
        .assignment(&Owner::new(SCOPE, "owner-three"))
        .unwrap();
    let right = allocator
        .assignment(&Owner::new(SCOPE, "owner-twenty-seven"))
        .unwrap();
    assert_eq!(left.slot, 3);
    assert_eq!(right.slot, 27);
    assert_eq!(left.sign, 3);
    assert_eq!(right.sign, left.sign);
    assert_eq!(allocator.save(), records);
}

/// A slot carries one sign and one dye index; a slot off the end carries none.
#[test]
fn a_slot_gives_one_sign_and_one_dye_index() {
    assert_eq!(allocator::SIGNS, 24);
    assert_eq!(allocator::FORMS, 20);
    let mut seen: BTreeSet<(u8, u8)> = BTreeSet::new();
    for slot in 0..allocator::SLOTS {
        let got = Assignment::of(slot).unwrap();
        assert_eq!(u16::from(got.sign), slot % u16::from(allocator::SIGNS));
        assert_eq!(got.dye, got.sign % allocator::FORMS);
        assert_eq!(got.slot, slot);
        seen.insert((got.sign, got.dye));
    }
    assert_eq!(seen.len(), usize::from(allocator::SIGNS));
    assert_eq!(Assignment::of(allocator::SLOTS), None);
}
