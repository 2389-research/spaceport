//! Vector Hive: a wave of activations crosses an addressable hexagonal array,
//! and a second front intersects it and lights the coincidence cells.
//!
//! Every cell sits a fixed step from its neighbours, so the two fronts read as
//! rings crossing the lattice rather than as loose dots. The control moves the
//! second emitter, which slides the collision through the array.

use super::super::{
    draw::{G, Ink, Part, Sweep, arc_points},
    stage::TAU,
};
use core::f32::consts::PI;

/// The rows of cells over and under the middle.
const ROWS: i32 = 8;
/// The cells either side of a row's middle.
const COLUMNS: i32 = 6;
/// The cells past the panel's edge are no cell of the array at all.
const REACH: f32 = 90.;
/// How far a front's ring has to travel to count as an activation.
const TRAVEL: f32 = 0.135;
/// The lamps at the two emitters.
const EMITTERS: [f32; 2] = [-1., 1.];

pub(super) fn plot(g: &mut G) {
    let (q, m) = (g.q, g.m);
    let spacing = 37. + 23. * m;
    let (left, right) = (29. * q.cos(), 34. * q.sin());
    for row in -ROWS..=ROWS {
        for column in -COLUMNS..=COLUMNS {
            let x = (column as f32 + 0.5 * (row % 2) as f32) * 14.5;
            if x.abs() > REACH {
                continue;
            }
            let y = row as f32 * 12.55;
            let near = front((x + spacing).hypot(y + left), q);
            let far = front((x - spacing).hypot(y - right), q);
            let ink = if near > far { Ink::Primary } else { Ink::Muted };
            let cell = arc_points(x, y, 7.34, PI / 6., TAU, 6, 1.);
            let shared = near.max(far);
            g.path(&cell, 0.16 + 0.34 * shared, 0.85, ink);
            g.path(&cell, 0.027 + 0.22 * shared, 0., ink);
            if near + far > 0.28 {
                let inner = arc_points(x, y, 4.6 * (near + far) / 2., PI / 6., TAU, 6, 1.);
                g.path(
                    &inner,
                    0.59,
                    1.06,
                    if near > far { Ink::Muted } else { Ink::Primary },
                );
            }
            g.dot((x, y), 1.2 + 2.6 * near * far, 0.39, ink);
        }
    }
    for side in EMITTERS {
        let y = if side > 0. { right } else { -left };
        let ink = if side > 0. { Ink::Muted } else { Ink::Primary };
        g.arc((side * spacing, y), 14., Sweep::ring(), 0.58, 1.3, ink);
        g.light((side * spacing, y), 8., 0.6, ink);
    }
    g.part(Part::Plate, |g| {
        g.corners((0., 0.), (198., 229.), 10., 0.53, Ink::Primary);
    });
}

/// How strongly a front that has travelled `distance` lights a cell, at `phase`
/// into the loop: a sharp crest once per turn.
fn front(distance: f32, phase: f32) -> f32 {
    (0.5 + 0.5 * (distance * TRAVEL - phase * 2.).cos()).powf(5.)
}

#[cfg(test)]
mod tests;
