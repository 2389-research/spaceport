//! Save → reverse → restore → reconnect (§11 H-06): a survivor keeps its slot
//! across a restart, a neighbour's retirement and a new terminal's arrival.

use super::*;

#[test]
fn a_reconnect_restores_every_saved_slot_in_any_order() {
    let mut allocator = Allocator::default();
    let records = loaded(&mut allocator);
    let mut reconnected = Allocator::default();
    for (fixture, (key, saved)) in FIXTURES.iter().zip(records.iter()).rev() {
        let allocation = reconnected.restore(key.clone(), *saved).unwrap();
        assert_eq!(
            allocation.slot(),
            fixture.slot,
            "fixture {} was saved",
            fixture.id
        );
    }
    for (fixture, (key, _)) in FIXTURES.iter().zip(records.iter()) {
        assert_eq!(
            reconnected.claim(key).map(Allocation::slot),
            Some(fixture.slot),
            "fixture {} is looked up, not reallocated",
            fixture.id
        );
    }
}

#[test]
fn a_departure_and_an_arrival_leave_the_survivors_alone() {
    let mut allocator = Allocator::default();
    let records = loaded(&mut allocator);
    let mut reconnected = Allocator::default();
    for (key, saved) in records {
        reconnected.restore(key, saved).unwrap();
    }

    let leaving = FIXTURES[4].key();
    assert!(reconnected.release(&leaving).is_some(), "the owner retired");
    let arrival = Key::new(SCOPE, "5b2f0c11-9a4e-5f39-8000-6d0e3c7a1f28");
    let arrived = reconnected.claim(&arrival).unwrap();

    for fixture in &FIXTURES {
        let key = fixture.key();
        if key == leaving {
            continue;
        }
        assert_eq!(
            reconnected.claim(&key).map(Allocation::slot),
            Some(fixture.slot),
            "fixture {} did not move",
            fixture.id
        );
    }
    assert!(
        !FIXTURES
            .iter()
            .any(|fixture| fixture.key() != leaving && fixture.slot == arrived.slot()),
        "the arrival took a slot no survivor holds"
    );
}

#[test]
fn one_slot_restored_twice_holds_until_its_last_record_goes() {
    let mut allocator = Allocator::default();
    let owner = FIXTURES[0].key();
    let allocation = allocator.claim(&owner).unwrap();
    let mirror = Key::new(SCOPE, "a-mirrored-view");
    assert_eq!(
        allocator.restore(mirror.clone(), allocation.saved()),
        Some(allocation)
    );

    assert!(allocator.release(&owner).is_some());
    let probing = Key::new(SCOPE, "a-new-terminal");
    let elsewhere = allocator
        .claim_hashed(&probing, u32::from(allocation.slot()))
        .unwrap();
    assert_ne!(
        elsewhere.slot(),
        allocation.slot(),
        "the mirrored record still holds the slot"
    );

    assert_eq!(allocator.release(&mirror), Some(allocation.saved()));
    let later = Key::new(SCOPE, "a-later-terminal");
    assert_eq!(
        allocator
            .claim_hashed(&later, u32::from(allocation.slot()))
            .map(Allocation::slot),
        Some(allocation.slot()),
        "the last record freed the slot"
    );
}

#[test]
fn a_record_from_another_scheme_is_not_restored() {
    let mut allocator = Allocator::default();
    for saved in [
        Saved {
            scheme: SCHEME_VERSION + 1,
            slot: 0,
        },
        Saved {
            scheme: SCHEME_VERSION,
            slot: SLOTS,
        },
    ] {
        assert_eq!(allocator.restore(Key::new(SCOPE, "an-owner"), saved), None);
    }
    assert_eq!(allocator.records().count(), 0, "nothing was held");
}
