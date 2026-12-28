//! Hotwork: a robot arm welding the seams of a pressure hull as it turns.
//!
//! The hull lies on driven rollers. The arm stands behind it on a turntable,
//! reaches over and holds its torch to the top of the hull while a whole turn of
//! seam passes under it. The bead comes away white and cools as it goes round.
//! The arc breaks, the arm lifts, swings to the other seam, and does it again.
//!
//! Every counted agent is a part on the rack in front, its mark on its face. A
//! working part turns and jogs on its jig, and a blocked one stands dead with
//! its lamp beating. A busier fleet throws more sparks.

use super::{
    depth::{badge, fitted, glow, mix},
    support::{Bay, bays},
};
use crate::ambient::{
    bench::{Bench, show, status_ink},
    draw::{G, Ink, Part},
    space::{Cover, Finish, Pose, Space, V3, add, scale, sub, unit},
    stage::{TAU, clamp, fract, hash, ramp},
};
use core::f32::consts::PI;
use spaceport_client::protocol::AgentStatus;

/// The shop floor, and the hull that lies over it: its radius, half its length
/// and where its axis runs.
const FLOOR: f32 = 92.;
const HULL: f32 = 50.;
const LONG: f32 = 84.;
const AXIS: (f32, f32) = (24., -14.);
/// How far either side of the middle the two seams run, and how far round from
/// the top toward the viewer the torch holds to them.
const SEAM: f32 = 34.;
const LEAN: f32 = 0.5;
/// When the first seam is welded, and the second.
const PASSES: [(f32, f32); 2] = [(0.03, 0.42), (0.53, 0.92)];
/// Where the arm stands, and how long its wrist and torch are.
const POST: f32 = -100.;
const TORCH: f32 = 27.;
/// The steps a seam is drawn in, and the sparks a loop throws.
const BEADS: usize = 44;
const SPARKS: i32 = 380;

pub(super) fn plot(g: &mut G, bench: Bench) {
    for bay in bays(bench, 350., 2) {
        let size = fitted(bench, &bay, (218., 296.));
        let room = if bench.down() >= bench.across() {
            bay.step
        } else {
            2. * bench.down()
        } / size;
        let t = fract(g.t + 0.31 * bay.i as f32);
        let shop = Shop::at(t, bench.load() as f32, room as f32);
        shop.draw(g, bench.inset((bay.x, bay.y), size), bay);
    }
}

/// The shop at one instant.
struct Shop {
    t: f32,
    load: f32,
    room: f32,
    view: Pose,
    /// The rack's own pose, which follows half the swing of the view.
    rack: Pose,
    /// The arm's joints, from the shoulder to the torch's tip.
    arm: [V3; 4],
}

impl Shop {
    fn at(t: f32, load: f32, room: f32) -> Self {
        let q = TAU * t;
        let stretch = clamp((room - 296.) / 170.);
        let tilted = Pose::FRONT
            .moved([0., -26. + 62. * stretch, 0.])
            .turned([1., 0., 0.], -0.44 + 0.05 * (q + 0.8).sin());
        Self {
            t,
            load,
            room,
            view: tilted.turned([0., 1., 0.], -0.5 + 0.24 * q.sin()),
            rack: tilted.turned([0., 1., 0.], 0.1 * q.sin()),
            arm: Self::reach(t, stretch),
        }
    }

    fn p(&self, at: V3) -> V3 {
        self.view.place(at)
    }

    /// Whether the arc is struck at `t`.
    fn lit(t: f32) -> bool {
        PASSES.iter().any(|&(from, to)| (from..to).contains(&t))
    }

    /// How far the hull has turned: once for each seam, and at rest between.
    fn turn(t: f32) -> f32 {
        PASSES
            .iter()
            .map(|&(from, to)| TAU * clamp((t - from) / (to - from)))
            .sum()
    }

    /// Where a point of the hull stands, `x` along it, `r` out and `angle` round
    /// from the top toward the viewer.
    fn skin(x: f32, r: f32, angle: f32) -> V3 {
        let (sin, cos) = angle.sin_cos();
        [x, AXIS.0 - r * cos, AXIS.1 + r * sin]
    }

