//! Stillwater: one drop falls into a drowned cistern, and its rings reach every
//! lamp afloat on it.
//!
//! The drop comes down a shaft of light from the open roof. It throws up a crown,
//! a column of water stands where it fell, and the bead that breaks off the top
//! drops back and starts a second ring. The rings run out over the whole pool,
//! and each lamp and lily pad rides over them as they pass. Later a smaller drop
//! falls to one side. Then the water lies still again.
//!
//! Each counted agent is a paper lamp on a float, blocked first in the near rows.
//! A working lamp lays rings of its own, and the harder the fleet works, the more
//! the roof drips.

use super::deck::{Berth, berths, crew, finish};
use super::depth::mix;
use crate::ambient::{
    bench::Bench,
    draw::{G, Ink, Part},
    space::{Pose, Space, V3, add, near, round},
    stage::{TAU, clamp, fract, hash, ramp},
};
use core::f32::consts::PI;
use spaceport_client::protocol::AgentStatus;

/// How far above the water's own level it is seen from, in radians.
const TILT: f32 = 0.62;
/// When the first drop lands, when the bead it throws up does, and when the
/// second drop does.
const DROP: f32 = 0.14;
const BEAD: f32 = 0.165;
const SECOND: f32 = 0.62;
/// How far a ring runs in a loop, how long it lasts, how long its waves are and
/// how many of them travel together.
const SPEED: f32 = 540.;
const LIFE: f32 = 0.52;
const WAVE: f32 = 8.6;
const PACKET: f32 = 25.;
/// How high the first drop heaps the water.
const BLOW: f32 = 15.;
const PADS: usize = 11;
/// How high the ledge round the pool stands over the water.
const LEDGE: f32 = 9.;

pub(super) fn plot(g: &mut G, bench: Bench) {
    for berth in berths(bench, (900., 900.), (1, 1), (232., 220.)) {
        Pool::at(g.t, bench.load() as f32, &berth).draw(g, &berth);
    }
}

/// The cistern at one instant. The deck's X runs right, its Y toward the viewer
/// and its Z up out of the water.
struct Pool {
    t: f32,
    load: f32,
    /// Half the gap.
    half: (f32, f32),
    /// Half the pool across and along.
    wide: f32,
    long: f32,
    n: usize,
    rows: usize,
    deck: Pose,
}

/// Something that struck the water: where, how long ago as a share of the loop,
/// and how hard.
struct Blow {
    at: (f32, f32),
    since: f32,
    force: f32,
}

impl Pool {
    fn at(t: f32, load: f32, berth: &Berth) -> Self {
        let (across, down) = berth.half;
        let (sin, cos) = TILT.sin_cos();
        // The near edge of the water lies along the foot of the gap.
        let long = (down * 340. / (340. * sin + down * cos)).min(330.);
        let wide = 0.86 * across;
        let n = berth.marks.len();
        let rows = (n as f32 * 1.1 * long / wide).sqrt().round() as usize;
        let sway = TAU * t;
        Self {
            t,
            load,
            half: berth.half,
            wide,
            long,
            n,
            rows: rows.clamp(1, n.max(1)),
            deck: Pose::FRONT
                .turned([1., 0., 0.], PI / 2. - TILT - 0.025 * sway.cos())
                .turned([0., 0., 1.], 0.025 * sway.sin()),
        }
    }

    fn draw(&self, g: &mut G, berth: &Berth) {
        let mut space = Space::behind(Vec::new());
        self.hall(&mut space);
        self.ledges(&mut space);
        self.water(&mut space);
        self.light(&mut space);
        self.rings(&mut space);
        self.drips(&mut space);
        self.pads(&mut space);
        self.splash(&mut space);
        for j in 0..self.n {
            self.lamp(&mut space, j, berth.marks.get(j));
        }
        let r = (0.5 * self.size()).clamp(3.2, 4.8);
        crew(g, berth.bench, space, berth.marks, r, |j| self.mark(j));
    }

    /// Everything that has struck the water.
    fn blows(&self) -> [Blow; 3] {
        let since = |when: f32| fract(self.t - when);
        [
            Blow {
                at: self.under(),
                since: since(DROP),
                force: BLOW,
            },
            Blow {
                at: self.under(),
                since: since(DROP + BEAD),
                force: 0.5 * BLOW,
            },
            Blow {
                at: self.aside(),
                since: since(SECOND),
                force: 0.65 * BLOW,
            },
        ]
    }

