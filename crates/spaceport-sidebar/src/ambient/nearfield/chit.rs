//! Chit: a continuous punched strip turning over in space, one row for each agent
//! in the fleet, with a wing of perforated foil splitting away on the reveal.
//!
//! Torsion runs along the stock rather than stepping it, so the strip twists as
//! it feeds: length buys more twists and a longer paper trail, and width opens the
//! strip and spreads its punch columns. Each row is punched from its own agent's
//! state — a blocked chit gains two square punches of its own — and the head
//! rides the strip's leading edge. The confetti the reveal throws off is the same
//! square the punches are cut with.

use super::{
    bench::{
        Bench, SIGN, Stock, TURN, count, dot, fill, line, mark, path, plate, polygon, ray, sample,
        seed, turn,
    },
    support::story,
};
use crate::ambient::draw::{G, Ink};
use spaceport_client::protocol::AgentStatus;

/// The punches a row can carry.
const PUNCHES: usize = 6;
/// How many of the strip's edges hold the folded trail.
const EDGES: [f64; 3] = [0.75, 0.98, 1.04];
/// The squares the reveal throws off the strip.
const CONFETTI: usize = 36;

/// The twists along the stock: `core.js`'s `n`, which the length is what buys.
fn twists(bench: Bench) -> usize {
    count(Stock::of(bench).len / 108. + 0.34, 1, 7)
}

/// The rows the strip carries: one for each counted agent, and enough more that a
/// short strip still reads as a strip rather than a single face.
fn rows(bench: Bench) -> usize {
    bench
        .mark_count()
        .max(count(Stock::of(bench).len / 7., 14, 100))
}

pub(super) fn plot(g: &mut G, bench: Bench) {
    let story = story(g, bench);
    let rig = Rig::of(g, bench, story.e);
    trail(g, bench, rig);
    for row in 0..rig.rows {
        face(g, bench, rig, row);
    }
    head(g, bench, rig);
    if rig.e > 0.002 {
        confetti(g, bench, rig);
    }
}

/// One frame's strip: the twist that runs along it, the rows it carries, and the
/// head that rides its leading edge.
#[derive(Clone, Copy)]
struct Rig {
    stock: Stock,
    /// How many twists the length buys.
    twists: usize,
    /// How many rows the strip carries.
    rows: usize,
    /// The loop's angle.
    q: f64,
    /// How open the reveal is, in 0..1.
    e: f64,
    /// How hard the fleet is working, which deepens the twist.
    load: f64,
    /// Where the strip's leading edge stands, along it.
    head: f64,
}

impl Rig {
    /// The strip the frame draws in `bench`, with the reveal `e` open.
    fn of(g: &G, bench: Bench, e: f64) -> Self {
        let q = turn(g);
        Self {
            stock: Stock::of(bench),
            twists: twists(bench),
            rows: rows(bench),
            q,
            e,
            load: bench.load(),
            head: 0.62 * bench.sway(q, 0.3, 2),
        }
    }

    /// A point on the strip: `v` across it from the feed edge, `t` along it from
    /// the tail to the head. The twist turns the strip's own normal as the feed
    /// runs, and the fleet's work deepens it. `core.js`'s `p`.
    fn at(self, v: f64, t: f64) -> (f64, f64) {
        let (len, wide) = (self.stock.len, self.stock.wide);
        let angle = t * self.twists as f64 * 0.92 * std::f64::consts::PI + self.q;
        let twist = angle.cos() * (0.55 + 0.71 * self.load + 0.13 * self.e);
        self.stock.at(
            wide * (0.24 * angle.sin() + 0.61 * v * twist.cos()),
            len * t + 18f64.min(len * 0.052) * v * twist.sin(),
        )
    }

    /// The face of the row at `t`, from `l` to `r` across the strip and `x` rows
    /// wide.
    fn face(self, t: f64, l: f64, r: f64, x: f64) -> [(f64, f64); 4] {
        let half = 0.97 / self.rows as f64;
        [
            self.at(l, t - half * x),
            self.at(r, t - half * x),
            self.at(r, t + half * x),
            self.at(l, t + half * x),
        ]
    }
}

/// The perforated trail down each edge of the strip.
fn trail(g: &mut G, bench: Bench, rig: Rig) {
    for side in SIGN {
        for v in EDGES {
            let (a, width, ink) = if v > 0.9 {
                (0.58, 1.9, Ink::Primary)
            } else {
                (0.41, 1.1, Ink::Muted)
            };
            path(
                g,
                bench,
                &sample(44 * rig.twists, |t, _| rig.at(side * v, 1.94 * t - 0.97)),
                a,
                width,
                ink,
            );
        }
    }
}

