//! Buoyancy: a gondola hung under a great cluster of gas bags, climbing through
//! a deck of cloud.
//!
//! The burner roars, the bags surge up on their lines and the gondola is
//! snatched after them. The cloud comes down from overhead, passes edge-on and
//! lies below as a floor. Then the crew cuts its sandbags loose and the whole
//! craft bounds again. Every counted agent is a bag that carries its mark. A
//! working one is full and tugs at its line, an idle one hangs slack, and a
//! blocked one has sunk beside the gondola with an iron weight under it. Bags
//! with no mark fill out a small fleet's cluster, so the craft always flies.

mod craft;

use super::{
    depth::{badge, fitted, glow, mix},
    support::{Bay, bays},
};
use crate::ambient::{
    bench::{Bench, show},
    draw::{G, Ink, Part},
    space::{Cover, Pose, Space, V3, add, scale, sub, unit},
    stage::{TAU, fract, hash, ramp},
};
use core::f32::consts::PI;
use spaceport_client::protocol::AgentStatus;

/// When the burner lights and dies, when the cloud deck passes the craft, and
/// when the sandbags go.
const LIT: f32 = 0.12;
const SPENT: f32 = 0.32;
const DROPPED: f32 = 0.6;
/// The fewest bags on the near side of the cluster, and those behind them.
const FRONT: usize = 13;
const BEHIND: usize = 8;
/// How far a cluster reaches to either side of its lines.
const WIDE: f32 = 80.;
/// The turn between one bag of the cluster and the next out.
const GOLDEN: f32 = 2.399_963;

pub(super) fn plot(g: &mut G, bench: Bench) {
    for bay in bays(bench, 330., 2) {
        let size = fitted(bench, &bay, (222., 280.));
        let room = if bench.down() >= bench.across() {
            bay.step
        } else {
            2. * bench.down()
        } / size;
        let t = fract(g.t + 0.45 * bay.i as f32);
        let flight = Flight::at(t, bench.load() as f32, room as f32);
        flight.draw(g, bench.inset((bay.x, bay.y), size), &bay);
    }
}

/// The craft at one instant.
struct Flight {
    t: f32,
    load: f32,
    /// How tall the room is that the craft flies in.
    room: f32,
    /// How hard the burner burns, 0 to 1.
    burn: f32,
    view: Pose,
}

/// One gas bag: its middle, its size, where its line is made fast, and the turn
/// it hangs at.
#[derive(Clone, Copy)]
struct Bag {
    at: V3,
    r: f32,
    tied: V3,
    /// The way it pulls: up its line, or straight up when the line is slack.
    way: V3,
    spin: f32,
    /// How much of its gas it holds.
    full: f32,
}

impl Flight {
    fn at(t: f32, load: f32, room: f32) -> Self {
        let q = TAU * t;
        Self {
            t,
            load,
            room,
            burn: ramp(LIT, LIT + 0.04, t) * (1. - ramp(SPENT - 0.06, SPENT, t)),
            // The craft is first seen from beneath and later from above.
            view: Pose::FRONT
                .turned([1., 0., 0.], 0.2 * (q + 0.5).cos())
                .turned([0., 1., 0.], 0.3 * (q - 0.6).sin())
                .turned([0., 0., 1.], 0.04 * (2. * q).sin()),
        }
    }

    /// How far a lift that starts at `from` has thrown something up: a surge,
    /// then a settling back.
    fn surge(&self, from: f32) -> f32 {
        let since = fract(self.t - from);
        ramp(0., 0.09, since) * (1. - ramp(0.09, 0.34, since))
            - 0.22 * (ramp(0.2, 0.34, since) - ramp(0.34, 0.5, since))
    }

    /// How far the cluster has pulled up from where it rests.
    fn lift(&self) -> f32 {
        0.05 * self.room * (self.surge(LIT + 0.02) + 0.7 * self.surge(DROPPED + 0.01))
            + 2.5 * (2. * TAU * self.t).sin()
    }

    /// The hoop the lines are gathered to, over the gondola. It follows the
    /// cluster late, so the lines stretch first.
    fn hoop(&self) -> V3 {
        let late = Self {
            t: fract(self.t - 0.035),
            ..*self
        };
        let swing = 5. * (TAU * (self.t - 0.05)).sin();
        [swing, 0.2 * self.room - late.lift(), 0.]
    }

    /// The middle of the cluster, and how far it reaches up and down.
    fn cluster(&self) -> (V3, f32) {
        let tall = (0.205 * self.room).min(125.);
        let sway = 4. * (TAU * self.t).sin();
        ([sway, -0.165 * self.room - self.lift(), 0.], tall)
    }

    /// Bag `j` of `count` on the near side of the cluster: they fill an oval from
    /// its middle out, and the middle ones stand nearest.
    fn front(&self, j: usize, count: usize, full: f32) -> Bag {
        let (middle, tall) = self.cluster();
        let r = 0.93 * (WIDE * tall / count.max(1) as f32).sqrt();
        let out = ((j as f32 + 0.35) / count.max(1) as f32).sqrt();
        let angle = GOLDEN * j as f32 + 0.6;
        let tug = 2.2 * (TAU * (2. * self.t + hash(j as i32, 3))).sin();
        let p = [
            WIDE * out * angle.cos(),
            tall * out * angle.sin() - full * tug,
            44. * (1. - out * out).max(0.).sqrt() + 7. * (hash(j as i32, 5) - 0.5),
        ];
        self.bag(add(middle, p), r * mix(0.8, 1., full), j as i32, full)
    }

