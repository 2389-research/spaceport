//! Vigil: an armoured eye keeps watch over one spark. It lets the spark out
//! through its own pupil, follows it round in quick glances, and closes a pair
//! of calipers on the pupil as the spark comes near and the iris shuts down.
//! When the spark comes home the plated lids snap shut on it, and open on the
//! next watch.
//!
//! The eyeball turns inside a head that stands nearly still. The lids are
//! shells about the line between the eye's two corners, so one angle says how
//! open each is and also what of the eye they hide. The camera and the light
//! are [`space`](super::super::space)'s.

use super::super::{
    draw::{G, Ink, Part},
    space::{Cover, Finish, Pose, Sector, Space, V3, add, dot, round, scale, sub, unit},
    stage::{TAU, clamp, hash, pulse, ramp},
    strain,
};
use core::f32::consts::PI;

/// The eyeball's radius, and how far off the gaze the white of it begins.
const EYE: f32 = 72.;
const LIMBUS: f32 = 0.76;
/// The folds of the iris and how high each stands.
const FOLDS: usize = 44;
const FOLD: f32 = 2.6;
/// The iris's two depths along the gaze: at its rim and at the pupil.
const IRIS_RIM: f32 = 51.;
const IRIS_DEEP: f32 = 41.;
/// The white's cells round the gaze, and its rows.
const WHITES: usize = 26;
/// The plates of each lid, the cells across one, and the radius of the inner.
const PLATES: usize = 3;
const LID_CELLS: usize = 12;
const LID: f32 = 77.;
/// Where the lids meet, as an angle up from straight ahead, and where the edge
/// of each stands when the eye is wide open.
const SEAM: f32 = -0.14;
const WIDE: (f32, f32) = (0.8, -0.72);
/// The housing the eye is set in.
const HOUSING: (f32, f32) = (90., 103.);
const HOUSED: usize = 24;
/// Where [`space`](super::super::space) sees the stage from.
const CAMERA: V3 = [0., 0., 340.];
/// When the lids shut, and when they start to open again.
const SHUTS: (f32, f32) = (0.875, 0.905);
const OPENS: (f32, f32) = (0.945, 0.995);
/// When the calipers have closed, and when they draw back.
const MEASURES: (f32, f32) = (0.4, 0.46);
const RELEASES: (f32, f32) = (0.62, 0.68);
/// The glances the eye takes to follow the spark round, and the share of each
/// spent moving.
const GLANCES: f32 = 11.;
const DART: f32 = 0.4;
const TRAIL: usize = 12;
const DUST: usize = 30;

pub(super) fn plot(g: &mut G) {
    let eye = Eye::at(g.t, g.m, g.mood.load);
    let mut space = Space::behind(eye.covers());
    eye.housing(&mut space);
    eye.white(&mut space);
    eye.iris(&mut space);
    eye.pupil(&mut space);
    eye.cornea(&mut space);
    eye.lids(&mut space);
    eye.calipers(&mut space);
    eye.spark(&mut space);
    eye.dust(&mut space);
    eye.strain(&mut space);
    space.draw(g);
}

/// The eye at one instant.
struct Eye {
    t: f32,
    /// How hard the machines are working.
    load: f32,
    /// What the lids, the calipers and the housing are fixed to.
    head: Pose,
    /// The eyeball, whose Z axis is where it looks.
    ball: Pose,
    pupil: f32,
    /// The angle each lid's edge stands at: the upper, then the lower.
    lids: (f32, f32),
}

impl Eye {
    /// `t` of the way through the loop. The review control at `m` opens the
    /// pupil.
    fn at(t: f32, m: f32, load: f32) -> Self {
        let q = TAU * t;
        let head = Pose::FRONT
            .turned([0., 1., 0.], 0.3 * (q + 0.5).sin())
            .turned([1., 0., 0.], 0.13 * (q - 0.8).cos());
        let shut = shut(t);
        let near = pulse((t - 0.52) / 0.13);
        // The lids ride the gaze a little, as they do on a living eye.
        // Under load the eye cannot settle on anything.
        let dart = [0.13 * (13. * q).sin(), 0.1 * (17. * q).cos(), 0.];
        let gaze = unit(add(gaze(t), scale(dart, load)));
        let ride = -0.35 * gaze[1];
        let squint = 0.2 * measured(t);
        let edge = |open: f32| open + (SEAM - open) * shut;
        Self {
            t,
            load,
            head,
            ball: head.along_gaze(gaze),
            pupil: 20. - 9. * near + 5. * shut + 1.3 * (5. * q).sin() + 6. * m
                - load * (3. - 2.4 * (11. * q).sin()),
            lids: (
                edge(WIDE.0 + ride - squint),
                edge(WIDE.1 + 0.6 * ride + squint),
            ),
        }
    }

