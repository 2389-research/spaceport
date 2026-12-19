//! Fixture 06's collision with fixture 05 (§12): the one row of the golden
//! table that steps, and the proof that a restored record never steps again.

use super::*;

/// Fixture 05's row, whose accepted slot 435 has sign 3.
const FIVE: usize = 4;
/// Fixture 06's row, whose own slot 363 also has sign 3.
const SIX: usize = 5;

#[test]
fn fixture_06_steps_once_past_fixture_05() {
    let (five, six) = (&FIXTURES[FIVE], &FIXTURES[SIX]);
    assert_eq!(
        u64::from(six.hash) % u64::from(SLOTS),
        363,
        "fixture 06 starts at slot 363"
    );
    assert_eq!(
        363 % u64::from(SIGNS),
        u64::from(five.sign),
        "fixture 06's own slot has the sign fixture 05 holds"
    );

    let mut allocator = Allocator::default();
    let holder = allocator.claim(&five.key()).unwrap();
    assert_eq!((holder.slot(), holder.sign()), (435, 3));

    let stepped = allocator.claim(&six.key()).unwrap();
    assert_eq!(
        (stepped.slot(), stepped.sign(), stepped.dye()),
        (560, 8, 8),
        "one step of the stride reaches 560"
    );
    assert_eq!(
        u64::from(stepped.slot()) - 363,
        197,
        "exactly one step of the probe"
    );
}

#[test]
fn a_reversed_list_restores_the_slots_it_was_given() {
    let mut forward = Allocator::default();
    let records = loaded(&mut forward);
    let mut reversed = Allocator::default();
    for (fixture, (key, saved)) in FIXTURES.iter().zip(records.iter()).rev() {
        let allocation = reversed.restore(key.clone(), *saved).unwrap();
        assert_eq!(
            allocation.slot(),
            fixture.slot,
            "fixture {} keeps its slot",
            fixture.id
        );
    }
    assert_eq!(
        reversed.claim(&FIXTURES[SIX].key()).map(Allocation::slot),
        Some(FIXTURES[SIX].slot),
        "fixture 06 is still at 560, not at its raw 363"
    );
}
