//! Lexicon: three curved drums carry a constructed alphabet past a reading
//! gate, and one glyph from each drum is enlarged along the centreline.
//!
//! Only the near half of each drum shows, so its glyphs foreshorten as they
//! come round. The control shifts the drums' relative phase, which brings a
//! different set of glyphs into the gate at the same moment.

use super::super::{
    draw::{G, Ink, Part, Sweep},
    stage::{TAU, pulse, ramp},
};
use core::f32::consts::PI;

/// The drums: one either side of the gate and one across it.
const DRUMS: [i32; 3] = [-1, 0, 1];
/// The glyph stations round each drum.
const GLYPHS: i32 = 28;
/// Either side of a drum, and either bar of the gate.
const SIDES: [f32; 2] = [-1., 1.];

pub(super) fn plot(g: &mut G) {
    let (q, m) = (g.q, g.m);
    for drum in DRUMS {
        let x = drum as f32 * 60.;
        let turning = q * if drum == 0 { -1. } else { 1. }
            + m * (1.4 + drum as f32 * 0.7)
            + 0.3 * drum as f32;
        let ink = if drum == 0 { Ink::Muted } else { Ink::Primary };
        for j in 0..GLYPHS {
            let p = turning + j as f32 * TAU / GLYPHS as f32;
            let depth = p.cos();
            if depth <= 0. {
                continue;
            }
            let y = 108. * p.sin();
            let gain = ramp(0., 0.31, depth);
            let hot = pulse(y / 19.);
            g.rune(
                (x, y),
                9. * depth + 6. * hot,
                j * 7 + (drum + 3) * 3,
                0.57 * gain,
                ink,
                0.,
            );
            for side in SIDES {
                g.part(Part::Hud, |g| {
                    g.rect(
                        (x + 20. * side - 1., y - 1.),
                        (2.1, 3.),
                        gain * 0.41,
                        Ink::Primary,
                    );
                });
            }
            if hot > 0.03 {
                g.light((x, y), 18., hot * 0.34, ink);
            }
        }
        // The drum's own edge either side, and its bearings at both ends.
        for side in SIDES {
            g.line(
                (x + side * 27., -110.),
                (x + side * 27., 110.),
                0.24,
                0.8,
                Ink::Primary,
            );
        }
        g.arc(
            (x, -108.),
            27.,
            Sweep::of(PI, PI).squashed(0.32),
            0.54,
            1.,
            Ink::Primary,
        );
        g.arc(
            (x, 108.),
            27.,
            Sweep::of(0., PI).squashed(0.32),
            0.54,
            1.,
            Ink::Primary,
        );
    }
    // The reading gate: the rules the drums run between, and its corner marks.
    g.part(Part::Plate, |g| {
        for side in SIDES {
            g.line(
                (-99., side * 18.),
                (99., side * 18.),
                0.55,
                1.16,
                Ink::Muted,
            );
        }
        g.corners((0., 0.), (198., 46.), 10., 0.56, Ink::Muted);
    });
}

#[cfg(test)]
mod tests;
