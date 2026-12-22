//! Pinion: two opposed banks of piston probes that feel across the gap for a
//! swept hull, with every working pin on its own telescopic foot.
//!
//! The banks reach from either rail until the reveal draws the hull between them:
//! a pin's throw is the fleet's — a working pin extends further, a blocked one
//! sits short of the surface — and the outline the tips leave is the negative of
//! the ship. Length buys more piston pairs, and width deepens the working stroke
//! so the sleeves' markings show. The scale along the foot is the roster's own.
//!
//! A blocked pin's own mark says the same thing structurally, so the room reads
//! the same on a single-ink panel.

use super::support::{register, story};
use crate::ambient::bench::{
    Bench, SIGN, Stock, bar, count, fill, glint, line, path, ray, sample, turn,
};
use crate::ambient::draw::{G, Ink};
use spaceport_client::protocol::AgentStatus;

/// The sleeves a long pin shows between its rail and its tip: the marking that
/// says how far it has come out.
const SLEEVES: usize = 3;

/// The piston pairs the machine carries: `core.js`'s `n`, which the long edge is
/// what buys.
fn stations(bench: Bench) -> usize {
    count(Stock::of(bench).len / 3.6, 24, 124)
}

/// How far a station's pin has come out of its rail, in 0..1 of the gap's own
/// half-width: the fleet's sway at the rate it works, a working pin's reach, and a
/// blocked pin's shortfall — `core.js`'s `lift`. A pin that sits short leaves the
/// surface it is feeling for, which is how this study says a lock is blocked.
fn lift(bench: Bench, q: f64, t: f64, side: f64, held: Option<AgentStatus>) -> f64 {
    let reach =
        0.17 + (0.17 + 0.14 * bench.load()) * (0.5 + 0.5 * bench.sway(q, t * 11. + side, 3));
    if held == Some(AgentStatus::Blocked) {
        reach + 0.2
    } else {
        reach
    }
}

pub(super) fn plot(g: &mut G, bench: Bench) {
    let story = story(g, bench);
    let rig = Rig::of(g, bench, story.e);
    rails(g, bench, rig.stock);
    bank(g, bench, rig);
    if story.e > 0.002 {
        outline(g, bench, rig);
    }
    register(g, bench);
}

/// One frame's machine: the axes it is laid out along, how many piston pairs it
/// carries, and the reveal it is drawn with.
#[derive(Clone, Copy)]
struct Rig {
    stock: Stock,
    /// How many piston pairs the long edge buys.
    stations: usize,
    /// The pitch from one pair to the next, in local units.
    step: f64,
    /// How far out the pins' own rail stands.
    rail: f64,
    /// The loop's angle.
    q: f64,
    /// How open the reveal is, in 0..1.
    e: f64,
}

impl Rig {
    /// The machine the frame draws in `bench`, with the reveal `e` open.
    fn of(g: &G, bench: Bench, e: f64) -> Self {
        let stock = Stock::of(bench);
        let stations = stations(bench);
        Self {
            stock,
            stations,
            step: 2. * stock.len / stations as f64,
            rail: stock.wide * 0.84,
            q: turn(g),
            e,
        }
    }
}

/// The three rails down each side of the machine, which every pin reaches out
/// from.
fn rails(g: &mut G, bench: Bench, stock: Stock) {
    for side in SIGN {
        for y in [
            stock.wide * 0.84,
            stock.wide * 0.84 + 3.,
            stock.wide * 0.84 + 7.,
        ] {
            line(
                g,
                bench,
                stock.at(y * side, -stock.len),
                stock.at(y * side, stock.len),
                0.39,
                1.3,
                Ink::Primary,
            );
        }
    }
}

/// The opposed banks: one station per piston pair, which the long edge buys, with
/// a pin reaching out from each rail at the throw its own agent gives it.
fn bank(g: &mut G, bench: Bench, rig: Rig) {
    let Rig {
        stock,
        stations,
        step,
        rail,
        q,
        e,
    } = rig;
    let (len, wide) = (stock.len, stock.wide);
    for station in 0..stations {
        let t = (station as f64 + 0.5) * 2. / stations as f64 - 1.;
        let held = bench.slot(station);
        let y = t * len;
        let width = if t.abs() < 0.91 { hull(t / 0.91) } else { 0. };
        for side in SIGN {
            // The pin's throw, and where its tip stands with the reveal open: the
            // hull's own line rather than the pin's reach.
            let x = wide * side * (lift(bench, q, t, side, held) * (1. - e) + e * (width + 0.043));
            let at = |along: f64| stock.at(x, along + y);
            bar(
                g,
                bench,
                stock,
                (rail * side, x),
                (y - 0.35 * step, y + 0.35 * step),
                if station % 3 != 0 { 0.117 } else { 0.205 },
                Ink::Primary,
            );
            line(
                g,
                bench,
                stock.at(rail * side, y),
                at(0.),
                0.39,
                step * 0.29,
                Ink::Primary,
            );
            line(
                g,
                bench,
                at(-0.42 * step),
                at(0.42 * step),
                0.59,
                2.35,
                Ink::Muted,
            );
            line(
                g,
                bench,
                stock.at(side * rail, y),
                stock.at(side * rail * 0.88, y),
                0.57,
                step * 0.52,
                if station % 5 != 0 {
                    Ink::Primary
                } else {
                    Ink::Muted
                },
            );
            if station % 3 == 0 {
                for sleeve in 1..=SLEEVES {
                    let u = x + (rail * side - x) * sleeve as f64 / 5.;
                    line(
                        g,
                        bench,
                        stock.at(u, y - 0.23 * step),
                        stock.at(u, y + 0.23 * step),
                        0.49,
                        1.09,
                        Ink::Primary,
                    );
                }
            }
        }
    }
}

/// The reveal: the banks retract around the hull, and the whole outline hangs in
/// the gap between the pin tips.
fn outline(g: &mut G, bench: Bench, rig: Rig) {
    let Rig { stock, e, .. } = rig;
    let (len, wide) = (stock.len, stock.wide);
    for side in SIGN {
        let points = sample(72, |t, _| {
            stock.at(side * wide * hull(t * 2. - 1.), len * 0.91 * (t * 2. - 1.))
        });
        ray(g, bench, &points, 0.59 * e, 1.66, Ink::Muted);
        fill(g, bench, &points, 0.16 * e, Ink::Muted);
        path(
            g,
            bench,
            &[
                stock.at(0., -0.72 * len),
                stock.at(side * 0.074 * wide, -0.34 * len),
                stock.at(0., 0.59 * len),
            ],
            0.6 * e,
            1.45,
            Ink::Primary,
        );
        for mark in 0..3 {
            let x = side * (mark as f64 + 1.) * 0.09 * wide;
            line(
                g,
                bench,
                stock.at(x, 0.26 * len),
                stock.at(x, 0.39 * len),
                0.57 * e,
                1.84,
                Ink::Primary,
            );
        }
    }
    let nose = stock.at(0., -0.83 * len);
    glint(g, bench, nose, 11., e, Ink::Muted);
}

/// The hull the pins feel for, as far out as it reaches at `t` along the gap: a
/// long forebody, the swell aft of its middle, and the fine tail.
fn hull(t: f64) -> f64 {
    let fore = (1. - (t - 0.35).abs() * if t < 0.35 { 1.64 } else { 8. }).max(0.);
    let tail = (1. - (t - 0.78).abs() * 7.).max(0.);
    0f64.max(0.12 * (1. - t * t) + 0.56 * fore).max(0.24 * tail)
}

#[cfg(test)]
mod tests;