    /// Where the first drop lands, and the second.
    fn under(&self) -> (f32, f32) {
        (0., 0.06 * self.long)
    }

    fn aside(&self) -> (f32, f32) {
        (0.46 * self.wide, 0.42 * self.long)
    }

    /// How much of a ring is left `since` its blow.
    fn left(since: f32) -> f32 {
        ramp(0., 0.025, since) * (1. - clamp(since / LIFE)).powf(1.4)
    }

    /// How high the water stands at a point of the pool.
    fn height(&self, x: f32, y: f32) -> f32 {
        let swell = 0.5 * (0.045 * x + TAU * self.t).sin() * (0.06 * y - TAU * self.t).cos();
        self.blows().iter().fold(swell, |sum, blow| {
            let left = Self::left(blow.since);
            if left <= 0. {
                return sum;
            }
            let r = (x - blow.at.0).hypot(y - blow.at.1);
            let from = r - SPEED * blow.since;
            // The waves follow the front rather than run before it.
            let packet = (-((from + 0.6 * PACKET) / PACKET).powi(2)).exp();
            sum + blow.force * left * packet * (from / WAVE).cos() / (1. + r / 90.).sqrt()
        })
    }

    /// The stage's point on the water, `over` it.
    fn on(&self, x: f32, y: f32, over: f32) -> V3 {
        self.deck.place([x, y, self.height(x, y) + over])
    }

    /// The axes of a thing afloat at a point of the pool, leaning as the water
    /// under it does.
    fn afloat(&self, x: f32, y: f32) -> Pose {
        let slope = |dx: f32, dy: f32| {
            (self.height(x + dx, y + dy) - self.height(x - dx, y - dy)) / (2. * (dx + dy))
        };
        self.deck
            .moved([x, y, self.height(x, y)])
            .turned([0., 1., 0.], -0.8 * slope(5., 0.))
            .turned([1., 0., 0.], 0.8 * slope(0., 5.))
    }

    /// Whether a crowd of lamps shares a gap wider than it is tall, where each is
    /// drawn small and the water between them hardly shows.
    fn packed(&self) -> bool {
        self.n > 20 && self.half.1 < 0.8 * self.half.0
    }

    /// How large a lamp is, so a crowd of them still has water between.
    fn size(&self) -> f32 {
        let each = 4. * self.wide * self.long / self.n.max(1) as f32;
        (0.18 * each.sqrt()).clamp(6., 12.)
    }

    /// Where lamp `j` is now, a little adrift of its berth.
    fn place(&self, j: usize) -> (f32, f32) {
        let (x, y) = self.berth(j);
        let q = TAU * (self.t + hash(j as i32, 3));
        (x + 1.6 * q.sin(), y + 1.6 * q.cos())
    }

    /// Where lamp `j` is moored: in staggered rows, the first nearest, all of them
    /// clear of where the drop falls.
    fn berth(&self, j: usize) -> (f32, f32) {
        let (row, k) = (j % self.rows, j / self.rows);
        let on = (self.n - row).div_ceil(self.rows);
        let f = (row as f32 + 0.5) / self.rows as f32;
        // The rows are spaced as the viewer sees them, wider apart up close.
        let (sin, cos) = TILT.sin_cos();
        let down = |share: f32| {
            let y = share * self.long;
            y * sin * near(y * cos)
        };
        let seen = mix(down(0.88), down(-0.94), f);
        let mut y = 340. * seen / (340. * sin + seen * cos);
        let stagger = if row.is_multiple_of(2) { 0.25 } else { -0.25 };
        let u = (k as f32 + 0.5 + if on > 1 { stagger } else { 0.8 * stagger }) / on as f32;
        let edge = self.deck.place([0., y, 0.])[2];
        let reach = ((self.half.0 - 18.) / near(edge)).min(self.wide - 11.);
        let mut x = reach * (2. * u - 1.);
        // The nearest are eased aside, and the ones beyond hardly at all.
        let (dx, dy) = (x - self.under().0, y - self.under().1);
        let r = dx.hypot(dy).max(1.);
        let room = (3.6 * self.size()).min(34.);
        let clear = r.hypot(room) / r;
        x = (self.under().0 + dx * clear).clamp(-reach, reach);
        y = (self.under().1 + dy * clear).clamp(-0.92 * self.long, 0.88 * self.long);
        (x, y)
    }

