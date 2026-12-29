//! Branchia: an Oru physician's gill graft, alive on its arch — two ranks of thin
//! blades that open one after another as water is drawn over them.
//!
//! The arch is a bowed piece of cartilage. Each blade is a leaf standing off it,
//! and the two ranks part and close like the pages of a book, each blade a little
//! later than the last, so a breath runs the arch's whole length. Blood goes out
//! along each blade's leading edge and comes home along the other, and the arch
//! turns a little either way so the ranks pass in front of each other.

use super::super::{
    draw::{G, Ink, Part},
    space::{Cover, Finish, Pose, Space, V3, add, scale},
    stage::{TAU, fract, ramp},
    strain,
};
use super::{Bench, peak};
use core::f32::consts::PI;

/// The blades along each rank, and the pieces each is cut in along its length.
const BLADES: usize = 22;
const PIECES: usize = 6;
/// Half the arch's height.
const REACH: f32 = 86.;

/// The graft at one instant.
struct Graft {
    pose: Pose,
    q: f32,
    fine: f32,
    /// How hard the machines are working.
    load: f32,
}

pub(super) fn plot(g: &mut G<'_>) {
    let mut g = Bench::of(g);
    let graft = Graft::at(g.q, g.fine, g.load);
    let mut space = Space::behind(vec![Cover::Ball {
        at: graft.arch(0.5),
        r: 7.,
    }]);
    graft.cartilage(&mut space);
    for blade in 0..BLADES {
        graft.blade(&mut space, blade, -1.);
        graft.blade(&mut space, blade, 1.);
    }
    space.part(Part::Plate, |s| graft.clamps(s));
    space.part(Part::Hud, |s| graft.water(s));
    graft.strain(&mut space);
    g.show(space);
}

impl Graft {
    fn at(q: f32, fine: f32, load: f32) -> Self {
        let pose = Pose::FRONT
            .turned([1., 0., 0.], -0.16)
            .turned([0., 1., 0.], 0.62 * q.sin());
        Self {
            pose,
            q,
            fine,
            load,
        }
    }

    /// The arch's middle, `t` of the way down it: it bows away from the viewer.
    fn arch(&self, t: f32) -> V3 {
        let along = 2. * t - 1.;
        self.pose
            .place([0., REACH * along, 26. - 44. * (PI * t).sin()])
    }

    /// How far open the blades stand at `t`, from 0 to 1. The breath runs down the
    /// arch twice a loop.
    fn breath(&self, t: f32) -> f32 {
        // Under load it gasps: the blades snatch at the water between breaths.
        let gasp = 0.3 * self.load * (9. * self.q - 9. * t).sin();
        0.5 + 0.5 * (2. * self.q - 3.6 * t).sin() + gasp
    }

    /// A point `u` along the blade at `t`, `across` its width from its leading
    /// edge, on the rank `side` says.
    fn leaf(&self, t: f32, side: f32, u: f32, across: f32) -> V3 {
        let long = 30. + 62. * (PI * t).sin().max(0.).powf(0.7);
        let open = 0.34 + 0.86 * self.breath(t);
        // The tip trails the root, so a blade bends as it is pulled.
        let swing = open - 0.34 * u * u * (2. * self.q - 3.6 * t - 0.9).cos();
        let r = 5. + u * long;
        let wide = (3. + 13. * (PI * (0.12 + 0.82 * u)).sin()) * across;
        self.pose.place([
            side * r * swing.sin(),
            REACH * (2. * t - 1.) + 13. * u * u + 0.55 * wide,
            26. - 44. * (PI * t).sin() + r * swing.cos() - wide,
        ])
    }