    fn covers(&self) -> Vec<Cover> {
        vec![Cover::Ball {
            at: [0.; 3],
            r: 0.94 * EYE,
        }]
    }

    /// The share of its opacity a point of the eyeball keeps: little of it when
    /// a lid is over it.
    fn bare(&self, p: V3) -> f32 {
        let up = -dot(p, self.head.aim([0., 1., 0.]));
        let ahead = dot(p, self.head.aim([0., 0., 1.]));
        let angle = up.atan2(ahead);
        let inside = (self.lids.0 - angle).min(angle - self.lids.1);
        0.06 + 0.94 * ramp(-0.05, 0.03, inside)
    }

    /// The point of the eyeball's own surface `off` the gaze and `p` round it.
    fn skin(&self, off: f32, p: f32) -> V3 {
        self.ball.place(round(EYE * off.sin(), p, EYE * off.cos()))
    }

    /// The ring of blocks the eye is set in, one lit for each part of the scale
    /// the pupil has opened.
    fn housing(&self, space: &mut Space) {
        let step = TAU / HOUSED as f32;
        for n in 0..HOUSED {
            let start = -PI / 2. + (n as f32 - 0.46) * step;
            let ink = if n % 6 == 0 { Ink::Muted } else { Ink::Primary };
            // The scale runs down from the top on both sides.
            let place = n.min(HOUSED - n) as f32 / (HOUSED / 2) as f32;
            let lit = ramp(0.08, 0., place - self.pupil / 34.);
            space.sector(
                &self.head,
                &Sector {
                    inner: HOUSING.0,
                    outer: HOUSING.1,
                    z: (-15., -5. + 5. * lit),
                    start,
                    span: 0.92 * step,
                },
                Finish {
                    ink,
                    face: 0.07 + 0.17 * lit,
                    edge: 0.24 + 0.32 * lit,
                    width: 1.,
                },
            );
        }
        space.part(Part::Plate, |space| {
            for r in [HOUSING.0 - 4., HOUSING.1 + 4.] {
                space.arc(&self.head, (r, -15.), (0., TAU), 0.3, 0.9, Ink::Primary);
            }
        });
    }

    /// The white: plates round the iris, scored where they meet.
    fn white(&self, space: &mut Space) {
        const ROWS: [f32; 4] = [LIMBUS, 1., 1.27, 1.6];
        for row in ROWS.windows(2) {
            for n in 0..WHITES {
                let p = |side: usize| TAU * (n + side) as f32 / WHITES as f32;
                let cell = [
                    self.skin(row[0], p(0)),
                    self.skin(row[0], p(1)),
                    self.skin(row[1], p(1)),
                    self.skin(row[1], p(0)),
                ];
                let out = unit(add(cell[0], cell[2]));
                if !space.sees(cell[0], out) {
                    continue;
                }
                let bare = self.bare(cell[0]).min(self.bare(cell[2]));
                space.face(&cell, out, 0.17 * bare, Ink::Primary);
                space.line(&[cell[0], cell[1]], 0.26 * bare, 0.8, Ink::Primary);
                if n % 2 == 0 {
                    space.line(&[cell[0], cell[3]], 0.26 * bare, 0.8, Ink::Primary);
                }
            }
        }
    }