    /// The torch's tip at `t`: on a seam while the arc is struck, and lifted
    /// clear on its way to the other.
    fn tip(t: f32) -> V3 {
        // Over to the second seam, and back round to the first.
        let over = ramp(0.45, 0.51, t);
        let back = ramp(0.94, 1., t);
        let x = SEAM * (2. * (over - back) - 1.);
        let hop = |from: f32, to: f32| {
            let f = clamp((t - from) / (to - from));
            (PI * f).sin().powi(2)
        };
        let lift = hop(0.425, 0.525) + hop(0.92, 1.);
        let weave = if Self::lit(t) {
            1.2 * (60. * TAU * t).sin()
        } else {
            0.
        };
        Self::skin(x + weave, HULL + 2. + 30. * lift, LEAN)
    }

    /// The joints that hold the torch on its tip: the shoulder on the turntable,
    /// the elbow above, the wrist square to the hull, and the tip.
    fn reach(t: f32, stretch: f32) -> [V3; 4] {
        let tip = Self::tip(t);
        let out = Self::skin(0., 1., LEAN);
        let out = [0., out[1] - AXIS.0, out[2] - AXIS.1];
        let wrist = add(tip, scale(out, TORCH));
        let shoulder = [0., 2. - 22. * stretch, POST];
        let (upper, fore) = (78. + 58. * stretch, 88. + 50. * stretch);
        let way = sub(wrist, shoulder);
        let far = (way[0] * way[0] + way[1] * way[1] + way[2] * way[2]).sqrt();
        let along = (upper * upper - fore * fore + far * far) / (2. * far);
        let rise = (upper * upper - along * along).max(0.).sqrt();
        // The elbow stands in the upright plane through the shoulder and wrist.
        let ahead = unit(way);
        let up = unit(sub([0., -1., 0.], scale(ahead, -ahead[1])));
        let elbow = add(shoulder, add(scale(ahead, along), scale(up, rise)));
        [shoulder, elbow, wrist, tip]
    }

    fn draw(&self, g: &mut G, bench: Bench, bay: Bay) {
        // The hull hides what stands behind it.
        let hull = Cover::Panel {
            pose: self.view.moved([0., AXIS.0, AXIS.1]),
            half: (LONG, 0.94 * HULL),
        };
        let mut space = Space::behind(vec![hull]);
        self.floor(&mut space);
        self.post(&mut space);
        self.rollers(&mut space);
        space.inside(|space| {
            self.hull(space);
            self.seams(space);
        });
        self.limbs(&mut space);
        self.arc(&mut space);
        let n = bay.marks.len();
        let beat = 0.5 + 0.5 * (4. * TAU * self.t).sin();
        let parts: Vec<(V3, f32, AgentStatus)> = (0..n)
            .map(|j| {
                let status = bay.marks.get(j);
                let (at, r) = self.part(&mut space, j, n, status);
                glow(&mut space, at, r, status, beat);
                (at, r, status)
            })
            .collect();
        show(g, bench, space);
        for (at, r, status) in parts {
            badge(g, bench, at, r, status);
        }
    }

    /// The floor's plates, the track the arm stands across, and the hood over it.
    fn floor(&self, space: &mut Space) {
        space.part(Part::Plate, |space| {
            for n in -4..=4 {
                let x = 30. * n as f32;
                let line = [self.p([x, FLOOR, -140.]), self.p([x, FLOOR, 108.])];
                space.curve((8, 2), |f| mix_v(line[0], line[1], f), 0.4, 1., Ink::Muted);
                let z = -140. + 31. * (n + 4) as f32;
                let line = [self.p([-120., FLOOR, z]), self.p([120., FLOOR, z])];
                space.curve((8, 2), |f| mix_v(line[0], line[1], f), 0.4, 1., Ink::Muted);
            }
        });
        // The fume hood, where the bay has the height for one. Its duct runs up out
        // of the bay.
        let low = self.arm[1][1] - 32.;
        let seen = self.p([0., low, AXIS.1])[1];
        let above = 0.5 * self.room + seen;
        if above < 26. {
            return;
        }
        space.part(Part::Hud, |space| {
            let duct = Finish {
                ink: Ink::Muted,
                face: 0.16,
                edge: 0.4,
                width: 1.,
            };
            let from = self.p([0., low, AXIS.1]);
            let to = self.p([0., low - 40., AXIS.1]);
            space.lathe(
                &Pose::along(from, to),
                &[
                    (40., 0.),
                    (40., 5.),
                    (11., 24.),
                    (11., (above * 0.95).max(25.)),
                ],
                14,
                duct,
            );
        });
    }

