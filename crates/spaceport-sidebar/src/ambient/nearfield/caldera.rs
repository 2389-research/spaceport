//! Caldera: you look down into a crater with a lake of fire in it, and something
//! lives in the lake.
//!
//! Its back and its eyes show as it swims round. The lake spills through a breach
//! in the near wall and runs down the mountain toward the viewer. On the reveal
//! the thing rears up out of the crater until its head is over the viewer,
//! breathes fire, and goes back down.
//!
//! Each counted agent is a beacon. They stand in two files from the foot of the
//! mountain, up either bank of the river and round the rim, blocked first and
//! nearest the viewer. A long gap opens more craters, each with its own share.

use super::support::{Bay, bays, relay, story};
use crate::ambient::{
    bench::{
        Bench, show,
        solid::{badge, fitted, glow, mix, seen},
    },
    draw::{G, Ink, Part},
    fleet::News,
    space::{Cover, Finish, Pose, Space, V3, add, cross, dot, round, scale, sub, unit},
    stage::{TAU, clamp, fract, hash, ramp},
};

mod heat;

/// The length of gap one crater asks for, down it and across it, and the most a
/// gap holds.
const PITCH: (f64, f64) = (470., 250.);
const CRATERS: (usize, usize) = (2, 3);
/// The room one crater is composed in.
const ROOM: (f64, f64) = (228., 262.);
/// The radius of the lake, of the rim, and of the mountain where the gap cuts it.
const LAKE: f32 = 47.;
const RIM: f32 = 84.;
const FOOT: f32 = 164.;
/// The rim's height over the lake, and how far under the lake the foot is.
const CREST: f32 = 50.;
const FALL: f32 = 104.;
/// The radii the rock is cut at, the shore first, and the sectors round it.
const CUTS: [f32; 9] = [LAKE, 54., 62., 71., RIM, 97., 113., 131., FOOT];
const SECTORS: usize = 32;
/// The bearing of the breach, toward the viewer.
const BREACH: f32 = 0.25 * TAU;
/// The knots of the creature's back, from its head.
const KNOTS: usize = 40;
/// The share of the creature that rears up.
const NECK: f32 = 0.46;
/// How much larger its head is than the numbers it is drawn in.
const HEAD: f32 = 1.35;
/// How often it swims round the lake in a loop.
const ROUNDS: f32 = 2.;

pub(super) fn plot(g: &mut G, bench: Bench) {
    let story = story(g, bench);
    let vertical = bench.down() >= bench.across();
    let (pitch, most) = if vertical {
        (PITCH.0, CRATERS.0)
    } else if bench.narrow() {
        (PITCH.1, CRATERS.0)
    } else {
        (PITCH.1, CRATERS.1)
    };
    for bay in bays(bench, pitch, most) {
        let size = fitted(bench, bay.step, ROOM);
        let high = if vertical {
            bay.step
        } else {
            2. * bench.down()
        } / size;
        let reveal = (relay(story, bay.i, bay.n) as f32, story.u as f32);
        let crater = Crater {
            heat: g.mood.load,
            craters: bay.n.max(1),
            news: g.mood.news,
            ..Crater::at(g.t, bench.load() as f32, reveal, (bay.i, high as f32))
        };
        crater.draw(g, bench.inset((bay.x, bay.y), size), &bay);
    }
}

/// One crater at one instant.
///
/// Its own axes are X to the right, Y toward the viewer and Z up, from the middle
/// of the lake.
struct Crater {
    t: f32,
    load: f32,
    /// How hard the machines are working, from 0 to 1, and the agents that just
    /// changed state.
    heat: f32,
    news: News,
    /// The craters that share what the heat throws up.
    craters: usize,
    /// How far the creature has reared up, and how far through the reveal it is.
    rear: f32,
    u: f32,
    i: usize,
    /// The height of the room, and how high the creature rears in it.
    high: f32,
    tall: f32,
    pose: Pose,
}

