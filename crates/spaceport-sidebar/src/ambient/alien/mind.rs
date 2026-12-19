//! Mind Map: a bifurcating neural circuit traces a signal through two lobes,
//! and the illuminated path splits and returns to the spine.
//!
//! Each branch is drawn from its parent's tip through one projection, so an
//! impulse travels out from the spine and back once a loop, and the control's
//! recruitment only makes the outer branches brighter: no branch moves when it
//! does, which keeps the circuit the same circuit at any setting.

use super::super::{
    draw::{G, Ink, Part},
    stage::{TAU, hash, sample},
};
use core::f32::consts::PI;

/// The stems each lobe hangs off the spine, and the forks each stem makes.
const STEMS: i32 = 7;
const DEPTH: u32 = 4;
/// The stations a branch is sampled at between its two ends.
const STATIONS: usize = 6;
/// The streamlines strung down each lobe, and the stations along one.
const STRANDS: usize = 10;
const STRAND_STATIONS: usize = 61;
/// The cells of the spine the lobes hang from.
const SEGMENTS: i32 = 29;

pub(super) fn plot(g: &mut G) {
    for side in [-1f32, 1.] {
        let fork = Fork {
            side,
            q: g.q,
            m: g.m,
        };
        stems(g, &fork);
        strands(g, side, g.q);
    }
    spine(g, g.q);
    g.part(Part::Plate, |g| {
        g.corners((0., 0.), (184., 266.), 12., 0.41, Ink::Primary);
    });
}

/// One lobe's fan: the side it grows out to and the impulse every fork in it
/// shares.
struct Fork {
    side: f32,
    q: f32,
    m: f32,
}

impl Fork {
    /// A branch from `at`, and the two forks it makes unless it is a leaf.
    fn branch(&self, g: &mut G, at: (f32, f32), branch: Branch) {
        let Branch {
            angle,
            reach,
            depth,
            seed,
            distance,
        } = branch;
        let z = angle + 0.095 * (self.q + seed as f32).sin();
        let tip = (at.0 + self.side * reach * z.cos(), at.1 + reach * z.sin());
        let along = distance + reach;
        let stalk: Vec<(f32, f32)> = sample(STATIONS, |f, _| {
            (
                at.0 + (tip.0 - at.0) * f + self.side * 1.42 * (f * PI * 2.).sin(),
                at.1 + (tip.1 - at.1) * f + 2. * (f * PI).sin(),
            )
        });
        let travel = TAU * (along / 173. - g.t * 2. - 0.36 + 0.055 * hash(seed, 66));
        let signal = (0.5 + 0.5 * travel.cos()).powf(8.);
        let power = 0.75 + 0.2 * self.m + 0.22 * hash(seed, 3);
        g.path(
            &stalk,
            (0.31 + 0.28 * signal) * power,
            0.64 + 0.23 * depth as f32,
            if seed % 7 == 0 {
                Ink::Muted
            } else {
                Ink::Primary
            },
        );
        g.dot(tip, 1.1 + signal * 2.1, 0.31 + 0.28 * signal, Ink::Primary);
        if seed % 7 == 1 {
            g.light(tip, 2.4 + 5. * signal, 0.32 + 0.25 * signal, Ink::Muted);
        }
        if depth == 0 {
            return;
        }
        // The fork's own seed sets both turns and both reaches, so the pair
        // never rewrites the impulse's path: it only splits it.
        for (turn, reach, seed) in [
            (0.23 + 0.54 * hash(seed, 3), reach * 0.74, seed * 2),
            (-0.31 - 0.51 * hash(seed, 8), reach * 0.72, seed * 2 + 1),
        ] {
            self.branch(
                g,
                tip,
                Branch {
                    angle: z + turn,
                    reach,
                    depth: depth - 1,
                    seed,
                    distance: along,
                },
            );
        }
    }
}

/// One fork of the circuit: where it runs from its parent's tip, how far, and
/// how far the impulse has already come when it starts.
struct Branch {
    angle: f32,
    reach: f32,
    depth: u32,
    seed: i32,
    distance: f32,
}

/// The stems each lobe hangs off the spine, with the lamp on the spine beside
/// each one: the fan's own source.
fn stems(g: &mut G, fork: &Fork) {
    for i in 0..STEMS {
        let across = i as f32 - 3.;
        let y = across * 27.;
        fork.branch(
            g,
            (5., y),
            Branch {
                angle: across * 0.29,
                reach: 25. + 6. * across.cos(),
                depth: DEPTH,
                seed: i + 8,
                distance: 8. * i as f32,
            },
        );
        g.light((fork.side * 5., y), 4.2, 0.54, Ink::Primary);
    }
}

/// The streamlines strung down each lobe. The first is the lobe's own edge and
/// the rest hang inside it, so the fan reads as a bundle rather than a sheet.
fn strands(g: &mut G, side: f32, q: f32) {
    for j in 0..STRANDS {
        let strand: Vec<(f32, f32)> = sample(STRAND_STATIONS, |f, _| {
            (
                side * (4.
                    + (75. + 8. * (5. * PI * f).cos())
                        * (PI * f).sin().max(0.).powf(0.64)
                        * (1. - j as f32 * 0.026)
                    + 1.8 * (64. * f + j as f32 + q).sin()),
                -136. + 268. * f,
            )
        });
        g.path(
            &strand,
            if j == 0 { 0.43 } else { 0.13 },
            0.78,
            if j % 5 == 0 { Ink::Muted } else { Ink::Primary },
        );
    }
}

/// The spine both lobes hang from: a column of cells whose brightness runs down
/// it on the loop's clock.
fn spine(g: &mut G, q: f32) {
    for i in 0..SEGMENTS {
        let l = (0.5 + 0.5 * (0.4 * i as f32 + q * 2.).cos()).powf(3.);
        g.rect(
            (-2.1, -112. + i as f32 * 8.),
            (4.2, 3.),
            0.22 + 0.37 * l,
            Ink::Muted,
        );
    }
}

#[cfg(test)]
mod tests;
