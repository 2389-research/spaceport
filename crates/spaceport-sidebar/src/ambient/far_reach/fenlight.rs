//! Fenlight: a marsh at last light, open water running away between banks of
//! cattails, with a heron fishing it and the fleet's fireflies over it.
//!
//! The heron stalks a step, draws its neck back and strikes. Its wings flare,
//! rings run out over the water, and it lifts a fish, swallows and settles. Every
//! counted agent is a firefly that carries its mark. A working one circles wide
//! and trails light, a finished one drifts in a small ring, an idle one hovers,
//! and a blocked one has landed on a cattail of its own and stays there. The
//! water is a true mirror: what hangs low over it is seen again below.

use super::depth::{badge, glow, mix};
use crate::ambient::{
    bench::{Bench, show, status_ink},
    draw::{G, Ink, Part},
    space::{Finish, Pose, Space, V3, add, scale, sub},
    stage::{TAU, clamp, hash, ramp},
};
use core::f32::consts::PI;
use spaceport_client::protocol::AgentStatus;

/// How deep the marsh runs before the far bank.
const FAR: f32 = -420.;
/// When the heron has coiled, when it strikes, and when it has its fish up.
const COIL: f32 = 0.36;
const STRIKE: f32 = 0.43;
const RAISED: f32 = 0.6;
/// How far the heron is turned out of profile, toward the viewer.
const TURNED: f32 = 0.34;
/// The steps a firefly's trail is drawn in, and how much of the loop it spans.
const TRAIL: usize = 12;
const TAIL: f32 = 0.13;
/// The most fireflies whose reeds are drawn with their blades, in a sidebar and in
/// a wider panel.
const BLADED: (usize, usize) = (12, 24);

pub(super) fn plot(g: &mut G, bench: Bench) {
    let marks = bench.marks();
    let n = marks.len();
    let half = (bench.across() as f32, bench.down() as f32);
    let most = if bench.narrow() { BLADED.0 } else { BLADED.1 };
    let fen = Fen {
        bladed: n <= most,
        ..Fen::at(g.t, bench.load() as f32, half, n)
    };
    let mut space = Space::behind(Vec::new());
    fen.shore(&mut space);
    fen.water(&mut space);
    fen.banks(&mut space);
    for upright in [true, false] {
        fen.heron(&mut space, upright);
    }
    fen.rings(&mut space);
    let beat = 0.5 + 0.5 * (4. * TAU * fen.t).sin();
    let r = if n > 24 { 3.2 } else { 4.2 };
    let flies: Vec<(V3, AgentStatus)> = (0..n)
        .map(|j| (fen.fly(j, marks.get(j), fen.t), marks.get(j)))
        .collect();
    for (j, &(at, status)) in flies.iter().enumerate() {
        fen.light(&mut space, j, at, status);
        glow(&mut space, at, r, status, beat);
    }
    show(g, bench, space);
    for (at, status) in flies {
        badge(g, bench, at, r, status);
    }
}

/// The marsh at one instant.
struct Fen {
    t: f32,
    load: f32,
    half: (f32, f32),
    n: usize,
    /// Whether the reeds the blocked land on are drawn with their blades.
    bladed: bool,
    /// How far below the eye the water lies.
    water: f32,
    /// The slow turn of the view over the marsh.
    view: Pose,
}

/// One cattail: where it stands, how tall it grows and how far it leans.
#[derive(Clone, Copy)]
struct Reed {
    foot: V3,
    tall: f32,
    lean: f32,
    seed: i32,
}

impl Fen {
    fn at(t: f32, load: f32, half: (f32, f32), n: usize) -> Self {
        Self {
            t,
            load,
            half,
            n,
            bladed: true,
            water: 0.56 * half.1,
            view: Pose::FRONT
                .moved([0., 0., -90.])
                .turned([0., 1., 0.], 15. / half.0 * (TAU * t).sin()),
        }
    }

    /// A point of the marsh, `y` above the water.
    fn place(&self, x: f32, y: f32, z: f32) -> V3 {
        self.view.place([x, self.water - y, z + 90.])
    }

    /// The gust over the marsh at `x`: it runs across from the left.
    fn breeze(&self, x: f32, seed: i32) -> f32 {
        let q = TAU * self.t;
        let own = TAU * hash(seed, 61);
        (q - 0.012 * x).sin() + 0.35 * (3. * q + own).sin()
    }

