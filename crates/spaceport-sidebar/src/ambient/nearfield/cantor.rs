//! Cantor: two crossed drives pull a sheet of light through the air of a case.
//!
//! One bar slides across the case three times while the other slides down it
//! twice, a perfect fifth, and the pen rides where they cross. It leaves a ribbon
//! ruled between two traces, bright where it is fresh, folding over itself in
//! depth. The harder the fleet works, the wider the ribbon stands open. On the
//! reveal the whole figure lights at once and sparks run off the pen.
//!
//! Each counted agent is a stud on the front of the case, in order from the
//! middle of its foot, blocked first. A long gap opens more cases, each with its
//! own share of them.

use super::support::{Bay, bays, relay, story};
use crate::ambient::{
    bench::{
        Bench, show,
        solid::{badge, fitted, glow, mix},
    },
    draw::{G, Ink, Part},
    space::{Finish, Pose, Space, V3, add, round, scale},
    stage::{TAU, clamp, fract, hash, ramp},
};

/// The length of gap one case asks for down it and across it, and the most a gap
/// holds.
const PITCH: (f64, f64) = (340., 240.);
const CASES: (usize, usize) = (3, 4);
/// The room one case is composed in.
const ROOM: (f64, f64) = (228., 236.);
/// Half the case across and in depth.
const WIDE: f32 = 78.;
const THICK: f32 = 47.;
/// How far the drives carry the pen across, as a share of the case.
const REACH: f32 = 0.92;
/// The strokes each drive makes while the figure is drawn once.
const FIFTH: (f32, f32) = (3., 2.);
/// How many times the figure is drawn in a loop.
const LAPS: f32 = 2.;
/// The pieces the ribbon is cut into.
const PIECES: usize = 150;
const SPARKS: usize = 14;

pub(super) fn plot(g: &mut G, bench: Bench) {
    let story = story(g, bench);
    let vertical = bench.down() >= bench.across();
    let (pitch, most) = if vertical {
        (PITCH.0, CASES.0)
    } else if bench.narrow() {
        (PITCH.1, 2)
    } else {
        (PITCH.1, CASES.1)
    };
    for bay in bays(bench, pitch, most) {
        let size = fitted(bench, bay.step, ROOM);
        let high = if vertical {
            bay.step
        } else {
            2. * bench.down()
        } / size;
        let lit = relay(story, bay.i, bay.n) as f32;
        let case = Case::at(g.t, bench.load() as f32, lit, (bay.i, high as f32));
        case.draw(g, bench.inset((bay.x, bay.y), size), &bay);
    }
}

/// One case and the figure in it at one instant.
struct Case {
    t: f32,
    load: f32,
    /// How far the reveal has lit the whole figure.
    lit: f32,
    i: usize,
    /// Half the case's height.
    tall: f32,
    pose: Pose,
}

impl Case {
    fn at(t: f32, load: f32, lit: f32, (i, high): (usize, f32)) -> Self {
        let q = TAU * t + 1.9 * i as f32;
        Self {
            t,
            load,
            lit,
            i,
            // The near foot of the case is what comes closest to the gap's edge.
            tall: ((0.5 * high - 33.) / 1.21).clamp(56., 164.),
            pose: Pose::FRONT
                .standing_at([0., -11., 0.])
                .turned([1., 0., 0.], -0.27 - 0.07 * (q + 0.8).cos())
                .turned([0., 1., 0.], 0.37 * q.sin()),
        }
    }

    fn draw(&self, g: &mut G, bench: Bench, bay: &Bay) {
        let mut space = Space::behind(Vec::new());
        self.motes(&mut space);
        self.frame(&mut space);
        self.ribbon(&mut space);
        self.drives(&mut space);
        self.pen(&mut space);
        let n = bay.c.len();
        let r = if n > 24 { 3.4 } else { 4.3 };
        let beat = 0.5 + 0.5 * (4. * TAU * self.t).sin();
        for j in 0..n {
            glow(&mut space, self.stud(j, n), r, bay.c.get(j), beat);
        }
        show(g, bench, space);
        for j in 0..n {
            badge(g, bench, self.stud(j, n), r, bay.c.get(j));
        }
    }

    /// Where along the figure the pen is, in laps.
    fn along(&self) -> f32 {
        LAPS * self.t + 0.37 * self.i as f32
    }