    /// The iris: a funnel of folds that fan out as the pupil shuts, each a
    /// ridge with a lit side and a shaded one.
    fn iris(&self, space: &mut Space) {
        let rim = EYE * LIMBUS.sin();
        const STEPS: usize = 3;
        let at = |fold: f32, step: usize| {
            let f = step as f32 / STEPS as f32;
            let r = rim + (self.pupil - rim) * f;
            let z = IRIS_RIM + (IRIS_DEEP - IRIS_RIM) * f.powf(0.8);
            // The folds shear round as the pupil pulls on them.
            let twist = 0.34 * f * (1. - self.pupil / rim);
            let ridge = (fold.fract() - 0.5).abs() * 4. - 1.;
            let swell = FOLD * ridge * (0.4 + (PI * f).sin());
            round(r, TAU * fold / FOLDS as f32 + twist, z + swell)
        };
        for n in 0..2 * FOLDS {
            let (from, to) = (n as f32 / 2., (n + 1) as f32 / 2.);
            let ink = if n % 8 < 2 { Ink::Muted } else { Ink::Primary };
            for step in 0..STEPS {
                let cell = [
                    at(from, step),
                    at(to, step),
                    at(to, step + 1),
                    at(from, step + 1),
                ]
                .map(|p| self.ball.place(p));
                let bare = self.bare(cell[0]);
                space.inside(|space| {
                    space.sheet(&cell, 0.36 * bare, ink);
                    if n % 2 == 0 {
                        let a = 0.34 + 0.2 * hash(n as i32, 6);
                        space.line(&[cell[0], cell[3]], a * bare, 1., ink);
                    }
                });
            }
        }
    }

    /// The pupil: its bright lip, and the lenses sunk behind it, down to the
    /// glow at the back of the eye.
    fn pupil(&self, space: &mut Space) {
        let bare = self.bare(self.ball.place([0., 0., EYE]));
        space.inside(|space| {
            for (n, a) in [0.6, 0.38, 0.28, 0.2].into_iter().enumerate() {
                let deep = n as f32;
                let r = self.pupil * (1. - 0.12 * deep);
                let z = IRIS_DEEP - 12. * deep;
                let width = if n == 0 { 2. } else { 1. };
                space.arc(&self.ball, (r, z), (0., TAU), a * bare, width, Ink::Muted);
            }
            let glow = 0.2 + 0.3 * pulse((self.t - 0.52) / 0.1);
            let back = self.ball.place([0., 0., 5.]);
            space.lamp(back, 0.7 * self.pupil, glow * bare, Ink::Muted);
        });
    }

    /// The cornea: a clear dome over the iris that shows as the light it throws
    /// back.
    fn cornea(&self, space: &mut Space) {
        let dome = |off: f32, p: f32| {
            let bulge = EYE + 6. * (1. - (off / LIMBUS).powi(2)).max(0.);
            self.ball
                .place(round(bulge * off.sin(), p, bulge * off.cos()))
        };
        for (off, p, wide, a) in [(0.36, -2.5, 0.42, 0.42), (0.5, 0.7, 0.24, 0.2)] {
            let window = [
                dome(off, p - wide),
                dome(off, p + wide),
                dome(off + 0.17, p + 0.8 * wide),
                dome(off + 0.17, p - 0.8 * wide),
            ];
            let bare = self.bare(window[0]);
            space.sheet(&window, a * bare, Ink::Primary);
        }
        const CUTS: usize = 24;
        for n in 0..CUTS {
            let p = |side: usize| TAU * (n + side) as f32 / CUTS as f32;
            let rim = [self.skin(LIMBUS, p(0)), self.skin(LIMBUS, p(1))];
            space.line(&rim, 0.6 * self.bare(rim[0]), 1.7, Ink::Primary);
        }
    }

    /// The lids: plates that slide out from under one another as they close,
    /// each with a bright edge and a row of rivets.
    fn lids(&self, space: &mut Space) {
        for (edge, side, open) in [(self.lids.0, 1., WIDE.0), (self.lids.1, -1., WIDE.1)] {
            // How far this lid has come down from fully open, in radians.
            let drawn = (side * (open - edge)).max(0.);
            for plate in 0..PLATES {
                let k = plate as f32;
                let from = edge + side * k * (0.13 + 0.42 * drawn);
                let to = from + side * (0.2 + 0.42 * drawn);
                let shell = LID + 2.6 * k;
                let at = |cell: usize, angle: f32| {
                    let across = PI * (cell as f32 / LID_CELLS as f32 - 0.5);
                    self.head.place([
                        shell * across.sin(),
                        -shell * across.cos() * angle.sin(),
                        shell * across.cos() * angle.cos(),
                    ])
                };
                for cell in 0..LID_CELLS {
                    let corners = [
                        at(cell, from),
                        at(cell + 1, from),
                        at(cell + 1, to),
                        at(cell, to),
                    ];
                    let out = unit(add(corners[0], corners[2]));
                    space.face(&corners, out, 0.34, Ink::Primary);
                    let ink = if plate == 0 { Ink::Muted } else { Ink::Primary };
                    let a = if plate == 0 { 0.6 } else { 0.5 };
                    space.line(&corners[..2], a, 1.9 - 0.35 * k, ink);
                    space.line(&corners[2..], 0.24, 0.8, Ink::Primary);
                    if cell % 3 == 1 && plate > 0 {
                        let rivet = scale(add(corners[0], corners[2]), 0.505);
                        space.dot(rivet, 1.9, 0.5, Ink::Primary);
                    }
                }
            }
        }
        for side in [-1., 1.] {
            let corner = self.head.place([side * (LID + 5.), 0., 0.]);
            space.dot(corner, 5., 0.55, Ink::Muted);
        }
    }

