//! Concourse: a deep hall of moving stairs, with a glass lift going up through
//! the middle of it.
//!
//! Twin flights zigzag from floor to floor, the near one up and the far one down,
//! and their steps never stop. The lift climbs between them a floor at a time. As
//! it arrives, that floor lights and the stairs under it run bright, and from the
//! top it drops back to the ground in one glide.
//!
//! Each counted agent is a passenger. One rides up, crosses the landing and rides
//! down again; a blocked one stands still behind a shut gate on the balcony beside
//! the lift. The harder the fleet works, the brighter the step lights chase.

use super::deck::{Berth, berths, crew, finish};
use super::depth::mix;
use crate::ambient::{
    bench::Bench,
    draw::{G, Ink, Part},
    space::{Pose, Space, V3, add, dot, scale, sub},
    stage::{TAU, clamp, fract, hash, ramp},
};
use core::f32::consts::PI;
use spaceport_client::protocol::AgentStatus;

/// How far in front of the lift the flights up stand, and behind it the flights
/// down; and half the width of a step.
const BANK: f32 = 38.;
const STEP: f32 = 12.;
/// How far apart the steps are along a flight, as near as a whole number allows.
const TREAD: f32 = 12.5;
/// How deep a flight's truss is under its steps and how high its handrail is over
/// them.
const TRUSS: f32 = 9.;
const RAIL: f32 = 13.;
/// How high a passenger's mark is over the floor they stand on.
const HEAD: f32 = 14.;
/// Half the lift's car, across, up and through.
const CAR: V3 = [15., 19., 13.];
/// When the lift sets off, when it gets to the top, and when it is down again.
const CLIMB: (f32, f32) = (0.04, 0.66);
const GLIDE: (f32, f32) = (0.74, 0.96);

pub(super) fn plot(g: &mut G, bench: Bench) {
    for berth in berths(bench, (900., 330.), (1, 3), (232., 220.)) {
        Hall::at(g.t, bench.load() as f32, &berth).draw(g, &berth);
    }
}

/// Where one passenger is: the storey they ride, their place among the others
/// there, and whether they are held at its gate.
struct Rider {
    storey: usize,
    place: usize,
    held: bool,
}

/// The hall at one instant. X runs right, Y down and Z toward the viewer.
struct Hall {
    t: f32,
    load: f32,
    half: (f32, f32),
    /// How far from the middle a flight's ends are.
    reach: f32,
    storeys: usize,
    /// From one floor to the next.
    rise: f32,
    pose: Pose,
    riders: Vec<Rider>,
    /// How many ride each storey, and how many are held there.
    share: Vec<(usize, usize)>,
}

impl Hall {
    fn at(t: f32, load: f32, berth: &Berth) -> Self {
        let tall = 1.5 * berth.half.1;
        let storeys = ((tall / 112.).round() as usize).clamp(2, 7);
        // A taller hall is leaned over less, or its top floor would come through the
        // panel.
        let lean = 0.3 * (236. / berth.half.1).min(1.).powi(3);
        let mut share = vec![(0, 0); storeys];
        let riders = (0..berth.marks.len())
            .map(|j| {
                let storey = j % storeys;
                let held = berth.marks.get(j) == AgentStatus::Blocked;
                let of = &mut share[storey];
                let count = if held { &mut of.1 } else { &mut of.0 };
                *count += 1;
                Rider {
                    storey,
                    place: *count - 1,
                    held,
                }
            })
            .collect();
        Self {
            t,
            load,
            half: berth.half,
            reach: (berth.half.0 - 50.).clamp(50., 92.),
            storeys,
            rise: tall / storeys as f32,
            pose: Pose::FRONT
                .turned([1., 0., 0.], -lean)
                .turned([0., 1., 0.], 0.22 + 0.1 * (TAU * t).sin()),
            riders,
            share,
        }
    }

    fn draw(&self, g: &mut G, berth: &Berth) {
        let mut space = Space::behind(Vec::new());
        self.shell(&mut space);
        self.ground(&mut space);
        for floor in 1..=self.storeys {
            self.landing(&mut space, floor);
        }
        for floor in 0..self.storeys {
            self.balcony(&mut space, floor);
            self.flight(&mut space, floor, 1.);
            self.flight(&mut space, floor, -1.);
        }
        self.lift(&mut space);
        self.daylight(&mut space);
        for j in 0..self.riders.len() {
            self.passenger(&mut space, j);
        }
        let r = if self.riders.len() > 24 { 4. } else { 4.8 };
        crew(g, berth.bench, space, berth.marks, r, |j| self.mark(j));
    }

