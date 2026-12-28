//! Occultation: a ringed world goes round its star and, once a loop, comes
//! between the star and the viewer. The camera sinks into the plane of the
//! orbit as it nears, so the world lands square on the star: the last bead of
//! light goes out on its limb, the corona stands clear all round it, and its
//! shadow opens straight at the viewer. A comb below measures the light left.
//!
//! The star is the only lamp here. The world, its rings and its moon are lit by
//! where they stand from it, and the shadow is the cone behind the world. What
//! the world hides of the star is worked out along the viewer's own lines of
//! sight, so the dark disc is truly dark. The projection and the order things
//! are drawn in are [`space`](super::super::space)'s.

use super::super::{
    draw::{G, Ink, Part},
    space::{Cover, Finish, Pose, Space, V3, add, dot, round, scale, sub, unit},
    stage::{TAU, hash, pulse, ramp},
    strain,
};
use core::f32::consts::PI;

/// Where [`space`](super::super::space) sees the stage from.
const CAMERA: V3 = [0., 0., 340.];
/// The star's middle and its radius, and the cells it is cut into.
const STAR: V3 = [0., 0., -60.];
const STAR_R: f32 = 48.;
const STAR_CELLS: (usize, usize) = (24, 12);
/// The world's radius and cells, and the orbit's reach across and toward the
/// viewer.
const WORLD_R: f32 = 37.;
const WORLD_CELLS: (usize, usize) = (22, 11);
const ORBIT: (f32, f32) = (92., 100.);
/// The bands of the world's rings, as pairs of radii, and the pieces of each.
const BANDS: [(f32, f32); 3] = [(46., 52.), (53.5, 62.), (64., 67.)];
const PIECES: usize = 30;
/// How far the shadow runs behind the world, and how much it has narrowed.
const SHADOW: f32 = 150.;
const NARROWS: f32 = 0.72;
const STREAMERS: usize = 46;
const COMB: i32 = 15;
/// How much of the loop the comb shows either side of now.
const WINDOW: f32 = 0.24;
const ROCKS: usize = 60;
/// The share of a face's opacity [`Space::face`] gives one square to the
/// viewer. A shape that shines by itself is raised by it.
const SQUARE_ON: f32 = 0.586;

pub(super) fn plot(g: &mut G) {
    let sky = Sky::at(g.t, g.m, g.mood.load);
    let mut space = Space::behind(sky.covers());
    sky.corona(&mut space);
    sky.star(&mut space);
    sky.rocks(&mut space);
    sky.shadow(&mut space);
    sky.world(&mut space);
    sky.rings(&mut space);
    sky.moon(&mut space);
    sky.limb(&mut space);
    sky.comb(&mut space, g.m);
    sky.strain(&mut space);
    space.draw(g);
}

/// The system at one instant.
struct Sky {
    t: f32,
    /// How hard the machines are working.
    load: f32,
    /// The plane of the orbit about the star, whose Y axis is the way up.
    orbit: Pose,
    /// The world's middle on the stage, and its own axes.
    world: V3,
    pose: Pose,
}

impl Sky {
    /// `t` of the way through the loop. The review control at `m` lifts the
    /// camera out of the orbit's plane, so the world only grazes the star.
    fn at(t: f32, m: f32, load: f32) -> Self {
        let q = TAU * t;
        let orbit = Pose::FRONT
            .moved(STAR)
            .turned([0., 0., 1.], 0.2 * (q + 0.6).cos())
            .turned([1., 0., 0.], -0.52 - 0.52 * q.cos() - 0.3 * m);
        // The world keeps slow time in front of the star and hurries behind it.
        let round = q - PI - 0.5 * (q - PI).sin();
        let world = orbit.place([ORBIT.0 * round.sin(), 0., ORBIT.1 * round.cos()]);
        let pose = Pose::FRONT
            .moved(world)
            .turned([0., 0., 1.], -0.34)
            .turned([1., 0., 0.], 1.22 + 0.16 * q.sin());
        Self {
            t,
            load,
            orbit,
            world,
            pose,
        }
    }

    fn covers(&self) -> Vec<Cover> {
        vec![
            Cover::Ball {
                at: STAR,
                r: 0.96 * STAR_R,
            },
            Cover::Ball {
                at: self.world,
                r: 0.96 * WORLD_R,
            },
        ]
    }

