//! The probe (§11 H-04): two owners that share a hash are separated, a full
//! set of dyes or signs stops rejecting, and a batch registers in canonical
//! key order.

use super::*;

/// An owner key from a synthetic ID under `SCOPE`.
fn owner(id: &str) -> Key {
    Key::new(SCOPE, id)
}

#[test]
fn two_owners_sharing_a_hash_are_separated_by_the_probe() {
    let first = owner("2c274234-e054-59b9-b23f-ea0fcc19552a");
    let second = owner("16d5f1a2-0000-5000-8000-000000000002");
    let shared = first.hash();

    let mut allocator = Allocator::default();
    let one = allocator.claim_hashed(&first, shared).unwrap();
    let other = allocator.claim_hashed(&second, shared).unwrap();
    assert_eq!(one.slot(), 192, "the hash's own slot is free");
    assert_eq!(
        other.slot(),
        (one.slot() + 197) % SLOTS,
        "the second owner steps one stride"
    );
    assert_ne!(one.dye(), other.dye(), "and reaches another dye");
    assert_eq!(
        allocator.claim_hashed(&second, shared),
        Some(other),
        "a known key is looked up, not probed again"
    );
}

#[test]
fn every_dye_in_use_still_assigns_a_repeated_form() {
    let mut allocator = Allocator::default();
    for index in 0..u32::from(DYES) {
        let claimed = owner(&format!("owner-{index}"));
        let allocation = allocator.claim_hashed(&claimed, index).unwrap();
        assert_eq!(allocation.slot(), index as u16);
        assert_eq!(allocation.dye(), index as u8);
    }

    // Slot 3, sign 3 and dye 3 are all held, so the probe walks until it finds
    // a free slot with one of the four unused signs: the dye repeats, as H-04
    // allows, and the visible disambiguator carries the difference.
    let next = owner("owner-20");
    let repeated = allocator.claim_hashed(&next, 3).unwrap();
    assert_eq!(
        (repeated.slot(), repeated.sign(), repeated.dye()),
        (791, 23, 3)
    );
    assert_eq!(
        allocator.claim_hashed(&next, 3),
        Some(repeated),
        "the repeat is deterministic"
    );
}

#[test]
fn every_sign_in_use_stops_rejecting_an_occupied_sign() {
    let mut allocator = Allocator::default();
    for index in 0..u32::from(SIGNS) {
        let claimed = owner(&format!("sign-{index}"));
        let allocation = allocator.claim_hashed(&claimed, index).unwrap();
        assert_eq!(allocation.slot(), index as u16);
    }

    // Twenty-four signs are held, so an occupied sign no longer rejects and
    // the first free slot after the hash's own takes the owner.
    let next = owner("sign-24");
    let allocation = allocator.claim_hashed(&next, 0).unwrap();
    assert_eq!(
        (allocation.slot(), allocation.sign(), allocation.dye()),
        (197, 5, 5)
    );
}

#[test]
fn a_batch_registers_new_owners_in_canonical_key_order() {
    let mut batched = Allocator::default();
    let claimed = batched.claim_batch(["c-owner", "a-owner", "b-owner"].map(owner));
    assert_eq!(
        claimed
            .iter()
            .map(|(key, _)| key.id())
            .collect::<Vec<&str>>(),
        ["a-owner", "b-owner", "c-owner"],
        "canonical key order, not the order given"
    );
    for (key, allocation) in &claimed {
        assert_eq!(
            batched.claim(key),
            *allocation,
            "each claim is the one the batch registered"
        );
    }
}
