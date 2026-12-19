// ABOUTME: Pins the owner hash H and the detail seed D to the PRD's golden values.
// ABOUTME: Covers the tuple bytes, JSON.stringify escaping and the non-ASCII scalars kept whole.
use super::*;

use fixtures::{FIRST, FIXTURES, SCOPE};

#[test]
fn every_fixture_hashes_to_its_published_owner_hash() {
    for fixture in &FIXTURES {
        assert_eq!(
            hash::owner_hash(SCOPE, fixture.id),
            fixture.hash,
            "row for {}",
            fixture.id
        );
    }
}

#[test]
fn the_callsign_sheet_detail_seeds_hold() {
    let id = FIXTURES[FIRST].id;
    assert_eq!(hash::detail_seed(SCOPE, id, 1), 315_680_141);
    assert_eq!(hash::detail_seed(SCOPE, id, 59), 2_882_989_465);
}

#[test]
fn the_tuple_is_the_compact_json_array() {
    let bytes = hash::tuple_bytes(SCOPE, FIXTURES[FIRST].id, 0);
    assert_eq!(
        String::from_utf8(bytes).unwrap(),
        "[\"sp-id-v1\",\"spaceport-demo\",\"2c274234-e054-59b9-b23f-ea0fcc19552a\",0]"
    );
}

#[test]
fn the_tuple_carries_no_bom_and_no_trailing_newline() {
    let bytes = hash::tuple_bytes(SCOPE, FIXTURES[FIRST].id, 0);
    assert_ne!(bytes.first(), Some(&0xef));
    assert_ne!(bytes.last(), Some(&b'\n'));
    assert_eq!(bytes.first(), Some(&b'['));
    assert_eq!(bytes.last(), Some(&b']'));
}

/// The reference `JSON.stringify` writes for the same tuple escapes the quote
/// and the backslash, writes the tab and the newline short, writes the control
/// character and the vertical tab as `\u00xx`, and keeps DELETE, U+2028 and
/// the emoji as the UTF-8 they are. The hash matches the reference too.
#[test]
fn escaping_and_non_ascii_scalars_match_json_stringify() {
    let scope = "spaceport-d\u{e9}mo";
    let id = "id\"quote\\back\ttab\nnewline\u{1}ctrl\u{7f}del\u{2028}linesep \u{1f680}";
    assert_eq!(
        String::from_utf8(hash::tuple_bytes(scope, id, 7)).unwrap(),
        "[\"sp-id-v1\",\"spaceport-d\u{e9}mo\",\"id\\\"quote\\\\back\\ttab\\nnewline\\u0001ctrl\u{7f}del\u{2028}linesep \u{1f680}\",7]"
    );
    assert_eq!(hash::owner_hash(scope, id), 4_067_660_490);
    assert_eq!(hash::detail_seed(scope, id, 7), 3_886_744_870);
}

#[test]
fn a_quoted_scope_and_a_backslash_id_hash_to_the_published_value() {
    assert_eq!(hash::owner_hash("a\"b", "c\\d"), 501_158_053);
}

/// The four control characters in the tuple take the short escapes
/// `JSON.stringify` writes, and the vertical tab takes `\u000b`.
#[test]
fn control_characters_take_the_short_escapes_or_u00xx() {
    let id = "\u{8}\u{c}\r\u{b}";
    assert_eq!(
        String::from_utf8(hash::tuple_bytes("s", id, 0)).unwrap(),
        "[\"sp-id-v1\",\"s\",\"\\b\\f\\r\\u000b\",0]"
    );
    assert_eq!(hash::owner_hash("s", id), 2_220_249_413);
}

#[test]
fn an_empty_scope_and_id_still_hash() {
    assert_eq!(hash::owner_hash("", ""), 2_636_513_355);
}

/// The salt reaches the bytes: the same owner at two salts is not one hash, and
/// the treatment number is the salt, so `D` is not `H`.
#[test]
fn the_salt_changes_the_hash() {
    let id = FIXTURES[FIRST].id;
    assert_ne!(hash::owner_hash(SCOPE, id), hash::detail_seed(SCOPE, id, 1));
    assert_ne!(
        hash::detail_seed(SCOPE, id, 1),
        hash::detail_seed(SCOPE, id, 2)
    );
}

/// `H` is a 32-bit seed and grants no authority: one ID seen under two scopes
/// is two owners, and their seeds differ.
#[test]
fn one_id_in_two_scopes_hashes_differently() {
    let id = FIXTURES[FIRST].id;
    assert_ne!(
        hash::owner_hash(SCOPE, id),
        hash::owner_hash("spaceport-other", id)
    );
}