    fn blade(&self, space: &mut Space, n: usize, side: f32) {
        let t = (n as f32 + 0.5) / BLADES as f32;
        let lit = peak(2. * self.q - 3.6 * t - 0.6);
        // Under load blood is driven down the ranks beat after beat.
        let beat = strain::beats(2. * t - 5. * self.q / TAU, 3);
        let lit = lit.max(0.9 * self.load * beat);
        let knot = |i: usize| i as f32 / PIECES as f32;
        for i in 0..PIECES {
            let (u, next) = (knot(i), knot(i + 1));
            space.sheet(
                &[
                    self.leaf(t, side, u, 0.),
                    self.leaf(t, side, next, 0.),
                    self.leaf(t, side, next, 1.),
                    self.leaf(t, side, u, 1.),
                ],
                0.46 + 0.36 * lit,
                Ink::Primary,
            );
        }
        let edge = |across: f32| -> Vec<V3> {
            (0..=PIECES)
                .map(|i| self.leaf(t, side, knot(i), across))
                .collect()
        };
        space.line(&edge(0.), 0.5 + 0.4 * lit, 1.3, Ink::Primary);
        space.line(&edge(1.), 0.3 * self.fine + 0.2 * lit, 0.8, Ink::Primary);
        // Out along the leading edge, and home along the other.
        let trip = fract(3. * self.q / TAU + 0.37 * n as f32);
        let (u, across) = if trip < 0.5 {
            (2. * trip, 0.)
        } else {
            (2. - 2. * trip, 1.)
        };
        let shown = ramp(0., 0.12, trip) * (1. - ramp(0.88, 1., trip));
        space.dot(
            self.leaf(t, side, u, across),
            2.1 + lit,
            0.95 * shown,
            Ink::Muted,
        );
        if n % 3 == 1 {
            space.lamp(
                self.leaf(t, side, 1., 0.3),
                3.4,
                0.35 + 0.5 * lit,
                Ink::Muted,
            );
        }
    }

    /// The arch itself, and the pulse that runs down the vessel along it.
    fn cartilage(&self, space: &mut Space) {
        let spine: Vec<V3> = (0..=20)
            .map(|i| self.arch(-0.03 + 1.06 * i as f32 / 20.))
            .collect();
        let bone = Finish {
            ink: Ink::Muted,
            face: 0.62,
            edge: 0.,
            width: 1.,
        };
        space.pipe(&spine, |t| 3.6 + 2.4 * (PI * t).sin(), 7, bone);
        let pulse = fract(2. * self.q / TAU);
        let shown = (PI * pulse).sin();
        space.lamp(
            add(self.arch(pulse), [0., 0., 9.]),
            11.,
            0.9 * shown,
            Ink::Muted,
        );
    }

    /// The two clamps that hold the graft in its bath.
    fn clamps(&self, space: &mut Space) {
        for (t, side) in [(-0.05, -1.), (1.05, 1.)] {
            let at = self.arch(t);
            let pose = self.pose.standing_at(at);
            let steel = Finish {
                ink: Ink::Primary,
                face: 0.4,
                edge: 0.5,
                width: 1.,
            };
            space.block(&pose, [14., 3., 9.], steel);
            space.block(&pose.moved([0., side * 7., 0.]), [6., 4., 5.], steel);
        }
    }

    /// Specks the breath draws past the blades, from behind to before.
    fn water(&self, space: &mut Space) {
        for n in 0..34 {
            let id = n as f32;
            let trip = fract(self.q / TAU * (1. + (n % 2) as f32) + 0.618 * id);
            let side = if n % 2 == 0 { 1. } else { -1. };
            let angle = 0.5 + 1.1 * fract(0.37 * id);
            let away = scale(
                [side * angle.sin(), 0., angle.cos()],
                38. + 60. * fract(0.71 * id),
            );
            let y = REACH * (2. * fract(0.29 * id) - 1.) + 16. * trip;
            let at = self.pose.place([away[0], y, away[2] - 90. + 110. * trip]);
            space.dot(at, 1.4, 0.55 * (PI * trip).sin(), Ink::Muted);
        }
    }

    /// Driven hard, the blades throw off bubbles in streams, and light jumps from
    /// one rank to the other.
    fn strain(&self, space: &mut Space) {
        let t = self.q / TAU;
        strain::flung(space, t, self.load, 56, |bubble, gone| {
            let side = if bubble.n.is_multiple_of(2) { 1. } else { -1. };
            let tip = self.leaf(bubble.seed(1), side, 0.9, 0.3);
            let out = [
                side * (10. + 20. * bubble.seed(2)) * gone,
                -(24. + 34. * bubble.seed(3)) * gone,
                24. * gone,
            ];
            add(tip, out)
        });
        strain::arcs(space, t, self.load, |strike| {
            let at = strike.seed(1);
            let to = (at + 0.2 * (strike.seed(2) - 0.5)).clamp(0., 1.);
            (self.leaf(at, -1., 1., 0.), self.leaf(to, 1., 1., 0.))
        });
    }
}

#[cfg(test)]
mod tests;
