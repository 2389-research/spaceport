//! Sounding: a Nacre engineer's survey of a drowned valley — a sonar bell towed
//! under the surface, reading the bed one line at a time.
//!
//! The bell sweeps up and down the valley on its cable. Its fan of sound lights
//! the line of the bed it stands over, each ping runs down the fan and comes back,
//! and the poles left along the axis hold the depth it read there until it passes
//! again.

use super::super::{
    draw::{G, Ink, Part},
    space::{Finish, Pose, Space, V3},
    stage::{TAU, fract, ramp},
    strain,
};
use super::Bench;
use core::f32::consts::PI;

/// Half the bed's width and depth.
const WIDE: f32 = 66.;
const LONG: f32 = 76.;
/// The cells the bed is drawn in.
const CELLS: (usize, usize) = (20, 20);
/// How high the surface, and the bell under it, stand over the bed's middle.
const SURFACE: f32 = 104.;
const BELL: f32 = 80.;

/// The survey at one instant.
struct Survey {
    /// X across the valley, Y down, Z to the viewer.
    pose: Pose,
    q: f32,
    fine: f32,
    /// How hard the machines are working.
    load: f32,
    /// How far along the valley the bell stands.
    along: f32,
}

pub(super) fn plot(g: &mut G<'_>) {
    let mut g = Bench::of(g);
    let survey = Survey::at(g.q, g.fine, g.load);
    let mut space = Space::behind(Vec::new());
    survey.bed(&mut space);
    survey.fan(&mut space);
    survey.bell(&mut space);
    survey.poles(&mut space);
    space.part(Part::Plate, |s| survey.surface(s));
    space.part(Part::Hud, |s| survey.silt(s));
    survey.strain(&mut space);
    g.show(space);
}

impl Survey {
    fn at(q: f32, fine: f32, load: f32) -> Self {
        let pose = Pose::FRONT
            .moved([0., 50., -6.])
            .turned([1., 0., 0.], -0.5)
            .turned([0., 1., 0.], 0.55 + 0.22 * q.sin());
        Self {
            pose,
            q,
            fine,
            load,
            along: 0.82 * LONG * q.sin(),
        }
    }

    /// The bed's height at a place: two flanks, a channel that winds between them
    /// and one lone seamount standing in it.
    fn height(x: f32, z: f32) -> f32 {
        let (u, v) = (x / WIDE, z / LONG);
        let channel = u - 0.24 * (2.6 * v + 0.6).sin();
        let flanks = 44. * (1. - (-3.4 * channel * channel).exp());
        let mount = 40. * (-(((u - 0.02) / 0.2).powi(2) + ((v - 0.12) / 0.17).powi(2))).exp();
        flanks + mount + 3.6 * (9. * u + 3. * v).sin() * (7. * v - 2. * u).cos()
    }

    fn place(&self, x: f32, up: f32, z: f32) -> V3 {
        self.pose.place([x, -up, z])
    }

    fn ground(&self, x: f32, z: f32) -> V3 {
        self.place(x, Self::height(x, z), z)
    }

    /// The bed, brightest where the sound falls on it, and its cut front edges.
    fn bed(&self, space: &mut Space) {
        let x = |i: usize| WIDE * (2. * i as f32 / CELLS.0 as f32 - 1.);
        let z = |j: usize| LONG * (2. * j as f32 / CELLS.1 as f32 - 1.);
        for j in 0..CELLS.1 {
            let heard = (-((z(j) + LONG / CELLS.1 as f32 - self.along) / 9.).powi(2)).exp();
            for i in 0..CELLS.0 {
                let patch = [
                    self.ground(x(i), z(j)),
                    self.ground(x(i + 1), z(j)),
                    self.ground(x(i + 1), z(j + 1)),
                    self.ground(x(i), z(j + 1)),
                ];
                space.sheet(&patch, 0.4 + 0.3 * heard, Ink::Primary);
            }
        }
        for j in 0..=CELLS.1 {
            let fine = if j % 2 == 0 { 1. } else { self.fine };
            for i in 0..CELLS.0 {
                let run = [self.ground(x(i), z(j)), self.ground(x(i + 1), z(j))];
                space.line(&run, 0.42 * fine, 0.9, Ink::Primary);
            }
        }
        for side in [CELLS.0, 0] {
            for j in 0..CELLS.1 {
                self.cut(space, (x(side), z(j)), (x(side), z(j + 1)));
            }
        }
        for i in 0..CELLS.0 {
            self.cut(space, (x(i), LONG), (x(i + 1), LONG));
        }
    }

