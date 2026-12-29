//! Keel: the fleet flies a winding gorge in formation behind one lead ship.
//!
//! The rock comes at the viewer and the gorge swings from side to side. The lead
//! leans into each bend before it gets there and the whole formation leans with
//! it. Gates stand across the gorge, and the formation threads every one. On the
//! reveal the engines open up and lights race along the floor to the horizon.
//!
//! Each counted agent is an escort with a place of its own in the formation,
//! blocked first and nearest the lead. While anyone is blocked, a warning lamp
//! burns on either post of every gate.

use super::support::story;
use crate::ambient::{
    bench::{
        Bench, show,
        solid::{badge, glow, mix},
    },
    draw::{G, Ink, Part},
    space::{Finish, Pose, Space, V3, add, cross, dot, near, scale, sub, unit},
    stage::{TAU, clamp, hash, ramp},
};
use spaceport_client::protocol::AgentStatus;

/// The rows the rock is cut into along the gorge and how far apart they are, the
/// nearest first, and the columns either side of its middle.
const ROWS: usize = 27;
const ROW: f32 = 34.;
const NEAREST: f32 = 214.;
const COLUMNS: usize = 13;
/// The rows after which the gorge repeats, and how many times it does in a loop.
const PERIOD: usize = 42;
const LAPS: usize = 2;
/// The rows from one gate to the next.
const GATE: usize = 14;
/// How far under the lead ship the floor of the gorge lies.
const FLOOR: f32 = 62.;
/// Half the width of the floor.
const BED: f32 = 50.;
/// Where the foot of the wall stands among the columns, as a share of the way out.
const FOOT: f32 = 3. / 13.;
/// How far toward the viewer the lead ship flies.
const LEAD: f32 = 26.;
/// The lead ship's corners: X to the right, Y down and Z out of its tail.
const NOSE: V3 = [0., 1., -46.];
const SPINE: V3 = [0., -9., 6.];
const TAIL: V3 = [0., -4., 22.];
const TIP: V3 = [43., 5., 24.];
const ROOT: V3 = [13., 2., 16.];
const BELLY: V3 = [0., 7., 12.];
const FIN: [V3; 3] = [[11., -2., 4.], [16., -19., 25.], [12., -1., 20.]];

pub(super) fn plot(g: &mut G, bench: Bench) {
    let story = story(g, bench);
    let run = Run::at(
        g.t,
        bench.load() as f32,
        story.e as f32,
        (bench.across() as f32, bench.down() as f32),
    );
    let marks = bench.marks();
    let n = marks.len();
    let mut space = Space::behind(Vec::new());
    run.sky(&mut space);
    run.sun(&mut space);
    run.rock(&mut space);
    run.lights(&mut space);
    run.gates(&mut space, bench.count(AgentStatus::Blocked) > 0);
    run.lead(&mut space);
    let beat = 0.5 + 0.5 * (4. * TAU * run.t).sin();
    let r = if n > 24 { 3.3 } else { 4.2 };
    for j in 0..n {
        run.escort(&mut space, j, n);
        glow(&mut space, run.post(j, n), r, marks.get(j), beat);
    }
    show(g, bench, space);
    for j in 0..n {
        badge(g, bench, run.post(j, n), r, marks.get(j));
    }
}

/// The run down the gorge at one instant.
struct Run {
    t: f32,
    load: f32,
    /// How far the engines have opened up.
    open: f32,
    half: (f32, f32),
    /// How much deeper than life the gorge is cut, so a tall gap is filled.
    deep: f32,
    /// The rock as the viewer sees it, pitched to look down the gorge.
    world: Pose,
    /// How many rows of it have gone by.
    gone: f32,
}