    /// The way from `p` to the star.
    fn sunward(p: V3) -> V3 {
        unit(sub(STAR, p))
    }

    /// How far the world's middle stands off the star's, seen from the camera,
    /// with their two seen radii: everything the eclipse is timed by.
    fn seen(&self) -> Seen {
        let flat = |p: V3| {
            let near = CAMERA[2] / (CAMERA[2] - p[2]);
            ([p[0] * near, p[1] * near], near)
        };
        let (star, star_near) = flat(STAR);
        let (world, world_near) = flat(self.world);
        Seen {
            off: [star[0] - world[0], star[1] - world[1]],
            star: STAR_R * star_near,
            world: WORLD_R * world_near,
            before: ramp(0., 40., self.world[2] - STAR[2]),
        }
    }

    /// Whether the world stands on the viewer's line to `p`, beyond it.
    fn hidden(&self, p: V3) -> bool {
        let ray = sub(p, CAMERA);
        let along = dot(sub(self.world, CAMERA), ray) / dot(ray, ray);
        let miss = sub(add(CAMERA, scale(ray, along)), self.world);
        along < 1. && dot(miss, miss) < WORLD_R * WORLD_R
    }

    /// The star: cells that boil at their own pace, dimmer toward the limb, and
    /// gone where the world stands before them.
    fn star(&self, space: &mut Space) {
        let q = TAU * self.t;
        let pose = Pose::FRONT
            .moved(STAR)
            .turned([1., 0., 0.], 1.25)
            .turned([0., 0., 1.], q);
        for (cell, [i, j]) in cells(STAR_CELLS) {
            let corners = cell.map(|p| pose.place(scale(p, STAR_R)));
            let middle = scale(add(corners[0], corners[2]), 0.5);
            let out = unit(sub(middle, STAR));
            let square = dot(out, unit(sub(CAMERA, middle)));
            if square <= 0. || self.hidden(middle) {
                continue;
            }
            let seed = hash(i as i32, j as i32);
            let boil = 0.5 + 0.5 * ((1 + i % 3) as f32 * 2. * q + TAU * seed).sin();
            let a = 0.05 + 0.1 * square.sqrt() + 0.07 * boil * boil;
            let ink = if seed > 0.94 {
                Ink::Muted
            } else {
                Ink::Primary
            };
            shine(space, &corners, COMES_FORWARD * a, ink);
            if boil > 0.62 {
                space.line(
                    &corners[..2],
                    0.34 * boil * COMES_FORWARD,
                    0.9,
                    Ink::Primary,
                );
            }
        }
        const CUTS: usize = 48;
        for n in 0..CUTS {
            let at = |side: usize| {
                let ring = round(STAR_R, TAU * (n + side) as f32 / CUTS as f32, 1.);
                add(STAR, ring)
            };
            if !self.hidden(at(0)) && !self.hidden(at(1)) {
                space.inside(|space| {
                    space.line(&[at(0), at(1)], 0.6 * COMES_FORWARD, 1.7, Ink::Primary);
                });
            }
        }
    }

    /// The corona: streamers that stand off the star, and leap once its face is
    /// covered.
    fn corona(&self, space: &mut Space) {
        let q = TAU * self.t;
        let dark = 1. - self.seen().light();
        let leap = dark.powi(3);
        for n in 0..STREAMERS {
            let seed = |k: i32| hash(n as i32, k);
            let p = TAU * (n as f32 + 0.6 * seed(1)) / STREAMERS as f32 + 0.05 * q.sin();
            let breath = 0.5 + 0.5 * (2. * q + TAU * seed(2)).sin();
            // Under load the corona leaps without waiting for the dark.
            let storm = 0.4 + 0.4 * (5. * q + TAU * seed(2)).sin();
            let leap = leap.max(self.load * storm);
            let long = (9. + 16. * seed(3)) * (0.7 + 0.3 * breath) * (1. + 2.3 * leap);
            let at = |r: f32, p: f32| add(STAR, round(r, p, 0.));
            let wide = 0.035 + 0.03 * seed(4);
            let bend = 0.1 * (q + TAU * seed(5)).sin();
            let foot = STAR_R + 2.;
            let blade = [
                at(foot, p - wide),
                at(foot + 0.5 * long, p - 0.4 * wide + 0.5 * bend),
                at(foot + long, p + bend),
                at(foot + 0.5 * long, p + 0.4 * wide + 0.5 * bend),
                at(foot, p + wide),
            ];
            if self.hidden(blade[2]) {
                continue;
            }
            shine(
                space,
                &blade,
                COMES_FORWARD * (0.1 + 0.08 * leap),
                Ink::Primary,
            );
            let ink = if n % 5 == 0 { Ink::Muted } else { Ink::Primary };
            space.line(
                &[blade[0], blade[1], blade[2]],
                COMES_FORWARD * (0.26 + 0.24 * leap),
                1.,
                ink,
            );
        }
        // Loops of fire standing on the limb.
        for (n, foot) in [0.5_f32, 2.5, 4.4].into_iter().enumerate() {
            let grown = 0.5 + 0.5 * (q + 2.1 * n as f32).sin();
            let tall = 5. + 15. * grown + 20. * self.load * (0.6 + 0.4 * (3. * q + n as f32).sin());
            let loop_at = |f: f32| {
                let r = STAR_R - 1. + tall * (PI * f).sin();
                add(STAR, round(r, foot + 0.3 * (f - 0.5), 6. * (f - 0.5)))
            };
            space.curve((12, 3), loop_at, 0.55 * COMES_FORWARD, 1.6, Ink::Muted);
        }
    }