    /// The point `f` of the way up a reed.
    fn stem(&self, reed: Reed, f: f32) -> V3 {
        let bend = reed.lean + 0.055 * self.breeze(reed.foot[0], reed.seed);
        let [x, _, z] = reed.foot;
        self.place(x + reed.tall * bend * f * f, reed.tall * f, z)
    }

    fn reed(&self, space: &mut Space, reed: Reed, fine: bool) {
        let ink = Ink::Primary;
        let (a, width) = if fine { (0.4, 1.4) } else { (0.62, 1.1) };
        space.curve((6, 1), |f| self.stem(reed, f), a, width, ink);
        // The head: a cylinder below the tip of the stem.
        let r = 0.02 * reed.tall + 1.1;
        let (low, top) = (self.stem(reed, 0.76), self.stem(reed, 0.93));
        if !fine {
            space.line(&[low, top], 0.6, (2. * r).min(5.), ink);
            return;
        }
        let head = Finish {
            ink,
            face: 0.22,
            edge: 0.3,
            width: 1.,
        };
        let long = 0.17 * reed.tall;
        let profile = [
            (0.4 * r, 0.),
            (r, 0.1 * long),
            (r, 0.9 * long),
            (0.3 * r, long),
        ];
        space.lathe(&Pose::along(low, top), &profile, 7, head);
        // Two blades that rise from the foot, fold over and droop.
        for side in [-1., 1.] {
            let own = hash(reed.seed, 71 + side as i32);
            let long = reed.tall * mix(0.6, 0.85, own);
            let reach =
                side * mix(0.2, 0.36, own) + 0.05 * self.breeze(reed.foot[0], reed.seed + 9);
            let at = |f: f32, wide: f32| {
                let droop = 0.42 * f.powi(4);
                let x = reed.foot[0] + long * reach * f.powf(1.6) + wide * (1. - f);
                self.place(x, long * (f - droop), reed.foot[2] + 8. * side * f)
            };
            for step in 0..5 {
                let (f, g) = (step as f32 / 5., (step + 1) as f32 / 5.);
                space.sheet(
                    &[at(f, -1.8), at(f, 1.8), at(g, 1.8), at(g, -1.8)],
                    0.2,
                    ink,
                );
            }
            space.curve((9, 3), |f| at(f, 1.8), 0.32, 1., ink);
        }
    }

    /// The banks: clumps of cattail down both sides, the near ones framing the
    /// water and the far ones closing it off.
    fn banks(&self, space: &mut Space) {
        let (wide, high) = self.half;
        for (n, z) in [70., 24., -110., -190., -300.].into_iter().enumerate() {
            let fine = z > 0.;
            for side in [-1., 1.] {
                let stems = if fine { 5 } else { 7 };
                for k in 0..stems {
                    let seed = 40 * n as i32 + 10 * side as i32 + k;
                    let near = 340. / (340. - z);
                    let inward = mix(0.02, if fine { 0.34 } else { 0.62 }, hash(seed, 3));
                    let x = side * wide * (1.04 - inward) / near;
                    let tall = high * mix(0.7, 1.35, hash(seed, 5)) * (1. - 0.5 * inward);
                    let reed = Reed {
                        foot: [x, 0., z + 14. * (hash(seed, 7) - 0.5)],
                        tall: tall.min(420.),
                        lean: 0.14 * (hash(seed, 9) - 0.5) - 0.05 * side,
                        seed,
                    };
                    self.reed(space, reed, fine);
                }
            }
        }
    }

