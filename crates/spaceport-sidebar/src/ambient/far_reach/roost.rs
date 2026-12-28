//! Roost: a line of poles marching away over the fields at dusk, and the fleet
//! as the flock on its wires.
//!
//! Every counted agent is a bird with its mark on its breast. A gust runs up the
//! line and the working birds go up with it, one after another from the near end.
//! They wheel round the pole together, banking into the turn and passing in front
//! of the moon and behind the crossarms, and come back each to its own perch. A
//! finished bird only hops, an idle one shifts its feet, and a blocked one holds
//! to its wire. The wires swing when the flock leaves and again when it lands.

use super::depth::{badge, glow, mix, seen};
use crate::ambient::{
    bench::{Bench, show, status_ink},
    draw::{G, Ink, Part},
    space::{Finish, Pose, Space, V3, add, scale, sub, unit},
    stage::{TAU, clamp, fract, hash, ramp},
};
use core::f32::consts::PI;
use spaceport_client::protocol::AgentStatus;

/// How far apart the poles stand across the stage, and where the near one is.
const SPAN: f32 = 122.;
const NEAR_POLE: f32 = -22.;
/// Half a crossarm's length, and where its two wires hang along it.
const ARM: f32 = 27.;
const WIRES: [f32; 2] = [-20., 20.];
/// How far a wire sags between poles.
const SAG: f32 = 15.;
/// When the first bird goes up and the last one lands.
const UP: f32 = 0.08;
const DOWN: f32 = 0.9;
/// How much later the far end of the flock goes than the near end.
const WAVE: f32 = 0.24;
/// How deep the fields run before they meet the sky.
const HORIZON: f32 = -230.;
/// The wing beats of a loop.
const BEATS: f32 = 26.;

pub(super) fn plot(g: &mut G, bench: Bench) {
    let marks = bench.marks();
    let n = marks.len();
    let half = (bench.across() as f32, bench.down() as f32);
    let line = Line::at(g.t, bench.load() as f32, half, n);
    let mut space = Space::behind(Vec::new());
    line.dusk(&mut space);
    line.fields(&mut space);
    line.poles(&mut space);
    line.wires(&mut space);
    line.wind(&mut space);
    let birds: Vec<Bird> = (0..n).map(|j| line.bird(j, marks.get(j))).collect();
    let beat = 0.5 + 0.5 * (4. * TAU * line.t).sin();
    for bird in &birds {
        bird.draw(&mut space);
        glow(&mut space, bird.breast(), bird.r(), bird.status, beat);
    }
    show(g, bench, space);
    for bird in &birds {
        badge(g, bench, bird.breast(), bird.r(), bird.status);
    }
}

/// The line of poles at one instant.
struct Line {
    t: f32,
    load: f32,
    half: (f32, f32),
    /// The birds on it, the crossarms up each pole, and the perches on a wire.
    n: usize,
    levels: usize,
    perches: usize,
    /// How fast the line falls away from the viewer as it runs right.
    away: f32,
}

impl Line {
    fn at(t: f32, load: f32, half: (f32, f32), n: usize) -> Self {
        let levels = ((2. * half.1 / 104.) as usize).clamp(2, 6);
        Self {
            t,
            load,
            half,
            n,
            levels,
            perches: n.div_ceil(levels * WIRES.len()).max(1),
            // The turn of the view shows a little of each side of the line.
            away: (0.74 + 0.12 * (TAU * t).sin()) * 94. / (half.0 + NEAR_POLE),
        }
    }

    /// The line's own point `x` along it and `out` toward the viewer from its
    /// middle, at the height `y`.
    fn place(&self, x: f32, out: f32, y: f32) -> V3 {
        let run = unit([1., 0., -self.away]);
        [
            x - run[2] * out * 0.8,
            y,
            6. - self.away * (x - NEAR_POLE) + run[0] * out,
        ]
    }

    /// The height of crossarm `level`, from the top down.
    fn arm(&self, level: usize) -> f32 {
        // The near ends of the wires are drawn larger, so the top one hangs low
        // enough to stay in the gap.
        let (top, foot) = (-0.75 * self.half.1 + 15., 0.5 * self.half.1);
        mix(top, foot, level as f32 / (self.levels - 1).max(1) as f32)
    }

    /// How hard the wires still swing: hit as the flock leaves and as it lands.
    fn swing(&self) -> f32 {
        let hit = |at: f32| {
            let since = self.t - at;
            ramp(0., 0.03, since) * (1. - ramp(0.03, 0.2, since)) * (22. * TAU * since).sin()
        };
        3.2 * (hit(UP + 0.04) + hit(DOWN - 0.1))
    }

