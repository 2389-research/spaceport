//! Grist: a mill of measuring glasses, each fed from its own hopper, with the
//! grain gathering below the neck.
//!
//! The gap is given as many glasses as its long axis holds and each takes a
//! disjoint share of the fleet, so the marks standing beside the glasses count
//! the room rather than repeating one agent at every station. The busy shifts
//! widen the stream and release more grain: the fill level, the stream and the
//! grain in the air are all the fleet's own load, and a still room draws the
//! glasses half full and no cascade at all.

use super::support::bays;
use crate::ambient::bench::{
    Arc, Bench, SIGN, Slice, arc, dot, fill, light, line, path, sample, seed, ticks, turn,
};
use crate::ambient::draw::{G, Ink, Part};
use core::f64::consts::PI;

/// The local units a station is composed in: a bay narrower than this draws the
/// whole station smaller rather than cropping it.
const STATION: f64 = 207.;
/// The graduations on each guide rail.
const TICKS: i32 = 21;
/// The grain the hoppers release into the air at most.
const GRAIN: i32 = 64;
/// The courses the stream is drawn across the neck.
const STREAM: i32 = 12;

pub(super) fn plot(g: &mut G, bench: Bench) {
    for bay in bays(bench, 211., 8) {
        let scale = 1f64.min((bay.step - 2.) / STATION);
        glass(g, bench.inset((bay.x, bay.y), scale), bay.i, bay.marks);
    }
}

/// One measuring glass: its walls both sides, its rails and graduations, the
/// grain gathered in the neck and the mound it has dropped below, and the bay's
/// own agents standing along the frame.
fn glass(g: &mut G, bench: Bench, i: usize, marks: Slice<'_>) {
    let q = turn(g);
    let load = bench.load();
    // The fill level: how full the glass stands, from half to a little over
    // three-quarters, on the bay's own slow sway.
    let level = 0.5 + 0.32 * bench.sway(q, i as f64 * PI, 1);
    for s in SIGN {
        wall(g, bench, s);
        held(g, bench, s, level, q, load);
    }
    grain(g, bench, level, q, load);
    ticks(g, bench, marks, 2.91, |_, _, t, j| {
        (if j % 2 != 0 { -92. } else { 92. }, 158. * t - 79.)
    });
    light(g, bench, (0., 0.), 5., 0.6, Ink::Muted);
}

/// One side of the glass: its funnel wall drawn up and down from the neck, the
/// guide rail and its graduations, the swept frameline and the floor the glass
/// stands on.
fn wall(g: &mut G, bench: Bench, s: f64) {
    // The glass's own profile: the funnel's wall, closed on the neck.
    let side = |t: f64| (s * (5. + 51. * (t * PI * 0.5).sin().powf(1.67)), 76. * t);
    // The wall is drawn down from the neck and up from it, so the glass reads
    // as one body whichever way the grain has fallen.
    for e in SIGN {
        let outer = sample(22, |t, _| (side(t).0, e * 76. * t));
        path(g, bench, &outer, 0.59, 1.37, Ink::Primary);
        let inner = sample(18, |t, _| (side(t).0 + s * 4., e * 76. * t));
        path(g, bench, &inner, 0.29, 0.89, Ink::Muted);
    }
    g.part(Part::Plate, |g| {
        line(
            g,
            bench,
            (s * 71., -88.),
            (s * 71., 88.),
            0.5,
            2.5,
            Ink::Primary,
        );
    });
    g.part(Part::Hud, |g| {
        for j in 0..TICKS {
            let y = j as f64 * 7. - 70.;
            let long = if j % 4 != 0 { 79. } else { 84. };
            line(
                g,
                bench,
                (s * 75., y),
                (s * long, y),
                0.37,
                1.,
                Ink::Primary,
            );
        }
    });
    arc(
        g,
        bench,
        Arc::ring((0., 79. * s), 63.).squashed(0.126).steps(36),
        0.55,
        1.6,
        Ink::Muted,
    );
    line(
        g,
        bench,
        (-65., s * 89.),
        (65., s * 89.),
        0.55,
        2.7,
        Ink::Primary,
    );
}

/// The grain the hopper has let fall: the stream down into the neck, the grain
/// held there, and the mound it has dropped below the glass.
fn held(g: &mut G, bench: Bench, s: f64, level: f64, q: f64, load: f64) {
    let mut held = sample(16, |z, _| {
        (
            s * (5. + 51. * (z * level * PI * 0.5).sin().powf(1.67)),
            -z * level * 76.,
        )
    });
    held.push((0., -level * 76.));
    fill(g, bench, &held, 0.19, Ink::Muted);
    // The stream from the hopper down into the neck.
    for j in 1..=STREAM {
        let f = j as f64 * level / STREAM as f64;
        let spread = s * (5. + 50. * (f * 1.57).sin().powf(1.67));
        line(
            g,
            bench,
            (0., -76. * f),
            (spread, -76. * f),
            0.32,
            0.92,
            Ink::Muted,
        );
    }
    // The mound dropped below the glass, its surface riding the load.
    let mound = sample(14, |z, _| {
        (
            s * z * 53.,
            73. - (1. - level) * (52. - 29. * z) + 4. * (z * 3. + q).sin() * load,
        )
    });
    let mut bed = mound.clone();
    bed.push((s * 53., 75.));
    bed.push((0., 75.));
    fill(g, bench, &bed, 0.185, Ink::Muted);
    path(g, bench, &mound, 0.48, 1.2, Ink::Muted);
}

/// The grain in the air: two throws of it, the upper drifting further the harder
/// the shift, the lower lying on the mound.
fn grain(g: &mut G, bench: Bench, level: f64, q: f64, load: f64) {
    for j in 0..GRAIN {
        let a = (2. + (j % 3) as f64) * q + j as f64 * 2.397;
        let x = seed(j, 1) * 2. - 1.;
        let drift = x * (1.5 + load * (j as f64 / 8.).min(5.));
        let bright = 0.58 * (a.cos() * 3.).clamp(0., 1.) * if j % 3 != 0 { load } else { 1. };
        let at = (drift, 22. + 22. * a.sin());
        dot(g, bench, at, 1.24 + load, bright, Ink::Muted);
        let settled = 74. - (1. - level) * seed(j, 2) * (43. - x.abs() * 20.);
        dot(g, bench, (42. * x, settled), 1.65, 0.52, Ink::Muted);
    }
}

#[cfg(test)]
mod tests;
