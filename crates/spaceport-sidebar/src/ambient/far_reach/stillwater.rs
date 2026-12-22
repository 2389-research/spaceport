//! Stillwater: the cistern skimmed by reed lamps, each agent floating one, with
//! the work laying raindrop rings, wakes and eddies between the lily pads and a
//! pair of bars marking each blocked lamp.
//!
//! The pads are scattered over the gap by a fixed salt, so every launch lays the
//! same field, and the lamps are spread in two dimensions by the lattice the
//! gap's shape divides into: a wider gap buys columns and a taller one rows,
//! with each lamp's rings scaled to the distance between its neighbours rather
//! than to the panel.

use super::support::grid;
use crate::ambient::bench::{
    Arc, Bench, TURN, arc, arc_points, count, light, line, mark, plate, polygon, seed, status_ink,
    turn,
};
use crate::ambient::draw::{G, Ink};

/// The base radius of a pad, in local units, before its own scatter is added.
const PAD: f64 = 9.;
/// The most a pad's radius grows by its own scatter.
const PAD_SCATTER: f64 = 22.;
/// The ribs a pad is drawn with, out from its middle.
const RIBS: usize = 7;
/// The rings a working lamp lays: three wavefronts a third of a turn apart.
const FRONTS: usize = 3;
/// How flat a ring is drawn: the cistern seen from a little above, never
/// edge-on.
const FLAT: f64 = 0.58;
/// The most a lamp's float is drawn across: a lamp keeps its eye when the
/// lattice is tight, and stops growing when the lattice is loose.
const LAMP: f64 = 13.;
/// The steps a ring is cut into.
const RING_STEPS: usize = 21;

pub(super) fn plot(g: &mut G, bench: Bench) {
    let (across, down, q) = (bench.across(), bench.down(), turn(g));
    let load = bench.load();
    let pads = count(across * down / 3950. + 5., 7, 35);
    for j in 0..pads {
        let x = (seed(j as i32, 3) * 2. - 1.) * across;
        let y = (seed(j as i32, 19) * 2. - 1.) * down;
        let r = PAD + PAD_SCATTER * seed(j as i32, 9);
        let angle = j as f64 * 2. + 0.25 * bench.sway(q, j as f64, 2);
        // A pad is a leaf, not a disc: the arc of its rim closes through its own
        // middle, so the wedge it is cut from reads.
        let mut leaf = arc_points((x, y), r, angle, TURN - 0.52, 0.65, 22);
        leaf.push((x, y));
        plate(g, bench, &leaf, 0.091, 0.32, Ink::Primary, 0.91);
        for k in 0..RIBS {
            let tilt = angle + 0.71 * k as f64;
            line(
                g,
                bench,
                (x, y),
                (x + 0.85 * r * tilt.cos(), y + 0.85 * r * tilt.sin() * 0.65),
                0.22,
                0.85,
                Ink::Primary,
            );
        }
    }
    for cell in grid(bench, bench.mark_count()) {
        let r = LAMP.min(0.28 * cell.dx).min(0.31 * cell.dy);
        // A lamp holds its station and its rings travel; only a small drift of
        // the surface moves it.
        let u = cell.x + 11f64.min(cell.dx * 0.19) * bench.sway(q, 1.39 * cell.j as f64, 2);
        let v = cell.y + 5. * (q + cell.j as f64).sin();
        for i in 0..FRONTS {
            let a = q * 2. + cell.j as f64 * 0.46 + i as f64 * TURN / 3.;
            let t = 0.5 + 0.5 * a.sin();
            let bright = (0.21 + 0.25 * load) * (3. * a.cos()).clamp(0., 1.);
            arc(
                g,
                bench,
                Arc::ring((u, v), r * (1.22 + 2.52 * t))
                    .squashed(FLAT)
                    .steps(RING_STEPS),
                bright,
                1.,
                Ink::Muted,
            );
        }
        // The lamp's float: a hexagon laid flat on the water, so it reads as
        // floating rather than standing in the cistern.
        let float = polygon((u, v), r, 6, 0.)
            .into_iter()
            .map(|(x, y)| (x, v + 0.62 * (y - v)))
            .collect::<Vec<_>>();
        plate(g, bench, &float, 0.19, 0.56, status_ink(cell.slot), 1.22);
        // The reed: the stem the lamp burns on, leaning on its own sway.
        line(
            g,
            bench,
            (u, v),
            (u - 3. * bench.sway(q, cell.j as f64, 3), v - r),
            0.59,
            1.46,
            Ink::Muted,
        );
        light(g, bench, (u, v - r), 4.6, 0.56, status_ink(cell.slot));
        mark(g, bench, (u, v), r * 0.41, cell.slot, 1.);
    }
}

#[cfg(test)]
mod tests;
