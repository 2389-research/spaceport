//! Intercept: a cluster of tracks converges in three dimensions, and drop lines
//! show each contact's altitude above the swept plane.
//!
//! Every contact, orbit and tick is one projection of the same tilted table, so
//! the separation the control sets spreads the tracks over the sweep without
//! moving the table under them.

use super::super::{
    draw::{G, Ink, Part, Sweep},
    stage::{TAU, hash, sample},
};
use core::f32::consts::PI;

/// The hops of the sweep round the table, and the posts standing up off it.
const HOPS: usize = 10;
const POSTS: usize = 16;
/// The orbits on the table, the spokes across it and the ticks round its rim.
const ORBITS: usize = 6;
const SPOKES: usize = 24;
const TICKS: usize = 108;
/// The sectors the sweep's reading is taken over.
const SECTORS: usize = 10;
/// The contacts over the table.
const CONTACTS: i32 = 19;
/// The stations of a contact's altitude trail.
const TRAIL: usize = 35;
/// The table's middle, down the panel in local units.
const TABLE_Y: f32 = 25.;

pub(super) fn plot(g: &mut G) {
    let (q, m) = (g.q, g.m);
    g.part(Part::Plate, hops);
    g.part(Part::Plate, posts);
    // The table's tilt, and the bearing the sweep reads at: both are the loop's.
    let tilt = 0.49 + 0.071 * q.sin();
    let bearing = q + 0.34;
    table(g, tilt, bearing);
    contacts(g, q, m, tilt, bearing);
    g.part(Part::Plate, |g| {
        g.corners((24., -47.), (24., 24.), 6., 0.6, Ink::Muted);
        g.arc((24., -47.), 6., Sweep::ring(), 0.54, 1.2, Ink::Muted);
    });
}

/// A point `a` round the table, `r` out from its middle and `lift` above it:
/// the one projection every part of the study goes through.
fn map(a: f32, r: f32, lift: f32, tilt: f32) -> (f32, f32) {
    (r * a.cos(), TABLE_Y + tilt * r * a.sin() - lift)
}

/// The sweep: ten hops round the table's rim, each a short arc of it.
fn hops(g: &mut G) {
    for j in 0..HOPS {
        let a = j as f32 * TAU / HOPS as f32;
        g.arc(
            (0., TABLE_Y),
            96.,
            Sweep::of(a, 0.51).squashed(0.92),
            0.115,
            0.8,
            Ink::Primary,
        );
    }
}

/// The posts standing up off the rim, one every sixteenth of a turn.
fn posts(g: &mut G) {
    for j in 0..POSTS {
        let phi = j as f32 * TAU / POSTS as f32;
        g.path(
            &[
                (95. * phi.cos(), TABLE_Y + 44. * phi.sin()),
                (95. * phi.cos(), -35. + 44. * phi.sin()),
            ],
            0.11,
            0.72,
            Ink::Primary,
        );
    }
}

/// The table under the contacts: its orbits, the spokes across it, the ticks
/// round its rim and the wedge the sweep reads.
fn table(g: &mut G, tilt: f32, bearing: f32) {
    g.part(Part::Plate, |g| {
        for i in 1..=ORBITS {
            g.arc(
                (0., TABLE_Y),
                16. * i as f32,
                Sweep::ring().squashed(tilt),
                if i % 3 != 0 { 0.23 } else { 0.48 },
                0.93,
                Ink::Primary,
            );
        }
        for i in 0..SPOKES {
            let a = i as f32 * TAU / SPOKES as f32;
            g.path(
                &[map(a, 5., 0., tilt), map(a, 99., 0., tilt)],
                if i % 3 != 0 { 0.16 } else { 0.39 },
                0.82,
                Ink::Primary,
            );
        }
        for j in 0..TICKS {
            let a = j as f32 * TAU / TICKS as f32;
            let reach = if j % 9 != 0 { 103. } else { 108. };
            g.path(
                &[map(a, 100., 0., tilt), map(a, reach, 0., tilt)],
                if j % 9 != 0 { 0.27 } else { 0.56 },
                1.1,
                Ink::Primary,
            );
        }
    });
    // The sweep's own reading: a wedge of sectors under the bearing, and the
    // beam that takes it.
    g.part(Part::Hud, |g| {
        for i in 0..SECTORS {
            let p = bearing - i as f32 * 0.034;
            g.path(
                &[
                    map(p, 0., 0., tilt),
                    map(p, 98., 0., tilt),
                    map(p - 0.035, 98., 0., tilt),
                ],
                0.22 * (1. - i as f32 / SECTORS as f32),
                0.,
                Ink::Primary,
            );
        }
        g.ray(
            &[map(bearing, 0., 0., tilt), map(bearing, 100., 0., tilt)],
            0.58,
            1.08,
            Ink::Primary,
        );
    });
}

/// The contacts: each one's altitude line down to its foot on the table, the
/// ring the foot sits in, the mark it is read by and the trails two of them
/// leave over the panel.
fn contacts(g: &mut G, q: f32, m: f32, tilt: f32, bearing: f32) {
    for j in 0..CONTACTS {
        let a = hash(j, 19) * TAU + 0.21 * (q + j as f32).sin();
        let r = (25. + hash(j, 66) * 61.) * (0.94 + 0.18 * m);
        let lift = 12. + hash(j, 28) * 66. + 8. * (q * 2. + j as f32).cos();
        let at = map(a, r, lift, tilt);
        let foot = map(a, r, 0., tilt);
        // How near the sweep's bearing the contact stands.
        let hot = 0.5 + 0.5 * (a - bearing).cos();
        let ink = if j % 4 != 0 { Ink::Primary } else { Ink::Muted };
        g.path(&[at, foot], 0.28 + 0.22 * hot, 0.74, ink);
        g.arc(
            foot,
            3.6,
            Sweep::ring().squashed(tilt),
            0.51,
            0.83,
            Ink::Primary,
        );
        g.path(
            &[
                (at.0 - 2.8, at.1 + 2.),
                (at.0, at.1 - 3.),
                (at.0 + 2.8, at.1 + 2.),
                (at.0 - 2.8, at.1 + 2.),
            ],
            0.58,
            1.14,
            ink,
        );
        if j % 4 == 0 {
            g.light(at, 6., 0.56, Ink::Muted);
        }
        if j == 0 || j == 8 {
            trail(g, q, j, at);
        }
    }
}

/// The line a contact's track is followed out over the panel by, with the lamp
/// that reads where it has got to.
fn trail(g: &mut G, q: f32, j: i32, at: (f32, f32)) {
    let beyond: Vec<(f32, f32)> = sample(TRAIL, |f, _| {
        (
            (1. - f) * at.0 + f * 24.,
            at.1 * (1. - f) - f * 47. - 34. * (f * PI).sin(),
        )
    });
    g.path(&beyond, 0.51, 1.1, Ink::Muted);
    let read = (TRAIL as f32 * (0.5 + 0.5 * (q + j as f32).sin())).round() as usize;
    g.light(beyond[read], 6., 0.54, Ink::Muted);
}

#[cfg(test)]
mod tests;
