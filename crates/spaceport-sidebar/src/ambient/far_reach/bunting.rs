//! Bunting: the signal flags dried on their lines, each flag carrying its
//! assignment in folds and stitching, and a working shift stiffening the wind so
//! the free hems lift and the lines run taut.
//!
//! The lines are added down the gap and the flags along each line, each by its
//! own count: a fuller fleet crowds more flags onto a line, and a line only ever
//! as long as the drop it hangs in has room for, so the flags never overlap into
//! a single band. Every counted agent is one flag, its own folds cut by its own
//! phase, and the free clips at each end show how much line is left.

use crate::ambient::bench::{
    Arc, Bench, SIGN, Slice, arc, count, dot, line, mark, path, plate, sample, seed, status_ink,
    turn,
};
use crate::ambient::draw::{G, Ink, Part};
use core::f64::consts::PI;

/// The most a flag is drawn across, in local units: a line with few flags keeps
/// them flag-sized rather than widening them to the line.
const FLAG: f64 = 155.;
/// The local units the lines are set in from the gap's own edges: the room the
/// clips at each end take.
const INSET: f64 = 9.;
/// The share of a flag the line keeps clear at either end of the run.
const ROOM: f64 = 0.39;
/// The stations down each end of a line a flag is clipped to.
const CLIPS: [f64; 3] = [0.12, 0.24, 0.36];
/// The shares of a flag a fold is drawn at, either side of its middle.
const FOLDS: [f64; 2] = [-0.61, 0.62];
/// The step down a fold stops at: a folded flag is cut short of its hem.
const FOLDED: f64 = 0.79;

pub(super) fn plot(g: &mut G, bench: Bench) {
    let (across, down) = (bench.across(), bench.down());
    let rows = count(
        (1.2 * bench.mark_count() as f64 * down / across).sqrt() + 0.75,
        1,
        16,
    );
    let dy = 2. * down / rows as f64;
    for row in 0..rows {
        let flags_on_line = bench.partition(row, rows);
        // A flag shrinks until its line is full, and the line stops short of the
        // gap's own edges so each drop reads as a run of its own.
        let room = (2. * across - 2. * INSET) / ((flags_on_line.len() as f64).max(1.) + ROOM);
        let drop = Line {
            row,
            y: -down + dy * row as f64 + 6.,
            dy,
            w: FLAG.min(dy * 1.26).min(room),
            across,
        };
        let rope = sample(26, |t, _| {
            (2. * across * t - across, drop.sag(bench.load(), t))
        });
        path(g, bench, &rope, 0.49, 1.1, Ink::Primary);
        // The clips at either end of the line: a stud, the fall of the clip and
        // the spare stations that show the line has room left.
        g.part(Part::Hud, |g| {
            for e in SIGN {
                let x = e * (across - 7.);
                stud(g, bench, (x, drop.y + 2.), 4.);
                line(
                    g,
                    bench,
                    (x, drop.y + 6.),
                    (x, drop.y + dy * 0.67),
                    0.27,
                    1.,
                    Ink::Primary,
                );
                for station in CLIPS {
                    let y = drop.y + station * dy;
                    line(g, bench, (x - 3., y), (x + 3., y), 0.41, 1.16, Ink::Muted);
                }
            }
        });
        flags(g, bench, drop, flags_on_line);
    }
}

/// One line of bunting: which drop it is, where it hangs and the widest flag it
/// has room for.
#[derive(Clone, Copy)]
struct Line {
    /// Which drop down the gap this is, from the first.
    row: usize,
    /// The line's own height at its middle, in local units.
    y: f64,
    /// The distance between one drop and the next.
    dy: f64,
    /// The widest flag this line has room for.
    w: f64,
    /// The gap's half-width, which the line spans.
    across: f64,
}

impl Line {
    /// The line's height `t` along it: it sags less the harder the fleet is
    /// working, as the wind takes it up.
    fn sag(self, load: f64, t: f64) -> f64 {
        self.y + self.dy * (0.22 - 0.13 * load) * (t * PI).sin()
    }
}

/// The flags hung along one line: a plate for each counted agent, its two folds
/// and the bright seam across its head, with the mark at its middle and the
/// clip it hangs from.
fn flags(g: &mut G, bench: Bench, drop: Line, flags_on_line: Slice<'_>) {
    let load = bench.load();
    let q = turn(g);
    let Line {
        row, dy, w, across, ..
    } = drop;
    for j in 0..flags_on_line.len() {
        let status = flags_on_line.get(j);
        let xx = w * (j as f64 + 0.5 - flags_on_line.len() as f64 * 0.5);
        let height = dy * (0.51 + 0.11 * seed(j as i32, row as i32));
        let phase = row as f64 * 1.7 + j as f64 * 1.29;
        // A point of the flag: `z` across it from the hoist at -1 to the free hem
        // at 1, `t` down it from the line to the hem. The free hem trails the
        // leading edge, and a working fleet lifts it.
        let at = |z: f64, t: f64| {
            let x = xx + z * w * 0.41;
            (
                x + w * t * (0.1 + 0.21 * load + 0.12 * bench.sway(q, phase + t * 2. + z, 2)),
                drop.sag(load, 0.5 + x / (2. * across))
                    + t * height * (1. + 0.13 * (q * 2. + z + phase).sin() - 0.25 * load * z),
            )
        };
        // The hem: every third flag is cut with a swallowtail rather than a
        // straight edge.
        let notch = |t: f64| {
            if j % 3 == 0 {
                0.37 * (t * PI).sin()
            } else {
                0.
            }
        };
        let mut flag = vec![at(-1., 0.), at(1., 0.), at(1., 0.5)];
        flag.extend(sample(8, |t, _| at(1. - 2. * t, 1. - notch(t))));
        flag.push(at(-1., 0.5));
        plate(g, bench, &flag, 0.17, 0.56, status_ink(status), 1.22);
        for z in FOLDS {
            let fold = sample(7, |t, _| at(z, t * FOLDED));
            path(g, bench, &fold, 0.31, 0.87, status_ink(status));
        }
        let seam = sample(9, |t, _| at(t * 2. - 1., 0.16));
        path(g, bench, &seam, 0.56, 1.3, status_ink(status));
        mark(
            g,
            bench,
            at(0., 0.47),
            (w * 0.17).min(height * 0.23).min(5.),
            status,
            1.,
        );
        dot(g, bench, at(-0.62, 0.01), 2.9, 0.54, Ink::Muted);
    }
}

/// The ring and stud a line is clipped to at its ends.
fn stud(g: &mut G, bench: Bench, at: (f64, f64), r: f64) {
    arc(g, bench, Arc::ring(at, r).steps(10), 0.54, 1., Ink::Muted);
    dot(g, bench, at, 1.55, 0.6, Ink::Muted);
}

#[cfg(test)]
mod tests;