impl Crater {
    fn at(t: f32, load: f32, (rear, u): (f32, f32), (i, high): (usize, f32)) -> Self {
        let q = TAU * t + 1.3 * i as f32;
        let middle = (0.5 * high - 186.).max(8.);
        Self {
            t: fract(t + 0.31 * i as f32),
            load,
            heat: 0.,
            news: News::default(),
            craters: 1,
            rear,
            u,
            i,
            high,
            tall: (0.46 * high).min(214.),
            pose: Pose::FRONT
                .standing_at([0., middle, -8.])
                .turned([1., 0., 0.], 0.8 + 0.05 * q.cos())
                .turned([0., 0., 1.], 0.11 * q.sin()),
        }
    }

    fn draw(&self, g: &mut G, bench: Bench, bay: &Bay) {
        let spine = self.spine();
        let covers = spine[1..KNOTS / 2]
            .iter()
            .enumerate()
            .step_by(2)
            .filter(|(_, p)| p[2] > 14.)
            .map(|(k, &p)| Cover::Ball {
                at: self.pose.place(p),
                r: 0.8 * Self::thick(k as f32 / KNOTS as f32),
            });
        let mut space = Space::behind(covers.collect());
        self.rock(&mut space);
        self.lake(&mut space);
        self.river(&mut space);
        // Its own covers dim what is behind it, and never itself.
        space.inside(|space| {
            self.body(space, &spine);
            self.head(space, &spine);
        });
        self.smoke(&mut space);
        self.splash(&mut space);
        self.embers(&mut space);
        self.boil(&mut space);
        let n = bay.c.len();
        let r = if n > 24 { 3.5 } else { 4.5 };
        let beat = 0.5 + 0.5 * (4. * TAU * self.t).sin();
        for j in 0..n {
            let foot = self.stand(j, n);
            let lamp = self.lamp(j, n);
            space.line(&[self.pose.place(foot), lamp], 0.58, 1.3, Ink::Primary);
            glow(&mut space, lamp, r, bay.c.get(j), beat);
        }
        show(g, bench, space);
        for j in 0..n {
            badge(g, bench, self.lamp(j, n), r, bay.c.get(j));
        }
    }

    /// How far into the breach `bearing` is, 0 on the whole wall to 1 in it.
    fn breach(bearing: f32) -> f32 {
        let off = (fract((bearing - BREACH) / TAU + 0.5) - 0.5).abs() * TAU;
        1. - ramp(0.1, 0.42, off)
    }

    /// The height of the rock over the lake at `r` and `bearing`.
    fn rise(&self, r: f32, bearing: f32) -> f32 {
        let k = self.i as f32;
        let ragged = 8. * (3. * bearing + 1. + k).sin()
            + 5. * (7. * bearing - k).sin()
            + 5. * (13. * bearing + 2.).cos();
        let crest = CREST + ragged;
        let cut = Self::breach(bearing);
        if r <= RIM {
            let u = clamp((r - LAKE) / (RIM - LAKE));
            // The wall comes down in ledges.
            let ledge = u + 0.11 * (2. * TAU * u).sin() * (1. - u);
            mix(crest * ledge, -u, cut)
        } else {
            let v = clamp((r - RIM) / (FOOT - RIM));
            let gully = 7. * v * (9. * bearing + 3. * v + k).sin();
            let flank = crest - (crest + FALL) * v.powf(0.86) + gully;
            mix(flank, -1. - (FALL - 1.) * v, cut)
        }
    }

    /// The crater's own point of the rock, `up` over it.
    fn ground(&self, r: f32, bearing: f32, up: f32) -> V3 {
        round(r, bearing, self.rise(r, bearing) + up)
    }