    /// How high floor `k` lies, the ground first.
    fn floor(&self, k: f32) -> f32 {
        0.79 * self.half.1 - k * self.rise
    }

    /// Which way storey `k`'s flights climb: right, then left.
    fn way(k: usize) -> f32 {
        if k.is_multiple_of(2) { 1. } else { -1. }
    }

    /// The round a storey's passengers ride: up the near flight, across the
    /// landing, down the far one and back across.
    fn round(&self, k: usize) -> [V3; 8] {
        let (d, low, high) = (
            Self::way(k),
            self.floor(k as f32),
            self.floor(k as f32 + 1.),
        );
        let (x, up, down) = (
            d * self.reach,
            d * (self.reach + 7.),
            d * (self.reach + 16.),
        );
        [
            [-x, low, BANK],
            [x, high, BANK],
            [up, high, BANK],
            [up, high, -BANK],
            [x, high, -BANK],
            [-x, low, -BANK],
            [-down, low, -BANK],
            [-down, low, BANK],
        ]
    }

    /// How long that round is, and the point `s` along it.
    fn long(&self) -> f32 {
        let way = self.round(0);
        (0..8).map(|n| apart(way[n], way[(n + 1) % 8])).sum()
    }

    fn along(way: &[V3; 8], s: f32) -> V3 {
        let mut left = s;
        for n in 0..8 {
            let (from, to) = (way[n], way[(n + 1) % 8]);
            let leg = apart(from, to);
            if left <= leg {
                return add(from, scale(sub(to, from), left / leg));
            }
            left -= leg;
        }
        way[0]
    }

    /// Where passenger `j` stands, in the hall's own axes.
    fn stand(&self, j: usize) -> V3 {
        let rider = &self.riders[j];
        let (riding, held) = self.share[rider.storey];
        if rider.held {
            return self.gate(rider.storey, rider.place, held);
        }
        let way = self.round(rider.storey);
        let long = self.long();
        // The storeys are out of step, so the hall is never all on one landing.
        let share = (rider.place as f32 + 0.37 * rider.storey as f32) / riding as f32;
        let s = long * (self.t + share);
        // A corner is walked round rather than turned on the spot.
        let sum = [-8., -4., 0., 4., 8.].iter().fold([0.; 3], |sum, off| {
            add(sum, Self::along(&way, (s + off).rem_euclid(long)))
        });
        scale(sum, 0.2)
    }

    /// The gate a held passenger stands behind, `place` of `of` along the balcony.
    fn gate(&self, storey: usize, place: usize, of: usize) -> V3 {
        let (from, to) = (CAR[0] + 12., self.reach + 14.);
        let f = (place as f32 + 0.5) / of as f32;
        [
            Self::way(storey) * mix(from, to, f),
            self.floor(storey as f32),
            6.,
        ]
    }

    /// Where agent `j`'s mark burns: at their head.
    fn mark(&self, j: usize) -> V3 {
        self.pose.place(sub(self.stand(j), [0., HEAD, 0.]))
    }

    /// The stage's axes for a thing that stands upright at a point of the hall.
    fn upright(&self, at: V3) -> Pose {
        self.pose
            .turned([1., 0., 0.], PI / 2.)
            .standing_at(self.pose.place(at))
    }

    /// A passenger's coat, and for a held one the shut gate before them.
    fn passenger(&self, space: &mut Space, j: usize) {
        let foot = self.stand(j);
        let coat = [(4.6, 0.), (2.4, 7.5), (3., 9.)];
        space.lathe(
            &self.upright(foot),
            &coat,
            6,
            finish(Ink::Muted, 0.25, 0.44, 0.9),
        );
        if !self.riders[j].held {
            return;
        }
        let half = 0.42 * (self.reach - CAR[0]) / self.share[self.riders[j].storey].1 as f32;
        let half = half.min(9.);
        let at = |x: f32, y: f32| self.pose.place(add(foot, [x, y, 9.]));
        for y in [-4., -8.] {
            space.line(&[at(-half, y), at(half, y)], 0.6, 1.5, Ink::Muted);
        }
        for x in [-half, half] {
            space.line(&[at(x, 0.), at(x, -11.)], 0.6, 2., Ink::Primary);
        }
    }

