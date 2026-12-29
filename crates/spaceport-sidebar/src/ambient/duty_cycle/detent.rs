//! Detent: a Keth airlock's inner door — three heavy shoes that lock shut across
//! the way, and draw back on greased races to let the light of the tunnel through.
//!
//! The door is seen from one side of its axis, so its thickness shows. In turn the
//! three bolts draw, the shoes slide out behind the housing as the race turns under
//! them, the lamps of the tunnel run away into the distance, and the shoes come
//! home and the bolts drop.

use super::super::{
    draw::{G, Ink, Part},
    space::{Cover, Finish, Pose, Sector, Space, V3, round},
    stage::{TAU, fract, ramp},
    strain,
};
use super::Bench;
use core::f32::consts::PI;

/// The shoes that close the way.
const SHOES: usize = 3;
/// The clear way's radius, and the housing's.
const WAY: f32 = 60.;
const HOUSING: f32 = 97.;
/// How far a shoe draws back, and how far the race turns while it does.
const DRAW: f32 = 35.;
const TWIST: f32 = 0.95;

/// The door at one instant.
struct Door {
    pose: Pose,
    q: f32,
    fine: f32,
    /// How hard the machines are working.
    load: f32,
    /// How far back the shoes and the bolts are drawn, from 0 to 1.
    open: f32,
    unbolted: f32,
}

pub(super) fn plot(g: &mut G<'_>) {
    let mut g = Bench::of(g);
    let door = Door::at(g.q, g.fine, g.load);
    let mut space = Space::behind(vec![Cover::Ring {
        pose: door.pose.moved([0., 0., 2.]),
        inner: WAY,
        outer: HOUSING,
    }]);
    door.tunnel(&mut space);
    for n in 0..SHOES {
        door.shoe(&mut space, n);
        door.bolt(&mut space, n);
    }
    space.part(Part::Plate, |s| door.housing(s));
    space.part(Part::Hud, |s| door.scale(s));
    door.index(&mut space);
    door.strain(&mut space);
    g.show(space);
}

impl Door {
    fn at(q: f32, fine: f32, load: f32) -> Self {
        let t = fract(q / TAU);
        // Under load the door is hammered from behind and will not stay shut.
        let hammer = load * (0.13 + 0.09 * (7. * q).sin());
        let rattle = load * (0.2 + 0.2 * (11. * q).sin());
        let pose = Pose::FRONT
            .turned(
                [0., 1., 0.],
                -0.5 + 0.13 * q.sin() + 0.02 * load * (13. * q).sin(),
            )
            .turned([1., 0., 0.], 0.2 + 0.06 * q.cos());
        Self {
            pose,
            q,
            fine,
            load,
            open: (ramp(0.16, 0.38, t) - ramp(0.64, 0.84, t)).max(hammer),
            unbolted: (ramp(0.08, 0.16, t) - ramp(0.85, 0.92, t)).max(rattle),
        }
    }

    /// The middle bearing of shoe `n`, turned by the race.
    fn bearing(&self, n: usize) -> f32 {
        TAU * n as f32 / SHOES as f32 - PI / 2. + TWIST * self.open
    }

    /// One shoe: a third of the way's disc, thick, sliding out along its bearing.
    fn shoe(&self, space: &mut Space, n: usize) {
        const RIM: usize = 9;
        let bearing = self.bearing(n);
        let slide = round(0.8 + DRAW * self.open, bearing, 0.);
        let spread = TAU / SHOES as f32 - 0.015;
        let outline: Vec<(f32, f32)> = core::iter::once((0., 0.))
            .chain((0..=RIM).map(|i| {
                let angle = bearing + spread * (i as f32 / RIM as f32 - 0.5);
                let p = round(WAY + 1., angle, 0.);
                (p[0], p[1])
            }))
            .collect();
        let pose = self.pose.moved([slide[0], slide[1], 0.]);
        let at = |(x, y): (f32, f32), z: f32| pose.place([x, y, z]);
        let (back, front) = (-30., -17.);
        let face: Vec<V3> = outline.iter().map(|&p| at(p, front)).collect();
        let steel = Finish {
            ink: Ink::Primary,
            face: 0.62,
            edge: 0.75,
            width: 1.3,
        };
        space.plate(&face, pose.facing(), steel);
        for i in 0..outline.len() {
            let (a, b) = (outline[i], outline[(i + 1) % outline.len()]);
            // The lips that meet are bright: they are what the door seals on.
            let lip = i == 0 || i + 1 == outline.len();
            space.sheet(
                &[at(a, front), at(b, front), at(b, back), at(a, back)],
                if lip { 0.8 } else { 0.35 },
                if lip { Ink::Muted } else { Ink::Primary },
            );
            if lip {
                space.line(&[at(a, front), at(b, front)], 0.95, 1.7, Ink::Muted);
            }
        }
        // Ribs cast into the face, and the boss it is drawn by.
        for rib in 1..4 {
            let r = 12. + 13. * rib as f32;
            let reach = 0.5 * spread - 6. / r;
            let points: Vec<V3> = (0..=6)
                .map(|i| {
                    let angle = bearing + reach * (i as f32 / 3. - 1.);
                    pose.place(round(r, angle, front + 0.6))
                })
                .collect();
            space.line(&points, 0.5 * self.fine, 0.9, Ink::Primary);
        }
        let boss = pose.moved(round(33., bearing, front));
        let brass = Finish {
            ink: Ink::Muted,
            face: 0.6,
            edge: 0.,
            width: 1.,
        };
        space.lathe(&boss, &[(8., 0.), (8., 5.), (5., 7.), (0., 7.)], 12, brass);
        space.arc(&boss, (8., 5.), (0., TAU), 0.7, 1., Ink::Muted);
    }