    fn steel(face: f32, edge: f32) -> Finish {
        Finish {
            ink: Ink::Primary,
            face,
            edge,
            width: 1.3,
        }
    }

    /// The pedestal and the turntable the arm swings on.
    fn post(&self, space: &mut Space) {
        let shoulder = self.arm[0];
        let tall = FLOOR - shoulder[1];
        let column = Pose::along(self.p([0., FLOOR, POST]), self.p(shoulder));
        let profile = [
            (30., 0.),
            (30., 6.),
            (17., 12.),
            (14., tall - 24.),
            (22., tall - 20.),
            (22., tall - 12.),
        ];
        space.lathe(&column, &profile, 14, Self::steel(0.2, 0.5));
        let swing = (self.arm[2][0] - shoulder[0]).atan2(self.arm[2][2] - shoulder[2]);
        for n in 0..6 {
            let bolt = column.turned([0., 0., 1.], swing + TAU * n as f32 / 6.);
            space.dot(bolt.place([19., 0., tall - 11.5]), 2.6, 0.8, Ink::Muted);
        }
    }

    /// Two pairs of driven rollers under the hull, on their stands.
    fn rollers(&self, space: &mut Space) {
        let angle = 0.62;
        for x in [-0.72 * LONG, 0.72 * LONG] {
            for side in [-1., 1.] {
                let at = Self::skin(0., HULL + 10., PI - side * angle);
                let ends = [
                    self.p([x - 7., at[1], at[2]]),
                    self.p([x + 7., at[1], at[2]]),
                ];
                let axle = Pose::along(ends[0], ends[1]);
                space.lathe(
                    &axle,
                    &[(3., 0.), (10., 0.1), (10., 13.9), (3., 14.)],
                    10,
                    Self::steel(0.18, 0.5),
                );
                let spun = axle.turned([0., 0., 1.], -side.signum() * 5. * Self::turn(self.t));
                space.line(
                    &[spun.place([-8., 0., 14.2]), spun.place([8., 0., 14.2])],
                    0.6,
                    1.3,
                    Ink::Muted,
                );
                let foot = [x, FLOOR, at[2] + 6. * side];
                let stand = [
                    self.p([x + 8., at[1], at[2]]),
                    self.p(add(foot, [8., 0., 0.])),
                ];
                space.line(&stand, 0.5, 2., Ink::Muted);
            }
        }
    }

    /// The hull: a lit shell with flanged ends, hatches that carry its turn round,
    /// and a bolted head on each end.
    fn hull(&self, space: &mut Space) {
        let axle = Pose::along(
            self.p([-LONG, AXIS.0, AXIS.1]),
            self.p([LONG, AXIS.0, AXIS.1]),
        );
        let profile = [
            (12., -9.),
            (34., -5.),
            (HULL + 4., 0.),
            (HULL + 4., 6.),
            (HULL, 6.1),
            (HULL, 2. * LONG - 6.1),
            (HULL + 4., 2. * LONG - 6.),
            (HULL + 4., 2. * LONG),
            (34., 2. * LONG + 5.),
            (12., 2. * LONG + 9.),
        ];
        space.lathe(&axle, &profile, 22, Self::steel(0.22, 0.46));
        let turn = Self::turn(self.t);
        for n in 0..6 {
            let angle = turn + TAU * n as f32 / 6.;
            for (x, wide) in [(-60., 9.), (0., 13.), (60., 9.)] {
                self.hatch(space, x, wide, angle + if x == 0. { 0.5 } else { 0. });
            }
        }
        // The bolts of the heads, and the lifting eyes that show their turn.
        for (x, out) in [(-LONG, -1.), (LONG, 1.)] {
            let normal = self.view.aim([out, 0., 0.]);
            for n in 0..12 {
                let angle = turn + TAU * n as f32 / 12.;
                let bolt = self.p(Self::skin(x + 3.6 * out, 41., angle));
                if space.sees(bolt, normal) {
                    space.dot(bolt, 2.8, 0.8, Ink::Primary);
                }
                if n % 4 == 0 {
                    let spoke = [13., 33.].map(|r| {
                        self.p(Self::skin(
                            x + out * mix(9., 5.2, (r - 12.) / 22.),
                            r,
                            angle,
                        ))
                    });
                    if space.sees(spoke[0], normal) {
                        space.line(&spoke, 0.6, 2.4, Ink::Primary);
                    }
                }
            }
        }
    }

