//! Splice: two linked molecular rails wind round a common axis while a reader
//! advances along their rungs. A rung joins the two sites at the same height,
//! so tightening the twist slides each pair past the other and the reader
//! lights the pair it has reached.
//!
//! Both rails are the same function of height and side, so a rung cannot drift
//! from the sites it joins.

use super::super::{
    draw::{G, Ink, Part},
    stage::{hash, pulse, sample},
};

/// The rungs each side of the molecule's middle, and the height between them.
const RUNGS: i32 = 25;
const RUNG_STEP: f32 = 5.2;
/// The samples along one rail, and the coats laid beside it: the first coat is
/// the rail itself and the rest are faint shadows of it.
const RAIL_STEPS: usize = 115;
const COATS: usize = 5;
/// The reader's gates out at either side of the rails.
const GATES: f32 = 80.;
/// Where the reader's band sits when the loop opens.
const READER_PHASE: f32 = 0.34;

pub(super) fn plot(g: &mut G) {
    let (q, m) = (g.q, g.m);
    // The reader is the height its rung has reached; the twist is the pitch the
    // rails wind at, which the control tightens.
    let reader = 124. * (q - READER_PHASE).sin();
    rails(g, q, m);
    rungs(g, q, m, reader);
    g.part(Part::Plate, |g| {
        g.corners((0., reader), (145., 29.), 8., 0.58, Ink::Muted);
    });
    for side in [-1., 1.] {
        g.light(strand(reader, side, 1., q, m), 8., 0.53, Ink::Muted);
    }
}

/// One rail `side` (-1 or 1) at height `y`, wound `reach` times its half-width
/// round the shared axis. The twist is the pitch its angle gains per unit of
/// height, and the sway is the whole molecule leaning with the loop.
fn strand(y: f32, side: f32, reach: f32, q: f32, m: f32) -> (f32, f32) {
    let angle = y * (0.046 + 0.012 * m) + q;
    (
        side * 49. * angle.cos() * reach + 8. * (y * 0.018 + q).sin(),
        y + side * 7. * angle.sin(),
    )
}

/// The rails: each side's own line, then the faint coats drawn beside it, so
/// the molecule reads as a braid rather than a pair of wires.
fn rails(g: &mut G, q: f32, m: f32) {
    for side in [-1., 1.] {
        let ink = if side > 0. { Ink::Muted } else { Ink::Primary };
        for coat in 0..COATS {
            let reach = 1. + coat as f32 * 0.041;
            let rail = sample(RAIL_STEPS, |f, _| {
                strand(270. * f - 135., side, reach, q, m)
            });
            let (a, width) = if coat == 0 { (0.59, 1.9) } else { (0.25, 0.82) };
            g.path(&rail, a, width, ink);
        }
    }
}

/// The rungs: a bar from each rail to the axis and on to the other rail, a stud
/// on each site and a gate out at either side. The rung nearest the reader is
/// the lit one.
fn rungs(g: &mut G, q: f32, m: f32, reader: f32) {
    for i in -RUNGS..=RUNGS {
        let y = RUNG_STEP * i as f32;
        let lit = pulse((reader - y) / 15.);
        let (a, b) = (strand(y, -1., 1., q, m), strand(y, 1., 1., q, m));
        let middle = ((a.0 + b.0) * 0.5, y);
        let ink = if i % 3 == 0 { Ink::Muted } else { Ink::Primary };
        g.path(&[a, middle], 0.25 + lit * 0.34, 1.71, Ink::Primary);
        g.path(&[middle, b], 0.25 + lit * 0.34, 1.71, Ink::Muted);
        for site in [a, b] {
            g.dot(site, 2.5 + lit * 2., 0.54, ink);
        }
        for side in [-1., 1.] {
            let gate = (side * GATES - 4., y);
            g.part(Part::Hud, |g| {
                g.rect(gate, (3. + 8. * hash(i, 41), 2.3), 0.22 + 0.36 * lit, ink);
            });
        }
    }
}

#[cfg(test)]
mod tests;
