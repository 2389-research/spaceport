//! The two phase tables: what each holds, and the difference between the
//! lookups that keeps the kit's two drawings apart.

use super::*;

#[test]
fn vector_carries_a_sentinel_and_pixel_does_not() {
    assert_eq!(phase::table().len(), 4097);
    assert_eq!(phase::lut().len(), 4096);
    // The sentinel repeats the first sample, so an interpolation at the wrap
    // still has a neighbour above it.
    assert_eq!(phase::table()[4096].to_bits(), phase::table()[0].to_bits());
}

/// Both tables are the kit's sine series, sampled a quarter turn apart, and
/// both are built with `f32` arithmetic in the C's own order.
#[test]
fn both_tables_are_a_sine_around_a_turn() {
    for table in [&phase::table()[..4096], &phase::lut()[..]] {
        assert_eq!(table[0], 0.);
        assert_eq!(table[1024], 1.000_003_6);
        assert_eq!(table[2048], 0.);
        assert_eq!(table[3072], -1.000_003_6);
        assert_eq!(table[1], 0.001_533_984_6);
        assert_eq!(table[4095], -0.001_533_984_6);
    }
}

/// Half a sample before the wrap, the Vector lookup is between the last sample
/// and the sentinel: it interpolates.
#[test]
fn vector_interpolates_between_its_samples() {
    let a = 4095.5 * math::TAU / 4096.;
    let last = phase::table()[4095];
    let sentinel = phase::table()[4096];
    let value = phase::sn(a);
    assert!(last <= value && value <= sentinel, "{value}");
    let between = (last + sentinel) / 2.;
    assert!((value - between).abs() < 1e-6, "{value} is not {between}");
}

/// The same half sample lands the Pixel lookup on the sample below it: it
/// truncates the index rather than interpolating, and masks it by 4095.
#[test]
fn pixel_truncates_its_index_and_masks_it() {
    let a = 4095.5 * math::TAU / 4096.;
    assert_eq!(phase::s(a), phase::lut()[4095]);
    // Past the end of the table the index wraps rather than running off it.
    let past = 4097.5 * math::TAU / 4096.;
    assert_eq!(phase::s(past), phase::lut()[1]);
}

/// Below zero the two lookups disagree exactly as the kit means them to: the
/// Vector table floors the index and wraps it to the last sample, so the value
/// is still a sine, while the Pixel table truncates toward zero and reads the
/// first sample twice over.
#[test]
fn the_two_tables_differ_below_zero() {
    let below = -0.001;
    assert_eq!(phase::s(below), phase::lut()[0]);
    assert_eq!(phase::s(below), 0.);
    assert!(
        (phase::sn(below) + 0.001).abs() < 1e-6,
        "{}",
        phase::sn(below)
    );
}

#[test]
fn a_cosine_is_a_sine_a_quarter_turn_on() {
    assert_eq!(phase::cs(0.), phase::sn(math::TAU / 4.));
    assert!((phase::cs(0.) - 1.).abs() < 1e-5, "{}", phase::cs(0.));
    assert!((phase::sn(0.)).abs() < 1e-6);
    assert!((phase::c(0.) - 1.).abs() < 1e-5, "{}", phase::c(0.));
}

/// The lookups are the kit's sine to four places, at both renderers' precision.
#[test]
fn a_lookup_is_the_kit_s_own_sine() {
    assert!((phase::sn(0.5) - 0.479_425_5).abs() < 1e-6);
    assert!((phase::cs(0.5) - 0.877_582_6).abs() < 1e-6);
    assert!((phase::s(0.5) - 0.478_147).abs() < 1e-6);
    assert!((phase::c(0.5) - 0.878_279_9).abs() < 1e-6);
}

/// A lookup is the sine of its angle at either precision, below zero included:
/// the Vector table interpolates between its samples, the Pixel one reads the
/// sample below the angle, so it is never more than a sample out.
#[test]
fn a_lookup_below_zero_is_the_sine_of_that_angle() {
    // One sample of either table is 0.00153 of a turn.
    for a in [-0.5, -1., -7.25, -100.125, 0.5, 100.125] {
        assert!((phase::sn(a) - a.sin()).abs() < 2e-3, "{a}");
        assert!((phase::s(a) - a.sin()).abs() < 4e-3, "{a}");
    }
}
