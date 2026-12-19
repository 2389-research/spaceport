//! Ward: a key blank in a control track, with a gauge station either side of it
//! and a cutter following each tooth.
//!
//! The blank runs down the gap's long axis from a round bow, and its cut edge is
//! built as it goes: each station steps in to the tooth's root and back out to
//! the shoulder, so the outline is one closed path rather than a set of notches.
//! A cutter's throw is the fleet's — a working station pushes its cutter into the
//! metal, a blocked one parks it clear of the blade — and the whole bank follows
//! the reveal, biting in and separating a second bright edge from the blank.
//!
//! The scale along the bottom edge is the roster's own: one mark per counted
//! agent, blocked first, in the ink its row draws its dot in.

use super::{
    bench::{
        self, Arc, Bench, SIGN, Stock, TURN, count, dot, fill, line, path, plate, polar, seed, turn,
    },
    support::{register, story},
};
use crate::ambient::draw::{G, Ink};
use spaceport_client::protocol::AgentStatus;

/// The stations a blank's cut edge is divided into, fewest and most, whatever the
/// gap's long axis holds.
const STATIONS: (usize, usize) = (7, 52);
/// The rungs of each station's gauge, drawn across the cutter's track.
const RUNGS: usize = 5;
/// The sparks a working station throws off as the reveal opens.
const SPARKS: usize = 4;
/// The spokes of the blank's bow.
const SPOKES: usize = 15;

pub(super) fn plot(g: &mut G, bench: Bench) {
    let story = story(g, bench);
    let stock = Stock::of(bench);
    let Stock { len, wide, .. } = stock;
    let q = turn(g);
    let e = story.e;
    let r = (0.36 * wide).min(len * 0.26);
    let base = -len + r * 2.;
    let end = 0.94 * len;
    let n = count((end - base) / 20., STATIONS.0, STATIONS.1);
    let step = (end - base) / n as f64;
    // The bow: four rings, the widest carrying the blank's own outline, and the
    // spokes that turn it.
    let bow = stock.at(0., -len + r);
    for i in [1., 0.89, 0.51, 0.43] {
        bench::arc(
            g,
            bench,
            Arc::ring(bow, r * i),
            0.56,
            if i == 1. { 2.1 } else { 1.3 },
            if i > 0.6 { Ink::Muted } else { Ink::Primary },
        );
    }
    for spoke in 0..SPOKES {
        let angle = spoke as f64 * TURN / SPOKES as f64;
        line(
            g,
            bench,
            polar(bow, 0.7 * r, angle),
            polar(bow, 0.86 * r, angle),
            0.46,
            1.6,
            Ink::Primary,
        );
    }
    for s in SIGN {
        cut(
            g,
            bench,
            stock,
            s,
            Layout {
                n,
                step,
                base,
                q,
                e,
            },
        );
        // The blank's own edges: the feed line down the middle and the shoulder
        // the cutters ride.
        line(
            g,
            bench,
            stock.at(s * 4., base),
            stock.at(s * 4., end),
            0.54,
            1.4,
            Ink::Primary,
        );
        line(
            g,
            bench,
            stock.at(s * 0.86 * wide, base),
            stock.at(s * 0.86 * wide, end),
            0.51,
            1.5,
            Ink::Primary,
        );
    }
    register(g, bench);
}

/// One side of the blank: the stations that cut it, the gauge under each of them,
/// and the out line they make between them.
///
/// `side` is -1 or 1 for the two edges. `layout` carries the count of stations,
/// their step down the blank, where the cut starts, and the loop's angle with the
/// reveal's opening.
fn cut(g: &mut G, bench: Bench, stock: Stock, side: f64, layout: Layout) {
    let Layout {
        n,
        step,
        base,
        q,
        e,
    } = layout;
    let Stock { len, wide, .. } = stock;
    let mut edge = vec![stock.at(0., base - 5.)];
    for j in 0..n {
        let at = base + step * j as f64;
        let y = at + step * 0.5;
        // The station's own agent, if the roster lists one there: a blocked
        // cutter parks clear of the blade, a working one bites in.
        let held = bench.slot(2 * j + usize::from(side > 0.));
        let d = 0.13 + 0.19 * seed(j as i32, if side > 0. { 10 } else { 8 });
        let x = wide * side * d;
        let u = if held == Some(AgentStatus::Blocked) {
            0.
        } else {
            let working = if held == Some(AgentStatus::Working) {
                0.31
            } else {
                0.
            };
            e + (1. - e) * (0.23 + 0.19 * bench.sway(q, j as f64 * 0.84 + side, 3) + working)
        };
        let p = x + (1. - u) * side * wide * 0.32;
        let tool = |along: f64, across: f64| stock.at(p + side * along, y + step * across);
        // The cut edge: in to the tooth's root, along it, and back out to the
        // shoulder at the station's own station line.
        edge.push(stock.at(side * 0.32 * wide, at));
        edge.push(stock.at(x, at + 0.3 * step));
        edge.push(stock.at(x, at + 0.72 * step));
        edge.push(stock.at(side * 0.32 * wide, at + step));
        line(
            g,
            bench,
            stock.at(side * 0.84 * wide, y),
            tool(4., 0.),
            0.34,
            2.,
            Ink::Primary,
        );
        for rung in 0..RUNGS {
            let across = side * (0.82 - 0.045 * rung as f64) * wide;
            line(
                g,
                bench,
                stock.at(across, y - step * 0.19),
                stock.at(across, y + step * 0.19),
                0.41,
                1.,
                Ink::Primary,
            );
        }
        plate(
            g,
            bench,
            &[
                tool(0., -0.13),
                tool(7., -0.32),
                tool(15., -0.32),
                tool(15., 0.32),
                tool(7., 0.32),
                tool(0., 0.13),
            ],
            0.17,
            0.6,
            if u > 0.5 { Ink::Muted } else { Ink::Primary },
            1.33,
        );
        if e > 0.01 && u > 0. {
            dot(g, bench, tool(0., 0.), 4.6, 0.59 * e, Ink::Primary);
            for spark in 0..SPARKS {
                let t = (q / TURN * 4. + seed(j as i32, spark as i32)) % 1.;
                line(
                    g,
                    bench,
                    tool(t * 24., -t * t * 1.3),
                    tool(t * 19., -t * t * 1.14),
                    e * 0.56 * (t * std::f64::consts::PI).sin(),
                    1.63,
                    Ink::Muted,
                );
            }
        }
    }
    edge.push(stock.at(0., len));
    fill(g, bench, &edge, 0.16, Ink::Muted);
    path(g, bench, &edge, 0.59, 1.93, Ink::Muted);
    // The second bright edge the reveal separates from the blank.
    if e > 0.002 {
        let (dx, dy) = stock.at(side * wide * 0.09 * e, 0.);
        let shifted = edge
            .iter()
            .map(|&(x, y)| (x + dx, y + dy))
            .collect::<Vec<_>>();
        path(g, bench, &shifted, 0.57 * e, 1.2, Ink::Primary);
    }
}

/// The blank's own division, and the loop's terms the whole side reads.
#[derive(Clone, Copy)]
struct Layout {
    /// How many stations the cut edge is divided into.
    n: usize,
    /// How far apart the stations sit, in local units.
    step: f64,
    /// Where the cut begins, measured along the blank from its middle.
    base: f64,
    /// The loop's angle at this frame.
    q: f64,
    /// How open the reveal is, in 0..1.
    e: f64,
}

#[cfg(test)]
mod tests;