    /// The mountain: lit rock inside and out, the ledges, the rim and the shore.
    fn rock(&self, space: &mut Space) {
        let bearing = |s: usize| BREACH + TAU * (s as f32 + 0.5) / SECTORS as f32;
        let at = |cut: usize, s: usize| self.pose.place(self.ground(CUTS[cut], bearing(s), 0.));
        for s in 0..SECTORS {
            for cut in 0..CUTS.len() - 1 {
                let cell = [
                    at(cut, s),
                    at(cut + 1, s),
                    at(cut + 1, s + 1),
                    at(cut, s + 1),
                ];
                let up = unit(cross(sub(cell[2], cell[0]), sub(cell[3], cell[1])));
                let up = if dot(up, self.pose.facing()) < 0. {
                    scale(up, -1.)
                } else {
                    up
                };
                let shown = space.sees(cell[0], up);
                space.face(&cell, up, 0.25, Ink::Primary);
                // The lake lights the wall that stands over it.
                if cut < 3 {
                    let heat = [0.2, 0.12, 0.06][cut] * (0.7 + 0.3 * self.rear + 0.9 * self.heat);
                    space.face(&cell, up, heat, Ink::Muted);
                }
                if shown && s.is_multiple_of(2) {
                    let a = if cut < 4 { 0.24 } else { 0.32 };
                    space.line(&[cell[0], cell[1]], a, 0.9, Ink::Primary);
                }
                let (a, width) = match cut + 1 {
                    4 => (0.6, 1.9),
                    8 => (0., 0.),
                    _ => (0.24, 0.8),
                };
                if shown || cut + 1 == 4 {
                    space.line(&[cell[1], cell[2]], a, width, Ink::Primary);
                }
            }
            space.line(&[at(0, s), at(0, s + 1)], 0.6, 1.8, Ink::Muted);
        }
    }

    /// The lake: its fire, and the rings the creature sends out over it.
    fn lake(&self, space: &mut Space) {
        const STEPS: usize = 28;
        let ring = |r: f32, z: f32| -> Vec<V3> {
            (0..=STEPS)
                .map(|n| self.pose.place(round(r, TAU * n as f32 / STEPS as f32, z)))
                .collect()
        };
        let shore: Vec<V3> = (0..=STEPS)
            .map(|n| self.pose.place(self.shore(TAU * n as f32 / STEPS as f32)))
            .collect();
        space.face(&shore, self.pose.facing(), 0.22, Ink::Muted);
        for n in 0..4 {
            let out = fract(n as f32 / 4. + 4. * self.t);
            let a = 0.5 * ramp(0., 0.2, out) * (1. - ramp(0.6, 1., out));
            let ripple = ring(mix(8., LAKE, out), 1.);
            for run in ripple.chunks(5).filter(|run| run.len() > 1) {
                space.line(run, a, 1.1, Ink::Muted);
            }
        }
        // Slabs of crust that turn with the lake.
        for n in (0..11).step_by(self.craters) {
            let seed = |k: i32| hash(n + 20 * self.i as i32, k + 5);
            let bearing = TAU * (seed(1) + self.t);
            let r = LAKE * mix(0.3, 0.86, seed(2).sqrt());
            let wide = mix(3.5, 7.5, seed(3));
            let slab: [V3; 6] = core::array::from_fn(|k| {
                let turn = TAU * (k as f32 / 6. + self.t) + seed(4);
                let edge = wide * (0.8 + 0.3 * hash(n, k as i32 + 30));
                let bob = 1.5 + 0.8 * (TAU * (3. * self.t + seed(5))).sin();
                self.pose
                    .place(add(round(r, bearing, bob), round(edge, turn, 0.)))
            });
            space.face(&slab, self.pose.facing(), 0.24, Ink::Primary);
            let [a, .., f] = slab;
            space.line(&slab, 0.4, 0.9, Ink::Primary);
            space.line(&[f, a], 0.4, 0.9, Ink::Primary);
        }
    }

    /// The river's course: `f` of the way from the lake to the foot, `aside` a
    /// share of the way to its bank.
    fn course(&self, f: f32, aside: f32) -> V3 {
        let r = mix(LAKE - 3., FOOT, f);
        let k = self.i as f32;
        // It pools and narrows on its way down.
        let bank =
            mix(8., 14., f) * (1. + 0.6 * self.heat) + 3.4 * (17. * f + k + aside.signum()).sin();
        let wide = bank * aside + 9. * f * (8. * f + k).sin();
        self.ground(r, BREACH - wide / r, 1.)
    }

