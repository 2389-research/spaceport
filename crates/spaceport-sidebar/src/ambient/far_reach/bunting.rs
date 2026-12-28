//! Bunting: a narrow street strung with signal flags, and the gust that comes
//! down it.
//!
//! The lines run from wall to wall over the street, the first almost overhead
//! and each one after it farther off. In the lull the flags hang and a carp
//! streamer droops from its pole. Then the wind comes up the street toward the
//! viewer. It lifts the far flags first and the near ones last, fills the carp
//! until it swims, and dies away. A busy shift keeps a breeze blowing in between.
//!
//! Each counted agent is one flag with its mark on the cloth, blocked first on
//! the nearest line.

use super::deck::{Berth, berths, crew, finish, hold};
use super::depth::mix;
use crate::ambient::{
    bench::Bench,
    draw::{G, Ink, Part},
    space::{Pose, Space, V3, add, near, scale, sub, unit},
    stage::{TAU, clamp, fract, hash, ramp},
};
use core::f32::consts::PI;

/// The share of the gap's height the lines hang in, from its top.
const LINES: f32 = 0.7;
/// How near the first line hangs and how far off the last.
const REACH: (f32, f32) = (58., -84.);
/// How far one end of a line stands behind the other.
const SKEW: f32 = 26.;
/// The largest a flag is cut, across.
const CLOTH: f32 = 52.;
/// The length of street one house takes, how near the first stands and how many
/// there are down either side.
const HOUSE: f32 = 62.;
const FIRST: f32 = 66.;
const HOUSES: usize = 7;
/// When the gust reaches the far end of the street, and how long after that it
/// passes the viewer.
const GUST: f32 = 0.1;
const TRAVEL: f32 = 0.17;
/// The joints the carp is built of and how long it is.
const JOINTS: usize = 13;
const CARP: f32 = 128.;
const PETALS: usize = 44;

pub(super) fn plot(g: &mut G, bench: Bench) {
    for berth in berths(bench, (330., 330.), (1, 2), (232., 232.)) {
        Street::at(g.t, bench.load() as f32, &berth).draw(g, &berth);
    }
}

/// The street and its wind at one instant.
struct Street {
    t: f32,
    load: f32,
    half: (f32, f32),
    n: usize,
    lines: usize,
    pose: Pose,
}

/// How one flag is hung and cut.
struct Flag {
    /// The middle of its head, on the line.
    head: V3,
    wide: f32,
    high: f32,
    /// How hard the wind blows on it.
    wind: f32,
    phase: f32,
}

impl Street {
    fn at(t: f32, load: f32, berth: &Berth) -> Self {
        let n = berth.marks.len();
        let (wide, high) = berth.half;
        let room = 2. * high * LINES;
        let lines = (n as f32 * room / (2.3 * wide)).sqrt().round() as usize;
        // A tall street keeps its lines up however few flags there are to fly.
        let fewest = ((room / 100.) as usize).clamp(1, 7);
        let most = ((room / 34.) as usize).max(fewest);
        Self {
            t: fract(t + 0.4 * berth.i as f32),
            load,
            half: berth.half,
            n,
            lines: lines.clamp(fewest, most),
            pose: Pose::FRONT.turned([0., 1., 0.], 0.035 * (TAU * t).sin()),
        }
    }

    fn draw(&self, g: &mut G, berth: &Berth) {
        let mut space = Space::behind(Vec::new());
        self.sky(&mut space);
        self.houses(&mut space);
        self.paving(&mut space);
        for line in 0..self.lines {
            self.line(&mut space, line);
            if line >= self.n {
                self.pennants(&mut space, line);
            }
        }
        for j in 0..self.n {
            self.flag(&mut space, j);
        }
        self.carp(&mut space);
        self.petals(&mut space);
        let r = if self.n > 24 { 3.4 } else { 4.6 };
        crew(g, berth.bench, space, berth.marks, r, |j| self.mark(j));
    }

    /// How hard the wind blows `z` toward the viewer, in 0..1. The gust comes
    /// from the far end, builds fast and dies slowly.
    fn wind(&self, z: f32) -> f32 {
        let late = TRAVEL * ramp(-330., 70., z);
        let t = fract(self.t - GUST - late);
        let gust = hold(t, (0., 0.11), (0.3, 0.66));
        let breeze =
            mix(0.1, 0.4, self.load) * (0.75 + 0.25 * (2. * TAU * self.t + 0.02 * z).sin());
        breeze + (1. - breeze) * gust
    }