    /// The shadow: a cone that narrows behind the world, ringed so it reads as
    /// a passage when it swings round to face the viewer.
    fn shadow(&self, space: &mut Space) {
        let away = scale(Self::sunward(self.world), -1.);
        let pose = Pose::along(self.world, add(self.world, away));
        const SIDES: usize = 16;
        const RINGS: usize = 6;
        let wide = |ring: usize| {
            let f = ring as f32 / RINGS as f32;
            (WORLD_R * (1. - NARROWS * f), 8. + SHADOW * f)
        };
        space.part(Part::Atmosphere, |space| {
            for side in 0..SIDES {
                let p = |n: usize| TAU * (side + n) as f32 / SIDES as f32;
                for ring in 0..RINGS {
                    let ((near, from), (far, to)) = (wide(ring), wide(ring + 1));
                    let fade = 1. - ring as f32 / RINGS as f32;
                    let wall = [
                        pose.place(round(near, p(0), from)),
                        pose.place(round(near, p(1), from)),
                        pose.place(round(far, p(1), to)),
                        pose.place(round(far, p(0), to)),
                    ];
                    space.sheet(&wall, 0.07 * fade, Ink::Muted);
                    if side % 4 == 0 {
                        space.line(&[wall[0], wall[3]], 0.26 * fade, 0.8, Ink::Muted);
                    }
                }
            }
            for ring in 1..=RINGS {
                let fade = 1. - ring as f32 / (RINGS + 1) as f32;
                // The rings run down the cone, a whole gap each half loop.
                let run = (2. * self.t).fract();
                let f = (ring as f32 - 1. + run) / RINGS as f32;
                let r = WORLD_R * (1. - NARROWS * f);
                let a = 0.4 * fade * if ring == 1 { run } else { 1. };
                space.arc(&pose, (r, 8. + SHADOW * f), (0., TAU), a, 1., Ink::Muted);
            }
        });
    }

    /// The world: banded cells, bright on the star's side and nearly nothing on
    /// the other.
    fn world(&self, space: &mut Space) {
        let pose = self.pose.turned([0., 0., 1.], 2. * TAU * self.t);
        for (cell, [i, j]) in cells(WORLD_CELLS) {
            let corners = cell.map(|p| pose.place(scale(p, WORLD_R)));
            let middle = scale(add(corners[0], corners[2]), 0.5);
            let out = unit(sub(middle, self.world));
            if dot(out, sub(CAMERA, middle)) <= 0. {
                continue;
            }
            let day = ramp(-0.12, 0.75, dot(out, Self::sunward(middle)));
            let band = if j % 3 == 1 { 0.72 } else { 1. };
            shine(space, &corners, 0.03 + 0.34 * day * band, Ink::Muted);
            if j % 3 != 0 {
                space.line(&corners[..2], 0.06 + 0.8 * day, 0.9, Ink::Muted);
            }
            // A few lights burn on the night side.
            if day < 0.2 && hash(i as i32, 40 + j as i32) > 0.86 {
                space.dot(scale_from(self.world, middle, 1.02), 1.6, 0.5, Ink::Primary);
            }
        }
    }

