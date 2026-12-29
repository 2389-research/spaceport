//! Transfer: two tanks refuel one another in orbit, through a coiled boom.
//!
//! The upper tank drains into the lower one for half the loop and drinks it back
//! for the other half. The liquid stands level in each and slops when the flow
//! turns. Beads of it ride the coil between them, the larger the harder the fleet
//! works. The boom runs through the hub of a ring, and while anyone is blocked the
//! hub's gate closes on it and less gets by. On the reveal the coupling fires and
//! a wave of light runs both ways along the boom.
//!
//! Each counted agent is a valve on the ring, in order from the front, blocked
//! first. A long gap opens more pairs, each with its own share.

use super::support::{Bay, bays, relay, story};
use crate::ambient::{
    bench::{
        Bench, show,
        solid::{badge, fitted, glow, mix},
    },
    draw::{G, Ink, Part},
    space::{Finish, Pose, Space, V3, round},
    stage::{TAU, clamp, fract, hash},
};
use spaceport_client::protocol::AgentStatus;

/// The length of gap one pair of tanks asks for down it and across it, and the
/// most a gap holds.
const PITCH: (f64, f64) = (360., 240.);
const PAIRS: (usize, usize) = (2, 4);
/// The room one pair is composed in.
const ROOM: (f64, f64) = (228., 236.);
/// A tank's radius, and how far its domes stand off its ends.
const TANK: f32 = 41.;
const DOME: f32 = 13.;
/// The sides a tank's liquid is cut into.
const SIDES: usize = 16;
/// The ring the valves stand on.
const RING: f32 = 89.;
/// The coil of the boom: its turns and its radius.
const TURNS: f32 = 3.;
const COIL: f32 = 13.;
/// The beads in the boom, and how many times each runs its length in a loop.
const BEADS: usize = 11;
const RUNS: f32 = 3.;

pub(super) fn plot(g: &mut G, bench: Bench) {
    let story = story(g, bench);
    let vertical = bench.down() >= bench.across();
    let (pitch, most) = if vertical {
        (PITCH.0, PAIRS.0)
    } else if bench.narrow() {
        (PITCH.1, PAIRS.0)
    } else {
        (PITCH.1, PAIRS.1)
    };
    let gate = gate(bench.count(AgentStatus::Blocked));
    for bay in bays(bench, pitch, most) {
        let size = fitted(bench, bay.step, ROOM);
        let high = if vertical {
            bay.step
        } else {
            2. * bench.down()
        } / size;
        let lit = relay(story, bay.i, bay.n) as f32;
        let load = bench.load() as f32;
        let pair = Pair::at(g.t, (load, lit, gate), (bay.i, high as f32));
        pair.draw(g, bench.inset((bay.x, bay.y), size), &bay);
    }
}

/// How far open the hub's gate stands with `blocked` agents waiting.
fn gate(blocked: usize) -> f32 {
    if blocked > 0 { 0.42 } else { 1. }
}

/// One pair of tanks at one instant.
struct Pair {
    t: f32,
    load: f32,
    /// How far the reveal has opened.
    lit: f32,
    /// How far open the hub's gate stands.
    gate: f32,
    i: usize,
    /// How far each tank's middle is from the ring, and half its length.
    apart: f32,
    half: f32,
    /// The ring, its Z axis up through the hub.
    ring: Pose,
}

impl Pair {
    fn at(t: f32, (load, lit, gate): (f32, f32, f32), (i, high): (usize, f32)) -> Self {
        let q = TAU * t + 1.7 * i as f32;
        // The tanks reach from the ring to the gap's ends, less their domes.
        let half = (0.25 * high - 31.).clamp(22., 72.);
        Self {
            t,
            load,
            lit,
            gate,
            i,
            apart: half + 33. + 0.03 * high,
            half,
            ring: Pose::FRONT
                .standing_at([0., 2., 0.])
                .turned([0., 0., 1.], 0.09 * q.sin())
                .turned([1., 0., 0.], 0.25 * TAU - 0.55 - 0.05 * (q + 0.6).cos()),
        }
    }

    fn draw(&self, g: &mut G, bench: Bench, bay: &Bay) {
        let mut space = Space::behind(Vec::new());
        self.sky(&mut space);
        for end in [-1., 1.] {
            self.wings(&mut space, end);
            self.liquid(&mut space, end);
            self.shell(&mut space, end);
        }
        self.boom(&mut space);
        self.hub(&mut space);
        let n = bay.c.len();
        let r = if n > 24 { 3.4 } else { 4.4 };
        let beat = 0.5 + 0.5 * (4. * TAU * self.t).sin();
        for j in 0..n {
            glow(&mut space, self.valve(j, n), r, bay.c.get(j), beat);
        }
        show(g, bench, space);
        for j in 0..n {
            badge(g, bench, self.valve(j, n), r, bay.c.get(j));
        }
    }