    /// The point `x` along the wire hung at `out` from crossarm `level`.
    fn wire(&self, level: usize, out: f32, x: f32) -> V3 {
        let along = fract((x - NEAR_POLE) / SPAN);
        let sag = 4. * along * (1. - along);
        let swing = self.swing() * sag;
        self.place(
            x,
            out + swing,
            self.arm(level) - 8. + SAG * sag + 0.4 * swing,
        )
    }

    /// The place along the line that is seen `x` across the panel.
    fn seen_at(&self, x: f32) -> f32 {
        let start = 6. + self.away * NEAR_POLE;
        x * (340. - start) / (340. - self.away * x)
    }

    /// Where bird `j` perches: the near wires fill first, each from its middle.
    fn perch(&self, j: usize) -> V3 {
        let rows = self.levels * WIRES.len();
        let (row, column) = (j % rows, j / rows);
        // The first birds take the middle levels, where the eye rests.
        let level = (row / 2 + self.levels / 2) % self.levels;
        let out = WIRES[1 - row % 2];
        let filled = (self.n - row).div_ceil(rows).max(1) as f32;
        let step = 2. * (self.half.0 - 22.) / filled;
        // The birds of the near wire fall between those of the far one.
        let shift = 0.25 * step * if row % 2 == 0 { -1. } else { 1. };
        let across = (column as f32 - (filled - 1.) / 2.) * step + shift;
        // Find the place on this wire that the panel shows there.
        let mut x = self.seen_at(across);
        for _ in 0..4 {
            let ((shown, _), near) = seen(self.wire(level, out, x));
            x += (across - shown as f32) / near;
        }
        let at = self.wire(level, out, x);
        add(at, [0., -5.6 * self.size(), 0.])
    }

    /// How large a bird is drawn: smaller as the wires fill.
    fn size(&self) -> f32 {
        let room = 2. * self.half.0 / self.perches as f32;
        (room / 34.).clamp(0.72, 1.5)
    }

    /// How far through its flight bird `j` is, or nothing while it perches. The
    /// near end of the flock goes first.
    fn flight(&self, j: usize) -> f32 {
        let late = WAVE * (0.6 * j as f32 / self.n.max(1) as f32 + 0.4 * hash(j as i32, 3));
        clamp((self.t - UP - late) / (DOWN - UP - WAVE))
    }

    /// Where bird `j` is on the wing: carried off its perch, round the pole and
    /// back onto it.
    fn wing(&self, j: usize) -> V3 {
        let f = self.flight(j);
        let perch = self.perch(j);
        let away = ramp(0., 0.2, f) * (1. - ramp(0.8, 1., f));
        let start = perch[2].atan2(perch[0]);
        // It eases off the wire, so the turn is slow at both ends.
        let turns = if self.load > 0.55 { 2. } else { 1. };
        let round = start + TAU * turns * ramp(0., 1., f);
        let lane = hash(j as i32, 5);
        let (rx, rz) = (self.half.0 * mix(0.5, 0.72, lane), mix(48., 82., lane));
        let climb = 0.42 * self.half.1;
        let y = -0.12 * self.half.1 + climb * (round + 0.8 * lane - 0.9).sin() + 26. * (lane - 0.5);
        let circle = [rx * round.cos(), y, rz * round.sin()];
        add(scale(perch, 1. - away), scale(circle, away))
    }

    /// Where bird `j` is now, for the state it is in.
    fn spot(&self, j: usize, status: AgentStatus) -> V3 {
        let q = TAU * self.t;
        let own = TAU * hash(j as i32, 9);
        match status {
            AgentStatus::Working => self.wing(j),
            AgentStatus::Done => {
                let hop = (2. * q + own).sin().max(0.);
                add(self.perch(j), [3. * (q + own).sin(), -9. * hop * hop, 0.])
            }
            AgentStatus::Idle => add(self.perch(j), [2.4 * (q + own).sin(), 0., 0.]),
            _ => self.perch(j),
        }
    }

