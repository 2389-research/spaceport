//! Parallax: a long hall of square gates that only makes sense from one place.
//! While the camera swings from side to side the hall is slack: it winds and
//! bends, and the near gates slide across the far ones. Then the camera finds
//! the line. The gates fall square, the farthest first, until every one is
//! nested in the one before it, and a cube comes down the middle from the
//! vanishing point and past the viewer, ringing each gate as it goes through.
//! The ring runs back down the hall, and the hall lets go.
//!
//! One function of depth, [`Hall::stand`], says where the hall's middle is and
//! how far it has wound there. The gates, the rails and the cube all ask it, so
//! they cannot part. The camera and the light are [`space`](super::super::space)'s.

use super::super::{
    draw::{G, Ink, Part},
    space::{Cover, Finish, Pose, Space, V3, scale},
    stage::{TAU, clamp, fract, hash, pulse, ramp},
    strain,
};
use core::f32::consts::PI;

/// The gates, the distance between two, and where the nearest leaves the hall.
const GATES: usize = 11;
const STEP: f32 = 72.;
const MOUTH: f32 = 190.;
/// The depth the hall swings about, toward the viewer.
const PIVOT: f32 = 60.;
/// Half a gate's opening, the breadth of its beams and half their depth.
const HALF: f32 = 57.;
const BEAM: f32 = 11.;
const DEEP: f32 = 6.;
/// The gates near enough to hide what is behind their beams.
const SOLID: usize = 4;
/// When the hall starts to draw straight, when it is, and when it lets go.
const DRAWS: (f32, f32) = (0.28, 0.4);
const SLACKENS: (f32, f32) = (0.73, 0.88);
/// How much later the nearest gate squares up than the farthest.
const LAG: f32 = 0.045;
/// When the cube sets out and when it is past the viewer.
const RUNS: (f32, f32) = (0.45, 0.635);
/// How long the ring takes to run back to the vanishing point.
const RETURNS: f32 = 0.1;
/// The far end of the hall.
const END: f32 = MOUTH - STEP * GATES as f32;
const TRAIL: usize = 9;
const SLATS: usize = 3;
const STARS: usize = 46;

pub(super) fn plot(g: &mut G) {
    let hall = Hall::at(g.t, g.m, g.mood.load);
    let mut space = Space::behind(hall.covers());
    for k in 0..GATES {
        hall.gate(&mut space, k);
        hall.bay(&mut space, k);
    }
    hall.end(&mut space);
    hall.cube(&mut space);
    hall.stars(&mut space);
    hall.strain(&mut space);
    space.draw(g);
}

/// The hall at one instant.
struct Hall {
    t: f32,
    /// How hard the machines are working.
    load: f32,
    pose: Pose,
    /// How far the gates have come forward, in steps.
    advance: f32,
}

impl Hall {
    /// `t` of the way through the loop. The review control at `m` swings the far
    /// end of the hall aside.
    fn at(t: f32, m: f32, load: f32) -> Self {
        let q = TAU * t;
        let slack = slack(t, 0.5);
        let yaw = 0.25 * slack * (2. * q).cos() + 0.22 * m;
        let pitch = -0.12 * slack * (q + 0.4).cos();
        Self {
            t,
            load,
            pose: Pose::FRONT
                .moved([0., 0., PIVOT])
                .turned([0., 1., 0.], yaw)
                .turned([1., 0., 0.], pitch),
            // The gates all but stand still while the hall is straight.
            advance: 2. * (t + 0.13 * q.sin()),
        }
    }

    /// How deep gate `k` stands, the nearest first.
    fn depth(&self, k: usize) -> f32 {
        MOUTH - STEP * (k as f32 + 1. - fract(self.advance))
    }