    /// Where the street's walls stand either side.
    fn wall(&self) -> f32 {
        0.85 * self.half.0
    }

    /// The point `u` of the way along line `k`, sagging and drawn after the wind.
    fn rope(&self, k: usize, u: f32) -> V3 {
        let step = 2. * self.half.1 * LINES / self.lines as f32;
        let far = k as f32 / (self.lines.max(2) - 1) as f32;
        let z = mix(REACH.0, REACH.1, far);
        let skew = if k.is_multiple_of(2) { SKEW } else { -SKEW };
        let bow = 4. * u * (1. - u);
        let wind = self.wind(z);
        let sag = 0.15 * step.min(110.) * (1. - 0.45 * wind);
        // The heights are set as the viewer sees them, so no line hides another.
        let y = (-self.half.1 + 0.16 * step.min(100.) + 5. + step * k as f32) / near(z);
        let sway = 2.5 * (3. * TAU * self.t + k as f32).sin() * wind;
        let wall = self.wall();
        [
            mix(-wall, wall, u),
            y + sag * bow + sway * bow,
            z + skew * (u - 0.5) + 12. * wind * bow,
        ]
    }

    /// Flag `j`: which line it is pegged to, and its cut.
    fn hung(&self, j: usize) -> Flag {
        let (line, place) = (j % self.lines, j / self.lines);
        let on = (self.n - line).div_ceil(self.lines);
        let depth = self.rope(line, 0.5)[2];
        // The near lines are wider than the gap, so their flags keep to its middle.
        let reach = ((self.half.0 - 9.) / near(depth + 14.)).min(self.wall() - 5.);
        let room = 2. * reach / on as f32;
        let x = room * (place as f32 + 0.5) - reach;
        let head = self.rope(line, 0.5 + 0.5 * x / self.wall());
        let step = 2. * self.half.1 * LINES / self.lines as f32 / near(depth);
        let wide = (0.86 * room).min(CLOTH);
        Flag {
            head,
            wide,
            high: (1.2 * wide).min(0.74 * step),
            wind: self.wind(head[2]),
            phase: hash(j as i32, 5),
        }
    }

    /// A point of a flag's cloth, `u` across it and `v` down. Each length down
    /// the cloth hangs from the one above it, so the fly end whips the most.
    fn cloth(&self, flag: &Flag, u: f32, v: f32) -> V3 {
        const STEPS: usize = 6;
        let mut at = flag.head;
        at[0] += flag.wide * (u - 0.5);
        for step in 0..STEPS {
            let s = (step as f32 + 0.5) / STEPS as f32;
            let part = clamp(v * STEPS as f32 - step as f32);
            if part <= 0. {
                break;
            }
            let run = TAU * (0.8 * s + 0.24 * u - 6. * self.t + flag.phase);
            let whip = (0.2 + 0.62 * flag.wind) * s * run.sin();
            let lift = 0.6 * flag.wind + whip;
            let long = flag.high / STEPS as f32 * part;
            let aside = 0.3 * flag.wind + 0.1 * (run + 1.).cos() * flag.wind;
            at = add(at, scale([aside, lift.cos(), lift.sin()], long));
        }
        at
    }

    /// Where agent `j`'s mark lies on its flag.
    fn mark(&self, j: usize) -> V3 {
        let flag = self.hung(j);
        let at = self.cloth(&flag, 0.5, 0.46);
        self.pose.place(add(at, [0., 0., 1.]))
    }

    /// A line from wall to wall, with the ring and the plate it is tied to.
    fn line(&self, space: &mut Space, k: usize) {
        let at = |u: f32| self.pose.place(self.rope(k, u));
        space.curve((18, 3), at, 0.56, 1.5, Ink::Muted);
        for (u, side) in [(0., 1.), (1., -1.)] {
            let bracket = self.pose.moved(add(self.rope(k, u), [2. * side, 0., 0.]));
            space.block(&bracket, [2., 5., 3.4], finish(Ink::Muted, 0.24, 0.5, 1.));
        }
    }