    /// The point of the case the drives put the pen at, `s` laps along the
    /// figure. `lag` holds one drive back, which draws the ribbon's other edge.
    fn trace(&self, s: f32, lag: f32) -> V3 {
        let q = TAU * fract(s);
        // The figure slowly turns inside out: the drives slip by one stroke a loop.
        let slip = 0.5 + 0.35 * (TAU * self.t).sin();
        [
            REACH * WIDE * (FIFTH.0 * q + slip - lag).sin(),
            REACH * self.tall * (FIFTH.1 * q + 0.4 * lag).sin(),
            0.88 * THICK * (q + 0.9 - 1.6 * lag).cos(),
        ]
    }

    /// How far apart the ribbon's two edges are.
    fn width(&self) -> f32 {
        mix(0.24, 0.42, self.load) + 0.2 * self.lit
    }

    /// How brightly the ribbon shows `age` laps behind the pen.
    fn shine(&self, age: f32) -> f32 {
        let fresh = (1. - age).max(0.).powf(1.7);
        mix(mix(0.42, 1., fresh), 1., 0.8 * self.lit)
    }

    /// The ribbon: lit cells between its two traces, ruled across.
    fn ribbon(&self, space: &mut Space) {
        let lag = self.width();
        let knot = |n: usize| {
            let s = self.along() - n as f32 / PIECES as f32;
            (self.trace(s, 0.), self.trace(s, lag))
        };
        let knots: Vec<(V3, V3)> = (0..=PIECES)
            .map(knot)
            .map(|(a, b)| (self.pose.place(a), self.pose.place(b)))
            .collect();
        for (n, pair) in knots.windows(2).enumerate() {
            let a = self.shine((n as f32 + 0.5) / PIECES as f32);
            let [(from, over), (to, next)] = [pair[0], pair[1]];
            let cell = [from, over, next, to];
            // Two skins, so the light stands up against the case behind it.
            space.sheet(&cell, 0.25 * a, Ink::Primary);
            space.sheet(&cell, 0.2 * a, Ink::Primary);
            if n % 3 == 0 {
                space.line(&[from, over], 0.5 * a, 0.9, Ink::Primary);
            }
        }
        for from in (0..PIECES).step_by(2) {
            let a = self.shine((from + 1) as f32 / PIECES as f32);
            let near: V3x3 = core::array::from_fn(|k| knots[from + k].0);
            let far: V3x3 = core::array::from_fn(|k| knots[from + k].1);
            space.line(&near, 0.62 * a, 2.2, Ink::Primary);
            space.line(&far, 0.62 * a, 1.6, Ink::Primary);
        }
    }

    /// The case: twelve edges, solid corners, and the scale the drives run on.
    fn frame(&self, space: &mut Space) {
        let at = |x: f32, y: f32, z: f32| self.pose.place([x * WIDE, y * self.tall, z * THICK]);
        let ends = [-1., 1.];
        for a in ends {
            for b in ends {
                for edge in [
                    [at(-1., a, b), at(1., a, b)],
                    [at(a, -1., b), at(a, 1., b)],
                    [at(a, b, -1.), at(a, b, 1.)],
                ] {
                    let bold = edge[0][2] + edge[1][2] > 0.;
                    let (a, width) = if bold { (0.44, 1.2) } else { (0.3, 1.) };
                    let mid = scale(add(edge[0], edge[1]), 0.5);
                    space.line(&[edge[0], mid], a, width, Ink::Muted);
                    space.line(&[mid, edge[1]], a, width, Ink::Muted);
                }
                for c in ends {
                    let corner = self.pose.moved([a * WIDE, b * self.tall, c * THICK]);
                    space.block(&corner, [3.4, 3.4, 3.4], STEEL);
                }
            }
        }
        for n in 0..=20 {
            let u = n as f32 / 10. - 1.;
            let long = if n % 5 == 0 { 0.13 } else { 0.07 };
            for side in ends {
                let across = [at(u, side, -1.), at(u, side, -1. + long)];
                let down = [at(side, u, -1.), at(side, u, -1. + long)];
                space.line(&across, 0.34, 0.9, Ink::Muted);
                space.line(&down, 0.34, 0.9, Ink::Muted);
            }
        }
    }