impl Run {
    fn at(t: f32, load: f32, open: f32, half: (f32, f32)) -> Self {
        let gone = t * (PERIOD * LAPS) as f32;
        let run = Self {
            t,
            load,
            open,
            half,
            deep: (half.1 / (1.2 * half.0)).powf(1.4).clamp(1., 2.6),
            world: Pose::FRONT,
            gone,
        };
        // A tall gap looks farther down on the gorge, so the rock fills it.
        let pitch = 0.2 + 0.16 * clamp(half.1 / half.0 - 0.8);
        let world = Pose::FRONT
            .turned([0., 0., 1.], -0.3 * run.bank())
            .turned([1., 0., 0.], -pitch);
        Self { world, ..run }
    }

    /// How far the gorge has swung aside `row` rows along it.
    fn bend(row: f32) -> f32 {
        let turn = TAU * row / PERIOD as f32;
        40. * turn.sin() + 17. * (2. * turn + 1.1).sin()
    }

    /// The row of the gorge now `z` toward the viewer.
    fn row(&self, z: f32) -> f32 {
        self.gone + (NEAREST - z) / ROW
    }

    /// How far aside the viewer follows, a little short of the lead.
    fn follow(&self) -> f32 {
        0.72 * Self::bend(self.row(LEAD))
    }

    /// How far over the lead leans, in radians: into the bend two rows ahead.
    fn bank(&self) -> f32 {
        let row = self.row(LEAD) + 2.;
        (0.05 * (Self::bend(row + 1.5) - Self::bend(row - 1.5))).clamp(-0.62, 0.62)
    }

    /// The rock's height over the floor `aside` from the middle of the gorge at
    /// whole row `row`.
    fn rise(aside: f32, row: usize) -> f32 {
        let row = (row % PERIOD) as f32;
        let turn = TAU * row / PERIOD as f32;
        let side = if aside < 0. { 1.7 } else { 0. };
        let wall = ramp(BED, BED + 44., aside.abs());
        let ledge = 0.26 * (3. * turn + side).sin() + 0.24 * (8. * turn + 2. * side).cos();
        let back = 0.62 * ramp(BED + 50., 300., aside.abs());
        let rough = 30. * (0.061 * aside + 5. * turn).sin() * (0.043 * aside - 11. * turn).cos();
        // A shelf half way up breaks the wall into two drops.
        let shelf = 0.2 * (TAU * wall).sin();
        (wall + shelf) * 108. * (1. + ledge + back) + wall * rough
    }

    /// The stage's point of the rock `x` from the lead's line, `up` over the
    /// floor and `z` toward the viewer.
    fn ground(&self, x: f32, up: f32, z: f32) -> V3 {
        self.world
            .place([x - self.follow(), self.deep * (FLOOR - up), z])
    }

    /// How strongly a thing `z` toward the viewer shows: it comes up out of the
    /// far haze, and goes before it reaches the viewer's eye.
    fn shown(z: f32) -> f32 {
        let far = NEAREST - ROWS as f32 * ROW;
        ramp(far, far + 7. * ROW, z) * (1. - ramp(NEAREST - ROW, NEAREST, z))
    }

    /// The rock itself: lit faces, a ridge along each row, and the edge of the
    /// floor on either side.
    fn rock(&self, space: &mut Space) {
        let first = self.gone.floor();
        let slip = self.gone - first;
        // The columns stand closer over the walls than out on the tableland.
        let reach = 330. * (self.half.0 / 116.).max(1.);
        let aside = |c: usize| {
            let v = c as f32 / COLUMNS as f32 * 2. - 1.;
            v.signum()
                * mix(
                    BED * v.abs() / FOOT,
                    reach,
                    ramp(FOOT, 1.4, v.abs()).powf(1.6) / ramp(FOOT, 1.4, 1.).powf(1.6),
                )
        };
        let z = |k: usize| NEAREST - (k as f32 - slip) * ROW;
        let knots: Vec<Vec<V3>> = (0..=ROWS)
            .map(|k| {
                let row = first as usize + k;
                let middle = Self::bend(row as f32);
                (0..=COLUMNS)
                    .map(|c| self.ground(middle + aside(c), Self::rise(aside(c), row), z(k)))
                    .collect()
            })
            .collect();
        for k in 0..ROWS {
            let a = Self::shown(z(k) - 0.5 * ROW);
            for c in 0..COLUMNS {
                let cell = [
                    knots[k][c],
                    knots[k][c + 1],
                    knots[k + 1][c + 1],
                    knots[k + 1][c],
                ];
                space.sheet(&cell, 0.25 * a, Ink::Primary);
            }
            let ridge = Self::shown(z(k));
            for run in knots[k].windows(2) {
                space.line(run, 0.44 * ridge, 1.1, Ink::Primary);
            }
        }
        // The foot of each wall, where the gorge's own line is read.
        for c in [COLUMNS / 2 - 1, COLUMNS / 2 + 2] {
            for (k, pair) in knots.windows(2).enumerate() {
                let foot = [pair[0][c], pair[1][c]];
                space.line(&foot, 0.55 * Self::shown(z(k)), 1.5, Ink::Primary);
            }
        }
    }

