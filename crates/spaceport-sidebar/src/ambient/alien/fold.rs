//! Fold Engine: a navigation computer folds a survey grid into a gravitational
//! sink, and a probe falls through the mesh and returns on the far side.
//!
//! Both families of mesh curve, and the tracer and the projected isoclines read
//! the same displaced surface, so the well's depth moves all of them together.

use super::super::{
    draw::{G, Ink, Part, Sweep},
    stage::{TAU, sample},
};

/// The ruled decks the mesh is laid over, either side of the fold.
const DECKS: i32 = 4;
/// The mesh curves across each family, and the stations sampled along one.
const CURVES: i32 = 14;
const STATIONS: usize = 47;
/// The isoclines ringing the well's mouth, and the stations along one.
const ISOCLINES: usize = 6;
const RING: usize = 42;
/// The stations of the probe's fall and return.
const FALL: usize = 22;

pub(super) fn plot(g: &mut G) {
    let (q, m) = (g.q, g.m);
    g.part(Part::Plate, decks);
    mesh(g, q, m);
    isoclines(g, q, m);
    probe(g, q, m);
}

/// The ruled decks: one chevron per rung, so the sheet reads as laid over them
/// rather than as floating.
fn decks(g: &mut G) {
    for j in -DECKS..=DECKS {
        let v = j as f32 * 17.;
        g.path(
            &[(-84., v + 12.), (0., v + 48.), (84., v + 12.)],
            0.16,
            0.68,
            Ink::Muted,
        );
    }
}

/// Both families of mesh curves, each sampled across the displaced surface: the
/// second family runs across the first, so the grid reads as a sheet rather
/// than as a fan.
fn mesh(g: &mut G, q: f32, m: f32) {
    for j in -CURVES..=CURVES {
        let across = j as f32 / CURVES as f32;
        for family in 0..2u8 {
            let curve: Vec<(f32, f32)> = sample(STATIONS, |f, _| {
                if family == 0 {
                    warp(q, m, 2. * f - 1., across)
                } else {
                    warp(q, m, across, 2. * f - 1.)
                }
            });
            g.path(
                &curve,
                if j % 5 != 0 { 0.29 } else { 0.55 },
                if j % 5 != 0 { 0.83 } else { 1.21 },
                if family == 0 {
                    Ink::Primary
                } else {
                    Ink::Muted
                },
            );
            if j % 3 == 0 {
                for station in curve.iter().step_by(6) {
                    g.dot(*station, 1.78, 0.48, Ink::Primary);
                }
            }
        }
    }
}

/// The isoclines ringing the well's mouth: closed curves of the same displaced
/// surface, so they follow the depth the mesh takes.
fn isoclines(g: &mut G, q: f32, m: f32) {
    for j in 0..ISOCLINES {
        let r = 0.084 + 0.077 * j as f32;
        let ring: Vec<(f32, f32)> = sample(RING, |f, _| {
            warp(
                q,
                m,
                0.19 * q.cos() + r * (TAU * f).sin(),
                0.2 * q.sin() + r * (TAU * f).cos(),
            )
        });
        g.path(&ring, 0.57 - j as f32 * 0.045, 1.24, Ink::Primary);
    }
}

/// The probe: its fall through the well and the light on it, the floor it falls
/// to, and the registration marks either side.
fn probe(g: &mut G, q: f32, m: f32) {
    let fall: Vec<(f32, f32)> = sample(FALL, |t, _| trail(q, m, 0.61 * t));
    g.ray(&fall, 0.58, 1.7, Ink::Muted);
    let probe = trail(q, m, 0.);
    g.light(probe, 10., 0.59, Ink::Muted);

    // The well's floor, and the depth it holds the surface down to.
    let (x, y) = warp(q, m, 0.19 * q.cos(), 0.2 * q.sin());
    g.line((x, y), (x, 104.), 0.46, 0.79, Ink::Primary);
    g.arc(
        (x, 102.),
        23.,
        Sweep::ring().squashed(0.23),
        0.44,
        0.9,
        Ink::Primary,
    );
    g.light((x, y), 6., 0.55, Ink::Primary);
    g.part(Part::Hud, |g| {
        for s in [-1f32, 1.] {
            g.cross((89. * s, 96.), 4., 0.52, Ink::Primary);
        }
    });
}

/// A point of the survey grid, `a` across it and `b` along it, on the surface
/// the sink displaces: the sheet turns on the loop's clock, and the well at its
/// middle pulls the surface down by the gravity `m` sets.
fn warp(q: f32, m: f32, a: f32, b: f32) -> (f32, f32) {
    let turn = 0.38 * q.sin();
    let (sin, cos) = turn.sin_cos();
    let u = a * cos - b * sin;
    let v = b * cos + a * sin;
    let x = u - 0.19 * q.cos();
    let y = v - 0.2 * q.sin();
    let well = x * x + y * y;
    (
        (u * 83.) / (1. + 0.12 * v),
        v * 54. - 26.
            + ((0.84 + 0.35 * m) * 104.) / (1. + 10. * well)
            + 5. * (q + 4. * v + 3. * u).sin(),
    )
}

/// Where the probe is `k` steps into its fall through the well.
fn trail(q: f32, m: f32, k: f32) -> (f32, f32) {
    let f = 0.5 + 0.5 * (q - k).sin();
    let r = 0.08 + 0.78 * f;
    let p = q * 2. - k * 1.6;
    warp(
        q,
        m,
        0.19 * q.cos() + r * p.sin(),
        0.2 * q.sin() + r * p.cos(),
    )
}

#[cfg(test)]
mod tests;