    /// The hall's own axes at `depth`: its middle, and how far it has wound.
    fn stand(&self, depth: f32) -> Pose {
        let q = TAU * self.t;
        let near = clamp((depth - END) / (MOUTH - END));
        let slack = slack(self.t, near);
        let wind = slack * (0.85 * (depth / 210. - q).sin() + 0.12 * (depth / 90. + q).cos());
        // Under load every gate rattles in its place.
        let rattle = 0.09 * self.load * (11. * q + depth / 31.).sin();
        let bend = [
            slack * 20. * (depth / 170. + q).sin(),
            slack * 13. * (depth / 130. - q).cos(),
            depth - PIVOT,
        ];
        self.pose
            .moved(bend)
            .turned([0., 0., 1.], wind + shake(self.t, near) + rattle)
    }

    /// How strongly a mark at `depth` shows: all of it through the hall, fading
    /// in at the far end and out as it passes the viewer. The far half is lifted
    /// against the stage's haze, since it is what the figure points at.
    fn shown(depth: f32) -> f32 {
        let lift = 1. + 0.9 * ramp(-20., -200., depth);
        ramp(END, END + 60., depth) * ramp(184., 128., depth) * lift
    }

    /// How brightly the hall rings at `depth`: where the cube is, and where the
    /// ring has got to on its way back.
    fn ring(&self, depth: f32) -> f32 {
        let run = if (RUNS.0..RUNS.1).contains(&self.t) {
            pulse((depth - cube_depth(self.t)) / 44.)
        } else {
            0.
        };
        let back = (self.t - RUNS.1 + 0.02) / RETURNS;
        let echo = if (0. ..1.).contains(&back) {
            let at = MOUTH + (END - MOUTH) * back;
            0.8 * pulse((depth - at) / 60.) * ramp(1., 0.8, back)
        } else {
            0.
        };
        // Under load rings run down the hall without a rest.
        let train = 0.8 * self.load * strain::beats(depth / 260. - 5. * self.t, 6);
        run.max(echo).max(train)
    }

    /// A gate's own size: it gives a little as it rings.
    fn half(&self, depth: f32) -> f32 {
        HALF + 3.5 * self.ring(depth)
    }

    fn covers(&self) -> Vec<Cover> {
        let beams = (0..SOLID).filter(|&k| Self::shown(self.depth(k)) > 0.5);
        beams
            .flat_map(|k| {
                let depth = self.depth(k);
                let (stand, half) = (self.stand(depth), self.half(depth));
                (0..4).map(move |side| Cover::Panel {
                    pose: stand.turned([0., 0., 1.], PI / 2. * side as f32).moved([
                        0.,
                        half + 0.5 * BEAM,
                        DEEP,
                    ]),
                    half: (half, 0.5 * BEAM),
                })
            })
            .collect()
    }

    /// Gate `k`: four mitred beams, scored along the middle, with a stud at each
    /// corner.
    fn gate(&self, space: &mut Space, k: usize) {
        let depth = self.depth(k);
        let shown = Self::shown(depth);
        if shown <= 0. {
            return;
        }
        let (ring, half) = (self.ring(depth), self.half(depth));
        let stand = self.stand(depth);
        // A gate keeps its ink as it comes forward and hands its place on.
        let turn = k as i32 - self.advance.floor() as i32;
        let ink = if turn.rem_euclid(2) == 0 {
            Ink::Primary
        } else {
            Ink::Muted
        };
        let finish = Finish {
            ink,
            face: (0.24 + 0.1 * ring) * shown,
            edge: (0.44 + 0.2 * ring) * shown,
            width: 1.2 + 0.8 * ring,
        };
        for side in 0..4 {
            let pose = stand.turned([0., 0., 1.], PI / 2. * side as f32);
            let at = |r: f32, way: f32, z: f32| pose.place([way * r, r, z]);
            let outer = half + BEAM;
            for z in [-DEEP, DEEP] {
                let face = [
                    at(half, -1., z),
                    at(half, 1., z),
                    at(outer, 1., z),
                    at(outer, -1., z),
                ];
                space.plate(&face, scale(pose.facing(), z.signum()), finish);
            }
            for (r, way) in [(half, -1.), (outer, 1.)] {
                let wall = [
                    at(r, -1., -DEEP),
                    at(r, 1., -DEEP),
                    at(r, 1., DEEP),
                    at(r, -1., DEEP),
                ];
                space.plate(&wall, pose.aim([0., way, 0.]), finish);
            }
            if depth > -160. {
                space.part(Part::Hud, |space| {
                    let score = [
                        at(half + 0.5 * BEAM, -0.86, DEEP + 0.2),
                        at(half + 0.5 * BEAM, 0.86, DEEP + 0.2),
                    ];
                    space.line(&score, 0.26 * shown, 0.8, ink);
                });
            }
            let corner = at(half + 0.5 * BEAM, 1., DEEP + 0.4);
            space.dot(corner, 3.4 + 2. * ring, 0.56 * shown, Ink::Muted);
        }
    }