    /// The rows down the gorge at which something stands every `each` rows, and
    /// how far toward the viewer each is now.
    fn along(&self, each: usize) -> impl Iterator<Item = (usize, f32)> {
        let first = (self.gone / each as f32).ceil() as usize;
        let last = ((self.gone + ROWS as f32) / each as f32) as usize;
        let gone = self.gone;
        (first..=last).map(move |n| {
            let row = n * each;
            (row, NEAREST - (row as f32 - gone) * ROW)
        })
    }

    /// The lights along the floor, and the pulse that races down them on the
    /// reveal.
    fn lights(&self, space: &mut Space) {
        for (row, z) in self.along(2) {
            let far = (NEAREST - z) / (ROWS as f32 * ROW);
            let race = 0.5 + 0.5 * (TAU * (3. * far - 12. * self.t)).cos();
            let a = Self::shown(z) * (0.3 + 0.3 * self.open * race.powi(3));
            for side in [-1., 1.] {
                let middle = Self::bend(row as f32);
                let at = |z| self.ground(middle + side * 20., 1., z);
                space.line(&[at(z), at(z - 11.)], a, 1.8, Ink::Muted);
                if self.open * race > 0.5 {
                    space.lamp(at(z), 7., a, Ink::Muted);
                }
            }
        }
    }

    /// The gates: two posts and a lintel, each a solid beam.
    fn gates(&self, space: &mut Space, blocked: bool) {
        for (row, z) in self.along(GATE) {
            let a = Self::shown(z);
            let middle = Self::bend(row as f32);
            let steel = Finish {
                ink: Ink::Muted,
                face: 0.24 * a,
                edge: 0.56 * a,
                width: 1.2,
            };
            let beam = |x: f32, up: f32| self.world.standing_at(self.ground(middle + x, up, z));
            const TOP: f32 = 104.;
            for side in [-1., 1.] {
                space.block(
                    &beam(side * 47., 0.5 * TOP),
                    [3.4, 0.5 * TOP * self.deep, 5.],
                    steel,
                );
                space.block(&beam(side * 41., TOP - 15.), [2.6, 2.6, 5.], steel);
                let lamp = self.ground(middle + side * 47., TOP + 9. / self.deep, z);
                let ink = if blocked { Ink::Blocked } else { Ink::Primary };
                space.lamp(lamp, 9., 0.5 * a, ink);
            }
            space.block(&beam(0., TOP), [52., 3.4, 5.], steel);
        }
    }

    /// The lead ship's own axes.
    fn ship(&self) -> Pose {
        let row = self.row(LEAD);
        let aside = Self::bend(row) - self.follow();
        let bob = 2.4 * (3. * TAU * self.t).sin();
        let heading = 0.012 * (Self::bend(row + 2.) - Self::bend(row));
        Pose::FRONT
            .standing_at([aside, 0.16 * self.half.1 + bob, LEAD + 14. * self.open])
            .turned([0., 0., 1.], self.bank())
            .turned([0., 1., 0.], -heading)
            .turned([1., 0., 0.], -0.36)
    }