    /// Where agent `j`'s mark burns: in its lamp, over the float.
    fn mark(&self, j: usize) -> V3 {
        let (x, y) = self.place(j);
        self.afloat(x, y).place([0., 0., 1.05 * self.size()])
    }

    /// One lamp: a float cut from a leaf, a paper shade on three ribs, the light
    /// it lays on the water and the rings a working one throws.
    fn lamp(&self, space: &mut Space, j: usize, status: AgentStatus) {
        let (x, y) = self.place(j);
        let size = self.size();
        let pose = self.afloat(x, y);
        // A crowd's lamps are small, so each is cut plainer.
        let crowd = self.n > 20;
        let (sides, ribs, dashes) = if crowd { (5, 0, 1) } else { (8, 6, 3) };
        let raft = [(0.5, -0.12), (1.15, 0.), (1.22, 0.22)].map(|(r, z)| (size * r, size * z));
        let raft = &raft[usize::from(crowd)..];
        space.lathe(&pose, raft, sides, finish(Ink::Primary, 0.24, 0.52, 1.1));
        let shade = [(0.5, 0.3), (0.78, 0.95), (0.5, 1.7)].map(|(r, z)| (size * r, size * z));
        let paper = finish(Ink::Muted, 0.24, 0.55, 1.);
        if self.packed() {
            // These shades are too small to show a waist.
            space.lathe(&pose, &[shade[1], shade[2]], 4, paper);
        } else {
            space.lathe(&pose, &shade, if crowd { 5 } else { 6 }, paper);
        }
        for rib in 0..ribs {
            let turn = TAU * rib as f32 / ribs as f32;
            let bent = shade.map(|(r, z)| pose.place(round(r, turn, z)));
            if space.sees(bent[1], pose.aim(round(1., turn, 0.))) {
                space.line(&bent, 0.5, 1., Ink::Muted);
            }
        }
        // The reflection hangs under it, broken by whatever ripple is passing.
        for n in 0..dashes {
            let f = n as f32 + 1.;
            let shake = 1.6 * (TAU * 3. * self.t + 2. * f + j as f32).sin();
            let half = size * (0.75 - 0.17 * f);
            let row = y + size * (0.9 + 0.55 * f);
            let dash = [-1., 1.].map(|s| self.on(x + s * half + shake, row, 0.3));
            space.line(&dash, 0.5 - 0.1 * f, 1.3, Ink::Muted);
        }
        if status == AgentStatus::Working {
            let gone = fract(4. * self.t + 0.37 * j as f32);
            let a = 0.6 * ramp(0., 0.15, gone) * (1. - gone);
            self.hoop(space, (x, y), size * (1.3 + 1.9 * gone), a);
        }
    }

    /// A small ring on the water, in one stroke.
    fn hoop(&self, space: &mut Space, (x, y): (f32, f32), r: f32, a: f32) {
        const STEPS: usize = 16;
        let ring: [V3; STEPS + 1] = core::array::from_fn(|n| {
            let (sin, cos) = (TAU * n as f32 / STEPS as f32).sin_cos();
            self.on(x + r * cos, y + r * sin, 0.3)
        });
        space.line(&ring, a, 1., Ink::Muted);
    }

    /// The water: a lit skin, ruled across so its waves are read against the
    /// stone, and brightest where a ring lifts it.
    fn water(&self, space: &mut Space) {
        let most = if self.packed() { 18 } else { 32 };
        let across = ((self.wide / 8.) as usize).clamp(14, most);
        // A crowd's lamps take the room in the frame's budget a row would.
        let rows = match self.n {
            0..=20 => 16,
            21..=30 => 15,
            _ => 12,
        };
        let along = ((self.long / 8.) as usize).clamp(12, rows);
        let at = |u: f32, v: f32| {
            let (x, y) = (self.wide * (2. * u - 1.), self.long * (2. * v - 1.));
            self.on(x, y, 0.)
        };
        space.drape((across, along), at, finish(Ink::Primary, 0.21, 0., 1.));
        for row in 0..=along {
            let v = row as f32 / along as f32;
            for piece in 0..across / 2 {
                let u = |n: usize| (2 * piece + n) as f32 / across as f32;
                let points = [0, 1, 2].map(|n| at(u(n), v));
                let (x, y) = (self.wide * (2. * u(1) - 1.), self.long * (2. * v - 1.));
                let stirred = clamp(0.22 * self.height(x, y).abs());
                space.line(&points, 0.15 + 0.4 * stirred, 1., Ink::Primary);
            }
        }
    }