    /// Where the tank at `end` stands, -1 the upper: its Z axis runs up its own
    /// length, leaning away from the other's.
    fn tank(&self, end: f32) -> Pose {
        let q = TAU * self.t + 1.7 * self.i as f32 + end;
        Pose::FRONT
            .standing_at([4. * end * q.sin(), end * self.apart + 2., 0.])
            .turned([0., 0., 1.], end * (0.1 + 0.05 * q.cos()))
            .turned([1., 0., 0.], 0.25 * TAU - 0.3 * end - 0.08 * q.sin())
    }

    /// How full the tank at `end` is. The two always hold the same between them.
    fn level(&self, end: f32) -> f32 {
        0.5 - 0.34 * end * (TAU * self.t).cos()
    }

    /// How fast the liquid runs down the boom, -1 to 1.
    fn flow(&self) -> f32 {
        (TAU * self.t).sin()
    }

    /// How far up its tank the liquid stands at the angle `p` round it: level,
    /// but for the slop that runs round the wall.
    fn surface(&self, end: f32, p: f32) -> f32 {
        let q = TAU * self.t;
        let slop = 2.2 + 3.4 * self.flow().abs();
        let wave = (p - 3. * q * end).cos() + 0.4 * (2. * p + 5. * q).sin();
        let z = mix(-self.half, self.half, self.level(end)) + slop * wave;
        z.clamp(-self.half, self.half)
    }

    /// The liquid in the tank at `end`: its walls, its foot and its surface.
    fn liquid(&self, space: &mut Space, end: f32) {
        let pose = self.tank(end);
        let angle = |n: usize| TAU * n as f32 / SIDES as f32;
        let wet = TANK - 2.5;
        let rim: [V3; SIDES + 1] = core::array::from_fn(|n| {
            let p = angle(n);
            pose.place(round(wet, p, self.surface(end, p)))
        });
        let foot: [V3; SIDES + 1] =
            core::array::from_fn(|n| pose.place(round(wet, angle(n), -self.half)));
        for n in 0..SIDES {
            let wall = [foot[n], foot[n + 1], rim[n + 1], rim[n]];
            let near = clamp(0.5 + (rim[n][2] - pose.place([0., 0., 0.])[2]) / (2. * TANK));
            space.sheet(&wall, 0.13 + 0.15 * near, Ink::Primary);
        }
        space.sheet(&foot, 0.16, Ink::Primary);
        space.sheet(&rim, 0.34 + 0.2 * self.lit, Ink::Primary);
        for from in (0..SIDES).step_by(4) {
            space.line(&rim[from..=from + 4], 0.62, 1.6, Ink::Primary);
        }
        for n in 0..7 {
            let seed = |s: i32| hash(n + 10 * (end as i32 + 2), s + 3);
            let up = fract(seed(1) + 2. * self.t);
            let r = wet * 0.8 * seed(2).sqrt();
            let top = mix(-self.half, self.half, self.level(end)) - 3.;
            let at = round(r, TAU * seed(3) + 3. * up, mix(-self.half, top, up));
            let a = 0.55 * (0.5 * TAU * up).sin();
            space.dot(pose.place(at), 1.4 + 1.6 * seed(4), a, Ink::Primary);
        }
    }

    /// The tank at `end` itself: glass between ribs, a dome at each end and the
    /// collar the boom couples to.
    fn shell(&self, space: &mut Space, end: f32) {
        let pose = self.tank(end);
        let ribs = 2 + (self.half / 22.) as usize;
        for n in 0..=ribs {
            let z = mix(-self.half, self.half, n as f32 / ribs as f32);
            let bold = n == 0 || n == ribs;
            let (a, width) = if bold { (0.56, 1.6) } else { (0.3, 1.) };
            space.arc(&pose, (TANK, z), (0., TAU), a, width, Ink::Muted);
        }
        // One stave takes the next one's place in a loop.
        for n in 0..8 {
            let p = TAU * (n as f32 + self.t) / 8.;
            let stave = [-self.half, self.half].map(|z| pose.place(round(TANK, p, z)));
            space.line(&stave, 0.26, 1., Ink::Muted);
        }
        for side in [-1., 1.] {
            let dome = [
                (TANK, side * self.half),
                (0.8 * TANK, side * (self.half + 0.6 * DOME)),
                (0.42 * TANK, side * (self.half + DOME)),
            ];
            let [a, b, c] = dome;
            let profile = if side > 0. { [a, b, c] } else { [c, b, a] };
            space.lathe(&pose, &profile, 12, HULL);
        }
        // The upper tank couples at its foot and the lower at its head.
        let side = end;
        let collar = [self.half + DOME, self.half + DOME + 7.].map(|z| side * z);
        let (low, high) = (collar[0].min(collar[1]), collar[0].max(collar[1]));
        let throat = [(13., low), (13., high)];
        space.lathe(&pose, &throat, 10, HULL);
        let a = 0.3 + 0.6 * self.lit;
        space.lamp(pose.place([0., 0., collar[1]]), 15., a, Ink::Primary);
    }

