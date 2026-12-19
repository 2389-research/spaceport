//! Cascade: a rank of hinged relay faces down each mail track, with the sealed
//! letters passing through the open lanes on the reveal.
//!
//! A moving cosine drives the rank: a face stands up as the wave reaches it, at a
//! rate the fleet's own work sets, and a blocked door stays shut whatever the
//! wave does. The lanes split the short edge, so a narrower panel holds narrower
//! lanes rather than fewer of them, and the long edge is spent on hinges and
//! their guide rails. Each lane takes every `lanes`th agent, so no agent stands
//! in two of them.
//!
//! The free edge of every face is drawn last, so the letters can pass under the
//! latch rather than over it.

use super::{
    bench::{
        Bench, SIGN, Stock, TURN, closed, count, dot, fill, line, mark, path, plate, ramp, ray,
        turn,
    },
    support::story,
};
use crate::ambient::draw::{G, Ink};
use spaceport_client::protocol::AgentStatus;

/// The letters a track sends through its open lanes as the reveal opens.
const LETTERS: usize = 3;

/// The lanes the gap holds: `core.js`'s `tracks`, which counts from the panel's
/// own detail rather than its width, so a slim panel holds fewer of them.
fn lanes(bench: Bench) -> usize {
    count(3. + bench.fine() * 2., 3, 5)
}

/// The hinges down each lane: as many as the long edge has room for, and never
/// fewer than the agents standing on that lane need. `core.js`'s `n`.
fn hinges(bench: Bench, lanes: usize) -> usize {
    let needed = (bench.mark_count() as f64 / lanes as f64).ceil();
    count((2. * Stock::of(bench).len / 24.).max(needed), 7, 41)
}

/// How far the face at one hinge of one lane has swung up, in 0..1: the moving
/// cosine the rank is driven by, at the rate the fleet's own work sets. A blocked
/// lock stays shut whatever the wave does, and the reveal throws the whole rank
/// open. `core.js`'s `u`.
fn open(bench: Bench, q: f64, t: f64, track: usize, held: Option<AgentStatus>, e: f64) -> f64 {
    if held == Some(AgentStatus::Blocked) {
        return 0.;
    }
    let wave = 0.5 + 0.5 * bench.sway(q, t * 10. + track as f64 * 0.85, 3);
    ramp(0.1, 0.91, wave) * (0.32 + 0.45 * bench.load()) * (1. - e) + e
}

pub(super) fn plot(g: &mut G, bench: Bench) {
    let story = story(g, bench);
    let rig = Rig::of(g, bench, story.e);
    for track in 0..rig.lanes {
        rails(g, bench, rig, track);
        hinges_at(g, bench, rig, track);
        if rig.e > 0.001 {
            letters(g, bench, rig, track);
        }
    }
}

/// One frame's rank: the axes it is laid out along, the lanes the short edge
/// holds, the hinges down each of them, and the reveal it is drawn with.
#[derive(Clone, Copy)]
struct Rig {
    stock: Stock,
    /// How many lanes the short edge holds.
    lanes: usize,
    /// How wide one lane is, in local units.
    lane: f64,
    /// How many hinges stand down each lane.
    hinges: usize,
    /// The pitch from one hinge to the next, in local units.
    step: f64,
    /// The loop's angle.
    q: f64,
    /// How open the reveal is, in 0..1.
    e: f64,
}

impl Rig {
    /// The rank the frame draws in `bench`, with the reveal `e` open. The lanes
    /// are the short edge split evenly, and the hinges down a lane are what the
    /// long edge is spent on.
    fn of(g: &G, bench: Bench, e: f64) -> Self {
        let stock = Stock::of(bench);
        let lanes = lanes(bench);
        let hinges = hinges(bench, lanes);
        Self {
            stock,
            lanes,
            lane: stock.wide * 2. / lanes as f64,
            hinges,
            step: 2. * stock.len / hinges as f64,
            q: turn(g),
            e,
        }
    }

    /// Where lane `track`'s own axis sits across the machine.
    fn axis(self, track: usize) -> f64 {
        -self.stock.wide + self.lane * (track as f64 + 0.5)
    }
}

