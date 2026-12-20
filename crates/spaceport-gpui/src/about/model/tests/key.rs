//! The scene-key vectors `spec/geometry.json` records, and the arithmetic around
//! them: a one-based picker, a zero-based visit, wrapping at every step and an id
//! of its own for every random choice.

use super::*;

/// `spec/geometry.json`'s `proposed_B1.visit_zero_keys`: each of the ten scenes'
/// keys with the kit's own seed, on its first visit.
#[test]
fn the_kits_visit_zero_keys_are_reproduced() {
    let keys = [
        959_033_637,
        1_508_277_719,
        1_327_402_025,
        3_806_645_409,
        3_829_215_021,
        238_810_385,
        1_926_534_341,
        857_463_115,
        580_463_012,
        2_700_582_067,
    ];
    let seed = Seed::fixed(SEED);
    for (at, key) in keys.iter().enumerate() {
        assert_eq!(seed.key(at as u8 + 1, 0), *key, "picker {}", at + 1);
    }
}

/// A visit is the count of times the scene has been left, so the same scene's
/// second showing has a key of its own: no picker and visit pair repeats another
/// one's key.
#[test]
fn every_visit_hashes_a_key_of_its_own() {
    let seed = Seed::fixed(SEED);
    let mut seen: Vec<u32> = Vec::new();
    for picker in 1..=10 {
        for visit in 0..4 {
            let key = seed.key(picker, visit);
            assert!(
                !seen.contains(&key),
                "picker {picker} visit {visit} repeated a key"
            );
            seen.push(key);
        }
    }
}

/// The arithmetic wraps instead of panicking or saturating: a seed at the top of
/// its range and a visit at the top of its own are both part of the value the kit
/// hashes, and the vector is computed by the kit's own arithmetic.
#[test]
fn the_key_wraps_at_every_step() {
    assert_eq!(Seed::fixed(u32::MAX).key(10, u32::MAX), 1_477_786_905);
    assert_eq!(Seed::fixed(u32::MAX).key(1, 0), 903_996_321);
}

/// Every random choice has an id of its own, and the same choice keeps it: the
/// same key and choice number always hash to the same id, the choices behind one
/// key are distinct, and two showings of a scene do not share one.
#[test]
fn every_choice_has_a_stable_id() {
    let seed = Seed::fixed(SEED);
    let key = seed.key(9, 0);
    assert_eq!(feature(key, 3), feature(key, 3));
    assert_ne!(feature(key, 0), feature(key, 1));
    assert_ne!(feature(key, 0), feature(seed.key(9, 1), 0));
}