    /// The crest of each ring, drawn whole as it runs out, as far as the stone.
    fn rings(&self, space: &mut Space) {
        for blow in self.blows() {
            let left = Self::left(blow.since);
            if left <= 0.01 {
                continue;
            }
            for crest in 0..3 {
                let r = SPEED * blow.since - TAU * WAVE * crest as f32;
                if r < 4. {
                    continue;
                }
                let a = left.sqrt() * blow.force / BLOW / (1. + 0.6 * crest as f32);
                const STEPS: usize = 60;
                for from in (0..STEPS).step_by(5) {
                    let point = |n: usize| {
                        let (sin, cos) = (TAU * n as f32 / STEPS as f32).sin_cos();
                        (blow.at.0 + r * cos, blow.at.1 + r * sin)
                    };
                    let (x, y) = point(from + 2);
                    if x.abs() > self.wide || y.abs() > self.long {
                        continue;
                    }
                    let run: [V3; 6] = core::array::from_fn(|n| {
                        let (x, y) = point(from + n);
                        self.on(x, y, 0.6)
                    });
                    space.line(&run, 0.75 * a, 1.7, Ink::Primary);
                }
            }
        }
    }

    /// The drops on their way down, and the crown, the column and the bead the
    /// first of them throws up.
    fn splash(&self, space: &mut Space) {
        const FALL: f32 = 0.065;
        for (at, when, r) in [(self.under(), DROP, 6.2), (self.aside(), SECOND, 4.2)] {
            let before = fract(when - self.t);
            if before < FALL {
                let high = 235. * (1. - (1. - before / FALL).powi(2));
                let drop = self.deck.moved([at.0, at.1, high + r]);
                let shape = [
                    (0., -r),
                    (0.8 * r, -0.4 * r),
                    (r, 0.3 * r),
                    (0.5 * r, 1.3 * r),
                    (0., 2.8 * r),
                ];
                space.lathe(&drop, &shape, 7, finish(Ink::Muted, 0.26, 0.6, 1.2));
                let trail = [
                    drop.place([0., 0., 3. * r]),
                    drop.place([0., 0., 3. * r + 0.35 * high]),
                ];
                space.line(&trail, 0.4, 1.4, Ink::Muted);
            }
        }
        for (blow, size) in self.blows().iter().zip([1.45, 0.5, 1.]) {
            self.crown(space, blow, size);
        }
        let since = fract(self.t - DROP);
        let rise = (since - 0.045) / (BEAD - 0.045);
        if !(0. ..1.).contains(&rise) {
            return;
        }
        // The column climbs, thins to a neck and lets its head go.
        let (x, y) = self.under();
        let foot = self.deck.moved([x, y, 0.]);
        let tall = 84. * (PI * rise.powf(0.8)).sin().max(0.);
        let neck = 1. - ramp(0.45, 0.75, rise);
        let stem = tall * mix(0.45, 0.94, neck);
        let column = [
            (14., 0.),
            (7., 0.14 * stem),
            (4.4, 0.5 * stem),
            (0.8 + 3. * neck, stem),
        ];
        space.lathe(&foot, &column, 8, finish(Ink::Muted, 0.26, 0.55, 1.1));
        let head = foot.moved([0., 0., tall.max(3.)]);
        space.ball(&head, 6.4, 8, finish(Ink::Muted, 0.26, 0.6, 1.));
        space.lamp(head.at, 15., 0.5 * (PI * rise).sin(), Ink::Muted);
    }