    /// One of the bags behind them.
    fn behind(&self, j: usize, r: f32) -> Bag {
        let (middle, tall) = self.cluster();
        let angle = TAU * (j as f32 + 0.3) / BEHIND as f32;
        let p = [
            0.78 * WIDE * angle.cos(),
            0.78 * tall * angle.sin(),
            -34. - 10. * hash(j as i32, 7),
        ];
        self.bag(add(middle, p), r, 60 + j as i32, 1.)
    }

    /// Blocked bag `j` of `count`: they have sunk to either side of the gondola.
    fn sunk(&self, j: usize, count: usize) -> Bag {
        let hoop = self.hoop();
        let side = if j.is_multiple_of(2) { -1. } else { 1. };
        let each = count.div_ceil(2);
        let columns = if each > 3 { 2 } else { 1 };
        let rows = each.div_ceil(columns);
        let (row, column) = ((j / 2) / columns, (j / 2) % columns);
        let deep = 0.24 * self.room;
        let r = (0.36 * deep / rows as f32).min(if columns > 1 { 11. } else { 17. });
        let across = if columns > 1 {
            58. + 24. * column as f32
        } else {
            74.
        };
        let down = (row as f32 + 0.35) / rows as f32 * deep;
        let sag = 2. * (TAU * (self.t + hash(j as i32, 9))).sin();
        let p = [side * across, 4. + down + sag, 14.];
        Bag {
            way: self.view.aim([0., -1., 0.]),
            ..self.bag(add(hoop, p), r, 90 + j as i32, 0.55)
        }
    }

    fn bag(&self, p: V3, r: f32, seed: i32, full: f32) -> Bag {
        let turns = if seed % 2 == 0 { 1. } else { -1. };
        let (at, tied) = (self.view.place(p), self.view.place(self.hoop()));
        Bag {
            at,
            r,
            tied,
            way: unit(sub(at, tied)),
            spin: TAU * (turns * self.t + hash(seed, 13)),
            full,
        }
    }

    fn draw(&self, g: &mut G, bench: Bench, bay: &Bay<'_>) {
        let marks = bay.marks;
        let n = marks.len();
        let blocked = (0..n)
            .filter(|&j| marks.get(j) == AgentStatus::Blocked)
            .count();
        let aloft = n - blocked;
        let front = aloft.max(FRONT);
        // The census puts the blocked agents first.
        let crew: Vec<(Bag, AgentStatus)> = (0..n)
            .map(|j| {
                let status = marks.get(j);
                let bag = match status {
                    AgentStatus::Blocked => self.sunk(j, blocked),
                    AgentStatus::Working => self.front(j - blocked, front, 1.),
                    AgentStatus::Done => self.front(j - blocked, front, 0.85),
                    _ => self.front(j - blocked, front, 0.4),
                };
                (bag, status)
            })
            .collect();
        let fine = bench.marks().len() <= 24;
        // A crowd hides most of what is behind it.
        let (behind, r) = if fine {
            (BEHIND, 25.)
        } else {
            (BEHIND / 2, 18.)
        };
        let spare = (aloft..front).map(|j| self.front(j, front, 0.9));
        let spare: Vec<Bag> = spare
            .chain((0..behind).map(|j| self.behind(j, r)))
            .collect();
        let covers = crew
            .iter()
            .map(|(bag, _)| bag)
            .chain(&spare)
            .map(|bag| Cover::Ball {
                at: bag.at,
                r: 0.93 * bag.r,
            })
            .collect();
        let mut space = Space::behind(covers);
        self.sky(&mut space);
        self.gondola(&mut space);
        for bag in &spare {
            self.silk(&mut space, bag, fine);
        }
        let beat = 0.5 + 0.5 * (4. * TAU * self.t).sin();
        let r = if n > 24 { 3.4 } else { 4.6 };
        for (bag, status) in &crew {
            self.silk(&mut space, bag, fine);
            if *status == AgentStatus::Blocked {
                self.weight(&mut space, bag);
            }
            glow(&mut space, bag.front(), r, *status, beat);
        }
        show(g, bench, space);
        for (bag, status) in &crew {
            badge(g, bench, bag.front(), r, *status);
        }
    }
}

impl Bag {
    /// The point on the silk nearest the viewer.
    fn front(&self) -> V3 {
        add(self.at, [0., 0., 0.9 * self.r])
    }

    /// How far along its axis and out from it the silk stands `down` radians from
    /// its crown: round over the top and drawn in to a neck.
    fn silk(&self, down: f32) -> (f32, f32) {
        let (sin, cos) = down.sin_cos();
        let under = (-cos).max(0.);
        let slack = 1. - self.full;
        (
            self.r * cos * (1. + (0.3 + 0.3 * slack) * under),
            self.r * sin * (1. - (0.24 + 0.3 * slack) * under),
        )
    }

    /// Where the line meets the neck.
    fn neck(&self) -> V3 {
        add(self.at, scale(self.way, self.silk(PI).0))
    }
}

#[cfg(test)]
mod tests;