    /// The river of fire down the near side of the mountain.
    fn river(&self, space: &mut Space) {
        const STEPS: usize = 18;
        let at =
            |n: usize, aside: f32| self.pose.place(self.course(n as f32 / STEPS as f32, aside));
        for n in 0..STEPS {
            let cell = [at(n, -1.), at(n, 1.), at(n + 1, 1.), at(n + 1, -1.)];
            space.sheet(&cell, 0.25, Ink::Muted);
        }
        for n in (0..STEPS).step_by(3) {
            for bank in [-1., 1.] {
                let run = [n, n + 1, n + 2, n + 3].map(|n| at(n, bank));
                space.line(&run, 0.6, 1.6, Ink::Muted);
            }
        }
        // Threads of brighter fire, each in a lane of its own.
        for n in 0..16 {
            let f = fract(n as f32 / 16. + (2 + n % 2) as f32 * self.t);
            let a = 0.55 * ramp(0., 0.12, f) * (1. - ramp(0.85, 1., f));
            let lane = 0.78 * (2.4 * n as f32).sin();
            let run = [0., 0.03, 0.06, 0.09].map(|d| {
                let weave = lane + 0.16 * (22. * (f + d) + n as f32).sin();
                self.pose.place(self.course((f + d).min(1.), weave))
            });
            space.line(&run, a, 1.2, Ink::Muted);
        }
    }

    /// How thick the creature is a share `k` along it from its head.
    fn thick(k: f32) -> f32 {
        9.6 * (1. - 0.75 * ramp(0.35, 1., k)) * (0.82 + 0.18 * ramp(0., 0.12, k))
    }

    /// The creature's back at a share `k` along it from its head, in the crater's
    /// own axes. Under 0 it is in the lake.
    fn back(&self, k: f32) -> V3 {
        let q = TAU * self.t;
        // Swimming, it winds round the lake with its back in humps.
        let bearing = ROUNDS * q - 4.6 * k;
        let hump = (TAU * (2.6 * k - 3. * self.t)).sin();
        let eyes = 1. - ramp(0., 0.07, k);
        let swum = round(
            29. + 5. * (2. * bearing).sin(),
            bearing,
            mix(8. * hump - 1.5, 3.5, eyes) - 5. * ramp(0.75, 1., k),
        );
        // Reared, its neck stands up out of the lake in a crook.
        let up = clamp(1. - k / NECK);
        let sway = (2. * q + 3. * up).sin();
        let crook = ramp(0.72, 1., up);
        let reared = [
            (4. + 13. * (1. - up)) * sway + 5. * (TAU * up).sin(),
            -10. + 14. * (TAU * 0.8 * up).sin() + 20. * crook,
            self.tall * (up - 0.07 * crook * up) - 8. * (1. - ramp(0., 0.12, up)),
        ];
        let by = self.rear * (1. - ramp(0.8 * NECK, 1.2 * NECK, k));
        core::array::from_fn(|axis| mix(swum[axis], reared[axis], by))
    }

    fn spine(&self) -> Vec<V3> {
        (0..=KNOTS)
            .map(|n| self.back(n as f32 / KNOTS as f32))
            .collect()
    }

    /// The creature's body, wherever it is out of the lake: scaled hoops, and the
    /// fins down its back.
    fn body(&self, space: &mut Space, spine: &[V3]) {
        let hide = Finish {
            ink: Ink::Muted,
            face: 0.25,
            edge: 0.44,
            width: 1.,
        };
        // A core under the hide, so the lake does not show through it.
        let core = Finish { edge: 0., ..hide };
        let out = |n: usize| spine[n][2] > -2.;
        let mut from = 0;
        while from < spine.len() {
            let len = (from..spine.len()).take_while(|&n| out(n)).count();
            if len > 1 {
                let run: Vec<V3> = spine[from..from + len]
                    .iter()
                    .map(|&p| self.pose.place(p))
                    .collect();
                let thick =
                    |f: f32| Self::thick((from as f32 + f * (len - 1) as f32) / KNOTS as f32);
                space.pipe(&run, thick, 7, hide);
                space.pipe(&run, |f| 0.9 * thick(f), 7, core);
                self.hoops(space, spine, from..from + len);
                self.fins(space, spine, from..from + len);
            }
            from += len + 1;
        }
    }