    /// The calipers: an arm from each side of the housing whose jaw stops at the
    /// pupil's edge.
    fn calipers(&self, space: &mut Space) {
        let measured = measured(self.t);
        let deep = 6. + 80. * measured;
        // The jaws hang well in front of the pupil, so they are set along the
        // viewer's own line to it.
        let pupil = self.ball.place([0., 0., IRIS_DEEP]);
        let sight = sub(CAMERA, pupil);
        let ahead = self.head.aim([0., 0., 1.]);
        let near = (deep - dot(pupil, ahead)) / dot(sight, ahead);
        let middle = add(pupil, scale(sight, near));
        let (x, y) = (
            dot(middle, self.head.aim([1., 0., 0.])),
            dot(middle, self.head.aim([0., 1., 0.])),
        );
        let gauge = self.pupil * (1. - near) + 4.;
        for side in [-1., 1.] {
            let foot = side * 97.;
            // The arm leans in as it comes forward, so it stays in the panel.
            let home = foot - side * 26. * measured;
            let jaw = home + (x + side * gauge - home) * measured;
            let lift = y * measured;
            let finish = |edge: f32| Finish {
                ink: Ink::Muted,
                face: 0.26,
                edge,
                width: 1.1,
            };
            // The post stands on the housing and carries the arm across.
            let post = [[foot, 0., -8.], [home, lift, deep]].map(|p| self.head.place(p));
            space.pipe(&post, |_| 4.2, 4, finish(0.36));
            let reach = 0.5 * (home - jaw).abs();
            if reach > 1. {
                let arm = self.head.moved([0.5 * (home + jaw), lift, deep]);
                space.block(&arm, [reach, 2., 1.6], finish(0.44));
            }
            let tip = self.head.moved([jaw, lift, deep]);
            space.block(&tip, [1.7, 5. + 8. * measured, 2.4], finish(0.6));
            space.part(Part::Plate, |space| {
                for tick in 1..7 {
                    let at = jaw + side * 8. * tick as f32;
                    if at.abs() < home.abs() {
                        let mark = [[at, lift - 2., deep + 1.8], [at, lift + 2., deep + 1.8]];
                        space.line(&mark.map(|p| self.head.place(p)), 0.5, 0.9, Ink::Primary);
                    }
                }
            });
        }
    }

    /// The spark, its tail, and the ring the lids throw out as they take it.
    fn spark(&self, space: &mut Space) {
        let shown = 1. - shut(self.t);
        let at = |back: f32| self.head.place(path(self.t - 0.006 * back));
        for n in 0..TRAIL {
            let ends = [at(n as f32), at(n as f32 + 1.)];
            let a = 0.6 * (1. - n as f32 / TRAIL as f32) * shown;
            space.line(&ends, a, 2.6 - 0.17 * n as f32, Ink::Muted);
        }
        space.lamp(at(0.), 11., 0.6 * shown, Ink::Muted);
        for n in 0..3 {
            let gone = (self.t - SHUTS.1 - 0.018 * n as f32) / 0.11;
            if (0. ..1.).contains(&gone) {
                let out = 1. - (1. - gone).powi(2);
                let r = 78. + 34. * out;
                let a = 0.55 * (1. - gone);
                let width = 2. - gone;
                space.arc(&self.head, (r, 20. * out), (0., TAU), a, width, Ink::Muted);
            }
        }
    }