    /// The rings, dark where the world's own shadow lies across them.
    fn rings(&self, space: &mut Space) {
        for (n, (inner, outer)) in BANDS.into_iter().enumerate() {
            for piece in 0..PIECES {
                let p = |side: usize| TAU * (piece + side) as f32 / PIECES as f32;
                let corners = [
                    round(inner, p(0), 0.),
                    round(outer, p(0), 0.),
                    round(outer, p(1), 0.),
                    round(inner, p(1), 0.),
                ]
                .map(|p| self.pose.place(p));
                let from = sub(corners[1], self.world);
                let sunward = Self::sunward(self.world);
                let along = dot(from, sunward);
                let off = sub(from, scale(sunward, along));
                let shaded = along < 0. && dot(off, off) < WORLD_R * WORLD_R;
                let lit = if shaded { 0.15 } else { 1. };
                let face = [0.13, 0.2, 0.13][n] * lit;
                shine(space, &corners, face, Ink::Muted);
                let edge = [0.3, 0.54, 0.4][n] * (0.2 + 0.8 * lit);
                space.line(&corners[1..3], edge, 1.1, Ink::Muted);
            }
        }
    }

    /// A cratered stone that goes round the world twice, across its rings.
    fn moon(&self, space: &mut Space) {
        let p = 2. * TAU * self.t + 0.9;
        let at = Pose::FRONT
            .moved(self.world)
            .turned([1., 0., 0.], 1.1)
            .turned([0., 1., 0.], 0.3)
            .place(round(58., p, 0.));
        let stone = Pose::FRONT
            .moved(at)
            .turned([0., 1., 0.], 3. * TAU * self.t);
        let day = 0.5 + 0.5 * dot(Self::sunward(at), [0., 0., 1.]);
        space.gem(
            &stone,
            7.,
            Finish {
                ink: Ink::Primary,
                face: 0.12 + 0.12 * day,
                edge: 0.34 + 0.2 * day,
                width: 0.9,
            },
        );
    }

    /// The world's edge against the star: the thread of light through its air,
    /// and the last bead before the dark and the first one after it.
    fn limb(&self, space: &mut Space) {
        let seen = self.seen();
        let dark = 1. - seen.light();
        // Clear of the star the world still has an outline, in its own ink.
        let (ink, a) = if dark > 0. {
            (Ink::Primary, 0.3 + 0.3 * dark)
        } else {
            (Ink::Muted, 0.42)
        };
        let edge = |p: f32, r: f32| {
            // The limb is seen a little before the middle of the ball.
            add(self.world, round(r, p, 0.12 * WORLD_R))
        };
        const CUTS: usize = 40;
        for n in 0..CUTS {
            let p = |side: usize| TAU * (n + side) as f32 / CUTS as f32;
            let ends = [edge(p(0), WORLD_R + 0.8), edge(p(1), WORLD_R + 0.8)];
            space.line(&ends, a, 1.2 + 1.2 * dark, ink);
        }
        let apart = seen.off[0].hypot(seen.off[1]);
        let bead = seen.before * pulse((apart - (seen.world - seen.star).abs() - 3.) / 3.2);
        if bead > 0.02 {
            let at = edge(seen.off[1].atan2(seen.off[0]), WORLD_R);
            space.lamp(at, 6. + 24. * bead, 0.6 * bead, Ink::Primary);
            for (reach, p) in [(34., 0.), (34., PI / 2.), (15., PI / 4.), (15., -PI / 4.)] {
                let spike = round(reach * bead, p, 0.);
                let ends = [sub(at, spike), at, add(at, spike)];
                space.line(&ends, 0.6 * bead, 1.1, Ink::Primary);
            }
        }
    }

    /// Rocks strewn along the orbit, which show how it lies.
    fn rocks(&self, space: &mut Space) {
        space.part(Part::Atmosphere, |space| {
            for n in 0..ROCKS {
                let seed = |k: i32| hash(n as i32, k);
                let p = TAU * (seed(1) + self.t);
                let r = 1.12 + 0.22 * seed(2);
                let at = self.orbit.place([
                    r * ORBIT.0 * p.sin(),
                    7. * (seed(3) - 0.5),
                    r * ORBIT.1 * p.cos(),
                ]);
                let ink = if n % 5 == 0 { Ink::Muted } else { Ink::Primary };
                space.dot(at, 1.1 + 1.3 * seed(4), 0.3 + 0.3 * seed(5), ink);
            }
        });
    }