    /// The edges of the scales across its near side, along the knots `run`.
    fn hoops(&self, space: &mut Space, spine: &[V3], run: core::ops::Range<usize>) {
        for n in (run.start.max(1)..run.end - 1).step_by(2) {
            let at = self.pose.place(spine[n]);
            let ahead = self.pose.place(spine[n - 1]);
            let hoop = Pose::along(at, ahead);
            let r = 1.02 * Self::thick(n as f32 / KNOTS as f32);
            let near = (0..=12).map(|k| hoop.place(round(r, TAU * k as f32 / 12., 0.)));
            let near: Vec<V3> = near.collect();
            for pair in near.windows(2) {
                if space.sees(pair[0], sub(pair[0], at)) {
                    space.line(pair, 0.36, 0.9, Ink::Muted);
                }
            }
        }
    }

    /// The fins along the knots `run` of its back.
    fn fins(&self, space: &mut Space, spine: &[V3], run: core::ops::Range<usize>) {
        let last = run.end - 1;
        for n in (run.start.max(3)..last).step_by(2) {
            let k = n as f32 / KNOTS as f32;
            let way = unit(sub(spine[n - 1], spine[n + 1]));
            // They stand off its back: up as it swims, behind it when it rears.
            let lean = add([0., 0., 1.], scale([0., -1., 0.], 2.4 * self.rear));
            let off = unit(sub(lean, scale(way, dot(lean, way))));
            let r = Self::thick(k);
            let tall = r * mix(1.1, 0.5, k);
            let at = |along: f32, up: f32| {
                let p = add(spine[n], add(scale(way, along), scale(off, up)));
                self.pose.place(p)
            };
            let fin = [at(4.6, 0.8 * r), at(-4.6, r + tall), at(-3.4, 0.8 * r)];
            space.sheet(&fin, 0.25, Ink::Muted);
            space.line(&fin, 0.58, 1.3, Ink::Muted);
        }
    }

    /// How wide its jaws are open.
    fn gape(&self) -> f32 {
        self.rear * ramp(0.36, 0.44, self.u) * (1. - ramp(0.6, 0.7, self.u))
    }

    /// The axes of its head: Z out along its snout, Y down through its jaw.
    fn skull(&self, spine: &[V3]) -> Pose {
        let swim = unit(sub(spine[0], spine[2]));
        // Reared, it turns to look at the viewer.
        let look = unit([0.25 * (TAU * 2. * self.t).sin(), 1., 0.05]);
        let ahead = unit(core::array::from_fn(|k| mix(swim[k], look[k], self.rear)));
        let [forward, up] = [ahead, [0., 0., 1.]].map(|v| self.pose.aim(v));
        let right = unit(cross(up, forward));
        let base = Pose::along(
            self.pose.place(spine[0]),
            add(self.pose.place(spine[0]), forward),
        );
        // Roll the head level about its own snout.
        let flat = base.aim([1., 0., 0.]);
        let turn = dot(cross(flat, right), forward).atan2(dot(flat, right));
        base.turned([0., 0., 1.], turn)
    }