/// One row of the strip: its face, the punch columns at either margin, the punches
/// its own agent's state cuts, and the counterfoil that splits away on the reveal.
fn face(g: &mut G, bench: Bench, rig: Rig, row: usize) {
    let Rig {
        stock,
        twists,
        rows,
        q,
        e,
        ..
    } = rig;
    let len = stock.len;
    let t = (row as f64 + 0.5) * 1.94 / rows as f64 - 0.97;
    let half = 0.97 / rows as f64;
    let held = bench.slot(row);
    fill(
        g,
        bench,
        &rig.face(t, -1., 1., 0.99),
        0.11 + 0.09 * (t * twists as f64 * std::f64::consts::PI + q).cos(),
        Ink::Primary,
    );
    if row.is_multiple_of(4) {
        line(
            g,
            bench,
            rig.at(-1., t - half),
            rig.at(1., t - half),
            0.26,
            1.1,
            Ink::Primary,
        );
    }
    // The punch columns at either margin of the face.
    for side in SIGN {
        plate(
            g,
            bench,
            &rig.face(t, 0.82 * side, 0.93 * side, 0.39),
            0.16,
            0.55,
            Ink::Muted,
            1.,
        );
    }
    if let Some(status) = held {
        for punch in 0..PUNCHES {
            if punched(status, row, punch) {
                let l = -0.44 + punch as f64 * 0.193;
                plate(
                    g,
                    bench,
                    &rig.face(t, l, l + 0.123, 0.47),
                    0.21,
                    0.58,
                    Ink::Muted,
                    1.22,
                );
            }
        }
        mark(
            g,
            bench,
            rig.at(-0.604, t),
            3.4f64.min(0.62 * len / rows as f64),
            status,
            1.,
        );
    }
    // Every other row's counterfoil splits away from the strip on the reveal.
    if e > 0.002 && row.is_multiple_of(2) {
        for side in SIGN {
            let f = 1. + e * (0.17 + 0.26 * (row as f64 * 0.5 + q).sin().powi(2));
            let wing = [
                rig.at(side, t - half),
                rig.at(side * f, t - 1.5 * half),
                rig.at(side * f, t + 0.27 * half),
                rig.at(side, t + half),
            ];
            fill(g, bench, &wing, 0.19 * e, Ink::Muted);
            path(g, bench, &wing, 0.57 * e, 1.7, Ink::Muted);
        }
    }
}

/// The head, riding the strip's leading edge.
fn head(g: &mut G, bench: Bench, rig: Rig) {
    let (len, wide) = (rig.stock.len, rig.stock.wide);
    for side in SIGN {
        let t = rig.head + side * 0.039;
        ray(
            g,
            bench,
            &[rig.stock.at(-wide, t * len), rig.stock.at(wide, t * len)],
            0.58,
            1.7,
            Ink::Muted,
        );
        for v in SIGN {
            dot(
                g,
                bench,
                rig.stock.at(v * (wide - 4.), t * len),
                8.,
                0.6,
                Ink::Primary,
            );
        }
    }
}

/// The shower of square confetti the punch throws off.
fn confetti(g: &mut G, bench: Bench, rig: Rig) {
    let (len, wide) = (rig.stock.len, rig.stock.wide);
    for i in 0..CONFETTI {
        let angle = seed(i as i32, 2) * TURN + rig.q;
        let (x, y) = rig.stock.at(
            wide * 0.88 * angle.sin(),
            rig.head * len + angle.cos() * (15. + 47. * seed(i as i32, 5)) * rig.e,
        );
        path(
            g,
            bench,
            &polygon((x, y), 2. + 3. * seed(i as i32, 1), 4, angle * 4.),
            rig.e * 0.59,
            1.8,
            if i % 2 != 0 { Ink::Muted } else { Ink::Primary },
        );
    }
}

/// The handoff's own index of a status, which a chit's punches are derived from:
/// the order the census counts in, blocked first.
fn code(status: AgentStatus) -> i32 {
    match status {
        AgentStatus::Blocked => 0,
        AgentStatus::Working => 1,
        AgentStatus::Idle => 2,
        AgentStatus::Done => 3,
        AgentStatus::Unknown => 4,
    }
}

/// Whether the punch at `punch` of `row` is cut: a blocked chit gains two square
/// punches of its own, and every other one is punched from its row and the state
/// its agent stands in. `core.js`'s punch test.
fn punched(status: AgentStatus, row: usize, punch: usize) -> bool {
    if status == AgentStatus::Blocked {
        return punch == 2 || punch == 3;
    }
    (row as i32 * 11 + code(status) * 7 + 13) & (1 << punch) != 0
}

#[cfg(test)]
mod tests;