    /// The wings of the tank at `end`: a panel of cells out to each side, turning
    /// together to face the sun.
    fn wings(&self, space: &mut Space, end: f32) {
        let pose = self.tank(end);
        let turn = 0.7 * (TAU * self.t + end).sin() + 0.25 * end;
        let long = (0.86 * self.half).min(34.);
        for side in [-1., 1.] {
            let arm = [TANK, TANK + 12.].map(|x| pose.place([side * x, 0., 0.]));
            space.pipe(&arm, |_| 1.8, 4, HULL);
            let at = |x: f32, v: f32| {
                let v = v * long;
                pose.place([
                    side * (TANK + 11. + 47. * x),
                    v * turn.sin(),
                    v * turn.cos(),
                ])
            };
            let panel = [at(0., -1.), at(1., -1.), at(1., 1.), at(0., 1.)];
            space.sheet(&panel, 0.17, Ink::Muted);
            space.line(
                &[panel[0], panel[1], panel[2], panel[3], panel[0]],
                0.5,
                1.2,
                Ink::Muted,
            );
            for n in 1..4 {
                let x = n as f32 / 4.;
                space.line(&[at(x, -1.), at(x, 1.)], 0.3, 0.8, Ink::Muted);
            }
            for n in 1..4 {
                let v = n as f32 / 2. - 1.;
                space.line(&[at(0., v), at(1., v)], 0.3, 0.8, Ink::Muted);
            }
            // The sun's glint crosses the cells once a loop.
            let sweep = fract(self.t + 0.2 * end + 0.25 * side);
            let cell = (8. * sweep).floor() / 8.;
            let glint = [
                at(cell, -1.),
                at(cell + 0.125, -1.),
                at(cell + 0.125, 1.),
                at(cell, 1.),
            ];
            let a = 0.3 * (0.5 * TAU * sweep).sin();
            space.sheet(&glint, a, Ink::Primary);
        }
    }

    /// The point `f` of the way down the boom: straight out of each collar, and
    /// coiled between. `r` is the coil's radius there.
    fn along(&self, f: f32) -> V3 {
        let mouth = |end: f32| {
            self.tank(end)
                .place([0., 0., end * (self.half + DOME + 6.)])
        };
        let (top, foot) = (mouth(-1.), mouth(1.));
        let hold = (0.5 * TAU * f).sin().max(0.);
        let p = TAU * (TURNS * f + self.t);
        // The coil draws in where it threads the hub.
        let r = COIL * hold * mix(1., 0.62, hold.powi(6));
        // It bows toward the hub's middle, which the collars drift about.
        let hub = self.ring.place([0., 0., 0.]);
        let mid = |k: usize| {
            let bow = hub[k] - 0.5 * (top[k] + foot[k]);
            mix(top[k], foot[k], f) + bow * hold * hold
        };
        [mid(0) + r * p.cos(), mid(1), mid(2) + r * p.sin()]
    }

    /// The boom, the beads in it and the wave the reveal sends along it.
    fn boom(&self, space: &mut Space) {
        const STEPS: usize = 40;
        let line: Vec<V3> = (0..=STEPS)
            .map(|n| self.along(n as f32 / STEPS as f32))
            .collect();
        for from in (0..STEPS).step_by(2) {
            let run = &line[from..=from + 2];
            let f = (from + 1) as f32 / STEPS as f32;
            // Out from the hub to both ends as the coupling fires.
            let wave = (1. - 5. * ((2. * f - 1.).abs() - fract(4. * self.t)).abs()).max(0.);
            let hot = self.lit * wave;
            space.line(run, 0.2, 7.5, Ink::Muted);
            space.line(run, 0.5 + 0.12 * hot, 1.3 + 2. * hot, Ink::Muted);
        }
        let flow = self.flow();
        // The run eases with the flow, so the beads slow, stop and turn.
        let ran = RUNS * 0.5 * (1. - (TAU * self.t).cos());
        for n in 0..BEADS {
            let f = fract(ran + n as f32 / BEADS as f32);
            let past = clamp(8. * f) * clamp(8. * (1. - f));
            let size = mix(3.4, 6., self.load) * mix(self.gate, 1., 0.3);
            let a = mix(0.34, 0.6, flow.abs()) * past;
            let bead = Finish {
                ink: Ink::Primary,
                face: 0.7 * a,
                edge: a,
                width: 0.9,
            };
            let at = Pose::FRONT
                .standing_at(self.along(f))
                .turned([0.6, 0.8, 0.], TAU * (2. * self.t + f));
            space.gem(&at, size, bead);
        }
    }