    /// One piece of the block's cut face, with the layers that show in it.
    fn cut(&self, space: &mut Space, from: (f32, f32), to: (f32, f32)) {
        const FOOT: f32 = -20.;
        let at = |(x, z): (f32, f32), share: f32| {
            let top = Self::height(x, z);
            self.place(x, top + share * (FOOT - top), z)
        };
        space.sheet(
            &[at(from, 0.), at(to, 0.), at(to, 1.), at(from, 1.)],
            0.2,
            Ink::Primary,
        );
        for (share, a) in [(0., 0.85), (0.35, 0.3), (0.65, 0.24), (1., 0.5)] {
            space.line(&[at(from, share), at(to, share)], a, 1., Ink::Primary);
        }
    }

    /// The line of the bed under the bell, the fan of sound that finds it, and the
    /// pings that go down it and return.
    fn fan(&self, space: &mut Space) {
        const RAYS: usize = 24;
        let lip = self.place(0., BELL - 7., self.along);
        let foot = |i: usize| {
            let x = 0.86 * WIDE * (2. * i as f32 / RAYS as f32 - 1.);
            self.ground(x, self.along)
        };
        let between = |i: usize, share: f32| -> V3 {
            let foot = foot(i);
            core::array::from_fn(|k| lip[k] + (foot[k] - lip[k]) * share)
        };
        for i in 0..RAYS {
            space.sheet(&[lip, foot(i), foot(i + 1)], 0.3, Ink::Muted);
            space.line(&[foot(i), foot(i + 1)], 1., 2., Ink::Muted);
        }
        for i in [0, RAYS] {
            space.line(&[lip, foot(i)], 0.8, 1.1, Ink::Muted);
        }
        for ping in 0..3 {
            let trip = fract(4. * self.q / TAU + ping as f32 / 3.);
            // Down over the first half and back over the second, fainter.
            let (share, a) = if trip < 0.5 {
                (2. * trip, 0.8)
            } else {
                (2. - 2. * trip, 0.36)
            };
            for i in 0..RAYS {
                let arc = [between(i, share), between(i + 1, share)];
                space.line(&arc, a * ramp(0., 0.15, share), 1.2, Ink::Muted);
            }
        }
    }

    /// The bell on its cable, with its lamp.
    fn bell(&self, space: &mut Space) {
        let foot = self.place(0., BELL - 7., self.along);
        let pose = Pose::along(foot, self.place(0., BELL, self.along));
        let brass = Finish {
            ink: Ink::Muted,
            face: 0.8,
            edge: 0.,
            width: 1.,
        };
        let shell = [(10., 0.), (9., 5.), (6.5, 10.), (3., 13.), (0., 14.)];
        space.lathe(&pose, &shell, 12, brass);
        for (r, z) in [(10., 0.), (9., 5.)] {
            space.arc(&pose, (r, z), (0., TAU), 0.95, 1.3, Ink::Muted);
        }
        let float = self.along - 5. * self.q.cos();
        let float = self.place(0., SURFACE + self.storm(0., float), float);
        space.line(&[pose.place([0., 0., 14.]), float], 0.8, 1.1, Ink::Muted);
        space.lamp(pose.place([0., 0., -2.]), 8., 0.9, Ink::Muted);
        let hull = self.pose.standing_at(float);
        let paint = Finish {
            ink: Ink::Primary,
            face: 0.7,
            edge: 0.8,
            width: 1.,
        };
        space.block(&hull.moved([0., -3., 0.]), [5., 3., 12.], paint);
        space.block(&hull.moved([0., -9., -3.]), [3.4, 3., 4.], paint);
    }

    /// The soundings: a pole along the axis for each depth read, fresh where the
    /// bell has just been and fading until it comes back.
    fn poles(&self, space: &mut Space) {
        const POLES: usize = 11;
        for n in 0..POLES {
            let share = 1.64 * n as f32 / (POLES - 1) as f32 - 0.82;
            let z = share * LONG;
            // The bell crosses this place twice a loop: once out, once home.
            let out = (share / 0.82).clamp(-1., 1.).asin() / TAU;
            let t = self.q / TAU;
            let since = fract(t - out).min(fract(t - (0.5 - out)));
            let fresh = 1. - ramp(0., 0.42, since);
            let top = self.place(0., Self::height(0., z) + 5. + 13. * fresh, z);
            space.line(
                &[self.ground(0., z), top],
                0.35 + 0.5 * fresh,
                1.2,
                Ink::Muted,
            );
            space.dot(top, 2.2 + 1.8 * fresh, 0.45 + 0.5 * fresh, Ink::Muted);
        }
    }