    /// The crown a blow throws up: a flaring wall of water and the beads that
    /// leave its points.
    fn crown(&self, space: &mut Space, blow: &Blow, size: f32) {
        const POINTS: usize = 10;
        let gone = blow.since / 0.075;
        if gone >= 1. {
            return;
        }
        let foot = self.deck.moved([blow.at.0, blow.at.1, 0.]);
        let up = size * 27. * (PI * gone.powf(0.7)).sin();
        let r = size * mix(9., 24., gone.sqrt());
        let a = 1. - ramp(0.7, 1., gone);
        let at = |n: usize, high: f32| {
            let tip = if n.is_multiple_of(2) { 1. } else { 0.56 };
            foot.place(round(
                r * (1. + 0.5 * high),
                PI * n as f32 / POINTS as f32,
                up * high * tip,
            ))
        };
        for n in 0..2 * POINTS {
            let wall = [at(n, 0.), at(n + 1, 0.), at(n + 1, 1.), at(n, 1.)];
            space.sheet(&wall, 0.34 * a, Ink::Muted);
            space.line(&[at(n, 1.), at(n + 1, 1.)], 0.6 * a, 1.5, Ink::Muted);
            if n % 2 == 0 {
                let out = r * (1.5 + 0.7 * gone);
                let high = up * (1.15 + 0.5 * gone) + size * 6. * gone;
                let bead = foot.place(round(out, PI * n as f32 / POINTS as f32, high));
                space.dot(bead, 2.6 * size + 0.8, 0.6 * a, Ink::Muted);
            }
        }
    }

    /// Small drips from the roof, more of them the harder the fleet works.
    fn drips(&self, space: &mut Space) {
        let count = 3 + (6. * self.load).round() as usize;
        for n in 0..count {
            let seed = |k: i32| hash(n as i32, k + 30);
            let at = (
                1.8 * self.wide * (seed(1) - 0.5),
                1.8 * self.long * (seed(2) - 0.5),
            );
            let gone = fract(2. * self.t + seed(3));
            if gone < 0.4 {
                let a = 0.5 * ramp(0., 0.04, gone) * (1. - gone / 0.4);
                self.hoop(space, at, 2. + 42. * gone, a);
            } else if gone > 0.9 {
                let high = 150. * (1. - gone) / 0.1;
                let line = [high, high + 9.].map(|z| self.deck.place([at.0, at.1, z]));
                space.line(&line, 0.4, 1., Ink::Muted);
            }
        }
    }

    /// Lily pads along the stone, each a leaf with a notch, riding the water.
    fn pads(&self, space: &mut Space) {
        const CUTS: usize = 12;
        for n in 0..PADS {
            let seed = |k: i32| hash(n as i32, k + 50);
            let side = if n.is_multiple_of(2) { -1. } else { 1. };
            let r = 8. + 8. * seed(1);
            let y = self.long * (0.86 - 1.7 * (n as f32 + 0.4 * seed(2)) / PADS as f32);
            let x = side * (self.wide - r - 1. - 12. * seed(3));
            // A leaf is left out where a lamp already lies.
            let taken = (0..self.n).any(|j| {
                let (u, v) = self.berth(j);
                (u - x).hypot(0.7 * (v - y)) < r + 1.6 * self.size()
            });
            if taken {
                continue;
            }
            let pose = self.afloat(x, y);
            let turn = TAU * seed(4) + 0.3 * (TAU * (self.t + seed(5))).sin();
            let edge = |k: usize| {
                let angle = turn + 0.25 + (TAU - 0.5) * k as f32 / CUTS as f32;
                pose.place(round(r, angle, 0.8 + 0.8 * (3. * angle).sin()))
            };
            let mut leaf: Vec<V3> = (0..=CUTS).map(edge).collect();
            leaf.push(pose.place([0., 0., 0.5]));
            space.sheet(&leaf, 0.24, Ink::Primary);
            leaf.push(leaf[0]);
            space.line(&leaf, 0.5, 1.2, Ink::Primary);
            for vein in (3..CUTS).step_by(3) {
                space.line(&[pose.at, edge(vein)], 0.26, 0.8, Ink::Primary);
            }
        }
    }

    /// The ledges either side of the pool: a lip over the water and paving.
    fn ledges(&self, space: &mut Space) {
        let stone = finish(Ink::Primary, 0.2, 0.42, 1.);
        let blocks = ((self.long / 30.) as usize).clamp(5, 14);
        for side in [-1., 1.] {
            for n in 0..blocks {
                let step = 2. * self.long / blocks as f32;
                let y = -self.long + step * (n as f32 + 0.5);
                let low = 1.5 * hash(n as i32, side as i32 + 9);
                let at = self
                    .deck
                    .moved([side * (self.wide + 19.), y, LEDGE - 7. - low]);
                space.block(&at, [19., 0.48 * step, 7.], stone);
            }
        }
        let back = self.deck.moved([0., -self.long - 14., LEDGE - 7.]);
        space.block(&back, [self.wide + 38., 14., 7.], stone);
    }

