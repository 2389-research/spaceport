//! What makes the shadow true: every point of its edge lies on the straight line
//! from the lamp past the shade, and the bright point shows only when it is square.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::*;
use crate::ambient::space::{cross, dot};
use core::prelude::v1::test;

#[test]
fn the_shadow_falls_on_the_line_from_the_lamp_past_the_shade() {
    for step in 0..24 {
        let optics = Optics::at(TAU * step as f32 / 24., 1., 0.);
        for n in 0..8 {
            let angle = TAU * n as f32 / 8.;
            let edge = sub(optics.cast(SHADE, angle, SHADED), LAMP);
            let shadow = sub(optics.cast(SHADE, angle, 1.), LAMP);
            let miss = cross(edge, shadow);
            let bend = (dot(miss, miss) / (dot(edge, edge) * dot(shadow, shadow))).sqrt();
            assert!(bend < 1e-3, "the light bends by {bend} at step {step}");
        }
    }
}

#[test]
fn the_bright_point_needs_the_shade_square_on() {
    assert_eq!(Optics::at(0., 1., 0.).square(), 1.);
    assert_eq!(Optics::at(TAU / 4., 1., 0.).square(), 0.);
}