    /// The water's surface, in rows of swell over the valley.
    fn surface(&self, space: &mut Space) {
        const ROWS: usize = 9;
        const STEPS: usize = 14;
        let swell = |x: f32, z: f32| {
            SURFACE
                + 2.4 * (0.07 * x + 0.04 * z - 3. * self.q).sin()
                + 1.4 * (0.09 * z + 2. * self.q).sin()
                + self.storm(x, z)
        };
        for n in 0..ROWS {
            let z = LONG * (2. * n as f32 / (ROWS - 1) as f32 - 1.);
            for i in 0..STEPS {
                let x = |i: usize| WIDE * (2. * i as f32 / STEPS as f32 - 1.);
                let run = [x(i), x(i + 1)].map(|x| self.place(x, swell(x, z), z));
                space.line(&run, 0.42, 0.9, Ink::Primary);
            }
        }
        let corner = |x: f32, z: f32| self.place(x, swell(x, z), z);
        space.sheet(
            &[
                corner(-WIDE, -LONG),
                corner(WIDE, -LONG),
                corner(WIDE, LONG),
                corner(-WIDE, LONG),
            ],
            0.1,
            Ink::Primary,
        );
    }

    /// Silt hanging in the water between.
    fn silt(&self, space: &mut Space) {
        for n in 0..36 {
            let id = n as f32;
            let trip = fract(self.q / TAU + 0.618 * id);
            let (x, z) = (
                WIDE * (2. * fract(0.37 * id) - 1.),
                LONG * (2. * fract(0.71 * id) - 1.),
            );
            let floor = Self::height(x, z);
            let at = self.place(
                x + 6. * (TAU * trip).sin(),
                SURFACE + trip * (floor - SURFACE),
                z,
            );
            let lit = (-((z - self.along) / 16.).powi(2)).exp();
            space.dot(at, 1.3, (0.4 + 0.5 * lit) * (PI * trip).sin(), Ink::Muted);
        }
    }

    /// How far the storm that load brings has lifted the water at a place.
    fn storm(&self, x: f32, z: f32) -> f32 {
        let waves = 6. * (0.08 * x - 0.05 * z - 6. * self.q).sin()
            + 4. * (0.05 * x + 0.12 * z + 5. * self.q).sin();
        self.load * waves
    }

    /// Driven hard, a storm breaks over the valley: rain drives into the water,
    /// lightning finds it, and the sound is heard again and again along the bed.
    fn strain(&self, space: &mut Space) {
        let t = self.q / TAU;
        strain::flung(space, t, 1.3 * self.load, 60, |drop, gone| {
            let (x, z) = (
                WIDE * (2. * drop.seed(1) - 1.),
                LONG * (2. * drop.seed(2) - 1.),
            );
            let up = SURFACE + (44. + 16. * drop.seed(3)) * (1. - gone);
            self.place(x + 14. * (gone - 1.), up, z)
        });
        const LINES: usize = 4;
        const STEPS: usize = 20;
        for line in 0..LINES {
            let trip = fract(3. * t + line as f32 / LINES as f32);
            let z = LONG * (2. * trip - 1.);
            let a = 0.9 * self.load * (PI * trip).sin();
            for i in 0..STEPS {
                let x = |i: usize| WIDE * (2. * i as f32 / STEPS as f32 - 1.);
                let run = [x(i), x(i + 1)].map(|x| self.ground(x, z));
                space.line(&run, a, 1.6, Ink::Muted);
            }
        }
        strain::arcs(space, t, self.load, |strike| {
            let at = |k: i32| 0.9 * (2. * strike.seed(k) - 1.);
            let (x, z) = (WIDE * at(1), LONG * at(2));
            let cloud = self.place(x + 24. * at(3), SURFACE + 58., z);
            (cloud, self.place(x, SURFACE + self.storm(x, z), z))
        });
    }
}

#[cfg(test)]
mod tests;
