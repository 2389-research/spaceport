//! The hash tuple's bytes and the arithmetic over them (§10 H-01, H-02).
//!
//! A port repeats these bytes exactly: compact JSON, `JSON.stringify` string
//! escaping, non-ASCII scalars left as UTF-8, and the salt as a plain decimal
//! integer. Nothing here mentions a session's authority — the hash is a visual
//! seed.

use super::*;
use crate::identity::hash::tuple;

/// Fixture 01's session UUID, whose hash and detail seeds the sheets print.
const FIXTURE: &str = "2c274234-e054-59b9-b23f-ea0fcc19552a";

#[test]
fn the_tuple_is_compact_json_with_no_bom_spaces_or_newline() {
    assert_eq!(
        tuple("spaceport-demo", FIXTURE, 0),
        b"[\"sp-id-v1\",\"spaceport-demo\",\"2c274234-e054-59b9-b23f-ea0fcc19552a\",0]"
    );
    assert_eq!(
        tuple("scope", "id", 75),
        b"[\"sp-id-v1\",\"scope\",\"id\",75]",
        "the treatment number is written in decimal, unpadded"
    );
}

#[test]
fn a_string_is_escaped_as_json_stringify_writes_it() {
    assert_eq!(
        tuple("s", "a\"b\\c", 7),
        b"[\"sp-id-v1\",\"s\",\"a\\\"b\\\\c\",7]",
        "quotes and backslashes keep their escape"
    );
    assert_eq!(
        tuple("s", "t\tu\u{7}", 0),
        b"[\"sp-id-v1\",\"s\",\"t\\tu\\u0007\",0]",
        "the named escapes stay named and other controls are written out"
    );
    assert_eq!(
        tuple("s", "ünïcödé 星", 0),
        "[\"sp-id-v1\",\"s\",\"ünïcödé 星\",0]".as_bytes(),
        "non-ASCII scalars stay UTF-8"
    );
}

#[test]
fn only_the_published_numbers_are_treatments() {
    assert_eq!(Treatment::new(0), None, "zero is the owner salt");
    assert!(Treatment::new(1).is_some());
    assert!(Treatment::new(TREATMENTS).is_some());
    assert_eq!(Treatment::new(TREATMENTS + 1), None);
}

#[test]
fn the_sheets_detail_seeds_are_the_treatment_salted_hashes() {
    let key = Key::new(SCOPE, FIXTURE);
    for (number, printed) in [
        (1, 315_680_141),
        (2, 3_549_962_658),
        (3, 1_441_777_707),
        (4, 4_100_921_467),
    ] {
        assert_eq!(
            detail_seed(&key, treatment(number)),
            printed,
            "treatment {number:02}'s sheet prints this D"
        );
    }
}

#[test]
fn a_key_is_compared_by_scope_and_id_not_by_its_hash() {
    let one = Key::new("runtime-one", "same-id");
    let two = Key::new("runtime-two", "same-id");
    assert_ne!(one, two, "the scope is part of the key");
    assert_eq!(one.id(), two.id());
}

#[test]
fn keys_order_by_their_canonical_bytes() {
    // Escaping rewrites a quote to `\"`, so the escaped bytes of `a#b` come
    // first even though `"` is the lower raw byte.
    let quoted = Key::new(SCOPE, "a\"b");
    let hashed = Key::new(SCOPE, "a#b");
    assert!(hashed < quoted, "canonical order is the escaped bytes'");
    assert!(
        Key::new("a-scope", "z") < Key::new("b-scope", "a"),
        "the scope orders first"
    );
}
