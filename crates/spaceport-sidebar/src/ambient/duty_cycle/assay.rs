//! Assay: a Zai clerk weighing a salt crystal by its light — one beam goes in,
//! breaks inside, and comes out as a fan of lines on a ring of receivers.
//!
//! The crystal is a real cut solid that turns on a tilted spindle, with an older
//! crystal grown over inside it. Each face that swings square to the beam flashes,
//! and the fan it throws sweeps over the receivers, which rise to meet it.

use super::super::{
    draw::{G, Ink, Part},
    space::{Finish, Pose, Space, V3, add, dot, round, scale, sub, unit},
    stage::{TAU, fract, ramp},
    strain,
};
use super::{Bench, peak};
use core::f32::consts::PI;

/// The crystal's sides, its girth and half its length to the shoulders and tips.
const SIDES: usize = 6;
const GIRTH: f32 = 37.;
const SHOULDER: f32 = 41.;
const TIP: f32 = 80.;
/// The lines the beam is broken into, and the receivers that read them.
const LINES: usize = 9;
const RECEIVERS: usize = 23;
/// Where the beam comes from, and the middle of the receivers' ring.
const SOURCE: V3 = [-96., -26., 62.];

/// The weighing at one instant.
struct Weighing {
    crystal: Pose,
    /// The receivers' ring, lying about the crystal's foot.
    ring: Pose,
    q: f32,
    fine: f32,
    /// How hard the machines are working.
    load: f32,
}

pub(super) fn plot(g: &mut G<'_>) {
    let mut g = Bench::of(g);
    let weighing = Weighing::at(g.q, g.fine, g.load);
    let mut space = Space::behind(Vec::new());
    weighing.crystal(&mut space, 1., 1.);
    space.inside(|s| weighing.crystal(s, 0.52, 0.85));
    weighing.beam(&mut space);
    weighing.receivers(&mut space);
    space.part(Part::Plate, |s| weighing.cradle(s));
    space.part(Part::Hud, |s| weighing.motes(s));
    weighing.strain(&mut space);
    g.show(space);
}

impl Weighing {
    fn at(q: f32, fine: f32, load: f32) -> Self {
        // The crystal's Z axis is its length: stood on end, leaned, and turned.
        let crystal = Pose::FRONT
            .moved([-4., -4., 0.])
            .turned([0., 0., 1.], 0.3)
            .turned([1., 0., 0.], PI / 2. - 0.3 + 0.025 * load * (13. * q).sin())
            .turned([0., 0., 1.], q);
        let ring = Pose::FRONT
            .moved([0., 30., 0.])
            .turned([1., 0., 0.], PI / 2. - 0.42);
        Self {
            crystal,
            ring,
            q,
            fine,
            load,
        }
    }

    /// How square crystal side `n` stands to the beam, from 0 to 1.
    fn square(&self, n: usize) -> f32 {
        let normal = self
            .crystal
            .aim(round(1., (n as f32 + 0.5) * TAU / SIDES as f32, 0.));
        let toward = unit(sub(SOURCE, self.crystal.at));
        // Under load every side flashes in its turn, square on or not.
        let own = strain::beats(4. * self.q / TAU + n as f32 / SIDES as f32, 3);
        ramp(0.72, 1., dot(normal, toward)).max(self.load * own)
    }

    /// The solid, `size` of its full self, showing `a` of its light.
    fn crystal(&self, space: &mut Space, size: f32, a: f32) {
        let corner = |n: usize, z: f32| {
            let r = size * GIRTH * if n.is_multiple_of(2) { 1. } else { 0.9 };
            self.crystal
                .place(round(r, n as f32 * TAU / SIDES as f32, z * size))
        };
        for n in 0..SIDES {
            let flash = self.square(n);
            let side = [
                corner(n, -SHOULDER),
                corner(n + 1, -SHOULDER),
                corner(n + 1, SHOULDER),
                corner(n, SHOULDER),
            ];
            space.sheet(&side, a * (0.3 + 0.55 * flash), Ink::Primary);
            space.line(
                &[side[1], side[2]],
                a * (0.8 + 0.4 * flash),
                1.5,
                Ink::Primary,
            );
            for end in [-1., 1.] {
                let tip = self.crystal.place([0., 0., end * TIP * size]);
                let (from, to) = (corner(n, end * SHOULDER), corner(n + 1, end * SHOULDER));
                space.sheet(&[tip, from, to], a * (0.34 + 0.3 * flash), Ink::Muted);
                space.line(&[from, to], 0.75 * a, 1.2, Ink::Primary);
                space.line(&[from, tip], 0.8 * a, 1.4, Ink::Primary);
            }
            // Growth lines across each side, which catch the flash.
            for step in 1..6 {
                let z = SHOULDER * (step as f32 / 3. - 1.);
                let run = [corner(n, z), corner(n + 1, z)];
                let shown = self.fine * a * (0.16 + 0.5 * flash);
                space.line(&run, shown, 0.8, Ink::Primary);
            }
        }
    }

    /// Where line `n` of the fan points round the ring, and how bright it is.
    fn thrown(&self, n: usize) -> (f32, f32) {
        let off = n as f32 / (LINES - 1) as f32 - 0.5;
        // A six-sided crystal throws the same fan six times a turn.
        let turn = fract(6. * self.q / TAU);
        let shown = (PI * turn).sin().powf(0.7);
        // Under load each fan is at its full for longer, and every line wavers. It
        // must still go dark at the end, where the next one starts over.
        let shown = (shown * (1. + 1.5 * self.load)).min(1.);
        let waver = 0.07 * self.load * (11. * self.q + 2.4 * n as f32).sin();
        (0.95 + 1.1 * (turn - 0.5) + 0.62 * off + waver, shown)
    }