    /// One flag: a cloth of two inks cut straight, swallow-tailed or to a point.
    fn flag(&self, space: &mut Space, j: usize) {
        let flag = self.hung(j);
        // A crowd in a gap wider than it is tall flies flags too small for their
        // finer work.
        let small = self.n > 12 && self.half.1 < 0.8 * self.half.0;
        let cells = match self.n {
            _ if small => (2, 3),
            21.. => (3, 4),
            _ => (4, 6),
        };
        let cut = j % 3;
        let at = |u: f32, v: f32| {
            let from_middle = 2. * (u - 0.5).abs();
            let (u, v) = match cut {
                0 => (u, v * (0.76 + 0.24 * from_middle)),
                1 => (0.5 + (u - 0.5) * (1. - 0.5 * v), v),
                _ => (u, v),
            };
            self.pose.place(self.cloth(&flag, u, v))
        };
        space.drape(cells, at, finish(Ink::Primary, 0.26, 0., 1.));
        // The hoist, the hem and the two edges between them.
        let steps = 2 * cells.1;
        for u in [0., 1.] {
            space.curve((steps, 4), |f| at(u, f), 0.54, 1.3, Ink::Primary);
        }
        space.curve((8, 4), |f| at(f, 1.), 0.56, 1.5, Ink::Primary);
        for v in [0., 0.13] {
            space.curve((6, 3), |f| at(f, v), 0.56, 1.6, Ink::Muted);
        }
        if small {
            return;
        }
        for v in [0.78, 0.86] {
            space.curve((6, 3), |f| at(f, v), 0.34, 1., Ink::Muted);
        }
        for u in [0.12, 0.88] {
            let peg = add(self.cloth(&flag, u, 0.), [0., -1.5, 0.5]);
            space.dot(self.pose.place(peg), 3.2, 0.58, Ink::Muted);
        }
    }

    /// The small pennants on a line no agent has a flag on.
    fn pennants(&self, space: &mut Space, line: usize) {
        const ALONG: usize = 9;
        for n in 0..ALONG {
            let head = self.rope(line, (n as f32 + 0.5) / ALONG as f32);
            let flag = Flag {
                head,
                wide: 13.,
                high: 17.,
                wind: self.wind(head[2]),
                phase: hash((n + 9 * line) as i32, 15),
            };
            let cut = [(0., 0.), (1., 0.), (0.5, 1.)]
                .map(|(u, v)| self.pose.place(self.cloth(&flag, u, v)));
            space.sheet(&cut, 0.26, Ink::Primary);
            space.line(&[cut[0], cut[2], cut[1]], 0.5, 1.1, Ink::Primary);
        }
    }

    /// How large the carp is cut, so a shallow gap has room for it to hang.
    fn size(&self) -> f32 {
        (self.half.1 / 190.).clamp(0.6, 1.)
    }

    /// The carp's backbone and how far its cloth is filled at each joint.
    fn swim(&self) -> (Vec<V3>, f32) {
        let base = self.pole().1;
        let wind = self.wind(base[2]);
        let full = ramp(0.12, 0.8, wind);
        let mut at = base;
        let mut spine = vec![at];
        for joint in 0..JOINTS {
            let s = (joint as f32 + 0.5) / JOINTS as f32;
            let run = TAU * (0.9 * s - 4. * self.t);
            // It hangs straight down when empty, and swims out over the street.
            let out = unit([0.86, 0.04 + 0.2 * s, 0.34]);
            let hang = [0.1, 1., 0.05];
            let way = add(scale(hang, 1. - full), scale(out, full));
            let wag = (0.1 + 0.42 * full) * (0.3 + s) * run.sin();
            let way = unit(add(way, [0., 0.45 * wag, wag]));
            // Empty, it folds up into less than its own length.
            at = add(
                at,
                scale(way, self.size() * CARP * mix(0.6, 1., full) / JOINTS as f32),
            );
            spine.push(at);
        }
        (spine, full)
    }

    /// The foot of the carp's pole on the wall, and its tip.
    fn pole(&self) -> (V3, V3) {
        let y = self.half.1 * (2. * LINES - 1.) + 0.12 * self.half.1;
        let wall = self.wall();
        ([-wall, y + 16., 6.], [-wall + 32., y, 22.])
    }

