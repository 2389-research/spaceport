//! Caldera: a bed of crest profiles projected from the back of the room to its
//! front, so the field reads as a surface rather than as a set of lines.
//!
//! Every section is one reading of the same bed, drawn nearer than the one
//! behind it, and the field is ruled across with a few transverse cuts. The
//! relief is a sum of harmonics about a drifting centre, so the peak travels
//! across the bed as the loop turns, and how hard the fleet is working sharpens
//! it. The reveal opens the summit into a ring-walled vent and throws hot
//! fragments out of it.
//!
//! The scale along the receiving edge is the roster's own: one mark per counted
//! agent, blocked first, in the ink its row draws its dot in.

use super::support::story;
use crate::ambient::bench::{
    Bench, SIGN, TURN, count, glint, line, path, ramp, sample, seed, ticks, turn,
};
use crate::ambient::draw::{G, Ink};

/// The sections the field is drawn with, fewest and most, whatever the bed holds.
const SECTIONS: (usize, usize) = (23, 125);
/// The samples each section is drawn from, fewest and most.
const SAMPLES: (usize, usize) = (40, 116);
/// The transverse paths the field is ruled with, from its back edge forward.
const RULINGS: usize = 14;
/// The fragments the vent throws through the reveal.
const FRAGMENTS: usize = 42;
/// The sections a ruling is sampled over, at most.
const RULING_STEPS: usize = 55;

pub(super) fn plot(g: &mut G, bench: Bench) {
    let q = turn(g);
    let e = story(g, bench).e;
    let load = bench.load();
    let across = bench.across();
    let down = bench.down();
    let n = count(down / 4.4, SECTIONS.0, SECTIONS.1);
    let nx = count(across * 0.45, SAMPLES.0, SAMPLES.1);
    // Where the crest's middle has drifted to, how far through its march across
    // the bed the vent's own ring stands, and how high the relief rises.
    let center = 0.18 * bench.sway(q, 1., 2);
    let march = (q / TURN * if load > 0.55 { 4. } else { 1. }) % 1.;
    let high = (0.57 * down).min(0.93 * across);
    let section = |t: f64, u: f64| {
        let x = 2. * u - 1.;
        let d = t - 0.54;
        let r = ((x - center).powi(2) + 4. * d * d).sqrt();
        let jag = 0.55
            + 0.18 * (13. * x + 3. * t + q).cos()
            + 0.1 * (31. * x + t * 8. - q * 3.).sin()
            + 0.057 * (61. * x + 6. * t + q).cos();
        let elev = (-r * r * 3.).exp() * jag * (0.7 + 0.64 * load)
            + 0.09 * (x * 8. + t * 20. - 2. * q).sin();
        // The vent: a ring wall round a depressed centre, whose lip rises with
        // the reveal. With the reveal shut the bed has a summit there and no
        // crater at all, which is the profile the handoff draws at rest.
        let vent = if e == 0. {
            0.
        } else {
            (-72. * (r - 0.43).powi(2)).exp() * (0.87 + 0.18 * jag) - 0.17 * (-r * r * 60.).exp()
        };
        (
            x * (across - 7.) * (0.77 + 0.23 * t),
            down * (1.64 * t - 0.74) - high * (elev * (1. - e) + vent * e),
        )
    };
    for j in 0..n {
        let t = (j as f64 + march) / n as f64;
        let fade = ramp(0., 0.052, t) * (1. - ramp(0.94, 1., t));
        let ink = if t > 0.46 && t < 0.63 {
            Ink::Muted
        } else {
            Ink::Primary
        };
        let crest = sample(nx, |u, _| section(t, u));
        path(
            g,
            bench,
            &crest,
            fade * (0.28 + 0.19 * t + 0.13 * e),
            if ink == Ink::Muted { 1.85 } else { 1.13 },
            ink,
        );
    }
    for j in 0..=RULINGS {
        let at = j as f64 / RULINGS as f64;
        let ruling = sample(n.min(RULING_STEPS), |t, _| section(t, at));
        path(g, bench, &ruling, 0.16, 0.96, Ink::Primary);
    }
    if e > 0.001 {
        fragments(g, bench, (across, down), (center, e, q));
    }
    // The receiving edge: a comb of short marks down either side of the bed,
    // wider every sixth one.
    for side in SIGN {
        for j in (0..n).step_by(2) {
            let y = down * (1.64 * j as f64 / n as f64 - 0.74);
            let reach = if j % 6 == 0 { 12. } else { 7. };
            line(
                g,
                bench,
                (side * (across - 3.), y),
                (side * (across - reach), y),
                0.46,
                1.2,
                Ink::Primary,
            );
        }
    }
    ticks(
        g,
        bench,
        bench.marks(),
        (3.25f64).min(0.79 * across / bench.population().max(1) as f64),
        |_, _, t, _| ((t * 2. - 1.) * (across - 7.), down - 8.),
    );
}

/// The fragments the vent throws through the reveal: one streak per seed, drawn
/// out of the crater's own origin, with a glint on every seventh.
fn fragments(g: &mut G, bench: Bench, bed: (f64, f64), vent: (f64, f64, f64)) {
    let (across, down) = bed;
    let (center, e, q) = vent;
    let pi = std::f64::consts::PI;
    let origin = (center * (across - 7.), down * 0.04);
    for j in 0..FRAGMENTS {
        let scatter = seed(j as i32, 5);
        let reach = seed(j as i32, 7);
        let t = (q / TURN * 3. + j as f64 / FRAGMENTS as f64) % 1.;
        let at = |u: f64| {
            (
                origin.0 + (2. * scatter - 1.) * across * 0.69 * u,
                origin.1 - down * 0.9 * (0.6 + reach * 0.61) * (1.77 * u - 0.81 * u * u),
            )
        };
        line(
            g,
            bench,
            at(t),
            at(t * 0.91),
            0.59 * e * (t * pi).sin(),
            1.19 + scatter * 2.,
            Ink::Muted,
        );
        if j % 7 == 0 {
            glint(g, bench, at(t), 6., (t * pi).sin() * e, Ink::Primary);
        }
    }
}

#[cfg(test)]
mod tests;
