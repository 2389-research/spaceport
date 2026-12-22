//! Seine: a diamond net hauled between two winches, every counted agent a catch
//! held in its mesh.
//!
//! The net is one continuous surface: courses down the gap and bars across them,
//! its mouth weighted with floats and its belly drawn in as the fleet hauls.
//! Every agent is a catch in its own cell — a net cannot repeat one to fill an
//! empty one — and a full shift sends the bubbles up off its belly.

use crate::ambient::bench::{
    Arc, Bench, SIGN, TURN, arc, count, dot, line, mark, path, plate, polygon, sample, seed,
    status_ink, turn,
};
use crate::ambient::draw::{G, Ink};
use core::f64::consts::PI;

/// The bars across the net, fewest and most, whatever the gap's width.
const BARS: [usize; 2] = [10, 35];
/// The courses down it, fewest and most, whatever its height.
const COURSES: [usize; 2] = [9, 38];
/// The bubbles a hauled net sends up.
const BUBBLES: i32 = 42;

pub(super) fn plot(g: &mut G, bench: Bench) {
    let net = Net {
        across: bench.across(),
        down: bench.down(),
        q: turn(g),
        load: bench.load(),
    };
    let bars = count(net.across / 11., BARS[0], BARS[1]);
    let courses = count(net.down / 12., COURSES[0], COURSES[1]);
    mesh(g, bench, net, courses, bars);
    catch(g, bench, net, bench.mark_count());
    bubbles(g, bench, net);
}

/// The net as the fleet stretches it: the gap it fills, and the loop's angle and
/// load its slack is drawn on.
#[derive(Clone, Copy)]
struct Net {
    across: f64,
    down: f64,
    q: f64,
    load: f64,
}

impl Net {
    /// The point `u` of the way along the mouth from one winch to the other and
    /// `t` of the way down the net. The belly draws inward the harder the fleet
    /// hauls, and the slack swings on its own slow phase.
    fn at(self, bench: Bench, u: f64, t: f64) -> (f64, f64) {
        let bend = 0.56 + 0.31 * (t * PI * 0.85).cos() + 0.09 * bench.sway(self.q, t * 3., 2);
        (
            self.across * ((u * 2. - 1.) * bend + 0.096 * t * (self.q + t * 2.).sin()),
            self.down
                * (-0.78
                    + 1.45 * t
                    + 0.22 * (u * PI).sin() * (1. - 0.58 * self.load)
                    + 0.04 * (u * TURN + 2. * self.q).sin() * t),
        )
    }
}

/// The net itself: its courses down the gap, its bars across them, the floats
/// weighting its mouth, and the two winches it is hauled on.
fn mesh(g: &mut G, bench: Bench, net: Net, courses: usize, bars: usize) {
    // The mouth is drawn heavier than the courses below it.
    for k in 0..=courses {
        let course = sample(bars, |t, _| net.at(bench, t, k as f64 / courses as f64));
        path(
            g,
            bench,
            &course,
            if k > 0 { 0.24 } else { 0.6 },
            if k > 0 { 0.98 } else { 1.84 },
            Ink::Primary,
        );
    }
    // The bars of the mesh, hanging half a cell off course, every fifth one in
    // the muted ink.
    for k in 0..=bars {
        let bar = sample(courses, |t, j| {
            net.at(
                bench,
                (k as f64 + if j % 2 != 0 { 0.36 } else { 0. }) / bars as f64,
                t,
            )
        });
        path(
            g,
            bench,
            &bar,
            0.37,
            0.96,
            if k % 5 != 0 { Ink::Primary } else { Ink::Muted },
        );
    }
    for j in 0..bars {
        dot(
            g,
            bench,
            net.at(bench, (j as f64 + 0.5) / bars as f64, 0.),
            4.9,
            0.58,
            Ink::Muted,
        );
    }
    // The two winches: each its drum, its collar and the cable it hauls.
    for s in SIGN {
        let edge = if s < 0. { 0. } else { 1. };
        let p = net.at(bench, edge, 0.);
        arc(g, bench, Arc::ring(p, 11.), 0.56, 1.84, Ink::Muted);
        arc(g, bench, Arc::ring(p, 7.), 0.53, 1.12, Ink::Primary);
        let crank = net.q * 2. * s;
        line(
            g,
            bench,
            p,
            (p.0 + 9. * crank.cos(), p.1 + 9. * crank.sin()),
            0.56,
            1.3,
            Ink::Primary,
        );
        path(
            g,
            bench,
            &sample(courses, |t, _| net.at(bench, edge, t)),
            0.6,
            1.47,
            Ink::Primary,
        );
    }
}

/// Every counted agent a catch in the net's own mesh: a five-sided body in the
/// ink the rows draw its state in, with the fleet's mark over it.
fn catch(g: &mut G, bench: Bench, net: Net, marks: usize) {
    // An empty net has no catch in it, and no lattice to divide by.
    if marks == 0 {
        return;
    }
    let cols = count(
        (marks as f64 * net.across / net.down).sqrt() + 0.7,
        1,
        marks,
    );
    let rows = marks.div_ceil(cols);
    for j in 0..marks {
        let Some(status) = bench.slot(j) else {
            continue;
        };
        let u = (j % cols) as f64 + 0.5;
        let t = (j / cols) as f64 + 0.5;
        let (x, y) = net.at(bench, u / cols as f64, 0.12 + 0.81 * t / rows as f64);
        plate(
            g,
            bench,
            &polygon((x, y), 6.4, 5, j as f64),
            0.2,
            0.54,
            status_ink(status),
            1.22,
        );
        mark(g, bench, (x, y), 3.1, status, 1.);
    }
}

/// The bubbles the haul loosens: one for each phase of the loop, brighter the
/// harder the fleet is working, rising through the net's own water.
fn bubbles(g: &mut G, bench: Bench, net: Net) {
    for j in 0..BUBBLES {
        let a = j as f64 * 1.37 + 2. * net.q;
        let at = (net.across * (seed(j, 1) * 2. - 1.), -net.down * a.sin());
        arc(
            g,
            bench,
            Arc::ring(at, 1. + seed(j, 2) * 3.).steps(10),
            0.48 * net.load * (3. * a.cos()).clamp(0., 1.),
            0.89,
            Ink::Muted,
        );
    }
}

#[cfg(test)]
mod tests;