    /// The stretch of hall behind gate `k`: a rail along each corner, and the
    /// slats of its floor and ceiling.
    fn bay(&self, space: &mut Space, k: usize) {
        let from = self.depth(k) - DEEP;
        let shown = Self::shown(from).min(Self::shown(from - 0.7 * STEP).max(0.4));
        if shown <= 0. || k + 1 == GATES {
            return;
        }
        let at =
            |f: f32, x: f32, y: f32| self.stand(from - (STEP - 2. * DEEP) * f).place([x, y, 0.]);
        for (x, y) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
            space.curve(
                (4, 2),
                |f| at(f, x * HALF, y * HALF),
                0.36 * shown,
                1.1,
                Ink::Primary,
            );
        }
        for slat in 0..SLATS {
            let f = (slat as f32 + 0.22) / SLATS as f32;
            let to = f + 0.56 / SLATS as f32;
            let lit = 0.5 + self.ring(from - STEP * f);
            for (y, a) in [(HALF, 0.3), (-HALF, 0.16)] {
                let reach = 0.82 * HALF;
                let board = [
                    at(f, -reach, y),
                    at(f, reach, y),
                    at(to, reach, y),
                    at(to, -reach, y),
                ];
                space.sheet(&board, a * lit * shown, Ink::Primary);
                if y > 0. {
                    space.line(&board[..2], 0.34 * lit * shown, 0.8, Ink::Primary);
                }
            }
        }
    }

    /// The vanishing point: a star that burns up when the ring comes home.
    fn end(&self, space: &mut Space) {
        let home = RUNS.1 - 0.02 + RETURNS;
        let flare = ramp(home - 0.02, home, self.t) * (1. - ramp(home, home + 0.12, self.t));
        let call = pulse((self.t - RUNS.0) / 0.04);
        let bright = 0.5 + 0.5 * flare.max(call);
        let at = self.stand(END).place([0., 0., 0.]);
        space.inside(|space| {
            space.lamp(at, 34. + 40. * flare + 22. * call, 1.7 * bright, Ink::Muted);
            for ray in 0..8 {
                let (sin, cos) = (TAU * ray as f32 / 8.).sin_cos();
                let long = if ray % 2 == 0 { 54. } else { 30. } * (0.5 + bright);
                let tip = [at[0] + long * cos, at[1] + long * sin, at[2]];
                space.line(&[at, tip], 1.5 * bright, 2., Ink::Muted);
            }
        });
    }

    /// The cube: it tumbles down the middle of the straight hall, with the light
    /// it leaves behind it.
    fn cube(&self, space: &mut Space) {
        if !(RUNS.0..RUNS.1).contains(&self.t) {
            return;
        }
        let depth = cube_depth(self.t);
        let shown = ramp(END, END + 80., depth) * ramp(276., 215., depth);
        let lift = 1. + 0.9 * ramp(-20., -200., depth);
        let q = TAU * (self.t - RUNS.0) / (RUNS.1 - RUNS.0);
        let body = self
            .stand(depth)
            .turned([0., 1., 0.], q)
            .turned([1., 0., 0.], 0.5 * q + 0.6);
        let finish = |face: f32, edge: f32| Finish {
            ink: Ink::Muted,
            face: face * shown * lift,
            edge: edge * shown * lift,
            width: 1.7,
        };
        space.block(&body, [15.; 3], finish(0.34, 0.6));
        space.block(&body, [7.; 3], finish(0.2, 0.4));
        space.lamp(body.place([0.; 3]), 22., 0.5 * shown * lift, Ink::Muted);
        for n in 0..TRAIL {
            let back = |n: usize| {
                let depth = (depth - 16. - 24. * n as f32).max(END);
                self.stand(depth)
            };
            let fade = (1. - n as f32 / TRAIL as f32) * shown * lift;
            for (x, y) in [(-9., -9.), (9., -9.), (9., 9.), (-9., 9.)] {
                let ends = [back(n).place([x, y, 0.]), back(n + 1).place([x, y, 0.])];
                space.line(&ends, 0.5 * fade, 1.4, Ink::Muted);
            }
        }
    }

    /// Stars outside the hall at every depth, which slide past one another as it
    /// swings.
    fn stars(&self, space: &mut Space) {
        space.part(Part::Atmosphere, |space| {
            for n in 0..STARS {
                let seed = |k: i32| hash(n as i32, k);
                let deep = fract(seed(1) + self.t * (1. + (n % 2) as f32));
                let depth = END + (MOUTH - END) * deep;
                let p = TAU * seed(2);
                let r = 96. + 110. * seed(3);
                let at = |back: f32| -> V3 {
                    let far = depth - back - PIVOT;
                    self.pose.place([r * p.cos(), r * p.sin(), far])
                };
                let a = 0.55 * Self::shown(depth) * (0.5 + 0.5 * seed(4));
                let ink = if n % 4 == 0 { Ink::Muted } else { Ink::Primary };
                space.line(&[at(0.), at(14.)], 0.6 * a, 0.8, ink);
                space.dot(at(0.), 1.7, a, ink);
            }
        });
    }

    /// Driven hard, the hall is a road: light streams out of the vanishing point
    /// past the viewer, and jumps from beam to beam.
    fn strain(&self, space: &mut Space) {
        strain::flung(space, self.t, self.load, 40, |spark, gone| {
            let p = TAU * spark.seed(1);
            let r = 14. + 34. * spark.seed(2);
            let depth = -280. + (MOUTH - 30. + 280.) * gone;
            self.stand(depth).place([r * p.cos(), r * p.sin(), 0.])
        });
        strain::arcs(space, self.t, self.load, |strike| {
            let depth = self.depth(strike.pick(1, SOLID + 2));
            let stand = self.stand(depth);
            let half = self.half(depth);
            let (x, y) = (2. * strike.seed(2) - 1., 2. * strike.seed(3) - 1.);
            if strike.seed(4) > 0.5 {
                let ends = [[-half, half * x, 0.], [half, half * y, 0.]];
                (stand.place(ends[0]), stand.place(ends[1]))
            } else {
                let ends = [[half * x, -half, 0.], [half * y, half, 0.]];
                (stand.place(ends[0]), stand.place(ends[1]))
            }
        });
    }
}

/// How slack the hall is `near` of the way from its far end to its mouth: 1
/// while it winds, and 0 once it is drawn straight.
fn slack(t: f32, near: f32) -> f32 {
    let late = LAG * near;
    let drawn = ramp(DRAWS.0 + late, DRAWS.1 + late, t);
    1. - drawn * (1. - ramp(SLACKENS.0, SLACKENS.1, t))
}

/// The knock a gate takes as it falls square, dying away before the cube runs.
fn shake(t: f32, near: f32) -> f32 {
    let since = t - DRAWS.1 - LAG * near + 0.03;
    if since <= 0. {
        return 0.;
    }
    0.1 * (-60. * since).exp() * (170. * since).sin()
}

/// How deep the cube is: slow out of the vanishing point and fast past the
/// viewer.
fn cube_depth(t: f32) -> f32 {
    let gone = clamp((t - RUNS.0) / (RUNS.1 - RUNS.0));
    END + (282. - END) * (0.62 * gone + 0.38 * gone.powi(3))
}

#[cfg(test)]
mod tests;