    /// Dust hanging in the light before the eye.
    fn dust(&self, space: &mut Space) {
        space.part(Part::Atmosphere, |space| {
            for n in 0..DUST {
                let seed = |k: i32| hash(n as i32, k);
                let p = TAU * (seed(1) + self.t * if n % 3 == 0 { -1. } else { 1. });
                let r = 60. + 46. * seed(2);
                let at = round(r, p, -30. + 130. * seed(3));
                let ink = if n % 4 == 0 { Ink::Muted } else { Ink::Primary };
                space.dot(at, 1. + 1.1 * seed(4), 0.24 + 0.26 * seed(5), ink);
            }
        });
    }

    /// Driven hard, the white of the eye is shot with veins of light, and a swarm
    /// of sparks flies round it that it cannot follow.
    fn strain(&self, space: &mut Space) {
        const VEINS: usize = 24;
        const KNOTS: usize = 6;
        for n in 0..VEINS {
            let seed = |k: i32| hash(n as i32, k + 310);
            let at = |k: usize| {
                let f = k as f32 / KNOTS as f32;
                let p = TAU * (n as f32 + 0.7 * seed(1)) / VEINS as f32;
                let kink = 0.24 * (seed(3 + k as i32) - 0.5);
                self.skin(LIMBUS + (0.4 + 0.4 * seed(2)) * f, p + kink)
            };
            for k in 0..KNOTS {
                let ends = [at(k), at(k + 1)];
                if !space.sees(ends[0], unit(ends[0])) {
                    continue;
                }
                let run = strain::beats(0.6 * k as f32 / KNOTS as f32 - 4. * self.t + seed(1), 3);
                let a = self.load * self.bare(ends[0]) * (0.24 + 0.36 * run);
                space.line(&ends, a, 1.1 + 0.9 * run, Ink::Muted);
            }
        }
        strain::flung(space, self.t, self.load, 26, |spark, gone| {
            let way = if spark.n.is_multiple_of(2) { 1. } else { -1. };
            let p = TAU * (spark.seed(1) + 0.7 * way * gone);
            let r = 50. + 44. * spark.seed(2) + 10. * (PI * gone).sin();
            self.head.place(round(r, p, 74. + 20. * spark.seed(3)))
        });
        strain::arcs(space, self.t, self.load, |strike| {
            let p = TAU * strike.seed(1);
            let q = p + 0.8 * (strike.seed(2) - 0.5);
            (
                self.head.place(round(HOUSING.0, p, -5.)),
                self.ball.place(round(self.pupil, q, IRIS_DEEP)),
            )
        });
    }
}

impl Pose {
    /// This pose turned so its Z axis looks along `gaze`, with no roll.
    fn along_gaze(self, gaze: V3) -> Self {
        self.turned([0., 1., 0.], gaze[0].atan2(gaze[2]))
            .turned([1., 0., 0.], (-gaze[1]).asin())
    }
}

/// How far shut the lids are: down fast, up slowly.
fn shut(t: f32) -> f32 {
    ramp(SHUTS.0, SHUTS.1, t) * (1. - ramp(OPENS.0, OPENS.1, t))
}

/// How far the calipers have closed.
fn measured(t: f32) -> f32 {
    ramp(MEASURES.0, MEASURES.1, t) * (1. - ramp(RELEASES.0, RELEASES.1, t))
}

/// Where the spark is, in the head's own axes: out from the pupil, round the
/// eye, close in front of it at the middle of the loop, and home.
fn path(t: f32) -> V3 {
    let s = clamp(t / SHUTS.1);
    let out = (PI * s).sin().max(0.).powf(0.7);
    let near = pulse((s - 0.57) / 0.13);
    let p = -2.3 + 1.75 * TAU * s;
    let r = out * (1. - 0.8 * near);
    [
        84. * r * p.cos(),
        68. * r * p.sin(),
        80. + 10. * out + 42. * near,
    ]
}

/// The way the eye looks, as a unit direction in the head's axes: at where the
/// spark was at each glance, darting from one to the next.
fn gaze(t: f32) -> V3 {
    let glance = (t * GLANCES).floor();
    let look = |n: f32| {
        let at = path(n / GLANCES);
        let open = 1. - ramp(SHUTS.0, SHUTS.1, n / GLANCES);
        unit([0.62 * open * at[0], 0.62 * open * at[1], at[2]])
    };
    let moved = ramp(0., DART, t * GLANCES - glance);
    unit(add(
        scale(look(glance), 1. - moved),
        scale(look(glance + 1.), moved),
    ))
}

#[cfg(test)]
mod tests;