    /// The far bank, the mist that lies along it, and the first stars.
    fn shore(&self, space: &mut Space) {
        let wide = 2.6 * self.half.0;
        let q = TAU * self.t;
        space.part(Part::Atmosphere, |space| {
            for n in 0..26 {
                let (x, y) = (hash(n, 81) - 0.5, hash(n, 82));
                let at = [
                    2.6 * self.half.0 * x,
                    -self.half.1 * (0.25 + 1.2 * y),
                    -170.,
                ];
                let twinkle = 0.6 + 0.4 * (q * (1 + n % 3) as f32 + n as f32).sin();
                space.dot(at, 1.3 + 0.9 * hash(n, 83), 1.3 * twinkle, Ink::Muted);
            }
        });
        for (row, (z, high, a)) in [(FAR, 0.34, 0.5), (FAR + 60., 0.2, 0.7)]
            .into_iter()
            .enumerate()
        {
            let top = |f: f32| {
                let x = mix(-wide, wide, f);
                let tree = (0.05 * x + 2. * row as f32).sin() + 0.6 * (0.13 * x).sin().abs();
                self.place(x, high * self.half.1 * (0.75 + 0.22 * tree), z)
            };
            for step in 0..16 {
                let (f, g) = (step as f32 / 16., (step + 1) as f32 / 16.);
                let foot = |f: f32| self.place(mix(-wide, wide, f), 0., z);
                space.sheet(&[top(f), top(g), foot(g), foot(f)], 0.3, Ink::Primary);
            }
            space.curve((40, 8), top, a, 1.2, Ink::Primary);
        }
        space.part(Part::Atmosphere, |space| {
            for n in 0..5 {
                let z = -330. + 62. * n as f32;
                let drift = 0.3 * wide * (q + 1.7 * n as f32).sin();
                let long = 0.75 * wide * mix(0.6, 1., hash(n, 91));
                let y = 6. + 5. * n as f32;
                let at = |f: f32| {
                    let swell = 9. * (PI * f).sin() * (1. + (9. * f + n as f32 + q).sin());
                    self.place(drift + long * (f - 0.5), y + swell, z)
                };
                space.curve((20, 4), at, 0.42, 2.6, Ink::Muted);
            }
        });
    }

    /// The surface: broken lines of ripple that close up toward the far bank, and
    /// lily pads lying on it.
    fn water(&self, space: &mut Space) {
        let q = TAU * self.t;
        space.part(Part::Plate, |space| {
            for n in 0..15 {
                let f = n as f32 / 14.;
                let z = mix(120., FAR + 70., f.powf(0.8));
                for k in 0..4 {
                    let seed = 5 * n + k;
                    let reach = self.half.0 * (340. - z) / 340.;
                    let long = reach * mix(0.25, 0.6, hash(seed, 21));
                    let middle = reach * (0.62 * k as f32 - 0.93 + 0.3 * hash(seed, 22));
                    let drift = 9. * (q + TAU * hash(seed, 23)).sin();
                    let at = |g: f32| {
                        let lift = 1.6 * (PI * g).sin() * (12. * g + 2. * q + n as f32).sin();
                        self.place(middle + drift + long * (g - 0.5), lift, z)
                    };
                    space.curve((8, 4), at, 0.62, 1.1, Ink::Primary);
                }
            }
            for n in 0..9 {
                let z = mix(110., -150., hash(n, 31));
                let reach = self.half.0 * (340. - z) / 340.;
                let x = reach * (1.7 * (n as f32 + 0.5) / 9. - 0.85);
                let r = mix(7., 13., hash(n, 33));
                let turn = 0.4 * (q + n as f32).sin() + 5. * hash(n, 34);
                let rim = |f: f32| {
                    let angle = turn + 0.4 + (TAU - 0.8) * f;
                    self.place(x + r * angle.cos(), 0.8, z + r * angle.sin())
                };
                let mut pad: Vec<V3> = (0..12).map(|k| rim(k as f32 / 11.)).collect();
                pad.push(self.place(x, 0.8, z));
                space.sheet(&pad, 0.22, Ink::Muted);
                pad.push(rim(0.));
                space.line(&pad, 0.6, 1.1, Ink::Muted);
            }
        });
    }

    /// The scale the heron is drawn at, and where it stands.
    fn stance(&self) -> (f32, V3) {
        self.stance_at(self.t)
    }

    fn stance_at(&self, t: f32) -> (f32, V3) {
        let k = (self.half.1 / 150.).clamp(0.66, 1.6);
        // It takes one slow step forward before the strike and one back after.
        let step = ramp(0.06, 0.26, t) - ramp(0.76, 0.94, t);
        (k, [-52. * k.min(1.1) + 12. * k * step, 0., -30.])
    }