    /// Bird `j`: where it is, which way it heads and how it holds its wings.
    fn bird(&self, j: usize, status: AgentStatus) -> Bird {
        let at = self.spot(j, status);
        let later = Self {
            t: fract(self.t + 0.004),
            ..*self
        };
        let way = sub(later.spot(j, status), at);
        let f = self.flight(j);
        let own = hash(j as i32, 7);
        let (open, bank) = match status {
            AgentStatus::Working => {
                let open = ramp(0., 0.04, f) * (1. - ramp(0.95, 1., f));
                (open, 0.75 * ramp(0.1, 0.3, f) * (1. - ramp(0.7, 0.9, f)))
            }
            AgentStatus::Done => {
                let hop = (2. * TAU * self.t + TAU * hash(j as i32, 9)).sin().max(0.);
                (0.8 * ramp(0.1, 0.6, hop), 0.)
            }
            _ => (0., 0.),
        };
        // At rest it sits across its wire, and turns to its path as it leaves.
        let side = if own < 0.5 { -1. } else { 1. };
        let rest = [0.8 * side, -0.5, 0.55];
        let path = unit(way);
        let steer = if status == AgentStatus::Working {
            open
        } else {
            0.
        };
        let heading = add(scale(rest, 1. - steer), scale(path, steer));
        let pose = Pose::along(at, add(at, heading)).turned([0., 0., 1.], -bank);
        // Strong beats to climb, a glide on the way round.
        let effort = mix(1., 0.45, ramp(0.2, 0.5, f) * (1. - ramp(0.7, 0.95, f)));
        Bird {
            pose,
            open,
            beat: effort * (TAU * (BEATS * self.t + own)).sin(),
            size: self.size(),
            status,
        }
    }

    /// The poles, their crossarms and what is bolted to them, each smaller than
    /// the one before.
    fn poles(&self, space: &mut Space) {
        let timber = Finish {
            ink: Ink::Primary,
            face: 0.2,
            edge: 0.,
            width: 1.,
        };
        let last = ((self.half.0 + 60.) / SPAN) as i32 + 1;
        for pole in -last..=last {
            let x = NEAR_POLE + SPAN * pole as f32;
            let foot = self.place(x, 0., 0.);
            let foot = [foot[0], self.ground(foot[2]), foot[2]];
            let top = self.place(x, 0., -self.half.1 + 16.);
            if foot[2] > 120. {
                continue;
            }
            let near = pole == 0;
            let post = Pose::along(foot, top);
            let tall = foot[1] - top[1];
            space.lathe(&post, &[(6., 0.), (4.2, tall), (0.1, tall + 5.)], 8, timber);
            for side in [-1., 1.] {
                let edge = [
                    add(foot, [6. * side, 0., 0.]),
                    add(top, [4.2 * side, 0., 0.]),
                ];
                space.curve(
                    (6, 1),
                    |f| add(scale(edge[0], 1. - f), scale(edge[1], f)),
                    0.55,
                    1.2,
                    Ink::Primary,
                );
            }
            for level in 0..self.levels {
                self.crossarm(space, x, level, near);
            }
            if near {
                self.can(space, x);
            }
        }
    }

    /// One crossarm: a beam across the line, its braces, and the cups its wires
    /// sit in.
    fn crossarm(&self, space: &mut Space, x: f32, level: usize, near: bool) {
        let y = self.arm(level);
        let ends = [self.place(x, -ARM, y), self.place(x, ARM, y)];
        let beam = Pose::along(self.place(x, 0., y), ends[1]);
        let wood = Finish {
            ink: Ink::Primary,
            face: 0.22,
            edge: 0.6,
            width: 1.2,
        };
        space.block(&beam, [3.4, 3.4, ARM], wood);
        for out in WIRES {
            let brace = [self.place(x, 0.7 * out, y + 3.), self.place(x, 0., y + 19.)];
            space.line(&brace, 0.5, 1.4, Ink::Primary);
            if !near {
                space.dot(self.place(x, out, y - 5.), 4., 0.5, Ink::Muted);
                continue;
            }
            let cup = Pose::along(self.place(x, out, y - 3.), self.place(x, out, y - 9.));
            let glass = Finish {
                ink: Ink::Muted,
                face: 0.22,
                edge: 0.6,
                width: 1.,
            };
            space.lathe(
                &cup,
                &[(3.2, 0.), (3.2, 2.), (1.8, 2.6), (2.6, 5.)],
                6,
                glass,
            );
        }
    }