    /// How far up the hall the lift has got, in floors.
    fn car(&self) -> f32 {
        let each = (CLIMB.1 - CLIMB.0) / self.storeys as f32;
        let up: f32 = (0..self.storeys)
            .map(|n| {
                let from = CLIMB.0 + each * n as f32;
                ramp(from, from + 0.62 * each, self.t)
            })
            .sum();
        up - self.storeys as f32 * ramp(GLIDE.0, GLIDE.1, self.t)
    }

    /// How brightly a floor is lit by the lift standing at it.
    fn lit(&self, floor: usize) -> f32 {
        clamp(1. - 1.6 * (self.car() - floor as f32).abs())
    }

    /// The lift: two guides the height of the hall, the glass car between them, its
    /// rope and the counterweight that goes the other way.
    fn lift(&self, space: &mut Space) {
        let (low, high) = (self.floor(0.), self.floor(self.storeys as f32) - 34.);
        let at = |x: f32, y: f32, z: f32| self.pose.place([x, y, z]);
        for x in [-CAR[0] - 3., CAR[0] + 3.] {
            for storey in 0..self.storeys {
                let y = |f: f32| mix(low, high, (storey as f32 + f) / self.storeys as f32);
                space.line(
                    &[at(x, y(0.), 0.), at(x, y(1.), 0.)],
                    0.42,
                    1.3,
                    Ink::Primary,
                );
            }
        }
        let y = self.floor(self.car()) - CAR[1];
        let car = self.pose.moved([0., y, 0.]);
        space.block(&car, CAR, finish(Ink::Muted, 0.26, 0.66, 1.6));
        let doors = 1.
            - 0.9
                * (0..=self.storeys)
                    .map(|k| self.lit(k))
                    .fold(0., f32::max)
                    .powi(2);
        for side in [-1., 1.] {
            let door = [
                (1., -0.92),
                (1. - doors, -0.92),
                (1. - doors, 0.96),
                (1., 0.96),
            ]
            .map(|(x, y)| car.place([0.86 * side * x * CAR[0], y * CAR[1], CAR[2] + 0.5]));
            space.sheet(&door, 0.3, Ink::Primary);
            space.line(&[door[1], door[2]], 0.6, 1.3, Ink::Primary);
        }
        space.lamp(car.at, 34., 0.5, Ink::Muted);
        for (x, y) in [(0., y - CAR[1]), (-CAR[0] - 9., low + high - y)] {
            space.line(&[at(x, high, 0.), at(x, y, 0.)], 0.4, 1., Ink::Muted);
        }
        let weight = self.pose.moved([-CAR[0] - 9., low + high - y, 0.]);
        space.block(&weight, [4., 12., 5.], finish(Ink::Primary, 0.26, 0.5, 1.1));
        let head = self.pose.moved([0., high, 0.]);
        space.block(
            &head,
            [CAR[0] + 12., 4., 9.],
            finish(Ink::Primary, 0.24, 0.5, 1.2),
        );
    }

    /// One flight of storey `k`, on the near bank for a `side` of 1 and the far
    /// bank for -1: its steps, truss, balustrades and chasing lights.
    fn flight(&self, space: &mut Space, k: usize, side: f32) {
        let d = Self::way(k);
        let way = self.round(k);
        let (from, to) = (way[0], way[1]);
        let run = apart(from, to);
        let z = side * BANK;
        let at = |s: f32, up: f32, out: f32| {
            let p = add(from, scale(sub(to, from), s / run));
            self.pose.place([p[0], p[1] - up, z + out])
        };
        let warm = self.lit(k + 1);
        self.steps(space, k, side, run);
        let slope = {
            let v = sub(to, from);
            self.pose.aim([-v[1] * d / run, v[0] * d / run, 0.])
        };
        let body = finish(Ink::Primary, 0.24, 0.5, 1.2);
        let under =
            [(0., -STEP), (run, -STEP), (run, STEP), (0., STEP)].map(|(s, out)| at(s, -TRUSS, out));
        space.plate(&under, slope, body);
        for out in [-STEP, STEP] {
            let wall =
                [(0., 0.), (run, 0.), (run, -TRUSS), (0., -TRUSS)].map(|(s, up)| at(s, up, out));
            space.plate(&wall, self.pose.aim([0., 0., out.signum()]), body);
            let glass =
                [(0., 0.), (run, 0.), (run, RAIL), (0., RAIL)].map(|(s, up)| at(s, up, out));
            space.sheet(&glass, 0.13, Ink::Muted);
            // The handrail turns over at each end and goes back into the skirt.
            let rail = [
                (-3., 2.),
                (-7., 6.),
                (-6., 11.),
                (0., RAIL),
                (run, RAIL),
                (run + 6., 11.),
                (run + 7., 6.),
                (run + 3., 2.),
            ]
            .map(|(s, up)| at(s, up, out));
            space.line(&rail, 0.62, 1.8, Ink::Muted);
        }
        const LIGHTS: usize = 9;
        for n in 0..LIGHTS {
            let f = (n as f32 + 0.5) / LIGHTS as f32;
            let chase = 0.5 + 0.5 * (TAU * (6. * self.t - side * 1.5 * f + 0.3 * k as f32)).cos();
            let a = 0.16 + (0.2 + 0.5 * self.load).max(0.7 * warm) * chase.powi(3);
            space.dot(
                at(f * run, -0.5 * TRUSS, STEP + 0.5),
                2.4,
                a.min(0.9),
                Ink::Muted,
            );
        }
    }