    /// Its head: a long skull, a jaw that drops, horns swept back, and two eyes.
    fn head(&self, space: &mut Space, spine: &[V3]) {
        let pose = self.skull(spine);
        let bone = Finish {
            ink: Ink::Muted,
            face: 0.25,
            edge: 0.6,
            width: 1.3,
        };
        // Its own up is whichever way along Y leads out of the lake.
        let up = if dot(pose.aim([0., 1., 0.]), self.pose.facing()) > 0. {
            1.
        } else {
            -1.
        };
        let drop = 0.75 * self.gape();
        let (sin, cos) = drop.sin_cos();
        let at = |x: f32, y: f32, z: f32| pose.place([HEAD * x, HEAD * up * y, HEAD * z]);
        let jaw = |x: f32, y: f32, z: f32| at(x, y * cos - z * sin, y * sin + z * cos);
        let core = at(0., 1., 4.);
        let mut plate = |corners: &[V3]| {
            let square = unit(cross(
                sub(corners[1], corners[0]),
                sub(corners[2], corners[0]),
            ));
            let out = if dot(square, sub(corners[0], core)) < 0. {
                scale(square, -1.)
            } else {
                square
            };
            space.plate(corners, out, bone);
            space.face(corners, out, 0.25, Ink::Muted);
        };
        for s in [-1., 1.] {
            plate(&[
                at(0., 8., -3.),
                at(s * 9., 4., -2.),
                at(s * 4., 3., 20.),
                at(0., 5., 19.),
            ]);
            plate(&[
                at(s * 9., 4., -2.),
                at(s * 8., -1., -2.),
                at(s * 3.5, 0., 19.),
                at(s * 4., 3., 20.),
            ]);
            plate(&[
                jaw(s * 7., -1., -2.),
                jaw(s * 3., -1., 17.),
                jaw(0., -5., 15.),
                jaw(0., -6., -1.),
            ]);
        }
        plate(&[
            at(4., 3., 20.),
            at(-4., 3., 20.),
            at(-3.5, 0., 19.),
            at(3.5, 0., 19.),
        ]);
        for s in [-1., 1.] {
            let horn = [
                at(s * 5., 6., -3.),
                at(s * 10., 13., -14.),
                at(s * 15., 13., -24.),
                at(s * 8.5, 5., -4.),
            ];
            space.sheet(&horn, 0.25, Ink::Muted);
            space.line(&horn, 0.6, 1.4, Ink::Muted);
            space.lamp(at(s * 6.4, 6., 5.), 4.6, 0.6, Ink::Primary);
        }
        self.breath(space, &pose, up);
    }

    /// The fire it breathes over the viewer.
    fn breath(&self, space: &mut Space, pose: &Pose, up: f32) {
        let gape = self.gape();
        if gape <= 0.01 {
            return;
        }
        for n in (0..38).step_by(self.craters) {
            let seed = |k: i32| hash(n, k + 60);
            let f = fract(seed(1) + 14. * self.t);
            let spread = 0.5 * seed(2).sqrt();
            let turn = TAU * seed(3);
            let at = |f: f32| {
                let r = 2. + 84. * f * spread;
                // It falls as it goes.
                let sink = -4. - 0.35 * 84. * f * f;
                pose.place([
                    r * turn.cos(),
                    up * (sink + 0.6 * r * turn.sin()),
                    16. + 74. * f,
                ])
            };
            let a = 0.6 * gape * (1. - f).powf(0.7);
            space.line(&[at(f), at(f + 0.16)], a, 2.2 * (1. - 0.6 * f), Ink::Muted);
        }
        let mouth = pose.place([0., -3. * up, 15.]);
        space.lamp(mouth, 11., 0.6 * gape, Ink::Primary);
    }

    /// The fire thrown up about it as it leaves the lake and as it goes back.
    fn splash(&self, space: &mut Space) {
        for (start, end) in [(0.1, 0.42), (0.72, 1.)] {
            let f = clamp((self.u - start) / (end - start));
            let a = self.rear.max(0.25 * self.load) * (1. - f) * ramp(0., 0.08, f);
            if a <= 0.01 || self.rear <= 0. {
                continue;
            }
            for n in 0..20 {
                let seed = |k: i32| hash(n, k + 70);
                let bearing = TAU * (n as f32 + seed(1)) / 20.;
                let at = |f: f32| {
                    let up = mix(60., 130., seed(2)) * f * (1. - f);
                    let out = 9. + mix(20., 36., seed(3)) * f;
                    self.pose.place(add(round(out, bearing, up), [0., -6., 0.]))
                };
                space.line(&[at(f), at((f + 0.07).min(1.))], a.min(0.6), 2., Ink::Muted);
            }
        }
    }