    /// How wide the gate's leaves leave the way through the hub.
    fn opening(&self) -> f32 {
        mix(5., 17., self.gate)
    }

    /// The ring, its spokes and the gate at its hub.
    fn hub(&self, space: &mut Space) {
        for (r, z, a, width) in [
            (RING, 3., 0.56, 1.6),
            (RING, -3., 0.4, 1.2),
            (RING - 7., 0., 0.34, 1.),
        ] {
            space.arc(&self.ring, (r, z), (0., TAU), a, width, Ink::Muted);
        }
        const STAYS: usize = 24;
        for n in 0..STAYS {
            let p = TAU * n as f32 / STAYS as f32;
            let z = if n % 2 == 0 { 3. } else { -3. };
            let stay = [
                self.ring.place(round(RING, p, z)),
                self.ring.place(round(RING - 7., p, 0.)),
                self.ring.place(round(RING, p + TAU / STAYS as f32, -z)),
            ];
            space.line(&stay, 0.34, 0.9, Ink::Muted);
        }
        for n in 0..6 {
            let p = TAU * (n as f32 / 6. + 0.04);
            let spoke = [23., RING - 7.].map(|r| self.ring.place(round(r, p, 0.)));
            space.pipe(&spoke, |_| 1.5, 4, HULL);
        }
        let hub = [(23., -4.), (23., 4.)];
        space.lathe(&self.ring, &hub, 14, HULL);
        space.arc(&self.ring, (23., 4.), (0., TAU), 0.6, 1.5, Ink::Muted);
        // Six leaves that swing in to close the gate on the boom.
        const LEAVES: usize = 6;
        let open = self.opening();
        for n in 0..LEAVES {
            let p = TAU * n as f32 / LEAVES as f32;
            let wide = TAU / LEAVES as f32;
            let leaf = [
                round(22., p, 0.),
                round(22., p + 0.5 * wide, 0.),
                round(22., p + wide, 0.),
                round(open, p + 1.25 * wide, 1.),
                round(open, p + 0.5 * wide, 1.),
            ]
            .map(|at| self.ring.place(at));
            space.sheet(&leaf, 0.24, Ink::Muted);
            space.line(&[leaf[2], leaf[3], leaf[4]], 0.55, 1.1, Ink::Muted);
        }
    }

    /// Stars, and the limb of the world the tanks hang over.
    fn sky(&self, space: &mut Space) {
        space.part(Part::Atmosphere, |space| {
            for n in 0..34 {
                let seed = |s: i32| hash(n + 50 * self.i as i32, s + 71);
                let high = self.apart + self.half + 20.;
                let at = [
                    290. * (seed(1) - 0.5),
                    2.8 * high * (seed(2) - 0.5),
                    -90. - 60. * seed(3),
                ];
                let turns = 1. + (3. * seed(4)).floor();
                let a = 0.3 + 0.2 * (TAU * (turns * self.t + seed(5))).sin();
                space.dot(at, 1.3 + 1.5 * seed(6), a, Ink::Muted);
            }
        });
    }

    /// Where valve `j` of `n` stands: round the outside of the ring, from the
    /// middle of its front out to both sides.
    fn valve(&self, j: usize, n: usize) -> V3 {
        let side = if j.is_multiple_of(2) { 1. } else { -1. };
        let step = (TAU / n.max(1) as f32).min(0.24);
        let p = side * step * ((j / 2) as f32 + 0.5);
        // The ring's own angle at its near edge.
        let front = 0.25 * TAU;
        let lift = 0.5 * (TAU * (2. * self.t + 0.19 * j as f32)).sin();
        self.ring.place(round(RING, front + p, lift))
    }
}

/// The metal of the tanks, the ring and the wings' arms.
const HULL: Finish = Finish {
    ink: Ink::Muted,
    face: 0.2,
    edge: 0.44,
    width: 1.,
};

#[cfg(test)]
mod tests;