    /// A flight's steps, which carry its passengers and so go at their pace.
    fn steps(&self, space: &mut Space, k: usize, side: f32, run: f32) {
        let way = self.round(k);
        let long = self.long();
        let each = long / (long / TREAD).round();
        // The far flight begins this far round.
        let begins = if side > 0. {
            0.
        } else {
            run + 2. * (7. + BANK)
        };
        let first = fract((long * self.t - begins) / each) - 1.;
        let count = (run / each).ceil() as usize + 1;
        let stone = finish(Ink::Primary, 0.24, 0., 1.);
        let (up, face) = (
            self.pose.aim([0., -1., 0.]),
            self.pose.aim([-Self::way(k), 0., 0.]),
        );
        for n in 0..count {
            let edge = |n: f32| {
                let s = begins + (each * (first + n)).clamp(0., run);
                Self::along(&way, s)
            };
            let (mut a, mut b) = (edge(n as f32), edge(n as f32 + 1.));
            if side < 0. {
                (a, b) = (b, a);
            }
            if apart(a, b) < 0.2 {
                continue;
            }
            let at = |x: f32, y: f32, out: f32| self.pose.place([x, y, side * BANK + out * STEP]);
            let tread = [
                at(a[0], b[1], -1.),
                at(b[0], b[1], -1.),
                at(b[0], b[1], 1.),
                at(a[0], b[1], 1.),
            ];
            space.plate(&tread, up, stone);
            let riser = [
                at(a[0], a[1], -1.),
                at(a[0], b[1], -1.),
                at(a[0], b[1], 1.),
                at(a[0], a[1], 1.),
            ];
            space.plate(&riser, face, stone);
            space.line(
                &[riser[0], riser[1], riser[2], riser[3]],
                0.42,
                1.,
                Ink::Primary,
            );
        }
    }

    /// The landing a storey's flights come out on, with a parapet at its end.
    fn landing(&self, space: &mut Space, floor: usize) {
        let d = Self::way(floor - 1);
        let y = self.floor(floor as f32);
        let slab = self.pose.moved([d * (self.reach + 16.), y + 3.5, 0.]);
        let a = 0.24 + 0.1 * self.lit(floor);
        space.block(
            &slab,
            [16., 3.5, BANK + STEP + 4.],
            finish(Ink::Primary, a, 0.55, 1.3),
        );
        let x = d * (self.reach + 31.);
        let out = BANK + STEP + 3.;
        let at = |y: f32, z: f32| self.pose.place([x, y, z]);
        space.sheet(
            &[
                at(y, -out),
                at(y, out),
                at(y - RAIL, out),
                at(y - RAIL, -out),
            ],
            0.13,
            Ink::Muted,
        );
        space.line(
            &[at(y - RAIL, -out), at(y - RAIL, out)],
            0.55,
            1.6,
            Ink::Muted,
        );
    }