    /// Where the heron's bill meets the water, `x` across and `z` deep.
    fn caught(&self) -> (f32, f32) {
        let (k, foot) = self.stance_at(STRIKE);
        let (sin, cos) = TURNED.sin_cos();
        (foot[0] + 80.6 * k * cos, foot[2] + 80.6 * k * sin)
    }

    /// The heron, or its reflection in the water.
    fn heron(&self, space: &mut Space, upright: bool) {
        let (k, foot) = self.stance();
        let t = self.t;
        let strike = ramp(STRIKE - 0.015, STRIKE + 0.012, t) * (1. - ramp(0.48, RAISED, t));
        Heron {
            fen: self,
            k,
            foot,
            upright,
            coil: ramp(0.28, COIL, t) * (1. - ramp(STRIKE - 0.015, STRIKE, t)),
            strike,
            gulp: ramp(0.56, 0.63, t) * (1. - ramp(0.7, 0.8, t)),
            flare: ramp(STRIKE - 0.03, STRIKE + 0.04, t) * (1. - ramp(0.54, 0.74, t)),
            fish: ramp(STRIKE + 0.02, 0.5, t) * (1. - ramp(0.64, 0.68, t)),
        }
        .draw(space);
    }

    /// The rings the strike sends out, and the ones about the heron's legs.
    fn rings(&self, space: &mut Space) {
        let (x, z) = self.caught();
        let ring = |space: &mut Space, (x, z): (f32, f32), r: f32, a: f32, width: f32| {
            let at = |f: f32| {
                let (sin, cos) = (TAU * f).sin_cos();
                self.place(x + r * cos, 0.5, z + r * sin)
            };
            space.curve((30, 5), at, a, width, Ink::Primary);
        };
        for n in 0..5 {
            let since = (self.t - STRIKE - 0.028 * n as f32) / 0.36;
            if (0. ..1.).contains(&since) {
                let r = 4. + 118. * since.powf(0.75);
                ring(space, (x, z), r, 0.85 * (1. - since).powf(1.3), 1.7);
            }
        }
        // Drops thrown up by the bill.
        let since = (self.t - STRIKE) / 0.075;
        if (0. ..1.).contains(&since) {
            for n in 0..14 {
                let (sin, cos) = (TAU * hash(n, 41)).sin_cos();
                let out = 34. * since * mix(0.4, 1., hash(n, 42));
                let up = mix(60., 130., hash(n, 43)) * since * (1. - since);
                let at = self.place(x + out * cos, up, z + out * sin);
                space.dot(at, 2.6, 0.9 * (1. - since * since), Ink::Primary);
            }
        }
        let (k, foot) = self.stance();
        for n in 0..2 {
            let f = (2. * self.t + 0.5 * n as f32).fract();
            let a = 0.4 * (PI * f).sin();
            ring(space, (foot[0], foot[2]), k * (5. + 17. * f), a, 1.);
        }
    }

    /// The place firefly `j` keeps: rows that fill the air from the water up, in
    /// the fleet's own order, each at a depth of its own.
    fn haunt(&self, j: usize) -> V3 {
        let (wide, high) = self.half;
        let columns = ((2. * wide / 50.) as usize).clamp(1, self.n.max(1));
        let least = self.n.div_ceil(columns);
        let columns = self.n.div_ceil(least.max(1)).max(1);
        let rows = self.n.div_ceil(columns).max(1);
        let (row, column) = (j / columns, j % columns);
        let filled = columns.min(self.n - row * columns) as f32;
        let step = 2. * (0.92 * wide - 17.) / filled.max(2.);
        let stagger = if row % 2 == 0 { -0.12 } else { 0.12 } * step.min(50.);
        let across = (column as f32 - (filled - 1.) / 2.) * step + stagger;
        let rise =
            (row as f32 + 0.5) / rows as f32 + 0.1 * (hash(j as i32, 53) - 0.5) / rows as f32;
        let down = mix(0.42, -0.86, rise) * high;
        let z = mix(-120., 20., hash(j as i32, 55));
        let away = (340. - z) / 340.;
        [across * away, self.water - down * away, z]
    }