    /// A flat plate of a hull through `corners`, looking away from `core`.
    fn plate(space: &mut Space, pose: &Pose, corners: [V3; 3], core: V3, finish: Finish) {
        let [a, b, c] = corners;
        let square = unit(cross(sub(b, a), sub(c, a)));
        let out = if dot(square, sub(a, core)) < 0. {
            scale(square, -1.)
        } else {
            square
        };
        space.plate(&corners.map(|p| pose.place(p)), pose.aim(out), finish);
    }

    /// The lead: a swept hull with two fins, and the fire behind it.
    fn lead(&self, space: &mut Space) {
        let pose = self.ship();
        let hull = Finish {
            ink: Ink::Muted,
            face: 0.25,
            edge: 0.6,
            width: 1.4,
        };
        let core = [0., 1., 4.];
        for side in [-1., 1.] {
            let flip = |p: V3| [side * p[0], p[1], p[2]];
            for skin in [
                [NOSE, SPINE, ROOT],
                [SPINE, TAIL, ROOT],
                [NOSE, ROOT, TIP],
                [ROOT, TAIL, BELLY],
                [NOSE, TIP, BELLY],
                [TIP, ROOT, BELLY],
            ] {
                Self::plate(space, &pose, skin.map(flip), core, hull);
            }
            let fin = FIN.map(|p| pose.place(flip(p)));
            space.sheet(&fin, 0.25, Ink::Primary);
            space.line(&[fin[0], fin[1], fin[2]], 0.6, 1.3, Ink::Primary);
            self.fire(space, &pose, [side * 6., 0., 21.], 1.);
        }
    }

    /// The fire out of one engine at `from` on `pose`, `size` the lead's own.
    fn fire(&self, space: &mut Space, pose: &Pose, from: V3, size: f32) {
        let flicker = 0.9 + 0.1 * (24. * TAU * self.t + from[0]).sin();
        let long = size * (13. + 12. * self.load + 26. * self.open) * flicker;
        let at = |z: f32| pose.place(add(from, [0., 0., z]));
        for (share, width, a) in [(1., 1.4, 0.3), (0.6, 2.6, 0.45), (0.3, 4., 0.55)] {
            space.line(&[at(0.), at(share * long)], a, width * size, Ink::Primary);
        }
        space.lamp(at(1.), size * (9. + 6. * self.open), 0.6, Ink::Primary);
    }

    /// Where escort `j` of `n` flies: in ranks of a chevron swept back from the
    /// lead, every other one on the other side.
    fn post(&self, j: usize, n: usize) -> V3 {
        let ranks = n.div_ceil(12).max(1);
        let (rank, place) = (j % ranks, j / ranks);
        let side = if place % 2 == 0 { -1. } else { 1. };
        let out = (place / 2) as f32;
        let files = n.div_ceil(2 * ranks).max(1) as f32;
        // The outermost keeps clear of the gap's edge when the formation leans.
        let room = 0.87 * self.half.0 - 32.;
        let step = (room / files).min(26.);
        let drift = |k: f32| (TAU * (k * self.t + 0.37 * j as f32)).sin();
        let x = side * (32. + step * (out + 0.35));
        let y = -26. - 23. * rank as f32 + 0.22 * step * out + 1.6 * drift(2.);
        // The ranks lean about their own middles, so the upper ones stay in the gap.
        let sway = 0.5 * self.bank();
        let ship = self.ship().at;
        let (sin, cos) = sway.sin_cos();
        let z = ship[2] - 34. - 26. * rank as f32 + 0.5 * step * out;
        let shrink = near(LEAD) / near(z);
        [
            0.4 * ship[0] + (x * cos - 0.3 * y * sin) * shrink,
            ship[1] + (x * sin + y * cos) * shrink,
            z,
        ]
    }

