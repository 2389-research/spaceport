//! Selvage: a Taan rigger tuning sail lines — two hoops strung with straight stays
//! that a turn of one hoop winds down to a waist.
//!
//! Every stay is a straight line from hoop to hoop, so as the upper hoop turns
//! against the lower the whole bank closes to a narrow throat and opens again. A
//! shuttle rides round the waist with its thread behind it, always just clear of
//! the lines, and each stay sounds as it goes by.

use super::super::{
    draw::{G, Ink, Part},
    space::{Finish, Pose, Sector, Space, V3, add, round, scale},
    stage::{TAU, fract, ramp},
    strain,
};
use super::{Bench, peak};
use core::f32::consts::PI;

/// The stays strung between the hoops, and the pieces each is drawn in.
const STAYS: usize = 44;
const PIECES: usize = 9;
/// The hoops' radius, and half the distance between them.
const HOOP: f32 = 80.;
const RISE: f32 = 78.;

/// The rig at one instant.
struct Rig {
    /// Z runs up through both hoops.
    pose: Pose,
    q: f32,
    fine: f32,
    /// How hard the machines are working.
    load: f32,
    /// How far the upper hoop is turned against the lower, in radians.
    wound: f32,
}

pub(super) fn plot(g: &mut G<'_>) {
    let mut g = Bench::of(g);
    let rig = Rig::at(g.q, g.fine, g.load);
    let mut space = Space::behind(Vec::new());
    rig.stays(&mut space);
    rig.hoops(&mut space);
    rig.shuttle(&mut space);
    space.part(Part::Plate, |s| rig.posts(s));
    space.part(Part::Hud, |s| rig.lint(s));
    rig.strain(&mut space);
    g.show(space);
}

impl Rig {
    fn at(q: f32, fine: f32, load: f32) -> Self {
        let pose = Pose::FRONT
            .turned([0., 0., 1.], 0.1 * q.sin())
            .turned([1., 0., 0.], PI / 2. - 0.4 - 0.08 * q.cos());
        Self {
            pose,
            q,
            fine,
            load,
            wound: 1.45 - 1.05 * q.cos() + 0.09 * load * (11. * q).sin(),
        }
    }

    /// The angle each end of stay `n` is made fast at, the lower first.
    fn ends(&self, n: usize) -> (f32, f32) {
        let angle = TAU * n as f32 / STAYS as f32 + self.q;
        (angle - 0.5 * self.wound, angle + 0.5 * self.wound)
    }

    /// The bank's radius `z` over its waist: how far a straight stay stands off
    /// the axis there.
    fn girth(&self, z: f32) -> f32 {
        let (sin, cos) = (0.5 * self.wound).sin_cos();
        HOOP * cos.hypot(sin * z / RISE)
    }

    /// Where the shuttle rides: round the bank three times a loop, and up and down
    /// it once.
    fn ride(&self, back: f32) -> V3 {
        let q = self.q - back;
        let z = 0.66 * RISE * q.sin();
        round(self.girth(z) + 6.5, 3. * q, z)
    }

    fn stays(&self, space: &mut Space) {
        let ride = self.ride(0.);
        let bearing = ride[1].atan2(ride[0]);
        for n in 0..STAYS {
            let (low, high) = self.ends(n);
            let (from, to) = (round(HOOP, low, -RISE), round(HOOP, high, RISE));
            // A stay the shuttle has just passed is still sounding.
            let level = ride[2] / RISE;
            let crossing = 0.5 * (low + high) + (level * (0.5 * self.wound).tan()).atan();
            let struck = peak(0.5 * (crossing - bearing)).powi(5);
            // Under load the wind is in the lines, and they all sound.
            let gust = strain::beats(2. * n as f32 / STAYS as f32 - 4. * self.q / TAU, 2);
            let struck = struck.max(self.load * (0.35 + 0.65 * gust));
            let (ink, a, width) = if n % 4 == 0 {
                (Ink::Muted, 0.62, 1.7)
            } else {
                (Ink::Primary, 0.5, 1.1)
            };
            let fine = if n % 2 == 1 {
                0.35 + 0.65 * self.fine
            } else {
                1.
            };
            let at = |i: usize| {
                let u = i as f32 / PIECES as f32;
                let straight = add(scale(from, 1. - u), scale(to, u));
                let shake = (3.4 + 2.6 * self.load)
                    * struck
                    * (PI * u).sin()
                    * (16. * self.q + n as f32).sin();
                let reach = straight[0].hypot(straight[1]).max(1.);
                self.pose.place([
                    straight[0] * (1. + shake / reach),
                    straight[1] * (1. + shake / reach),
                    straight[2],
                ])
            };
            for i in 0..PIECES {
                space.line(&[at(i), at(i + 1)], fine * a + 0.4 * struck, width, ink);
            }
            let bead = fract(2. * self.q / TAU + 0.618 * n as f32);
            let along = add(scale(from, 1. - bead), scale(to, bead));
            space.dot(
                self.pose.place(along),
                1.8,
                0.8 * (PI * bead).sin(),
                Ink::Muted,
            );
        }
        // The skin the lines make, just enough to give the throat a body.
        for ring in 0..6 {
            let z = |ring: usize| RISE * (2. * ring as f32 / 6. - 1.);
            for n in 0..18 {
                let at = |n: usize, ring: usize| {
                    let z = z(ring);
                    self.pose
                        .place(round(self.girth(z), TAU * n as f32 / 18. + self.q, z))
                };
                space.sheet(
                    &[
                        at(n, ring),
                        at(n + 1, ring),
                        at(n + 1, ring + 1),
                        at(n, ring + 1),
                    ],
                    0.13,
                    Ink::Primary,
                );
            }
        }
    }