    /// One hatch let into the shell, `wide` along it.
    fn hatch(&self, space: &mut Space, x: f32, wide: f32, angle: f32) {
        let half = 0.17;
        let normal = self
            .view
            .aim(sub(Self::skin(0., 1., angle), [0., AXIS.0, AXIS.1]));
        if !space.sees(self.p(Self::skin(x, HULL, angle)), normal) {
            return;
        }
        let corner =
            |u: f32, v: f32| self.p(Self::skin(x + wide * u, HULL + 0.8, angle + half * v));
        let rim = [
            (-1., -0.6),
            (-0.7, -1.),
            (0.7, -1.),
            (1., -0.6),
            (1., 0.6),
            (0.7, 1.),
            (-0.7, 1.),
            (-1., 0.6),
        ]
        .map(|(u, v)| corner(u, v));
        space.face(&rim, normal, 0.2, Ink::Muted);
        let mut loop_ = rim.to_vec();
        loop_.push(rim[0]);
        space.line(&loop_, 0.5, 1., Ink::Muted);
    }

    /// How hot the bead is `lag` of a turn behind the torch on seam `i`, and
    /// nothing where no bead lies yet.
    fn heat(&self, i: usize, lag: f32) -> Option<f32> {
        let (from, to) = PASSES[i];
        let done = clamp((self.t - from) / (to - from));
        if lag > done {
            return None;
        }
        // Time since the torch left this place, as a share of the loop.
        let since = lag * (to - from) + (self.t - to).max(0.);
        Some((-since / 0.085).exp())
    }

    /// The two seams: an open groove, then the bead that fills it.
    fn seams(&self, space: &mut Space) {
        // The finished hull rolls away as the arm swings home to the next.
        let fresh = 1. - ramp(0.93, 1., self.t);
        for (i, x) in [-SEAM, SEAM].into_iter().enumerate() {
            for n in 0..BEADS {
                let lag = (n as f32 + 0.5) / BEADS as f32;
                let at = |lag: f32, r: f32| self.p(Self::skin(x, r, LEAN + TAU * lag));
                let normal = self.view.aim(sub(
                    Self::skin(0., 1., LEAN + TAU * lag),
                    [0., AXIS.0, AXIS.1],
                ));
                if !space.sees(at(lag, HULL), normal) {
                    continue;
                }
                let ends = [n, n + 1].map(|n| at(n as f32 / BEADS as f32, HULL + 0.9));
                let (a, width) = match self.heat(i, lag) {
                    Some(heat) => (
                        mix(0.3, mix(0.62, 1., heat), fresh),
                        mix(1.2, 2.4 + 3. * heat, fresh),
                    ),
                    None => (0.3, 1.2),
                };
                space.line(&ends, a, width, Ink::Primary);
                if let Some(heat) = self.heat(i, lag).filter(|heat| *heat > 0.25) {
                    space.lamp(ends[0], 11. * heat, 0.5 * heat * fresh, Ink::Primary);
                }
            }
        }
    }

