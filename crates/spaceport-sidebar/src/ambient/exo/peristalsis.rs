//! Peristalsis: a chain of articulated plates bends round a travelling
//! contraction, and light races along the nerve cords either side of it. Each
//! plate is set square to the local tangent of one spine, so the wave moving
//! down the chain is what turns the plates and what the cords follow.
//!
//! The spine is analytic: [`rib`] walks out from it along its own normal, so
//! every plate, cord and lamp is the same curve read at another height.

use super::super::{
    draw::{G, Ink},
    stage::{fract, sample},
};
use core::f32::consts::PI;

/// The plates each side of the chain's middle, and the height between them.
const PLATES: i32 = 18;
const PLATE_STEP: f32 = 7.;
/// The samples along one nerve cord.
const CORD_STEPS: usize = 99;
/// The lamps that travel the chain, and the loop each one is behind the last.
const LAMPS: usize = 5;
/// The half-width of a plate's waist, where it joins its neighbours.
const WAIST: f32 = 4.;

pub(super) fn plot(g: &mut G) {
    let (q, m, t) = (g.q, g.m, g.t);
    for i in -PLATES..=PLATES {
        let y = PLATE_STEP * i as f32;
        // The chain tapers at both ends and swells where the contraction is;
        // the flexion the control adds is the spine's own amplitude.
        let taper = 1. - 0.58 * (i as f32 / PLATES as f32).abs().powf(2.);
        let swell = 0.5 + 0.5 * (0.21 * i as f32 - q * 2.).cos();
        let reach = (35. + 14. * swell) * taper;
        for side in [-1., 1.] {
            let plate = [
                rib(y - 2., WAIST * side, q, m),
                rib(y - 7., reach * 0.58 * side, q, m),
                rib(y + 2., reach * side, q, m),
                rib(y + 7., reach * 0.9 * side, q, m),
                rib(y + 1., WAIST * side, q, m),
            ];
            g.path(&plate, 0.07 + 0.13 * swell, 0., Ink::Primary);
            g.path(&plate, 0.27 + 0.26 * swell, 0.97, Ink::Primary);
            g.dot(plate[2], 2.3, 0.52, Ink::Muted);
        }
        g.dot(rib(y, 0., q, m), 3.6, 0.59, Ink::Muted);
    }
    for side in [-1., 1.] {
        let cord = sample(CORD_STEPS, |f, _| rib(f * 273. - 136., side * 7., q, m));
        g.path(&cord, 0.49, 1.4, Ink::Muted);
    }
    for i in 0..LAMPS {
        let f = fract(t + i as f32 * 0.2);
        g.light(
            rib(f * 260. - 130., 0., q, m),
            8.,
            0.58 * (PI * f).sin(),
            Ink::Muted,
        );
    }
}

/// The chain's spine at height `y`: a standing wave whose amplitude the control
/// raises, bent back by a second, slower term.
fn spine(y: f32, q: f32, m: f32) -> f32 {
    (23. + 12. * m) * (y * 0.034 + q).sin() + 6. * (0.06 * y - q).cos()
}

/// `r` out from the spine at `y`, square to its local tangent: the point a
/// plate's rib reaches at that height.
fn rib(y: f32, r: f32, q: f32, m: f32) -> (f32, f32) {
    // The spine's slope by a symmetric difference, then the unit normal that
    // follows from it.
    let slope = (spine(y + 0.1, q, m) - spine(y - 0.1, q, m)) / 0.2;
    let z = 1. / (1. + slope * slope).sqrt();
    (spine(y, q, m) + r * z, y - r * slope * z)
}

#[cfg(test)]
mod tests;