    /// The transformer hung from the near pole, and the rungs below it.
    fn can(&self, space: &mut Space, x: f32) {
        let y = mix(self.arm(0), self.arm(1), 0.62);
        let at = self.place(x, 15., y);
        let can = Pose::along(add(at, [0., 13., 0.]), at);
        let steel = Finish {
            ink: Ink::Muted,
            face: 0.22,
            edge: 0.5,
            width: 1.,
        };
        space.lathe(
            &can,
            &[(9., 0.), (9.6, 2.), (9.6, 23.), (7., 26.), (0.1, 27.)],
            12,
            steel,
        );
        for rung in 0..7 {
            let y = self.half.1 - 34. - 13. * rung as f32;
            let side = if rung % 2 == 0 { 9. } else { -9. };
            let peg = [
                self.place(x, 0., y),
                add(self.place(x, 0., y), [side, 0., 2.]),
            ];
            space.line(&peg, 0.5, 1.6, Ink::Muted);
        }
    }

    /// The wires, from the near edge of the panel away to the far one.
    fn wires(&self, space: &mut Space) {
        let (from, to) = (
            self.seen_at(-self.half.0 - 6.),
            self.seen_at(self.half.0 + 6.).min(NEAR_POLE + 4. * SPAN),
        );
        for level in 0..self.levels {
            for out in WIRES {
                let at = |f: f32| self.wire(level, out, mix(from, to, f));
                let (a, width) = if out > 0. { (0.6, 1.5) } else { (0.46, 1.1) };
                space.curve((36, 3), at, a, width, Ink::Primary);
            }
        }
    }

    /// The gust: streamers that pour along the line as the flock goes up.
    fn wind(&self, space: &mut Space) {
        space.part(Part::Atmosphere, |space| {
            for n in 0..13 {
                let seed = |k: i32| hash(n, k + 30);
                let gust = (self.t + 0.02 - 0.16 * seed(1)) / 0.24;
                let calm = fract(self.t + seed(2));
                // Most blow with the gust; the rest wander past all loop.
                let (f, a) = if n % 3 == 0 {
                    (calm, 0.35)
                } else {
                    (gust, 0.6)
                };
                if !(0. ..1.).contains(&f) {
                    continue;
                }
                let fade = a * (PI * f).sin().powi(2);
                let y = self.half.1 * (1.7 * seed(3) - 0.95);
                let at = |g: f32| {
                    let x = self.half.0 * (2.6 * (f + 0.24 * g) - 1.6);
                    let wave = 9. * (TAU * (0.8 * g + 2. * f + seed(4))).sin();
                    self.place(x, 60. * seed(5) - 10., y + wave)
                };
                space.curve((12, 3), at, fade, 1.1, Ink::Muted);
            }
        });
    }

    /// The moon low behind the line, with the cloud that crosses it.
    fn dusk(&self, space: &mut Space) {
        space.part(Part::Plate, |space| {
            let r = 0.62 * self.half.0.min(self.half.1);
            let at = [0.5 * self.half.0, -0.36 * self.half.1, -150.];
            let moon = Pose::FRONT.moved(at);
            let disc: Vec<V3> = (0..40)
                .map(|n| {
                    let (sin, cos) = (TAU * n as f32 / 40.).sin_cos();
                    moon.place([r * cos, r * sin, 0.])
                })
                .collect();
            space.sheet(&disc, 0.34, Ink::Muted);
            space.arc(&moon, (r, 0.), (0., TAU), 1., 1.6, Ink::Muted);
            for (x, y, size) in [
                (-0.3, -0.35, 0.2),
                (0.25, 0.1, 0.27),
                (-0.1, 0.5, 0.13),
                (0.5, -0.4, 0.1),
            ] {
                let crater = moon.moved([r * x, r * y, 0.]);
                space.arc(&crater, (r * size, 0.), (0., TAU), 0.5, 1.2, Ink::Muted);
            }
            for cloud in 0..4 {
                let y = r * (0.32 * cloud as f32 - 0.2);
                let drift = 0.18 * r * (TAU * self.t + cloud as f32).sin();
                let half = r * (1.25 - 0.2 * cloud as f32);
                let line = |f: f32| {
                    let x = drift + half * (2. * f - 1.);
                    moon.place([x, y + 4. * (5. * f + cloud as f32).sin(), 14.])
                };
                space.curve((14, 7), line, 0.8, 1.5, Ink::Primary);
            }
        });
    }

    /// The fields under the line: furrows that run away to a low horizon.
    fn fields(&self, space: &mut Space) {
        let depth = |f: f32| mix(70., HORIZON, f);
        space.part(Part::Plate, |space| {
            for n in -9..=9 {
                let x = 0.42 * self.half.0 * n as f32;
                let at = |f: f32| [x + 30. * f, self.ground(depth(f)), depth(f)];
                space.curve((10, 2), at, 0.6, 1.1, Ink::Primary);
            }
            // The horizon, and two rows of low hills on it.
            for (n, a) in [(0, 1.2), (1, 1.), (2, 0.8)] {
                let wide = 1.9 * self.half.0;
                let high = 11. * n as f32;
                let at = |g: f32| {
                    let roll = (5. * g + 2.1 * n as f32).sin() + 0.5 * (13. * g).cos();
                    [
                        mix(-wide, wide, g),
                        self.ground(HORIZON) - high * (0.9 + 0.5 * roll),
                        HORIZON,
                    ]
                };
                space.curve((24, 4), at, a, 1.3, Ink::Primary);
            }
        });
    }