/// The guide rails either side of one lane, one bright and one muted.
fn rails(g: &mut G, bench: Bench, rig: Rig, track: usize) {
    let Rig { stock, lane, .. } = rig;
    let (x, len) = (rig.axis(track), stock.len);
    for side in SIGN {
        line(
            g,
            bench,
            stock.at(x + lane * side * 0.43, -len),
            stock.at(x + lane * side * 0.43, len),
            0.32,
            1.24,
            Ink::Primary,
        );
        line(
            g,
            bench,
            stock.at(x + lane * side * 0.48, -len),
            stock.at(x + lane * side * 0.48, len),
            0.35,
            1.04,
            Ink::Muted,
        );
    }
}

/// The hinged faces down one lane, each drawn with its free edge last so a letter
/// can pass under the latch.
fn hinges_at(g: &mut G, bench: Bench, rig: Rig, track: usize) {
    let Rig {
        stock,
        lanes,
        lane,
        hinges,
        step,
        q,
        e,
    } = rig;
    let (x, len) = (rig.axis(track), stock.len);
    for hinge in 0..hinges {
        let t = hinge as f64 / hinges as f64;
        let y = t * 2. * len - len + step * 0.28;
        // The agent standing at this hinge of this lane, if the census lists one
        // there.
        let held = bench.slot(hinge * lanes + track);
        // How far the face has swung up: a blocked door stays shut, and the whole
        // rank is thrown open by the reveal.
        let open = open(bench, q, t, track, held, e);
        let tip = y + step * (0.64 - open * 0.73);
        let offset = -lane * open * 0.23;
        let face = |side: f64, along: f64| {
            stock.at(
                x + lane * side * 0.35 + along * offset,
                y + along * (tip - y),
            )
        };
        plate(
            g,
            bench,
            &[face(-1., 0.), face(1., 0.), face(1., 1.), face(-1., 1.)],
            0.07 + 0.14 * open,
            0.5,
            Ink::Primary,
            1.28,
        );
        line(
            g,
            bench,
            face(-1., 1.),
            face(1., 1.),
            0.59,
            1.3 + 2. * open,
            Ink::Muted,
        );
        dot(g, bench, face(-1., 0.), 3.24, 0.58, Ink::Primary);
        if let Some(status) = held {
            mark(
                g,
                bench,
                stock.at(x, y + step * 0.28),
                3.55f64.min(step * 0.23),
                status,
                1.,
            );
        }
        if hinge % 3 == 1 {
            line(
                g,
                bench,
                stock.at(x - lane * 0.46, y),
                stock.at(x - lane * 0.46, y + step * 0.44),
                0.59,
                2.4,
                Ink::Muted,
            );
        }
    }
}

/// The letters, passing under the open latches of one lane.
fn letters(g: &mut G, bench: Bench, rig: Rig, track: usize) {
    let Rig {
        stock, lane, q, e, ..
    } = rig;
    let (x, len) = (rig.axis(track), stock.len);
    for i in 0..LETTERS {
        let t = (q / TURN * 2. + track as f64 * 0.73 + i as f64 / LETTERS as f64).rem_euclid(1.);
        let y = (2. * t - 1.) * len;
        let f = (std::f64::consts::PI * t).sin() * e;
        let at = |a: f64, b: f64| stock.at(x + a * lane * 0.31, y + b * lane * 0.21);
        let edge = [at(-1., -1.), at(1., -1.), at(1., 1.), at(-1., 1.)];
        fill(g, bench, &edge, 0.22 * f, Ink::Muted);
        ray(g, bench, &closed(&edge), 0.59 * f, 2.15, Ink::Muted);
        path(
            g,
            bench,
            &[at(-1., -1.), at(0., 0.15), at(1., -1.)],
            0.59 * f,
            2.15,
            Ink::Primary,
        );
        for side in SIGN {
            line(
                g,
                bench,
                at(side * 0.56, -1.3),
                at(side * 0.56, -2.3),
                0.55 * f,
                1.55,
                Ink::Primary,
            );
        }
    }
}

#[cfg(test)]
mod tests;
