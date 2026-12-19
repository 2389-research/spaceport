//! Rosetta: a vertical writing system resolves into one large, shifting
//! ideograph, and the keys around it show fragments of its construction.
//!
//! The address columns drift on the loop's clock while the seal holds the
//! middle, so the glyphs round it read as the parts the mark is built from; the
//! cipher key sets the seal's width and which glyphs the columns carry.

use super::super::{
    draw::{G, Ink, Part, Sweep},
    stage::clamp,
};
use core::f32::consts::PI;

/// The address columns either side of the seal, and the glyphs down each.
const COLUMNS: i32 = 4;
const GLYPHS: i32 = 19;
/// The rules down the panel either side of the seal, and the studs on each.
const RAILS: [f32; 2] = [-1., 1.];
const STUDS: i32 = 11;
/// The cipher keys the control picks between: eleven, the middle one at rest.
const KEYS: f32 = 5.;
/// The seal's half-width at rest, and what the key adds to it.
const SEAL_WIDTH: f32 = 36.;
const SEAL_SPREAD: f32 = 6.;

/// The seal's chain, each hinge as a share of the seal's width and its own
/// height: out to one flank, back through the middle, then down and round the
/// other side to where it started.
const CHAIN: [[f32; 2]; 11] = [
    [0., -60.],
    [1., -38.],
    [0., -18.],
    [-1., -38.],
    [0., -60.],
    [0., 50.],
    [1., 26.],
    [1., -9.],
    [-1., 34.],
    [-1., 5.],
    [0., -18.],
];

pub(super) fn plot(g: &mut G) {
    let (q, m) = (g.q, g.m);
    let key = key(m);
    g.part(Part::Hud, |g| columns(g, q, key));
    g.part(Part::Plate, |g| {
        g.corners((0., 0.), (115., 150.), 12., 0.58, Ink::Primary);
    });
    g.part(Part::Plate, rails);
    seal(g, q, m);
    crossing(g, q, key);
}

/// The cipher key the control selects: the middle key at the control's rest.
fn key(m: f32) -> i32 {
    (KEYS * (m + 1.)).floor() as i32
}

/// The machine alphabet: every address column's glyphs drift on the loop's
/// clock, fading in outside the frame the seal sits in.
fn columns(g: &mut G, q: f32, key: i32) {
    for j in -COLUMNS..=COLUMNS {
        for n in 0..GLYPHS {
            let y = -126. + 14. * n as f32 + 5. * (q + j as f32 * 0.72).sin();
            let x = 21. * j as f32;
            // How far this address stands outside the seal's frame: the middle
            // of the panel keeps its glyphs to the figure.
            let f = clamp(((y.abs() / 1.26).max(x.abs()) - 48.) / 23.);
            if f <= 0. {
                continue;
            }
            let a = 0.48 * f * (0.68 + 0.32 * (q * 2. + j as f32 + n as f32 * 0.7).sin());
            g.rune(
                (x, y),
                4.8 + 1.2 * (n as f32).cos(),
                n * 7 + key + j * 11,
                a,
                if j % 3 == 0 { Ink::Muted } else { Ink::Primary },
                0.,
            );
        }
    }
}

/// The rules either side of the seal, each carrying its studs: the scales the
/// mark is measured against.
fn rails(g: &mut G) {
    for side in RAILS {
        g.line(
            (65. * side, -103.),
            (65. * side, 101.),
            0.33,
            0.9,
            Ink::Primary,
        );
        for k in 0..STUDS {
            g.rect(
                (63. * side - 1., 80. - k as f32 * 16.),
                (3., 5.),
                0.51,
                Ink::Muted,
            );
        }
    }
}

/// The seal itself: its chain of returns, the two arcs hinged off it, and the
/// shadow the chain casts under itself.
fn seal(g: &mut G, q: f32, m: f32) {
    let chain = chain(q, m);
    g.ray(&chain, 0.59, 2.9, Ink::Primary);
    let shadow: Vec<(f32, f32)> = chain.iter().map(|(x, y)| (x + 4., y + 1.)).collect();
    g.path(&shadow, 0.32, 1., Ink::Primary);
    for start in [-PI * 0.5, PI * 0.5] {
        g.arc(
            (0., 0.),
            48.,
            Sweep::of(start + q, 1.6).squashed(1.28),
            0.54,
            1.18,
            Ink::Muted,
        );
    }
}

/// The weight the mark rides, the lamp over it, and the two glyphs that name
/// the cipher key.
fn crossing(g: &mut G, q: f32, key: i32) {
    let y = 57. * (2. * q).sin();
    g.line((-55., y), (55., y), 0.44, 1.15, Ink::Muted);
    g.light((0., y), 10., 0.6, Ink::Muted);
    g.part(Part::Hud, |g| {
        for (side, id) in [(-1., key + 6), (1., key + 2)] {
            g.rune((side * 25., 53.), 6., id, 0.58, Ink::Muted, 0.);
        }
    });
}

/// The seal's chain on the loop's clock: each hinge sways by the share of the
/// key's width it stands at.
fn chain(q: f32, m: f32) -> Vec<(f32, f32)> {
    let width = SEAL_WIDTH + SEAL_SPREAD * m;
    CHAIN
        .iter()
        .enumerate()
        .map(|(i, [x, y])| {
            let i = i as f32;
            (
                x * width * (0.85 + 0.15 * (q + i).cos()),
                y + 4. * (q + i * 3.).sin(),
            )
        })
        .collect()
}

#[cfg(test)]
mod tests;
