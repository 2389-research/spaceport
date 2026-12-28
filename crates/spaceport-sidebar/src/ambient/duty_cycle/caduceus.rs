//! Caduceus: a Syla orderly warming a culture — a twisted specimen in a glass
//! tube, and a heater that travels its length and opens it.
//!
//! The specimen is two strands wound about each other and joined by rungs. Where
//! the heater stands the strands swell apart and the rungs part in the middle and
//! glow; behind it they close again. The tube leans across the gap and turns, so
//! each strand passes in front of the other and through the heater's ring.

use super::super::{
    draw::{G, Ink, Part},
    space::{Cover, Finish, Pose, Sector, Space, V3, add, round, scale, sub},
    stage::{TAU, fract, ramp},
    strain,
};
use super::Bench;
use core::f32::consts::PI;

/// Half the specimen's length, and the turns it is wound in.
const REACH: f32 = 86.;
const WOUND: f32 = 2.2;
/// The rungs along it.
const RUNGS: usize = 30;

/// The culture at one instant.
struct Culture {
    pose: Pose,
    q: f32,
    fine: f32,
    /// How hard the machines are working.
    load: f32,
    /// Where the heater stands along the tube.
    heater: f32,
}

pub(super) fn plot(g: &mut G<'_>) {
    let mut g = Bench::of(g);
    let culture = Culture::at(g.q, g.fine, g.load);
    let mut space = Space::behind(vec![Cover::Ball {
        at: culture.pose.place([0., 0., culture.heater]),
        r: 9.,
    }]);
    culture.strands(&mut space);
    culture.rungs(&mut space);
    culture.collar(&mut space);
    space.part(Part::Plate, |s| culture.tube(s));
    space.part(Part::Hud, |s| culture.motes(s));
    culture.strain(&mut space);
    g.show(space);
}

impl Culture {
    fn at(q: f32, fine: f32, load: f32) -> Self {
        // The tube's own Z axis runs up it, so it is stood on end and leaned.
        let pose = Pose::FRONT
            .turned([0., 0., 1.], 0.3 + 0.07 * q.sin())
            .turned([1., 0., 0.], PI / 2. - 0.3 + 0.1 * q.cos());
        Self {
            pose,
            q,
            fine,
            load,
            heater: 58. * q.sin(),
        }
    }

    /// How warm the specimen is at `z`, from 0 to 1.
    fn warmth(&self, z: f32) -> f32 {
        // Under load the whole culture is on the boil.
        let boil = 0.45 + 0.4 * (z / 13. - 5. * self.q).sin();
        (-((z - self.heater) / 21.).powi(2))
            .exp()
            .max(self.load * boil)
    }

    /// The angle the specimen is wound to at `z`.
    fn twist(&self, z: f32) -> f32 {
        WOUND * PI * z / REACH + 2. * self.q
    }

    /// Strand `side`'s middle at `z`.
    fn strand(&self, z: f32, side: usize) -> V3 {
        let r = 31. + 16. * self.warmth(z);
        self.pose
            .place(round(r, self.twist(z) + PI * side as f32, z))
    }

    fn strands(&self, space: &mut Space) {
        const STEPS: usize = 46;
        for side in 0..2 {
            let points: Vec<V3> = (0..=STEPS)
                .map(|i| self.strand(REACH * (2. * i as f32 / STEPS as f32 - 1.), side))
                .collect();
            let ink = if side == 0 { Ink::Primary } else { Ink::Muted };
            let flesh = Finish {
                ink,
                face: 0.78,
                edge: 0.,
                width: 1.,
            };
            space.pipe(&points, |_| 4.8, 6, flesh);
            for pair in points.windows(2) {
                let lift = [0., 0., 3.];
                space.line(&[add(pair[0], lift), add(pair[1], lift)], 0.5, 1., ink);
            }
        }
    }

    /// The rungs, each in two halves that meet cold and part where it is warm.
    fn rungs(&self, space: &mut Space) {
        for n in 0..RUNGS {
            let z = REACH * (2. * (n as f32 + 0.5) / RUNGS as f32 - 1.);
            let warm = self.warmth(z);
            let ends = [self.strand(z, 0), self.strand(z, 1)];
            let middle = scale(add(ends[0], ends[1]), 0.5);
            let gap = 0.05 + 0.5 * ramp(0.25, 1., warm);
            for (side, &end) in ends.iter().enumerate() {
                let tip = add(middle, scale(sub(end, middle), gap));
                let ink = if side == 0 { Ink::Primary } else { Ink::Muted };
                let fine = if n % 2 == 0 { 1. } else { self.fine };
                space.line(&[end, tip], fine * (0.55 + 0.5 * warm), 2.1, ink);
                space.dot(tip, 2.4 + 1.6 * warm, fine * (0.6 + 0.5 * warm), ink);
            }
        }
    }

