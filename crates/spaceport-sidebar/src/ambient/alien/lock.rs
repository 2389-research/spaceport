//! Phase Lock: three segmented rotors hunt for the same bearing, and when they
//! align an iris closes around the central seal.
//!
//! Each rotor bank carries its own phase, so the offsets drift apart and come
//! back together once a turn; the iris follows that agreement, and the
//! mechanical event reads before the aperture narrows.

use super::super::{
    draw::{G, Ink, Part, Sweep, polar},
    stage::TAU,
};
use core::f32::consts::PI;

/// The spokes from the hub out to the bezel.
const SPOKES: usize = 16;
/// The bezel's tick marks: every fifth one is long and bright.
const TICKS: usize = 120;
/// The rotor banks, and the segments each one carries.
const ROTORS: usize = 3;
const SEGMENTS: usize = 8;
/// The spines laid between each segment's arcs.
const SPINES: usize = 6;
/// The iris blades around the aperture.
const BLADES: usize = 12;
/// The crosses on the outer ring, one at each quarter turn.
const CROSSES: usize = 4;

pub(super) fn plot(g: &mut G) {
    let (q, m) = (g.q, g.m);
    let grip = grip(q);
    g.part(Part::Plate, spokes);
    g.part(Part::Plate, bezel);
    rotors(g, q, m, grip);
    iris(g, q, grip);
}

/// How far the rotors have settled onto one bearing: 0 apart, and 1 when they
/// are aligned and holding the iris shut.
fn grip(q: f32) -> f32 {
    (0.5 + 0.5 * (q + 0.51).cos()).powf(4.)
}

/// The spoked hub the rotors turn over.
fn spokes(g: &mut G) {
    for j in 0..SPOKES {
        let p = j as f32 * TAU / SPOKES as f32;
        g.path(
            &[polar(0., 0., 28., p), polar(0., 0., 100., p)],
            0.107,
            0.8,
            Ink::Primary,
        );
    }
}

/// The bezel's tick marks, every fifth of them long and bright.
fn bezel(g: &mut G) {
    for i in 0..TICKS {
        let p = TAU * i as f32 / TICKS as f32;
        let major = i % 5 == 0;
        g.path(
            &[
                polar(0., 0., if major { 94. } else { 98. }, p),
                polar(0., 0., 101., p),
            ],
            if major { 0.54 } else { 0.31 },
            if major { 1.35 } else { 0.82 },
            Ink::Primary,
        );
    }
}

/// The rotor banks: each one's segments, the spines between them, the glyph
/// under every first segment, and the lamp on the bank's own bearing.
fn rotors(g: &mut G, q: f32, m: f32, grip: f32) {
    let bearing = -PI / 2. + m * 1.4;
    for j in 0..ROTORS {
        let ring = j as f32;
        let a = bearing
            + (1. - grip) * (1.6 * (q * (ring + 1.) + ring * 2.).sin() + 0.6 * ring)
            + m * (ring - 1.);
        let r = 89. - ring * 17.;
        for b in 0..SEGMENTS {
            let p = a + b as f32 * TAU / SEGMENTS as f32;
            g.arc(
                (0., 0.),
                r,
                Sweep::of(p + 0.045, 0.685),
                if b % 3 != 0 { 0.32 } else { 0.56 },
                if j == 1 { 4. } else { 2.1 },
                if b == 0 { Ink::Muted } else { Ink::Primary },
            );
            for n in 0..SPINES {
                g.arc(
                    (0., 0.),
                    r - 4.5,
                    Sweep::of(p + 0.058 + n as f32 * 0.113, 0.078),
                    if (n + b) % 3 != 0 { 0.23 } else { 0.59 },
                    2.,
                    Ink::Primary,
                );
            }
            if j != 1 {
                let at = polar(0., 0., r - 10., p + 0.38);
                let ink = if b == 0 { Ink::Muted } else { Ink::Primary };
                g.part(Part::Hud, |g| {
                    g.rune(
                        at,
                        3.4,
                        (b * 3) as i32 + j as i32,
                        0.56,
                        ink,
                        p + PI / 2. + 0.38,
                    );
                });
            }
        }
        // The wedge each bank carries at its bearing, and the lamp inside it.
        let p = a + 0.384;
        g.path(
            &[
                polar(0., 0., r + 7., p - 0.073),
                polar(0., 0., r + 7., p + 0.073),
                polar(0., 0., r - 0.1, p),
            ],
            0.25,
            0.,
            Ink::Muted,
        );
        g.light(polar(0., 0., r, p), 9., 0.6, Ink::Muted);
    }
}

/// The iris: blades that fold in as the rotors come onto one bearing, the ring
/// they close around, and the crosses at each quarter turn outside it.
fn iris(g: &mut G, q: f32, grip: f32) {
    let aperture = 19. + 11. * (1. - grip);
    for i in 0..BLADES {
        let p = i as f32 * TAU / BLADES as f32 + 0.09 * q.sin();
        let blade = [
            polar(0., 0., 44., p),
            polar(0., 0., aperture, p + 0.74),
            polar(0., 0., aperture, p + 1.18),
            polar(0., 0., 41., p + 0.42),
        ];
        g.path(&blade, 0.09 + 0.07 * grip, 0., Ink::Primary);
        g.path(&blade[..3], 0.48, 1.12, Ink::Primary);
    }
    g.arc(
        (0., 0.),
        aperture - 0.4,
        Sweep::ring(),
        0.59,
        1.75,
        Ink::Primary,
    );
    g.part(Part::Hud, |g| {
        g.rune((0., 0.), 13., 5, 0.59, Ink::Muted, 0.12 * q.sin());
    });
    g.part(Part::Plate, |g| {
        for j in 0..CROSSES {
            let at = polar(0., 0., 102., j as f32 * PI / 2.);
            g.cross(at, 4., 0.56, Ink::Muted);
        }
    });
    g.light((0., 0.), 27., 0.25 + 0.34 * grip, Ink::Primary);
}

#[cfg(test)]
mod tests;