    /// The carp: a tube of cloth with a hooped mouth, scales, fins and a tail.
    fn carp(&self, space: &mut Space) {
        let (foot, tip) = self.pole();
        let rod = [foot, tip].map(|p| self.pose.place(p));
        space.pipe(&rod, |f| 2.4 - f, 5, finish(Ink::Primary, 0.24, 0.5, 1.));
        let (spine, full) = self.swim();
        let spine: Vec<V3> = spine.into_iter().map(|p| self.pose.place(p)).collect();
        let girth = |s: f32| {
            let body = 11.5 + 7. * (PI * (1.15 * s + 0.08)).sin().max(0.) - 9.5 * s * s;
            self.size()
                * body.max(2.6)
                * mix(0.42, 1., (full * (1.5 - 0.5 * s)).min(1.)).max(1. - 5. * s)
        };
        space.pipe(&spine, girth, 10, finish(Ink::Muted, 0.26, 0.16, 0.8));
        let axis = |n: usize| Pose::along(spine[n], spine[(n + 1).min(JOINTS)]);
        let last = JOINTS as f32;
        let mouth = Pose::along(spine[0], spine[1]);
        space.arc(&mouth, (girth(0.), 0.), (0., TAU), 0.6, 2.4, Ink::Muted);
        for n in 1..JOINTS {
            let pose = axis(n);
            let r = 1.02 * girth(n as f32 / last);
            // Scales overlap down the body, half a scale out of step each row.
            let scales = if n == 1 { 1 } else { 7 };
            for k in 0..scales {
                let from = TAU * (k as f32 + 0.5 * (n % 2) as f32) / scales as f32;
                let span = TAU / scales as f32;
                let at = |f: f32| {
                    let turn = from + span * f;
                    let bulge =
                        5.5 * self.size() * (PI * f).sin() * if scales > 1 { 1. } else { 0. };
                    pose.place([r * turn.cos(), r * turn.sin(), bulge])
                };
                if scales > 1 && !space.sees(at(0.5), unit(sub(at(0.5), pose.at))) {
                    continue;
                }
                space.curve((6, 6), at, 0.5, 1.2, Ink::Muted);
            }
        }
        let head = axis(1);
        for side in [-1., 1.] {
            let r = 1.04 * girth(1. / last);
            let eye = head.place([0.6 * side * r, -0.78 * r, -2.]);
            space.dot(eye, 6., 0.6, Ink::Primary);
            space.dot(eye, 2.6, 0.6, Ink::Muted);
        }
        self.fins(space, &spine, full);
    }

    /// The tail and the two side fins, which spread as the carp fills.
    fn fins(&self, space: &mut Space, spine: &[V3], full: f32) {
        let end = Pose::along(spine[JOINTS - 1], spine[JOINTS]);
        let size = self.size();
        let cloth = finish(Ink::Primary, 0.26, 0., 1.);
        for side in [-1., 1.] {
            let at = |u: f32, v: f32| {
                let flick = 5. * v * (TAU * (0.7 * v - 4. * self.t) + 5.).sin() * full;
                let spread = side * v * mix(5., 21., full) * (0.35 + 0.65 * u);
                let back = 9. + 26. * v - 7. * (1. - u) * v;
                end.place([flick, spread, back].map(|k| size * k))
            };
            space.drape((2, 3), at, cloth);
            space.curve((6, 3), |f| at(1., f), 0.55, 1.4, Ink::Primary);
            space.curve((4, 4), |f| at(f, 1.), 0.55, 1.4, Ink::Primary);
        }
        let root = 4;
        let chest = Pose::along(spine[root], spine[root + 1]);
        for side in [-1., 1.] {
            let beat = 0.4 * (TAU * 4. * self.t + side).sin() * full;
            let tip = [side * (15. + 13. * full), 9. + 8. * beat, 18.];
            let fin = [[side * 12., 2., -3.], tip, [side * 11., 5., 9.]]
                .map(|p| chest.place(scale(p, size)));
            space.sheet(&fin, 0.26, Ink::Primary);
            space.line(&[fin[0], fin[1], fin[2]], 0.52, 1.2, Ink::Primary);
        }
    }

    /// The height of the street's stones, and of the eaves of house `n`.
    fn ground(&self) -> f32 {
        0.98 * self.half.1
    }

    fn eaves(&self, side: usize, n: usize) -> f32 {
        -self.half.1 * (1.06 + 0.3 * hash((n + 11 * side) as i32, 61))
    }