    /// The comb: one post for each moment about this one, as tall as the light
    /// left at it, so the eclipse comes down the row and passes.
    fn comb(&self, space: &mut Space, m: f32) {
        space.part(Part::Hud, |space| {
            for n in -COMB..=COMB {
                let f = n as f32 / COMB as f32;
                let when = (self.t + WINDOW * f).rem_euclid(1.);
                let light = Self::at(when, m, self.load).seen().light();
                let tall = 1.5 + 11. * light;
                let at = [92. * f, 126. - tall, 24. - 46. * f * f];
                let (ink, lift) = if n == 0 {
                    (Ink::Muted, 0.2)
                } else {
                    (Ink::Primary, 0.)
                };
                let finish = Finish {
                    ink,
                    face: 0.24,
                    edge: 0.36 + lift,
                    width: 0.8,
                };
                let post = Pose::FRONT.moved(at).turned([0., 1., 0.], 0.5 * f);
                space.block(&post, [1.9, tall, 2.6], finish);
            }
        });
    }

    /// Driven hard, the star throws a storm: fire flies off it every way, and
    /// lights the poles of the world.
    fn strain(&self, space: &mut Space) {
        strain::flung(space, self.t, self.load, 44, |spark, gone| {
            let r = STAR_R + (40. + 60. * spark.seed(1)) * gone;
            let p = TAU * spark.seed(2) + 0.4 * gone;
            add(STAR, round(r, p, 110. * spark.seed(3) * gone))
        });
        for pole in [-1., 1.] {
            for n in 0..4 {
                let up = 0.62 + 0.1 * n as f32;
                let r = 1.05 * WORLD_R * (1. - up * up).sqrt();
                let beat = strain::beats(5. * self.t - 0.2 * n as f32, 2);
                let at = (r, 1.05 * pole * up * WORLD_R);
                let a = self.load * (0.2 + 0.4 * beat);
                space.arc(&self.pose, at, (0., TAU), a, 1.8, Ink::Primary);
            }
        }
        strain::arcs(space, self.t, self.load, |strike| {
            let about = |k: i32| {
                let p = TAU * strike.seed(k);
                round(0.7, p, 0.)
            };
            let way = unit(sub(self.world, STAR));
            let from = unit(add(way, about(1)));
            let to = unit(add(scale(way, -1.), about(2)));
            (
                add(STAR, scale(from, STAR_R)),
                add(self.world, scale(to, WORLD_R)),
            )
        });
    }
}

/// How much brighter a mark on the star is drawn for standing at the back of
/// the stage, so the haze does not dull the one lamp there is.
const COMES_FORWARD: f32 = 2.2;

/// The star and the world as the camera sees them, in the stage's flat units.
struct Seen {
    /// From the world's middle to the star's.
    off: [f32; 2],
    star: f32,
    world: f32,
    /// How far the world has come round to this side of the star.
    before: f32,
}

impl Seen {
    /// The share of the star's light that still gets past the world.
    fn light(&self) -> f32 {
        let apart = self.off[0].hypot(self.off[1]);
        let covered = (self.star + self.world - apart) / (2. * self.star);
        1. - self.before * ramp(0., 1., covered)
    }
}

/// A shape that gives its own light, `a` strong however it is turned.
fn shine(space: &mut Space, corners: &[V3], a: f32, ink: Ink) {
    let Some(&first) = corners.first() else {
        return;
    };
    space.face(corners, unit(sub(CAMERA, first)), a / SQUARE_ON, ink);
}

/// `p` moved to `by` times its distance from `from`.
fn scale_from(from: V3, p: V3, by: f32) -> V3 {
    add(from, scale(sub(p, from), by))
}

/// The cells of a ball cut `round` ways about its axis and `down` from pole to
/// pole, as corners a unit from its middle, with each one's place.
fn cells((about, down): (usize, usize)) -> impl Iterator<Item = ([V3; 4], [usize; 2])> {
    let at = move |i: usize, j: usize| {
        let (sin, cos) = (PI * j as f32 / down as f32).sin_cos();
        round(sin, TAU * i as f32 / about as f32, -cos)
    };
    (0..down).flat_map(move |j| {
        (0..about).map(move |i| {
            let corners = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
            (corners, [i, j])
        })
    })
}

#[cfg(test)]
mod tests;