    /// The heater: a jointed ring round the tube, two coils and four feet.
    fn collar(&self, space: &mut Space) {
        let pose = self.pose.moved([0., 0., self.heater]);
        let iron = Finish {
            ink: Ink::Muted,
            face: 0.5,
            edge: 0.8,
            width: 1.2,
        };
        for n in 0..8 {
            let ring = Sector {
                inner: 58.,
                outer: 67.,
                z: (-6., 6.),
                start: TAU * n as f32 / 8. - self.q + 0.03,
                span: TAU / 8. - 0.06,
            };
            space.sector(&pose, &ring, iron);
        }
        for z in [-3., 3.] {
            space.arc(&pose, (56.5, z), (0., TAU), 1., 1.7, Ink::Muted);
        }
        for n in 0..4 {
            let angle = TAU * n as f32 / 4. - self.q + PI / 8.;
            space.lamp(pose.place(round(70., angle, 0.)), 5.5, 0.8, Ink::Muted);
        }
        // The heat itself, a disc of light the specimen passes through.
        for r in [54., 38., 22.] {
            let disc: Vec<V3> = (0..20)
                .map(|i| pose.place(round(r, TAU * i as f32 / 20., 0.)))
                .collect();
            space.sheet(&disc, 0.1, Ink::Muted);
        }
    }

    /// The glass, its two caps and the graduations up its side.
    fn tube(&self, space: &mut Space) {
        const STAVES: usize = 6;
        let cap = Finish {
            ink: Ink::Primary,
            face: 0.42,
            edge: 0.,
            width: 1.,
        };
        for end in [-1., 1.] {
            let from = self.pose.place([0., 0., end * REACH]);
            let to = self.pose.place([0., 0., end * (REACH + 1.)]);
            let pose = Pose::along(from, to);
            space.lathe(
                &pose,
                &[(54., 0.), (54., 7.), (30., 12.), (0., 12.)],
                18,
                cap,
            );
            for (r, z) in [(54., 0.), (54., 7.), (30., 12.)] {
                space.arc(&pose, (r, z), (0., TAU), 0.65, 1.1, Ink::Primary);
            }
        }
        for n in 0..STAVES {
            let angle = TAU * n as f32 / STAVES as f32 + 0.3;
            let at = |z: f32| self.pose.place(round(54., angle, z));
            let pieces = 8;
            for i in 0..pieces {
                let z = |i: usize| REACH * (2. * i as f32 / pieces as f32 - 1.);
                space.line(&[at(z(i)), at(z(i + 1))], 0.34, 0.9, Ink::Primary);
            }
        }
        for n in 0..24 {
            let z = REACH * (2. * (n as f32 + 0.5) / 24. - 1.);
            let span = if n % 4 == 0 { 0.34 } else { 0.17 };
            space.arc(
                &self.pose,
                (54., z),
                (0.3, span),
                0.5 * self.fine,
                0.9,
                Ink::Primary,
            );
        }
    }

    /// What the heat drives off, rising up the tube.
    fn motes(&self, space: &mut Space) {
        for n in 0..26 {
            let id = n as f32;
            let trip = fract(self.q / TAU * (1. + (n % 3) as f32) + 0.618 * id);
            let r = 8. + 34. * fract(0.37 * id);
            let z = REACH * (2. * trip - 1.);
            let at = self
                .pose
                .place(round(r, TAU * fract(0.71 * id) + self.q, z));
            let shown = (PI * trip).sin() * (0.3 + 0.7 * self.warmth(z));
            space.dot(at, 1.7, 0.8 * shown, Ink::Muted);
        }
    }

    /// Driven hard, bubbles stream up the tube and light jumps from strand to
    /// strand.
    fn strain(&self, space: &mut Space) {
        let t = self.q / TAU;
        strain::flung(space, t, 1.3 * self.load, 60, |bubble, gone| {
            let r = 12. + 38. * bubble.seed(1);
            let angle = TAU * (bubble.seed(2) + 0.25 * gone);
            let z = REACH * (1.9 * bubble.seed(3) - 0.95);
            let z = (z + 80. * gone).min(REACH);
            self.pose.place(round(r, angle, z))
        });
        strain::arcs(space, t, self.load, |strike| {
            let z = REACH * (1.6 * strike.seed(1) - 0.8);
            let to = z + 30. * (strike.seed(2) - 0.5);
            (self.strand(z, 0), self.strand(to, 1))
        });
    }
}

#[cfg(test)]
mod tests;