    /// The houses down either side: walls, eaves, storeys and windows.
    fn houses(&self, space: &mut Space) {
        let ground = self.ground();
        let storey = (ground / 3.4).clamp(38., 72.).max(ground / 7.);
        for side in 0..2 {
            let x = if side == 0 { -self.wall() } else { self.wall() };
            let inward = self.pose.aim([-x.signum(), 0., 0.]);
            let at = |y: f32, z: f32| self.pose.place([x, y, z]);
            for n in 0..HOUSES {
                let (front, back) = (FIRST - HOUSE * n as f32, FIRST - HOUSE * (n + 1) as f32);
                let top = self.eaves(side, n);
                let wall = [
                    at(top, front),
                    at(top, back),
                    at(ground, back),
                    at(ground, front),
                ];
                space.face(&wall, inward, 0.24, Ink::Primary);
                space.line(&[wall[0], wall[1]], 0.6, 1.5, Ink::Primary);
                space.line(&[wall[2], wall[3]], 0.5, 1.2, Ink::Primary);
                space.line(&[wall[1], wall[2]], 0.34, 1., Ink::Primary);
                // The gable that shows over a lower neighbour.
                space.line(
                    &[at(top, back), at(self.eaves(side, n + 1), back)],
                    0.4,
                    1.,
                    Ink::Primary,
                );
                let floors = ((ground - top) / storey) as usize;
                for floor in 0..floors {
                    let sill = ground - storey * (floor as f32 + 0.3);
                    for pane in 0..2 {
                        let z = mix(front, back, 0.18 + 0.4 * pane as f32);
                        let lit = hash((floor * 5 + pane + n * 31 + side * 97) as i32, 9);
                        let ring = [
                            at(sill, z),
                            at(sill, z - 14.),
                            at(sill - 0.52 * storey, z - 14.),
                            at(sill - 0.52 * storey, z),
                        ];
                        if lit > 0.62 {
                            space.sheet(&ring, 0.42, Ink::Muted);
                        }
                        let ink = if lit > 0.62 { Ink::Muted } else { Ink::Primary };
                        space.line(
                            &[ring[0], ring[1], ring[2], ring[3], ring[0]],
                            0.42,
                            1.,
                            ink,
                        );
                    }
                }
            }
        }
    }

    /// The stones of the street.
    fn paving(&self, space: &mut Space) {
        let (ground, wall) = (self.ground(), self.wall());
        for course in 0..13 {
            let z = FIRST - 30. * course as f32;
            let row = [-1., 1.].map(|x| self.pose.place([x * wall, ground, z]));
            space.line(&row, 0.3, 1., Ink::Primary);
        }
        for lane in -1..=1 {
            let x = 0.4 * wall * lane as f32;
            for length in 0..3 {
                let from = FIRST - 125. * length as f32;
                let run = [from, from - 125.].map(|z| self.pose.place([x, ground, z]));
                space.line(&run, 0.3, 1., Ink::Primary);
            }
        }
    }

    /// The low sun at the end of the street, and the haze about it.
    fn sky(&self, space: &mut Space) {
        space.part(Part::Atmosphere, |space| {
            let at = self.pose.moved([0., 0.2 * self.half.1, -400.]);
            let r = 0.62 * self.wall();
            let disc: Vec<V3> = (0..28)
                .map(|n| {
                    let (sin, cos) = (TAU * n as f32 / 28.).sin_cos();
                    at.place([r * cos, r * sin, 0.])
                })
                .collect();
            space.sheet(&disc, 0.75, Ink::Muted);
            space.arc(&at, (r, 0.), (0., TAU), 0.9, 1.6, Ink::Muted);
            for ring in 1..4 {
                let wide = r * (1. + 0.32 * ring as f32);
                let breath = 0.3 + 0.08 * (TAU * self.t - ring as f32).sin();
                space.arc(
                    &at,
                    (wide, 0.),
                    (0., TAU),
                    breath / ring as f32,
                    1.,
                    Ink::Muted,
                );
            }
        });
    }

    /// Petals the gust carries up the street, each streaked by its own speed.
    fn petals(&self, space: &mut Space) {
        space.part(Part::Atmosphere, |space| {
            for n in 0..PETALS {
                let seed = |k: i32| hash(n as i32, k + 20);
                let gone = fract(self.t - GUST + 0.04 - 0.28 * seed(1)) / 0.3;
                if gone >= 1. {
                    continue;
                }
                let at = |f: f32| {
                    let turn = TAU * (1.5 * f + seed(2));
                    let r = 14. * (0.4 + seed(3));
                    self.pose.place([
                        1.7 * self.wall() * (seed(4) - 0.5) + r * turn.cos(),
                        1.8 * self.half.1 * (seed(5) - 0.45) + r * turn.sin(),
                        mix(-340., 150., f),
                    ])
                };
                let a = 1.1 * ramp(0., 0.12, gone) * (1. - ramp(0.86, 1., gone));
                let back = (gone - 0.035).max(0.);
                space.line(&[at(back), at(gone)], 0.6 * a, 1.1, Ink::Muted);
                space.dot(at(gone), 2.2 + 1.6 * seed(6), a, Ink::Muted);
            }
        });
    }
}

#[cfg(test)]
mod tests;