    /// The beam in, the light inside, and the fan out.
    fn beam(&self, space: &mut Space) {
        let heart = self.crystal.at;
        let entry = add(heart, scale(unit(sub(SOURCE, heart)), 34.));
        for (width, a) in [(8., 0.13), (3.4, 0.36), (1.6, 1.)] {
            for piece in 0..4 {
                let at = |n: usize| add(SOURCE, scale(sub(entry, SOURCE), n as f32 / 4.));
                space.line(&[at(piece), at(piece + 1)], a, width, Ink::Muted);
            }
        }
        space.lamp(entry, 10., 0.9, Ink::Muted);
        space.lamp(heart, 17., 0.55, Ink::Muted);
        space.line(&[entry, heart], 0.7, 1.6, Ink::Muted);
        for n in 0..LINES {
            let (angle, shown) = self.thrown(n);
            let end = self.ring.place(round(92., angle, 5.));
            let ink = if n % 2 == 0 { Ink::Muted } else { Ink::Primary };
            for piece in 0..5 {
                let at = |n: usize| add(heart, scale(sub(end, heart), n as f32 / 5.));
                space.line(&[at(piece), at(piece + 1)], 0.75 * shown, 1.3, ink);
            }
            space.lamp(end, 4., 0.8 * shown, ink);
        }
    }

    /// The receivers: posts round the front of the ring that rise to the light.
    fn receivers(&self, space: &mut Space) {
        for n in 0..RECEIVERS {
            let angle = -0.15 + 2.2 * n as f32 / (RECEIVERS - 1) as f32;
            let heard = (0..LINES)
                .map(|line| {
                    let (at, shown) = self.thrown(line);
                    shown * (-((angle - at) / 0.07).powi(2)).exp()
                })
                .fold(0., f32::max);
            let pose = self
                .ring
                .moved(round(97., angle, 0.))
                .turned([0., 0., 1.], angle);
            let tall = 4. + 9. * heard;
            let brass = Finish {
                ink: Ink::Muted,
                face: 0.4 + 0.5 * heard,
                edge: 0.55 + 0.4 * heard,
                width: 1.,
            };
            space.block(&pose.moved([0., 0., tall]), [3., 3., tall], brass);
        }
    }

    /// The table the crystal turns over, and the spindle's two cups.
    fn cradle(&self, space: &mut Space) {
        for (r, a) in [(104., 0.6), (88., 0.5), (56., 0.4)] {
            space.arc(&self.ring, (r, 0.), (0., TAU), a, 1.2, Ink::Primary);
        }
        for n in 0..60 {
            let angle = TAU * n as f32 / 60.;
            let end = if n % 5 == 0 { 80. } else { 84. };
            let tick = [88., end].map(|r| self.ring.place(round(r, angle, 0.)));
            space.line(&tick, 0.5 * self.fine, 0.9, Ink::Primary);
        }
        let steel = Finish {
            ink: Ink::Primary,
            face: 0.5,
            edge: 0.,
            width: 1.,
        };
        for end in [-1., 1.] {
            let from = self.crystal.place([0., 0., end * (TIP - 9.)]);
            let to = self.crystal.place([0., 0., end * TIP]);
            let cup = Pose::along(from, to);
            space.lathe(&cup, &[(9., 0.), (8., 7.), (3., 12.), (3., 20.)], 10, steel);
            space.arc(&cup, (9., 0.), (0., TAU), 0.8, 1.2, Ink::Primary);
        }
    }

    /// Salt shaken loose, falling to the table and glinting on the way.
    fn motes(&self, space: &mut Space) {
        for n in 0..28 {
            let id = n as f32;
            let trip = fract(self.q / TAU + 0.618 * id);
            let angle = TAU * fract(0.37 * id);
            let r = 40. + 44. * fract(0.71 * id);
            let at = self.ring.place(round(r, angle, 90. * (1. - trip * trip)));
            let glint = 0.35 + 0.65 * peak(4. * self.q + id);
            space.dot(
                at,
                1.6,
                glint * ramp(0., 0.15, trip) * (1. - ramp(0.9, 1., trip)),
                Ink::Muted,
            );
        }
    }

    /// Driven hard, the crystal is overlit: splinters of light fly off it, and it
    /// strikes at the receivers.
    fn strain(&self, space: &mut Space) {
        let t = self.q / TAU;
        space.inside(|space| space.lamp(self.crystal.at, 30., 0.7 * self.load, Ink::Muted));
        strain::flung(space, t, 1.4 * self.load, 56, |splinter, gone| {
            let z = SHOULDER * (2.4 * splinter.seed(1) - 1.2);
            let r = GIRTH + (20. + 44. * splinter.seed(2)) * gone;
            let at = round(r, TAU * splinter.seed(3), z);
            add(self.crystal.place(at), [0., 26. * gone * gone, 0.])
        });
        strain::arcs(space, t, self.load, |strike| {
            let side = TAU * strike.seed(1);
            let angle = -0.15 + 2.2 * strike.seed(2);
            (
                self.crystal.place(round(GIRTH, side, 0.)),
                self.ring.place(round(97., angle, 16.)),
            )
        });
    }
}

#[cfg(test)]
mod tests;
