//! §12's twenty golden fixtures load in row order under `spaceport-demo`: the
//! hash `H`, the accepted slot, its sign and its dye `R` for each row.
//!
//! The row order is the atlas's, and it is not the canonical one. It is the
//! creation order the fixtures were published in, which is why the table's one
//! collision — fixture 06 stepping past fixture 05 — belongs to it.

use super::*;

#[test]
fn the_twenty_fixtures_hash_and_allocate_in_row_order() {
    let mut allocator = Allocator::default();
    for (index, fixture) in FIXTURES.iter().enumerate() {
        let row = index + 1;
        let key = fixture.key();
        assert_eq!(key.hash(), fixture.hash, "fixture {row:02} H");
        let allocation = allocator.claim(&key).unwrap();
        assert_eq!(allocation.slot(), fixture.slot, "fixture {row:02} slot");
        assert_eq!(allocation.sign(), fixture.sign, "fixture {row:02} sign");
        assert_eq!(allocation.dye(), fixture.dye, "fixture {row:02} R");
        assert_eq!(
            detail_seed(&key, treatment(1)),
            fixture.detail,
            "fixture {row:02} D"
        );
    }
    assert_eq!(allocator.records().count(), FIXTURES.len());
}
