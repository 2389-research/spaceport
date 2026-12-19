//! The arithmetic both rasters share: the wrap, the fixed scatter and the two
//! spellings of a full turn.

use super::*;

#[test]
fn a_phase_is_what_is_left_above_the_floor() {
    assert_eq!(math::phase(0.), 0.);
    assert_eq!(math::phase(0.25), 0.25);
    assert_eq!(math::phase(2.25), 0.25);
    assert_eq!(math::phase(1.), 0.);
}

/// Rust's own `fract` keeps the sign of a negative number, so the kit's wrap
/// cannot be it: a coordinate below zero has to land at the end of the turn.
#[test]
fn a_negative_phase_wraps_to_the_end_of_the_turn() {
    assert_eq!((-0.25f32).fract(), -0.25);
    assert_eq!(math::phase(-0.25), 0.75);
    assert_eq!(math::phase(-1.), 0.);
    assert_eq!(math::phase(-2.75), 0.25);
}

#[test]
fn a_phase_past_a_turn_is_its_remainder() {
    assert_eq!(math::phase(4096.25), 0.25);
    assert_eq!(math::phase(100_000.), 0.);
    assert_eq!(math::phase(-4096.5), 0.5);
}

/// The hash is the kit's, not one Rust chose: these are the words the dev kit's
/// own C produces for the same inputs.
#[test]
fn the_hash_scatters_the_same_way_every_time() {
    assert_eq!(math::hash(0), 0);
    assert_eq!(math::hash(1), 0x6889_90c0);
    assert_eq!(math::hash(42), 0x1727_33c2);
    assert_eq!(math::hash(651), 0x202b_b8ae);
    assert_eq!(math::hash(u32::MAX), 0x6768_824a);
    assert_eq!(math::hash(0x8000_0000), 0xcc4b_4124);
}

#[test]
fn a_sample_is_the_low_half_of_the_hash() {
    assert_eq!(math::sample(0), 0.);
    assert_eq!(math::sample(1), 0.565_429_7);
    assert_eq!(math::sample(42), 0.202_178_96);
    for n in [0, 1, 7, 42, 651, 4096, u32::MAX] {
        assert!((0. ..1.).contains(&math::sample(n)), "{n}");
        assert_eq!(
            math::sample(n),
            (math::hash(n) & 0xffff) as f32 / 65536.,
            "{n}"
        );
    }
}

#[test]
fn a_clamp_holds_the_ends() {
    assert_eq!(math::clamp(-2.), 0.);
    assert_eq!(math::clamp(0.), 0.);
    assert_eq!(math::clamp(0.25), 0.25);
    assert_eq!(math::clamp(1.), 1.);
    assert_eq!(math::clamp(2.), 1.);
}

#[test]
fn a_lerp_runs_between_its_ends() {
    assert_eq!(math::lerp(1., 3., 0.), 1.);
    assert_eq!(math::lerp(1., 3., 0.25), 1.5);
    assert_eq!(math::lerp(1., 3., 0.5), 2.);
    assert_eq!(math::lerp(1., 3., 1.), 3.);
}

/// The two files spell a full turn at different precision. As `f32` the two
/// literals are the same value, and the constants stay apart so each table is
/// built from its own file's spelling.
#[test]
fn the_two_files_turn_the_same_circle() {
    assert_eq!(math::TAU.to_bits(), math::TAU_PIXEL.to_bits());
    assert!((math::TAU - core::f32::consts::TAU).abs() < 1e-6);
}