    /// The two hoops, each in jointed segments that turn with their stays.
    fn hoops(&self, space: &mut Space) {
        let iron = Finish {
            ink: Ink::Primary,
            face: 0.6,
            edge: 0.75,
            width: 1.1,
        };
        for side in [-1., 1.] {
            for n in 0..11 {
                let hoop = Sector {
                    inner: HOOP - 3.,
                    outer: HOOP + 7.,
                    z: (side * RISE - 3.5, side * RISE + 3.5),
                    start: TAU * n as f32 / 11. + self.q + 0.5 * side * self.wound + 0.02,
                    span: TAU / 11. - 0.04,
                };
                space.sector(&self.pose, &hoop, iron);
            }
        }
    }

    /// The shuttle, nose along its way, and the thread it lays.
    fn shuttle(&self, space: &mut Space) {
        const THREAD: usize = 44;
        let at = |back: f32| self.pose.place(self.ride(back));
        let pose = Pose::along(at(0.02), at(-0.02));
        let brass = Finish {
            ink: Ink::Muted,
            face: 1.1,
            edge: 0.,
            width: 1.,
        };
        let hull = [(0., -13.), (4., -7.), (5.4, 0.), (4., 7.), (0., 13.)];
        space.lathe(&pose, &hull, 8, brass);
        space.lamp(pose.at, 9., 0.8, Ink::Muted);
        for n in 0..THREAD {
            let back = |n: usize| 0.05 + 1.5 * n as f32 / THREAD as f32;
            let shown = 1. - ramp(0.2, 1., n as f32 / THREAD as f32);
            space.line(
                &[at(back(n)), at(back(n + 1))],
                1.1 * shown,
                1.8,
                Ink::Muted,
            );
        }
    }

    /// The four posts that hold the hoops apart.
    fn posts(&self, space: &mut Space) {
        for n in 0..4 {
            let angle = TAU * n as f32 / 4. + 0.42;
            let at = |z: f32| self.pose.place(round(HOOP + 14., angle, z));
            for i in 0..6 {
                let z = |i: usize| RISE * (2. * i as f32 / 6. - 1.);
                space.line(&[at(z(i)), at(z(i + 1))], 0.45, 1.8, Ink::Primary);
            }
            for z in [-RISE, RISE] {
                let arm = self.pose.place(round(HOOP + 7., angle, z));
                space.line(&[arm, at(z)], 0.6, 1.6, Ink::Primary);
                space.dot(at(z), 4., 0.7, Ink::Primary);
            }
        }
    }

    /// Lint shaken off the lines, drifting down through the throat.
    fn lint(&self, space: &mut Space) {
        for n in 0..22 {
            let id = n as f32;
            let trip = fract(self.q / TAU + 0.618 * id);
            let z = RISE * (1. - 2. * trip);
            let r = 0.8 * self.girth(z) * fract(0.37 * id);
            let at = self
                .pose
                .place(round(r, TAU * fract(0.71 * id) - self.q, z));
            space.dot(at, 1.4, 0.6 * (PI * trip).sin(), Ink::Muted);
        }
    }

    /// Driven hard, threads are torn off the bank and blown round it, and light
    /// jumps from hoop to hoop.
    fn strain(&self, space: &mut Space) {
        let t = self.q / TAU;
        strain::flung(space, t, 1.3 * self.load, 48, |thread, gone| {
            let z = RISE * (1.8 * thread.seed(1) - 0.9);
            let r = self.girth(z) + (8. + 34. * thread.seed(2)) * gone;
            let angle = TAU * (thread.seed(3) + 0.18 * gone);
            self.pose.place(round(r, angle, z + 12. * gone))
        });
        strain::arcs(space, t, self.load, |strike| {
            let (low, high) = self.ends(strike.pick(1, STAYS));
            (
                self.pose.place(round(HOOP, low, -RISE)),
                self.pose.place(round(HOOP, high, RISE)),
            )
        });
    }
}

#[cfg(test)]
mod tests;
