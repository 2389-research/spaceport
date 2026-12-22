//! Cantor: two drives pulling a sheet of light in perpendicular directions, so
//! the trace stands between the two oscillators at every point of the family.
//!
//! The sheet is a ruled surface: a trace for each share of the way across it,
//! and a chord across the surface for every sample of the loop. The drives pull
//! the same ordered samples, so a trace closes on itself every turn; the harder
//! the fleet works the more of the surface opens into the folded figure the
//! handoff calls the perfect fifth, and its edge carries a spark.
//!
//! A wide gap replicates the emitters along the longer axis and phases each one
//! separately. The scale beneath the sheet is the roster's own, divided between
//! the emitters: one mark per counted agent, blocked first, in the ink its row
//! draws its dot in, so a blocked bed shows as the row's own stop marks.

use super::support::{modules, relay, story};
use crate::ambient::bench::{
    Bench, SIGN, TURN, count, glint, line, path, ray, sample, ticks, turn,
};
use crate::ambient::draw::{G, Ink};

/// The emitters a long gap earns, and how many fit at most.
const PITCH: f64 = 217.;
const EMITTERS: usize = 8;
/// The traces the sheet is ruled with, fewest and most.
const TRACES: (usize, usize) = (6, 14);
/// The samples each trace is drawn from, and the chords it is ruled across with.
const SAMPLES: usize = 118;
const CHORDS: usize = 54;
/// The harmonics the spark's spray leaves round the edge.
const SPRAY: usize = 10;

pub(super) fn plot(g: &mut G, bench: Bench) {
    let q = turn(g);
    let load = bench.load();
    let story = story(g, bench);
    let pi = std::f64::consts::PI;
    modules(g, bench, PITCH, EMITTERS, |g, h, b| {
        let z = relay(story, b.i, b.n);
        let a = q + b.i as f64 * 0.6;
        // The two drives: one pulled by the loop's own angle, the other lagging.
        let drive = 0.6 * a.sin() + 0.48 + h.sway(q, 0.5, 3) * 0.36;
        let lag = 0.36 * a.sin();
        // One sample of the surface, `m` of the way across it. The drives' traces
        // crossfade into the folded figure as the emitter's reveal opens.
        let trace = |t: f64, m: f64| {
            let u = t * TURN;
            let phi = drive + m * (0.17 + load * 0.44);
            let x = 85. * (((3 + b.i % 3) as f64) * u + phi).sin();
            let y = 76. * (((2 + b.i % 2) as f64) * u - lag + m * 0.33).sin();
            if z == 0. {
                return (x, y);
            }
            let radius =
                68. + m * 13. + 19. * (((5 + 2 * (b.i % 3)) as f64) * u + q * 2. + m * 0.52).cos();
            (
                (1. - z) * x + z * radius * (2. * u + a).cos(),
                (1. - z) * y + z * radius * (2. * u + a).sin(),
            )
        };
        // The rail: a bed of ticks either side of the sheet, every third one
        // running out further.
        for side in SIGN {
            for i in -9..=9 {
                let at = i as f64 * 10.;
                line(
                    g,
                    h,
                    (at, side * 95.),
                    (at, side * if i % 3 != 0 { 92. } else { 87. }),
                    0.38,
                    1.08,
                    Ink::Primary,
                );
                if i % 3 == 0 {
                    line(
                        g,
                        h,
                        (side * 92., at),
                        (side * 96., at),
                        0.4,
                        1.,
                        Ink::Primary,
                    );
                }
            }
        }
        line(g, h, (-87., 0.), (87., 0.), 0.23, 0.9, Ink::Primary);
        line(g, h, (0., -84.), (0., 84.), 0.23, 0.9, Ink::Primary);
        // The surface itself: a trace for each share of the way across, the
        // middle one the brightest.
        let n = count(6. + load * 4. + h.fine() * 3., TRACES.0, TRACES.1);
        for i in 0..=n {
            let m = i as f64 / n as f64 * 2. - 1.;
            let ink = if (i as f64) < n as f64 / 2. {
                Ink::Primary
            } else {
                Ink::Muted
            };
            let ruled = sample(SAMPLES, |t, _| trace(t, m));
            let (alpha, width) = if i > 0 && i < n {
                (0.2, 0.95)
            } else {
                (0.58, 1.85)
            };
            path(g, h, &ruled, alpha, width, ink);
        }
        for j in 0..CHORDS {
            let t = j as f64 / CHORDS as f64;
            line(g, h, trace(t, -1.), trace(t, 1.), 0.24, 1.13, Ink::Muted);
        }
        // The spark that runs the surface's edge, and its spray of harmonics.
        let t = q / TURN * if load > 0.55 { 3. } else { 1. } + b.i as f64 / 7.;
        let spark = sample(12, |v, _| trace(t - 0.054 * v, 1.));
        ray(g, h, &spark, 0.57, 2.8, Ink::Primary);
        glint(g, h, trace(t, 1.), 12., 0.97, Ink::Muted);
        if z > 0.001 {
            for j in 0..SPRAY {
                let at = trace((j as f64 + 0.5 - q / pi) / 10., 1.);
                let ink = if j % 2 == 1 { Ink::Muted } else { Ink::Primary };
                glint(g, h, at, 5. + (j % 3) as f64, z, ink);
            }
        }
        ticks(
            g,
            h,
            b.c,
            (3.1f64).min(74. / b.c.len().max(1) as f64),
            |_, _, t, _| ((t * 2. - 1.) * 89., 101.),
        );
    });
}

#[cfg(test)]
mod tests;