    /// Where firefly `j` is at `t`.
    fn fly(&self, j: usize, status: AgentStatus, t: f32) -> V3 {
        let [x, y, z] = self.haunt(j);
        let own = hash(j as i32, 57);
        let turns = if status == AgentStatus::Working && self.load > 0.55 {
            3.
        } else {
            2.
        };
        let way = if j.is_multiple_of(2) { 1. } else { -1. };
        let q = TAU * (way * turns * t + own);
        let (rx, ry, rz) = match status {
            AgentStatus::Working => (21., 13., 42.),
            AgentStatus::Done => (6., 3., 9.),
            AgentStatus::Idle => (0., 2.4, 0.),
            _ => return self.perch(j),
        };
        let lift = (TAU * (t + own)).sin();
        self.place(x + rx * q.cos(), y + ry * lift, z + rz * q.sin())
    }

    /// The cattail a blocked firefly has landed on.
    fn landed(&self, j: usize) -> Reed {
        let [x, y, z] = self.haunt(j);
        Reed {
            foot: [x, 0., z],
            tall: y.max(24.),
            lean: 0.,
            seed: 300 + j as i32,
        }
    }

    fn perch(&self, j: usize) -> V3 {
        self.stem(self.landed(j), 1.)
    }

    /// What firefly `j` lights: the trail behind it or the reed under it, and its
    /// reflection.
    fn light(&self, space: &mut Space, j: usize, at: V3, status: AgentStatus) {
        let ink = status_ink(status);
        if status == AgentStatus::Blocked {
            self.reed(space, self.landed(j), self.bladed);
        }
        if matches!(status, AgentStatus::Working | AgentStatus::Done) {
            let steps = if self.n > 24 { TRAIL / 2 } else { TRAIL };
            let trail: Vec<V3> = (0..=steps)
                .map(|n| self.fly(j, status, self.t - TAIL * n as f32 / steps as f32))
                .collect();
            for (n, pair) in trail.windows(2).enumerate() {
                let left = 1. - n as f32 / steps as f32;
                space.line(pair, 0.9 * left, 0.8 + 1.8 * left, Ink::Primary);
            }
        }
        // The mirror image, drawn out into a wavering streak.
        let below = |y: f32| 2. * self.water - y;
        let shake = 2. * (3. * TAU * self.t + j as f32).sin();
        space.lamp([at[0], below(at[1]), at[2]], 9., 0.34, ink);
        for n in 0..4 {
            let y = below(at[1]) + 7. * (n as f32 - 1.5);
            let half = 5. - (n as f32 - 1.5).abs();
            let x = at[0] + shake * if n % 2 == 0 { 1. } else { -1. };
            // A glint is a lamp's own colour on the water, too low to be a mark.
            space.dot([x, y, at[2]], half, 0.3, ink);
        }
    }
}

/// The heron at one instant, or its reflection.
struct Heron<'a> {
    fen: &'a Fen,
    k: f32,
    foot: V3,
    upright: bool,
    /// How far its neck is drawn back, thrown forward, or tipped up to swallow.
    coil: f32,
    strike: f32,
    gulp: f32,
    /// How far its wings are spread, and how much of a fish it holds.
    flare: f32,
    fish: f32,
}