    /// The craft under one escort's mark: a small dart, leaning as the lead does.
    fn escort(&self, space: &mut Space, j: usize, n: usize) {
        let size = if n > 24 { 0.62 } else { 0.86 };
        let pose = Pose::FRONT
            .standing_at(self.post(j, n))
            .turned([0., 0., 1.], self.bank())
            .turned([1., 0., 0.], -0.36);
        let skin = Finish {
            ink: Ink::Primary,
            face: 0.25,
            edge: 0.55,
            width: 0.9,
        };
        let at = |p: V3| scale(p, size);
        for side in [-1., 1.] {
            let wing = [[0., 6., -13.], [side * 12., 10., 9.], [0., 7., 5.]];
            Self::plate(space, &pose, wing.map(at), at([0., 12., 0.]), skin);
        }
        let tail = at([0., 8., 6.]);
        let long = size * (6. + 6. * self.load + 9. * self.open);
        let fire = [tail, add(tail, [0., 0., long])].map(|p| pose.place(p));
        space.line(&fire, 0.5, 1.5, Ink::Muted);
    }

    /// The sun low at the end of the gorge, barred by its own haze.
    fn sun(&self, space: &mut Space) {
        const BARS: usize = 11;
        let r = 172. * (self.half.1 / 123.).clamp(0.8, 1.4);
        let low = self.deep * FLOOR + 6.;
        space.part(Part::Atmosphere, |space| {
            let at = |x: f32, up: f32| self.world.place([x - 0.4 * self.follow(), low - up, -660.]);
            for bar in 0..BARS {
                let share = |n: f32| (n / BARS as f32).powf(0.8);
                // The bars thin toward the horizon.
                let (foot, top) = (
                    share(bar as f32 + 0.62 - 0.05 * bar as f32),
                    share(bar as f32 + 1.),
                );
                let half = |up: f32| (1. - up * up).max(0.).sqrt();
                let edge = |up: f32| r * half(up);
                let mid = 0.5 * (foot + top);
                let ring = [
                    at(-edge(foot), r * foot),
                    at(edge(foot), r * foot),
                    at(edge(mid), r * mid),
                    at(edge(top), r * top),
                    at(-edge(top), r * top),
                    at(-edge(mid), r * mid),
                ];
                space.sheet(&ring, 0.5, Ink::Muted);
            }
            let rim = self.world.moved([-0.4 * self.follow(), low, -660.]);
            space.arc(&rim, (r, 0.), (0.5 * TAU, 0.5 * TAU), 0.8, 2.2, Ink::Muted);
        });
    }

    /// Stars over the gorge, and dust the formation flies through.
    fn sky(&self, space: &mut Space) {
        space.part(Part::Atmosphere, |space| {
            for n in 0..46 {
                let seed = |k: i32| hash(n, k + 20);
                let at = [
                    2.2 * self.half.0 * (2. * seed(1) - 1.),
                    -2.3 * self.half.1 * seed(2),
                    -420.,
                ];
                let twinkle = 0.6 + 0.4 * (TAU * (seed(3) + 2. * self.t)).sin();
                space.dot(at, 2.4 + 3. * seed(4), 0.6 * twinkle, Ink::Primary);
            }
            for n in 0..26 {
                let seed = |k: i32| hash(n, k + 30);
                let along = (seed(1) + self.t * (6. + (n % 3) as f32)).fract();
                let z = mix(-420., 190., along);
                let at = [
                    1.5 * self.half.0 * (2. * seed(2) - 1.),
                    mix(-1., 0.7, seed(3)) * self.half.1,
                    z,
                ];
                let a = 0.4 * ramp(0., 0.3, along) * (1. - ramp(0.85, 1., along));
                let trail = add(at, [0., 0., -(12. + 18. * self.load)]);
                space.line(&[at, trail], a, 0.9, Ink::Muted);
            }
        });
    }
}

#[cfg(test)]
mod tests;