    /// One bolt over a seam, with the lamp that says whether it is home.
    fn bolt(&self, space: &mut Space, n: usize) {
        let angle = TAU * (n as f32 + 0.5) / SHOES as f32 - PI / 2.;
        let out = 61. + 15. * self.unbolted;
        let pose = self
            .pose
            .moved(round(out, angle, 16.))
            .turned([0., 0., 1.], angle);
        let steel = Finish {
            ink: Ink::Muted,
            face: 0.6,
            edge: 0.85,
            width: 1.1,
        };
        space.block(&pose, [15., 5., 4.], steel);
        let lamp = self.pose.place(round(88., angle, 20.));
        space.lamp(lamp, 6.5, 0.95 - 0.55 * self.unbolted, Ink::Muted);
    }

    /// The housing: a ring of cast segments with bolts round it.
    fn housing(&self, space: &mut Space) {
        let iron = Finish {
            ink: Ink::Primary,
            face: 0.42,
            edge: 0.55,
            width: 1.,
        };
        for n in 0..12 {
            let start = TAU * n as f32 / 12. + 0.012;
            let segment = Sector {
                inner: WAY,
                outer: if n % 4 == 1 { HOUSING + 5. } else { HOUSING },
                z: (2., 12.),
                start,
                span: TAU / 12. - 0.024,
            };
            space.sector(&self.pose, &segment, iron);
            let stud = round(HOUSING - 7., start + TAU / 24., 13.);
            space.dot(self.pose.place(stud), 2.6, 0.7, Ink::Primary);
        }
    }

    /// The degrees engraved round the way.
    fn scale(&self, space: &mut Space) {
        for n in 0..72 {
            let long = n % 6 == 0;
            let angle = TAU * n as f32 / 72.;
            let end = if long { 72. } else { 67. };
            space.line(
                &[
                    self.pose.place(round(63., angle, 12.6)),
                    self.pose.place(round(end, angle, 12.6)),
                ],
                if long { 0.75 } else { 0.4 * self.fine },
                1.,
                if long { Ink::Muted } else { Ink::Primary },
            );
        }
    }

    /// The index that rides the race, and the travel the shoes have made.
    fn index(&self, space: &mut Space) {
        for n in 0..SHOES {
            let start = TAU * n as f32 / SHOES as f32 - PI / 2.;
            let span = 0.06 + TWIST * self.open;
            space.arc(&self.pose, (79., 13.), (start, span), 0.9, 2.2, Ink::Muted);
            let at = self.pose.place(round(79., start + span, 15.));
            space.lamp(at, 4.5, 0.8, Ink::Muted);
        }
    }

    /// The tunnel beyond: ribs that run away down the axis, and a light coming up
    /// it whenever the way stands open.
    fn tunnel(&self, space: &mut Space) {
        const RIBS: usize = 7;
        let seen = 0.15 + 0.85 * self.open;
        let drift = fract(3. * self.q / TAU);
        for n in 0..RIBS {
            let deep = (n as f32 + 1. - drift) / RIBS as f32;
            let z = -36. - 240. * deep;
            let shown = seen * ramp(0., 0.12, deep) * (1. - ramp(0.85, 1., deep));
            space.arc(
                &self.pose,
                (56., z),
                (0., TAU),
                1.6 * shown,
                1.6,
                Ink::Primary,
            );
            for lamp in 0..3 {
                let angle = TAU * (lamp as f32 + 0.5) / 3. + PI / 2.;
                space.lamp(
                    self.pose.place(round(54., angle, z)),
                    7.,
                    1.5 * shown,
                    Ink::Muted,
                );
            }
        }
        let end = self.pose.place([0., 0., -190.]);
        space.lamp(end, 34., 1.7 * self.open, Ink::Muted);
    }

    /// Driven hard, the light behind the door bursts through its seams, and jumps
    /// from bolt to bolt over it.
    fn strain(&self, space: &mut Space) {
        let t = self.q / TAU;
        for n in 0..SHOES {
            let seam = self.bearing(n) + PI / SHOES as f32;
            let beat = strain::beats(5. * t + n as f32 / SHOES as f32, 2);
            let ends = [3., WAY - 2.].map(|r| self.pose.place(round(r, seam, -15.)));
            // An open door has no seams for it to come through.
            let a = self.load * (1. - self.open) * (0.4 + 0.6 * beat);
            space.line(&ends, 0.3 * a, 11., Ink::Muted);
            space.line(&ends, a, 2.6, Ink::Muted);
        }
        strain::flung(space, t, 1.3 * self.load, 48, |spark, gone| {
            // Most of it comes out along the three seams.
            let seam = self.bearing(spark.n % SHOES) + PI / SHOES as f32;
            let angle = seam + 0.7 * (spark.seed(1) - 0.5) * gone;
            let r = 58. * spark.seed(2) + 44. * gone;
            let out = -14. + (50. + 50. * spark.seed(3)) * gone;
            self.pose.place(round(r, angle, out))
        });
        strain::arcs(space, t, self.load, |strike| {
            let from = strike.pick(1, SHOES);
            let to = (from + 1 + strike.pick(2, SHOES - 1)) % SHOES;
            let bolt = |n: usize| {
                let angle = TAU * (n as f32 + 0.5) / SHOES as f32 - PI / 2.;
                self.pose.place(round(62., angle, 20.))
            };
            (bolt(from), bolt(to))
        });
    }
}

#[cfg(test)]
mod tests;