    /// The arm: two tapered limbs, a drum at each joint, the ram that lifts the
    /// forearm, the hose that feeds the torch, and the torch.
    fn limbs(&self, space: &mut Space) {
        let [shoulder, elbow, wrist, tip] = self.arm;
        // The joints turn about the axis square to the plane the arm works in.
        let flat = unit([wrist[2] - shoulder[2], 0., shoulder[0] - wrist[0]]);
        let limb = |space: &mut Space, from: V3, to: V3, (wide, narrow): (f32, f32)| {
            let (a, b) = (self.p(from), self.p(to));
            let long = length(sub(b, a));
            space.lathe(
                &Pose::along(a, b),
                &[
                    (wide, 0.),
                    (wide, 0.18 * long),
                    (narrow, 0.8 * long),
                    (narrow, long),
                ],
                8,
                Self::steel(0.22, 0.5),
            );
        };
        limb(space, shoulder, elbow, (11., 8.));
        limb(space, elbow, wrist, (9., 5.5));
        for (at, r, half) in [(shoulder, 17., 14.), (elbow, 13., 12.), (wrist, 8., 8.)] {
            let ends = [-half, half].map(|by| self.p(add(at, scale(flat, by))));
            space.lathe(
                &Pose::along(ends[0], ends[1]),
                &[
                    (0.4 * r, -0.1),
                    (r, 0.),
                    (r, 2. * half),
                    (0.4 * r, 2. * half + 0.1),
                ],
                12,
                Self::steel(0.2, 0.6),
            );
        }
        // The ram: a cylinder on the upper limb, its rod on the forearm's heel.
        let heel = add(elbow, scale(unit(sub(elbow, wrist)), 22.));
        limb(space, elbow, heel, (7., 7.));
        let root = add(
            mix_v(shoulder, elbow, 0.22),
            scale(unit([0., -0.2, -1.]), 14.),
        );
        let sleeve = mix_v(root, heel, 0.62);
        space.line(&[self.p(root), self.p(sleeve)], 0.55, 5., Ink::Muted);
        space.line(&[self.p(sleeve), self.p(heel)], 0.7, 2., Ink::Muted);
        // The hose sags between the elbow and the torch and swings as they move.
        let swing = 5. * (TAU * 2. * self.t).sin();
        let sag = |f: f32| {
            let p = mix_v(add(elbow, [0., -12., 0.]), add(wrist, [0., -9., 0.]), f);
            let hang = 4. * f * (1. - f);
            self.p(add(p, [swing * hang, -20. * hang, -6. * hang]))
        };
        space.curve((14, 7), sag, 0.6, 2.2, Ink::Muted);
        limb(space, wrist, mix_v(wrist, tip, 0.62), (5.5, 4.));
        limb(space, mix_v(wrist, tip, 0.6), tip, (3., 1.2));
    }

    /// The arc: its glare, the sparks it throws and the smoke that climbs off it.
    fn arc(&self, space: &mut Space) {
        let tip = self.arm[3];
        if Self::lit(self.t) {
            let flicker = 0.8 + 0.2 * (97. * TAU * self.t).sin() * (61. * TAU * self.t).cos();
            let at = self.p(tip);
            space.lamp(at, 62. * flicker, 0.42, Ink::Primary);
            space.lamp(at, 24. * flicker, 0.8, Ink::Primary);
            space.dot(at, 6., 1., Ink::Primary);
            for n in 0..8 {
                let (sin, cos) = (TAU * (n as f32 / 8. + 0.06)).sin_cos();
                let long = flicker * if n % 2 == 0 { 26. } else { 13. };
                let ray = [
                    add(at, [5. * cos, 5. * sin, 2.]),
                    add(at, [long * cos, long * sin, 2.]),
                ];
                space.line(&ray, 0.75, 1.3, Ink::Primary);
            }
        }
        for k in 0..SPARKS {
            if hash(k, 17) > 0.45 + 0.55 * self.load {
                continue;
            }
            let born = k as f32 / SPARKS as f32;
            let life = mix(0.05, 0.13, hash(k, 11));
            let age = fract(self.t - born);
            if age < life && Self::lit(born) {
                let trail =
                    [0.011, 0.].map(|back| self.p(Self::spark(k, born, (age - back).max(0.))));
                let left = 1. - age / life;
                space.line(&trail, 0.95 * left.sqrt(), 1. + 1.6 * left, Ink::Primary);
            }
        }
        space.part(Part::Atmosphere, |space| {
            for n in 0..7 {
                let f = fract(3. * self.t + n as f32 / 7.);
                let on = if Self::lit(fract(self.t - f / 3.)) {
                    1.
                } else {
                    0.
                };
                let from = Self::tip(fract(self.t - f / 3.));
                let at = |g: f32| {
                    let up = 120. * (f + 0.2 * g);
                    let curl = (4. + 14. * f) * (TAU * (0.7 * g + 1.4 * f) + n as f32).sin();
                    self.p(add(from, [curl, -8. - up, 0.5 * curl]))
                };
                space.curve(
                    (8, 4),
                    at,
                    0.32 * on * (PI * f).sin(),
                    1.4 + 3. * f,
                    Ink::Muted,
                );
            }
        });
    }