    /// The radius a file starts at: as far down the mountain as the gap shows.
    fn foot(&self) -> f32 {
        let shown = |r: f32| {
            let (_, y) = seen(self.pose.place(self.ground(r, BREACH + 26. / r, 0.))).0;
            y < f64::from(0.5 * self.high - 9.)
        };
        let mut r = FOOT - 6.;
        while r > RIM && !shown(r) {
            r -= 3.;
        }
        r
    }

    /// Where beacon `j` of `n` stands, in the crater's own axes: up a bank of the
    /// river from the foot, then round the rim. Even ones are on the left.
    fn stand(&self, j: usize, n: usize) -> V3 {
        let side = if j.is_multiple_of(2) { 1. } else { -1. };
        let foot = self.foot();
        let bank = foot - RIM;
        // The two files stop just short of each other at the back.
        let round = (0.48 * TAU - 0.42) * RIM - 21. - 0.2 * bank;
        let file = n.div_ceil(2).max(1) as f32;
        let gone = (bank + round) * ((j / 2) as f32 + 0.3) / file;
        // The bank leads out onto the rim round a corner.
        let r = RIM + (bank - gone).max(0.);
        let aside = 0.42 * RIM * ramp(0., 1.2 * bank + 12., gone) + (gone - 0.8 * bank).max(0.);
        let bearing = BREACH + side * ((21. + aside) / r).min(0.485 * TAU);
        // In a crowd every other one stands on the ledge inside, so no two marks touch.
        let out = if n > 24 && !(j / 2).is_multiple_of(2) {
            -15. * ramp(0., 6., RIM + 6. - r)
        } else {
            0.
        };
        self.ground(r + out, bearing, 0.)
    }

    /// Where the mark of beacon `j` of `n` is, at the top of its post.
    fn lamp(&self, j: usize, n: usize) -> V3 {
        let tall = if n > 24 { 9. } else { 13. };
        self.pose.place(add(self.stand(j, n), [0., 0., tall]))
    }

    /// Smoke off the lake, in puffs that swell and lean as they climb.
    fn smoke(&self, space: &mut Space) {
        const PUFFS: usize = 9;
        space.part(Part::Atmosphere, |space| {
            for n in 0..PUFFS {
                let up = fract(n as f32 / PUFFS as f32 + self.t);
                let seed = |k: i32| hash(n as i32 + 10 * self.i as i32, k + 110);
                let lean = 34. * up * up + 16. * (TAU * (0.8 * up + seed(1))).sin() * up;
                let at = [
                    lean + 14. * (seed(2) - 0.5),
                    -26. - 16. * up,
                    1.12 * self.tall * up,
                ];
                let shown = ramp(0., 0.16, up) * (1. - ramp(0.55, 1., up));
                let puff = Finish {
                    ink: Ink::Primary,
                    face: 0.17 * (1. + 0.4 * self.heat) * shown,
                    edge: 0.,
                    width: 1.,
                };
                let pose = self.pose.moved(at).turned([0., 0., 1.], TAU * seed(3));
                space.gem(&pose, mix(9., 27., up), puff);
            }
        });
    }

    /// Embers going up from the lake.
    fn embers(&self, space: &mut Space) {
        space.part(Part::Atmosphere, |space| {
            // Craters that share a panel share its shapes.
            for n in (0..24).step_by(self.craters) {
                let seed = |k: i32| hash(n + 40 * self.i as i32, k + 90);
                let up = fract(seed(1) + self.t * (1 + n % 3) as f32);
                let r = LAKE * seed(2).sqrt() * (1. + 0.6 * up);
                let bearing = TAU * (seed(3) + 0.4 * up);
                let at = self.pose.place(round(r, bearing, 1.1 * self.tall * up));
                let a = 0.55 * ramp(0., 0.1, up) * (1. - up);
                space.dot(at, 1.2 + 1.3 * seed(4), a, Ink::Muted);
            }
        });
    }
}

#[cfg(test)]
mod tests;