    /// The height of the field where it is `z` deep.
    fn ground(&self, z: f32) -> f32 {
        self.half.1 - 12. - 26. * (70. - z) / (70. - HORIZON)
    }
}

/// One bird at one instant.
struct Bird {
    /// Its middle, its bill along Z and its back up.
    pose: Pose,
    /// How far its wings are spread, 0 folded, and where they are in their beat.
    open: f32,
    beat: f32,
    size: f32,
    status: AgentStatus,
}

impl Bird {
    fn at(&self, p: V3) -> V3 {
        self.pose.place(scale(p, self.size))
    }

    /// How large its mark is drawn.
    fn r(&self) -> f32 {
        (3.1 * self.size).max(2.7)
    }

    /// Where its mark sits.
    fn breast(&self) -> V3 {
        add(self.at([0., 0., 0.]), [0., 0., 3.])
    }

    /// A body, a fanned tail and two jointed wings, in the ink of its state.
    fn draw(&self, space: &mut Space) {
        let ink = status_ink(self.status);
        let feathers = Finish {
            ink: Ink::Primary,
            face: 0.22,
            edge: 0.,
            width: 1.,
        };
        let body = [(0.2, -6.), (3.2, 0.), (2., 5.), (2.2, 7.), (0.2, 11.)]
            .map(|(r, z)| (r * self.size, z * self.size));
        space.lathe(&self.pose, &body, 5, feathers);
        let spine = [
            [0., -2.9, -2.],
            [0., -3.2, 2.],
            [0., -2.2, 6.],
            [0., 0., 11.],
        ];
        space.line(&spine.map(|p| self.at(p)), 0.6, 1.3, Ink::Primary);
        let belly = [[0., 2.6, -4.], [0., 3.3, 1.], [0., 2.2, 5.], [0., 0., 11.]];
        space.line(&belly.map(|p| self.at(p)), 0.55, 1.1, Ink::Primary);
        // Its feet come down as its wings close.
        for side in [-1.2, 1.2] {
            let hip = self.at([side, 2.6, 0.]);
            let foot = add(hip, [0., 3. * self.size * (1. - self.open), 0.]);
            space.line(&[hip, foot], 0.6, 1.1, Ink::Primary);
        }
        let fan = 2. + 2.6 * self.open;
        let tail = [[0., -0.5, -5.], [-fan, 0., -13.], [fan, 0., -13.]].map(|p| self.at(p));
        space.sheet(&tail, 0.22, ink);
        for side in [-1., 1.] {
            let [root, wrist, tip, hind, back] = self.wing(side);
            space.sheet(&[root, wrist, hind, back], 0.22, ink);
            space.sheet(&[wrist, tip, hind], 0.22, ink);
            space.line(&[back, root, wrist, tip], 0.6, 1.3, ink);
            space.line(&[wrist, tip, hind, back], 0.42, 0.9, ink);
        }
    }

    /// The corners of the wing on `side`: its root, wrist, tip, and the two along
    /// its trailing edge. Folded, it lies along the body.
    fn wing(&self, side: f32) -> [V3; 5] {
        let o = self.open;
        // The outer half follows the inner one.
        let (inner, outer) = (0.62 * self.beat * o, (0.95 * self.beat + 0.15) * o);
        let wrist = [2.8 + 8.6 * o * inner.cos(), 2.2 + 8.6 * inner.sin()];
        let tip = [
            wrist[0] + 12. * o * outer.cos(),
            wrist[1] + 12. * o * outer.sin(),
        ];
        let at = |[x, up]: [f32; 2], z: f32| self.at([side * x, -up, z]);
        [
            at([2., 2.], 4.),
            at(wrist, mix(1., 5.5, o)),
            at(tip, mix(-9., -2., o)),
            at(
                [wrist[0] * mix(0.9, 1., o), wrist[1] - 0.6],
                mix(-7., -3.5, o),
            ),
            at([2., 1.6], -3.),
        ]
    }
}

#[cfg(test)]
mod tests;
