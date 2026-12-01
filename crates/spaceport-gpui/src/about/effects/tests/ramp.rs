//! The stops a layer's palette is mixed from.

use super::super::ramp::{darkens, horizon, mix, ramp, saturate};
use super::STOPS;
use crate::contrast::luminance;

#[test]
fn a_ramp_ends_on_its_own_stops() {
    assert_eq!(ramp(&STOPS, 0.), STOPS[0]);
    assert_eq!(ramp(&STOPS, 0.5), STOPS[1]);
    assert_eq!(ramp(&STOPS, 1.), STOPS[2]);
}

#[test]
fn a_ramp_is_clamped_at_either_end() {
    assert_eq!(ramp(&STOPS, -2.), STOPS[0]);
    assert_eq!(ramp(&STOPS, 2.), STOPS[2]);
}

/// These stops climb in red, so a ramp between them climbs too: a layer's
/// palette never folds back on itself.
#[test]
fn a_ramp_climbs_between_its_stops() {
    let red = |colour: u32| (colour >> 16) & 0xff;
    let mut last = 0;
    for step in 0..=20 {
        let colour = ramp(&STOPS, step as f32 / 20.);
        assert!(red(colour) >= last, "{colour:#08x} at {step}");
        last = red(colour);
    }
}

#[test]
fn a_mix_runs_from_one_colour_to_the_other() {
    assert_eq!(mix(0x123456, 0xabcdef, 0.), 0x123456);
    assert_eq!(mix(0x123456, 0xabcdef, 1.), 0xabcdef);
    assert_eq!(mix(0x000000, 0xffffff, 0.5), 0x808080);
    assert_eq!(mix(0x000000, 0xffffff, 3.), 0xffffff);
}

/// A lift moves a colour's chroma and leaves its light where it was, so a layer
/// gains colour without spending contrast it does not have.
#[test]
fn a_saturation_lift_moves_chroma_and_holds_light() {
    assert_eq!(saturate(0x203040, 1.), 0x203040);
    assert_eq!(
        saturate(0x808080, 1.6),
        0x808080,
        "a shade has no hue to lift"
    );
    let spread = |colour: u32| {
        let channels = [16, 8, 0].map(|shift| ((colour >> shift) & 0xff) as i32);
        channels.iter().max().unwrap_or(&0) - channels.iter().min().unwrap_or(&0)
    };
    let pastel = STOPS[1];
    let lifted = saturate(pastel, 1.6);
    assert!(spread(lifted) > spread(pastel), "{lifted:06x}");
    assert!(
        (luminance(lifted) - luminance(pastel)).abs() < 0.02,
        "{lifted:06x} moved the light"
    );
    // The ends of the gamut do not fold over: a colour already at the edge
    // lifts as far as it can and stops there.
    assert_eq!(saturate(0xff, 3.), 0xff);
}

/// A horizon is the layer colour the credits are worst off against: the one
/// furthest from the ground once a veil of it is laid over, across every layer
/// the pool paints.
#[test]
fn a_horizon_is_the_layer_colour_furthest_from_the_ground() {
    let ground = 0x101419;
    let dark = [0x000080, 0x004040, 0x400040];
    let light = [0x00ffff, 0xffff00, 0xff00ff];
    // Nothing shows under no veil, and a stage's own ground is no colour of
    // its own to stand off.
    assert_eq!(horizon(ground, 0., &[&light]), ground);
    // A bright layer over a dark ground is the horizon, and a dark one over a
    // bright ground is.
    let bright = horizon(ground, 0.3, &[&dark, &light]);
    assert!(luminance(bright) > luminance(ground), "{bright:06x}");
    let pale = horizon(0xf0f0f0, 0.3, &[&dark, &light]);
    assert!(luminance(pale) < luminance(0xf0f0f0), "{pale:06x}");
    for layer in [dark, light] {
        for step in 0..=32 {
            let hue = ramp(&layer, step as f32 / 32.);
            let composite = mix(ground, hue, 0.3);
            let apart = (luminance(composite) - luminance(ground)).abs();
            assert!(
                apart <= (luminance(bright) - luminance(ground)).abs() + 1e-6,
                "{composite:06x} stands further off than {bright:06x}"
            );
        }
    }
}

/// Which way a stage steps is the ground's own question: a ground nearer white
/// has the room below it to darken into, and one nearer black has the room
/// above instead.
#[test]
fn the_ground_decides_which_way_a_stage_steps() {
    assert!(darkens(0xffffff));
    assert!(darkens(0xeff1f5));
    assert!(!darkens(0x000000));
    assert!(!darkens(0x101419));
}