    /// The balcony across from the landing, where the lift lets out and the gates
    /// are. The ground has its gates on the paving.
    fn balcony(&self, space: &mut Space, floor: usize) {
        let d = Self::way(floor);
        let y = self.floor(floor as f32);
        let lit = self.lit(floor);
        let (from, to) = (CAR[0] + 5., self.reach + 30.);
        let middle = d * 0.5 * (from + to);
        let half = 0.5 * (to - from);
        if floor > 0 {
            let slab = self.pose.moved([middle, y + 3., 2.]);
            space.block(
                &slab,
                [half, 3., 17.],
                finish(Ink::Primary, 0.25 + 0.1 * lit, 0.55, 1.3),
            );
            let rail = |x: f32, up: f32| self.pose.place([d * x, y - up, -13.]);
            space.line(&[rail(from, RAIL), rail(to, RAIL)], 0.5, 1.5, Ink::Muted);
            for post in 0..=4 {
                let x = mix(from, to, post as f32 / 4.);
                space.line(&[rail(x, 0.), rail(x, RAIL)], 0.4, 1., Ink::Muted);
            }
        }
        // The strip light under the balcony's lip comes on as the lift arrives.
        let strip = [from, to].map(|x| self.pose.place([d * x, y + 3., 19.5]));
        space.line(&strip, 0.25 + 0.6 * lit, 2., Ink::Muted);
    }

    /// The ground: paving out from the foot of the stairs.
    fn ground(&self, space: &mut Space) {
        let y = self.floor(0.);
        let (wide, deep) = (self.half.0 + 24., 92.);
        let at = |x: f32, z: f32| self.pose.place([x * wide, y + 0.5, z * deep]);
        space.sheet(
            &[at(-1., -1.), at(1., -1.), at(1., 1.), at(-1., 1.)],
            0.2,
            Ink::Primary,
        );
        for n in 0..=8 {
            let f = n as f32 / 4. - 1.;
            space.line(&[at(f, -1.), at(f, 1.)], 0.26, 1., Ink::Primary);
            space.line(&[at(-1., f), at(1., f)], 0.26, 1., Ink::Primary);
        }
    }

    /// The hall about it all: a pillar at each back corner, and the far wall's
    /// galleries with their lit doorways.
    fn shell(&self, space: &mut Space) {
        const DOORS: usize = 6;
        let (low, high) = (self.floor(0.), self.floor(self.storeys as f32) - 60.);
        let (x, z) = (self.half.0 + 6., -112.);
        for side in [-1., 1.] {
            let shaft = [(8., 0.), (8., 5.), (5.5, 9.), (5.5, low - high)];
            let foot = self.upright([side * (self.half.0 - 4.), low, -84.]);
            space.lathe(&foot, &shaft, 8, finish(Ink::Primary, 0.3, 0.55, 1.1));
        }
        for storey in 0..=self.storeys {
            let y = self.floor(storey as f32);
            let at = |x: f32, y: f32| self.pose.place([x, y, z]);
            for up in [0., 14.] {
                space.line(&[at(-x, y - up), at(x, y - up)], 0.5, 1.1, Ink::Primary);
            }
            for n in 0..DOORS {
                let middle = x * (2. * (n as f32 + 0.5) / DOORS as f32 - 1.);
                let half = 0.55 * x / DOORS as f32;
                let top = y - 0.62 * self.rise;
                let door = [
                    at(middle - half, y - 14.),
                    at(middle + half, y - 14.),
                    at(middle + half, top),
                    at(middle - half, top),
                ];
                let open = hash(n as i32, storey as i32 + 40) > 0.55;
                let ink = if open { Ink::Muted } else { Ink::Primary };
                space.sheet(&door, if open { 0.3 } else { 0.16 }, ink);
                space.line(&[door[0], door[3], door[2], door[1]], 0.4, 1., ink);
            }
        }
    }

    /// Daylight from the roof, falling across the hall in three shafts.
    fn daylight(&self, space: &mut Space) {
        let top = -1.05 * self.half.1;
        let low = self.floor(0.);
        space.part(Part::Atmosphere, |space| {
            for n in 0..3 {
                let x = self.reach * (0.75 * n as f32 - 1.1);
                let drift = 7. * (TAU * (self.t + 0.33 * n as f32)).sin();
                let at = |x: f32, y: f32| self.pose.place([x, y, -58.]);
                let shaft = [
                    at(x + drift, top),
                    at(x + drift + 20., top),
                    at(x + drift + 78., low),
                    at(x + drift + 34., low),
                ];
                space.sheet(&shaft, 0.12, Ink::Muted);
            }
        });
    }
}

/// How far apart two points are.
fn apart(a: V3, b: V3) -> f32 {
    dot(sub(a, b), sub(a, b)).sqrt()
}

#[cfg(test)]
mod tests;