    /// Where spark `k` is `age` after it left the torch. It falls, and bounces
    /// once off the floor with half its speed.
    fn spark(k: i32, born: f32, age: f32) -> V3 {
        let from = Self::tip(born);
        let round = TAU * hash(k, 12);
        let fast = mix(260., 900., hash(k, 13).powi(2));
        let (vx, vz) = (fast * round.cos(), 0.6 * fast * round.sin() + 320.);
        let vy = -mix(120., 900., hash(k, 14));
        let pull = 11_000.;
        let fall = |age: f32| from[1] + vy * age + 0.5 * pull * age * age;
        let mut y = fall(age);
        if y > FLOOR {
            let drop = FLOOR - from[1];
            let land = (-vy + (vy * vy + 2. * pull * drop).sqrt()) / pull;
            let speed = 0.42 * (vy + pull * land);
            let after = age - land;
            y = (FLOOR - speed * after + 0.5 * pull * after * after).min(FLOOR);
        }
        [from[0] + vx * age, y, from[2] + vz * age]
    }

    /// Part `j` of the `n` on the rack, and where its mark goes.
    fn part(&self, space: &mut Space, j: usize, n: usize, status: AgentStatus) -> (V3, f32) {
        let tiers = match n {
            0..=5 => 1,
            6..=14 => 2,
            _ => n.div_ceil(9).max(3),
        };
        let columns = n.div_ceil(tiers).max(1);
        let (tier, column) = (j / columns, j % columns);
        let filled = columns.min(n - tier * columns) as f32;
        let step = (138. / columns as f32).min(26.);
        let half = (0.4 * step).min(8.5);
        let rise = 2. * half + 4.;
        let x = (column as f32 - (filled - 1.) / 2.) * step;
        // The first tier is the lowest and nearest, so the agents that wait are
        // met first, and each tier behind stands clear of the one before.
        let (z, foot) = (100. - 1.5 * half * tier as f32, FLOOR - rise * tier as f32);
        if column == 0 {
            let high = 0.5 * (rise * tier as f32 + 3.);
            let wide = 0.5 * columns as f32 * step + 3.;
            let shelf = self.rack.moved([0., foot + high - 3., z]);
            space.block(&shelf, [wide, high, 0.8 * half], Self::steel(0.14, 0.3));
        }
        let own = hash(j as i32, 21);
        let (jog, turn) = match status {
            AgentStatus::Working => (
                0.3 * half * (TAU * (2. * self.t + own)).sin().max(0.),
                0.42 * (TAU * (self.t + own)).sin(),
            ),
            AgentStatus::Done => (0., 0.14 * (TAU * (self.t + own)).sin()),
            _ => (0., 0.),
        };
        let part = self
            .rack
            .moved([x, foot - 3.4 - half - jog, z])
            .turned([0., 1., 0.], turn);
        let edge = if tiers > 2 { 0.4 } else { 0.6 };
        space.block(&part, [half, half, 0.7 * half], Self::steel(0.22, edge));
        let face = [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)]
            .map(|(u, v)| part.place([0.78 * half * u, 0.78 * half * v, 0.72 * half]));
        space.sheet(&face, 0.12, status_ink(status));
        let mark = part.place([0., 0., 0.74 * half]);
        (mark, (0.46 * half).max(2.6))
    }
}

fn length(v: V3) -> f32 {
    crate::ambient::space::dot(v, v).sqrt()
}

/// The point `f` of the way from `a` to `b`.
fn mix_v(a: V3, b: V3, f: f32) -> V3 {
    add(scale(a, 1. - f), scale(b, f))
}

#[cfg(test)]
mod tests;