    /// The hall behind the pool: a row of columns under arches, another row
    /// beyond it, and stumps on the ledges where columns have fallen.
    fn hall(&self, space: &mut Space) {
        let bays = ((self.wide / 40.) as usize).clamp(3, 9);
        let step = 2. * (self.wide + 20.) / bays as f32;
        let tall = (0.56 * self.half.1).clamp(60., 250.);
        for (row, back) in [(0_usize, 20.), (1, 78.)] {
            // It stands in the far haze, so it is drawn stronger to be read there.
            let a = 2.2 - 0.8 * row as f32;
            let y = -self.long - back;
            let shift = 0.5 * step * row as f32;
            for n in 0..=bays {
                let x = -self.wide - 20. + step * n as f32 + shift;
                let foot = self.deck.moved([x, y, LEDGE]);
                let r = 0.12 * step + 1.5;
                let shaft = [
                    (1.5 * r, 0.),
                    (r, 7.),
                    (0.86 * r, tall - 9.),
                    (1.5 * r, tall),
                ];
                space.lathe(
                    &foot,
                    &shaft[row..],
                    7,
                    finish(Ink::Primary, 0.24 * a, 0.42 * a, 1.),
                );
                if n == bays {
                    continue;
                }
                // The arch springs from one column's head to the next.
                for (rise, a, width) in [(0., 0.6 * a, 1.6), (6., 0.4 * a, 1.1)] {
                    let half = 0.5 * step;
                    let arch = |f: f32| {
                        let (sin, cos) = (PI * f).sin_cos();
                        let (along, up) = (half - (half - r + rise) * cos, (half - r + rise) * sin);
                        self.deck.place([x + along, y, LEDGE + tall + up])
                    };
                    space.curve((12, 12), arch, a, width, Ink::Primary);
                }
            }
        }
        for (side, along, high) in [(-1., -0.38, 34.), (1., 0.1, 20.)] {
            let stump = self
                .deck
                .moved([side * (self.wide + 16.), along * self.long, LEDGE]);
            let shaft = [(11., 0.), (11., 4.), (7.5, 8.), (7., high), (4., high + 3.)];
            space.lathe(&stump, &shaft, 7, finish(Ink::Primary, 0.24, 0.46, 1.));
        }
    }

    /// The light down the open roof, and the pool of it on the water.
    fn light(&self, space: &mut Space) {
        let (x, y) = self.under();
        space.part(Part::Atmosphere, |space| {
            const SIDES: usize = 12;
            let breath = 0.85 + 0.15 * (TAU * self.t).cos();
            for n in 0..SIDES {
                let at = |n: usize, r: f32, z: f32| {
                    let ring = round(r, TAU * n as f32 / SIDES as f32, z);
                    self.deck.place(add([x, y, 0.], ring))
                };
                for (low, high, a) in [(0., 80., 0.12), (80., 170., 0.16)] {
                    let wide = |z: f32| 40. - 0.12 * z;
                    let wall = [
                        at(n, wide(low), low),
                        at(n + 1, wide(low), low),
                        at(n + 1, wide(high), high),
                        at(n, wide(high), high),
                    ];
                    space.sheet(&wall, a * breath, Ink::Muted);
                }
            }
            let motes = if self.n > 30 { 10 } else { 20 };
            for n in 0..motes {
                let seed = |k: i32| hash(n, k + 70);
                let fall = fract(seed(1) + self.t);
                let turn = TAU * (seed(2) + self.t);
                let at = add(
                    [x, y, 170. * (1. - fall)],
                    round(36. * seed(3).sqrt(), turn, 0.),
                );
                let a = 0.6 * (PI * fall).sin().max(0.) * (0.5 + 0.5 * seed(4));
                space.dot(self.deck.place(at), 1.4, a, Ink::Muted);
            }
        });
    }
}

#[cfg(test)]
mod tests;