    /// The two bars and their carriages, crossing behind the pen, and the arm
    /// that reaches from the crossing to it.
    fn drives(&self, space: &mut Space) {
        let [x, y, z] = self.trace(self.along(), 0.);
        let back = -THICK;
        let bar = |pose: Pose, half: V3, space: &mut Space| space.block(&pose, half, STEEL);
        bar(self.pose.moved([x, 0., back]), [2.2, self.tall, 2.2], space);
        bar(self.pose.moved([0., y, back + 5.]), [WIDE, 2.2, 2.2], space);
        for side in [-1., 1.] {
            let top = self.pose.moved([x, side * self.tall, back]);
            let edge = self.pose.moved([side * WIDE, y, back + 5.]);
            bar(top, [8., 4.6, 5.], space);
            bar(edge, [4.6, 8., 5.], space);
        }
        let crossing = self.pose.moved([x, y, back + 3.]);
        space.block(&crossing, [6.4, 6.4, 5.], STEEL);
        let arm = [back + 8., z - 4.].map(|z| self.pose.place([x, y, z]));
        space.pipe(&arm, |f| 2.6 - 1.4 * f, 5, STEEL);
    }

    /// The pen's own light, and the sparks that come off it on the reveal.
    fn pen(&self, space: &mut Space) {
        let at = self.pose.place(self.trace(self.along(), 0.));
        space.lamp(at, 11. + 9. * self.lit, 0.6, Ink::Primary);
        for n in 0..SPARKS {
            let life = fract(10. * self.t + n as f32 / SPARKS as f32);
            // Each spark left the figure where the pen was when it was struck.
            let from = self.trace(self.along() - LAPS * life / 10., 0.);
            let seed = |k: i32| hash(n as i32, k + 5);
            let angle = TAU * seed(1);
            let fly = 26. * life * mix(0.5, 1., seed(2));
            let fall = [0., 16. * life * life, 0.];
            let out = round(fly, angle, 20. * (seed(3) - 0.5) * life);
            let at = self.pose.place(add(from, out));
            let tail = self.pose.place(add(from, scale(out, 0.7)));
            let a = (0.2 + 0.4 * self.lit) * (1. - life);
            space.line(&[add(tail, fall), add(at, fall)], a, 1.3, Ink::Muted);
        }
    }

    /// Where stud `j` of `n` stands on the front of the case: from the middle of
    /// its foot out to both sides, then up them.
    fn stud(&self, j: usize, n: usize) -> V3 {
        // Clear of the case's own edges, so the marks have the margin to stand in.
        let (wide, tall) = (WIDE + 9., self.tall + 13.);
        let half = 2. * (wide + tall);
        let side = if j.is_multiple_of(2) { 1. } else { -1. };
        let gap = (half / (n.max(1) as f32)).min(17.);
        let place = gap * (j as f32 * 0.5).floor() + 0.5 * gap;
        let (x, y) = if place < wide {
            (place, tall)
        } else if place < wide + 2. * tall {
            (wide, tall - (place - wide))
        } else {
            (wide - (place - wide - 2. * tall), -tall)
        };
        let lift = 1.4 * (TAU * (2. * self.t + 0.13 * j as f32)).sin();
        self.pose.place([side * x, y, THICK + lift])
    }

    /// Dust in the light of the figure.
    fn motes(&self, space: &mut Space) {
        space.part(Part::Atmosphere, |space| {
            for n in 0..30 {
                let seed = |k: i32| hash(n + 40 * self.i as i32, k + 21);
                let drift = fract(seed(1) + self.t);
                let at = [
                    2.2 * WIDE * (seed(2) - 0.5),
                    2.2 * self.tall * (drift - 0.5),
                    2.4 * THICK * (seed(3) - 0.5),
                ];
                let a = 0.44 * clamp(5. * drift) * clamp(5. * (1. - drift));
                let size = 1.3 + 1.5 * seed(4);
                space.dot(
                    self.pose.place(at),
                    size,
                    a * ramp(0., 0.6, seed(5)),
                    Ink::Muted,
                );
            }
        });
    }
}

/// Three points of an edge.
type V3x3 = [V3; 3];

/// The case, its bars and its carriages.
const STEEL: Finish = Finish {
    ink: Ink::Muted,
    face: 0.22,
    edge: 0.46,
    width: 1.,
};

#[cfg(test)]
mod tests;