impl Heron<'_> {
    /// The bird's own point: `x` the way it faces, `y` up from its feet and `z`
    /// toward the viewer.
    fn at(&self, [x, y, z]: V3) -> V3 {
        let y = if self.upright { y } else { -y };
        let (sin, cos) = TURNED.sin_cos();
        let (x, z) = (x * cos - z * sin, x * sin + z * cos);
        let k = self.k;
        self.fen
            .place(self.foot[0] + k * x, k * y, self.foot[2] + k * z)
    }

    /// The body's own point, which tips forward about the hips as it strikes.
    fn trunk(&self, [x, y, z]: V3) -> V3 {
        let (sin, cos) = (-0.42 * self.strike + 0.1 * self.coil + 0.12 * self.gulp).sin_cos();
        let y = y - 62.;
        [x * cos - y * sin, 62. + x * sin + y * cos, z]
    }

    fn a(&self) -> f32 {
        if self.upright { 1. } else { 0.4 }
    }

    fn finish(&self, face: f32) -> Finish {
        Finish {
            ink: Ink::Primary,
            face: face * self.a(),
            edge: 0.,
            width: 1.,
        }
    }

    fn stroke(&self, space: &mut Space, points: &[V3], a: f32, width: f32) {
        let points: Vec<V3> = points.iter().map(|&p| self.at(p)).collect();
        space.line(&points, a * self.a(), width, Ink::Primary);
    }

    fn draw(&self, space: &mut Space) {
        self.legs(space);
        self.wing(space, -1.);
        let (tail, chest) = (
            self.at(self.trunk([-34., 54., 0.])),
            self.at(self.trunk([28., 84., 0.])),
        );
        let body = [
            (1., 0.),
            (7., 14.),
            (12., 34.),
            (12.5, 48.),
            (8., 62.),
            (3., 69.),
        ]
        .map(|(r, z)| (r * self.k, z * self.k));
        space.lathe(&Pose::along(tail, chest), &body, 9, self.finish(0.22));
        let edges = [
            [
                [-34., 54., 0.],
                [-14., 71., 0.],
                [6., 86., 0.],
                [26., 88., 0.],
            ],
            [
                [-34., 54., 0.],
                [-8., 52., 0.],
                [12., 62., 0.],
                [29., 80., 0.],
            ],
        ];
        for edge in edges {
            self.stroke(space, &edge.map(|p| self.trunk(p)), 0.6, 1.5);
        }
        self.wing(space, 1.);
        self.neck(space);
    }

    /// Two legs with their knees turned back. One lifts as the bird steps.
    fn legs(&self, space: &mut Space) {
        let t = self.fen.t;
        let lift = |from: f32, to: f32| {
            let f = clamp((t - from) / (to - from));
            (PI * f).sin().powi(2)
        };
        let raised = [lift(0.04, 0.2), lift(0.14, 0.3) + lift(0.76, 0.94)];
        for (side, up) in [(-5., raised[0]), (5., raised[1])] {
            let hip = self.trunk([0., 58., side]);
            let knee = [-7. + 15. * up, 33. + 10. * up, side];
            let ankle = [side * 0.8 + 5. * up, 17. * up, side];
            self.stroke(space, &[hip, knee, ankle], 0.62, 2.2);
            for toe in [-3., 7.] {
                let tip = [ankle[0] + toe, ankle[1] - 0.5, side + 0.4 * toe];
                self.stroke(space, &[ankle, tip], 0.5, 1.3);
            }
        }
    }

    /// The wing on `side`: folded along the body, or thrown up and out.
    fn wing(&self, space: &mut Space, side: f32) {
        let f = self.flare;
        let beat = 4. * f * (9. * TAU * self.fen.t).sin();
        let at = |folded: V3, open: V3| {
            let p = add(scale(folded, 1. - f), scale(open, f));
            self.at(self.trunk([p[0], p[1] + beat * p[2] / 40., side * p[2]]))
        };
        let shoulder = at([20., 84., 10.], [20., 86., 8.]);
        let wrist = at([24., 74., 13.], [22., 118., 34.]);
        // The feathers' tips, from the longest back to the body.
        let tips = [
            at([-40., 50., 7.], [-12., 158., 74.]),
            at([-34., 52., 10.], [-34., 138., 64.]),
            at([-26., 54., 12.], [-46., 114., 48.]),
            at([-16., 58., 12.], [-46., 90., 28.]),
            at([-8., 62., 11.], [-34., 72., 10.]),
        ];
        let roots = |n: usize| {
            let along = n as f32 / 4.;
            add(scale(wrist, 1. - along), scale(shoulder, along))
        };
        for n in 0..4 {
            space.sheet(
                &[roots(n), tips[n], tips[n + 1], roots(n + 1)],
                0.2 * self.a(),
                Ink::Primary,
            );
        }
        for (n, tip) in tips.iter().enumerate() {
            space.line(&[roots(n), *tip], 0.42 * self.a(), 1., Ink::Primary);
        }
        space.line(&tips, 0.5 * self.a(), 1.1, Ink::Primary);
        space.line(
            &[shoulder, wrist, tips[0]],
            0.62 * self.a(),
            1.6,
            Ink::Primary,
        );
    }

    /// The neck's four guides, from the chest to the head, for how it is held.
    fn guides(&self) -> [V3; 4] {
        let rest = [[24., 80.], [56., 100.], [-12., 112.], [22., 146.]];
        let drawn = [[24., 80.], [62., 88.], [-34., 104.], [12., 124.]];
        let struck = [[24., 80.], [44., 92.], [66., 64.], [68., 26.]];
        let tipped = [[24., 80.], [44., 104.], [8., 124.], [26., 152.]];
        core::array::from_fn(|n| {
            let mut p = rest[n];
            for (pose, by) in [
                (drawn, self.coil),
                (struck, self.strike),
                (tipped, self.gulp),
            ] {
                p = [mix(p[0], pose[n][0], by), mix(p[1], pose[n][1], by)];
            }
            if n == 0 {
                self.trunk([p[0], p[1], 0.])
            } else {
                [p[0], p[1], 0.]
            }
        })
    }

    /// The neck, the head with its crest, the bill, and the fish in it.
    fn neck(&self, space: &mut Space) {
        let [a, b, c, d] = self.guides();
        let along = |f: f32| {
            let e = 1. - f;
            let near = add(scale(a, e * e * e), scale(b, 3. * e * e * f));
            add(near, add(scale(c, 3. * e * f * f), scale(d, f * f * f)))
        };
        let points: Vec<V3> = (0..=12).map(|n| self.at(along(n as f32 / 12.))).collect();
        let k = self.k;
        space.pipe(
            &points,
            |f| k * mix(6.4, 3., f.powf(0.6)),
            6,
            self.finish(0.22),
        );
        for side in [-1., 1.] {
            let edge = |f: f32| {
                let way = sub(along((f + 0.02).min(1.)), along((f - 0.02).max(0.)));
                let long = way[0].hypot(way[1]).max(0.01);
                let r = side * mix(6.4, 3., f.powf(0.6));
                let p = along(f);
                self.at([p[0] - r * way[1] / long, p[1] + r * way[0] / long, 0.])
            };
            space.curve((18, 3), edge, 0.6 * self.a(), 1.3, Ink::Primary);
        }
        let angle = mix(mix(-0.14, -1.12, self.strike), 0.7, self.gulp);
        let (sin, cos) = angle.sin_cos();
        let from = |x: f32, y: f32| [d[0] + x * cos - y * sin, d[1] + x * sin + y * cos, 0.];
        let head = [(2.6, 0.), (5.2, 4.), (4.6, 10.), (2., 16.)].map(|(r, z)| (r * k, z * k));
        let pose = Pose::along(self.at(from(-5., 0.)), self.at(from(11., 0.)));
        space.lathe(&pose, &head, 7, self.finish(0.22));
        let gape = 1.4 * self.fish + 0.4;
        self.stroke(
            space,
            &[from(-5., 3.), from(3., 5.2), from(11., 2.), from(41., gape)],
            0.62,
            1.6,
        );
        self.stroke(
            space,
            &[from(-5., -3.), from(9., -3.), from(40., -gape)],
            0.62,
            1.6,
        );
        let bill = [
            from(10., 2.),
            from(41., gape),
            from(40., -gape),
            from(9., -3.),
        ];
        space.sheet(&bill.map(|p| self.at(p)), 0.22 * self.a(), Ink::Primary);
        // The crest streams behind the head.
        let blown = 2. * self.fen.breeze(0., 4);
        for n in 0..2 {
            let low = 3. - 2.5 * n as f32;
            self.stroke(
                space,
                &[from(0., 4.), from(-14., low + 3.), from(-28., low + blown)],
                0.55,
                1.2,
            );
        }
        if self.upright {
            space.dot(
                self.at([from(5., 1.6)[0], from(5., 1.6)[1], 4.5]),
                1.8 * k,
                1.,
                Ink::Primary,
            );
        }
        if self.fish > 0.02 {
            let wag = 3. * (14. * TAU * self.fen.t).sin();
            let s = self.fish;
            let outline = [
                from(34., 9. * s),
                from(39., 4. * s),
                from(38., -6. * s),
                from(34. + 0.4 * wag, -13. * s),
                from(39. + wag, -20. * s),
                from(29. + wag, -20. * s),
                from(32. + 0.4 * wag, -13. * s),
                from(29., -4. * s),
                from(34., 9. * s),
            ]
            .map(|p| self.at(p));
            space.sheet(&outline, 0.22, Ink::Muted);
            space.line(&outline, 0.6 * self.a(), 1.4, Ink::Muted);
        }
    }
}

#[cfg(test)]
mod tests;
