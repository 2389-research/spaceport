//! Umbra: an Esh optics custodian's bench — a lamp near the viewer, a round shade
//! swung across its light, and the shadow it throws on a far screen.
//!
//! The shadow is worked out from the lamp and the shade, so it always falls where
//! the light says it must. Round its edge stand the fringes light makes passing any
//! edge, and when the shade is square on, a bright point appears in the very middle
//! of the dark: light bending round every side of the disc and meeting there.

use super::super::{
    draw::{G, Ink, Part},
    space::{Finish, Pose, Space, V3, add, scale, sub},
    stage::{TAU, fract, hash, ramp},
    strain,
};
use super::Bench;
use core::f32::consts::PI;

/// Where the lamp stands and where the screen does, on the bench's axis.
const LAMP: V3 = [-60., 66., 78.];
const SCREEN: V3 = [30., -36., -70.];
/// How far along the axis the shade swings, its radius and the screen's.
const SHADED: f32 = 0.42;
const SHADE: f32 = 15.;
const FIELD: f32 = 76.;

/// The bench at one instant.
struct Optics {
    /// Square to the axis, Z back toward the lamp.
    axis: Pose,
    q: f32,
    fine: f32,
    /// How hard the machines are working.
    load: f32,
    /// How far off the axis the shade swings, across and up.
    swing: (f32, f32),
}

pub(super) fn plot(g: &mut G<'_>) {
    let mut g = Bench::of(g);
    let optics = Optics::at(g.q, g.fine, g.load);
    let mut space = Space::behind(Vec::new());
    optics.screen(&mut space);
    optics.shadow(&mut space);
    optics.light(&mut space);
    optics.shade(&mut space);
    optics.lamp(&mut space);
    space.part(Part::Plate, |s| optics.rail(s));
    space.part(Part::Hud, |s| optics.dust(s));
    optics.strain(&mut space);
    g.show(space);
}

impl Optics {
    fn at(q: f32, fine: f32, load: f32) -> Self {
        let reach = 24. * q.sin().powi(3);
        // Under load the shade shudders on its arm, and its shadow with it.
        let shudder = (2.6 * load * (9. * q).sin(), 2.2 * load * (13. * q).cos());
        Self {
            axis: Pose::along(SCREEN, LAMP),
            q,
            fine,
            load,
            swing: (reach + shudder.0, 0.22 * reach * q.cos() + shudder.1),
        }
    }

    /// How square on the shade is, from 0 to 1.
    fn square(&self) -> f32 {
        1. - ramp(1., 14., self.swing.0.hypot(self.swing.1))
    }

    /// A point `x` and `y` off the axis, `share` of the way from lamp to screen.
    fn off(&self, x: f32, y: f32, share: f32) -> V3 {
        let middle = add(LAMP, scale(sub(SCREEN, LAMP), share));
        self.axis.standing_at(middle).place([x, y, 0.])
    }

    /// The point at `r` and `angle` about the shade's middle, carried by the light
    /// to `share` of the way along.
    fn cast(&self, r: f32, angle: f32, share: f32) -> V3 {
        let grown = share / SHADED;
        self.off(
            grown * (self.swing.0 + r * angle.cos()),
            grown * (self.swing.1 + r * angle.sin()),
            share,
        )
    }

    /// The screen: a lit round of fringes about the shadow, which stays dark.
    fn screen(&self, space: &mut Space) {
        const RINGS: usize = 13;
        const SIDES: usize = 36;
        let grown = 1. / SHADED;
        let middle = (grown * self.swing.0, grown * self.swing.1);
        let dark = grown * SHADE;
        let pitch = 2. * FIELD / RINGS as f32;
        for ring in 0..RINGS {
            for side in 0..SIDES {
                let at = |ring: usize, side: usize| {
                    let r = dark + pitch * ring as f32 * 0.7;
                    let angle = TAU * side as f32 / SIDES as f32;
                    (middle.0 + r * angle.cos(), middle.1 + r * angle.sin())
                };
                let corners = [
                    at(ring, side),
                    at(ring, side + 1),
                    at(ring + 1, side + 1),
                    at(ring + 1, side),
                ];
                // Only what lands on the screen shows, so its edge stays round.
                let held = corners.map(|(x, y)| {
                    let k = (FIELD / x.hypot(y).max(1.)).min(1.);
                    (x * k, y * k)
                });
                let (a, b) = (held[0], held[2]);
                if (a.0 - b.0).hypot(a.1 - b.1) < 1.6 {
                    continue;
                }
                let fringe = 0.5 + 0.5 * (PI * ring as f32).cos();
                let far = ring as f32 / RINGS as f32;
                // Under load the fringes run in to the edge of the dark.
                let run = strain::beats(0.25 * ring as f32 + 5. * self.q / TAU, 2);
                let face = 0.5 + 1.5 * fringe * (1. - 0.7 * far) + 0.9 * self.load * run;
                let points = held.map(|(x, y)| self.off(x, y, 1.));
                space.face(&points, self.axis.facing(), face, Ink::Muted);
            }
        }
        let rim = self.axis.standing_at(SCREEN);
        space.arc(&rim, (FIELD, 0.), (0., TAU), 1.1, 1.8, Ink::Primary);
        space.arc(&rim, (FIELD + 5., 0.), (0., TAU), 0.7, 1., Ink::Primary);
        for n in 0..48 {
            let angle = TAU * n as f32 / 48.;
            let long = if n % 4 == 0 { 11. } else { 8. };
            let at = |r: f32| rim.place([r * angle.cos(), r * angle.sin(), 0.]);
            let a = if n % 4 == 0 { 1. } else { 0.7 * self.fine };
            space.line(&[at(FIELD + 5.), at(FIELD + long)], a, 1., Ink::Primary);
        }
        let spot = self.off(middle.0, middle.1, 0.98);
        space.lamp(spot, 13., 1.7 * self.square(), Ink::Muted);
    }

    /// The dark cone behind the shade, drawn by its edges.
    fn shadow(&self, space: &mut Space) {
        const SIDES: usize = 18;
        for n in 0..SIDES {
            let angle = |n: usize| TAU * n as f32 / SIDES as f32;
            for piece in 0..3 {
                let share = |piece: usize| SHADED + (0.98 - SHADED) * piece as f32 / 3.;
                let (near, far) = (share(piece), share(piece + 1));
                space.sheet(
                    &[
                        self.cast(SHADE, angle(n), near),
                        self.cast(SHADE, angle(n + 1), near),
                        self.cast(SHADE, angle(n + 1), far),
                        self.cast(SHADE, angle(n), far),
                    ],
                    0.09,
                    Ink::Primary,
                );
                if n % 3 == 0 {
                    let edge = [
                        self.cast(SHADE, angle(n), near),
                        self.cast(SHADE, angle(n), far),
                    ];
                    space.line(&edge, 0.5, 0.9, Ink::Primary);
                }
            }
        }
    }

    /// The light that gets past, as rays from the lamp to the screen's edge.
    fn light(&self, space: &mut Space) {
        const RAYS: usize = 20;
        for n in 0..RAYS {
            let angle = |n: usize| TAU * n as f32 / RAYS as f32 + 0.1;
            let at = |n: usize, share: f32| {
                let r = FIELD * share;
                self.off(r * angle(n).cos(), r * angle(n).sin(), share)
            };
            for piece in 0..5 {
                let (near, far) = (0.06 + 0.186 * piece as f32, 0.246 + 0.186 * piece as f32);
                space.sheet(
                    &[at(n, near), at(n + 1, near), at(n + 1, far), at(n, far)],
                    0.085,
                    Ink::Muted,
                );
                if n % 2 == 0 {
                    space.line(&[at(n, near), at(n, far)], 0.34, 0.8, Ink::Muted);
                }
            }
        }
    }

    /// The shade: a thick disc on an arm, its lit side to the lamp.
    fn shade(&self, space: &mut Space) {
        let middle = self.off(self.swing.0, self.swing.1, SHADED);
        let pose = self.axis.standing_at(middle);
        let steel = Finish {
            ink: Ink::Primary,
            face: 0.95,
            edge: 0.,
            width: 1.,
        };
        let turned = [(SHADE, -2.5), (SHADE, 2.5), (SHADE - 5., 4.), (0., 4.)];
        space.lathe(&pose, &turned, 24, steel);
        for (r, a) in [(SHADE, 1.), (SHADE - 5., 0.8), (5., 0.7)] {
            space.arc(&pose, (r, 4.2), (0., TAU), a, 1.5, Ink::Primary);
        }
        // Light licks round the rim as the shade comes square.
        let lick = 0.35 + 0.65 * self.square();
        space.arc(&pose, (SHADE + 1.6, 0.), (0., TAU), lick, 1.8, Ink::Muted);
        for n in 0..3 {
            let angle = TAU * n as f32 / 3. + 2. * self.q;
            let spoke =
                [5., SHADE - 5.].map(|r| pose.place([r * angle.cos(), r * angle.sin(), 4.4]));
            space.line(&spoke, 0.7, 1.4, Ink::Primary);
        }
    }

    /// The lamp in its hood.
    fn lamp(&self, space: &mut Space) {
        let pose = Pose::along(LAMP, sub(LAMP, SCREEN));
        let back = pose.standing_at(LAMP);
        let hood = Finish {
            ink: Ink::Primary,
            face: 0.6,
            edge: 0.,
            width: 1.,
        };
        let shell = [(13., -7.), (12., 2.), (8., 9.), (0., 12.)];
        space.lathe(&back, &shell, 14, hood);
        for (r, z) in [(13., -7.), (12., 2.), (8., 9.)] {
            space.arc(&back, (r, z), (0., TAU), 0.75, 1.2, Ink::Primary);
        }
        let glow = 0.88 + 0.12 * (3. * self.q).cos();
        space.lamp(add(LAMP, [0., 0., 16.]), 15., glow, Ink::Muted);
    }

    /// The rail under it all, and the carriages the three stand on.
    fn rail(&self, space: &mut Space) {
        let under = |share: f32, drop: f32| add(self.off(0., 0., share), [0., drop, 0.]);
        for side in [-4., 4.] {
            for n in 0..10 {
                let at = |n: usize| add(under(n as f32 / 10., 34.), [side, 0., 0.]);
                space.line(&[at(n), at(n + 1)], 0.6, 1.4, Ink::Primary);
            }
        }
        for n in 0..=20 {
            let at = under(n as f32 / 20., 34.);
            let tie = [add(at, [-4., 0., 0.]), add(at, [4., 0., 0.])];
            space.line(&tie, 0.45, 1., Ink::Primary);
        }
        let shade = self.off(self.swing.0, self.swing.1, SHADED);
        space.line(&[shade, under(SHADED, 34.)], 0.8, 1.8, Ink::Primary);
        space.line(&[LAMP, under(0., 34.)], 0.7, 1.8, Ink::Primary);
    }

    /// Dust, which shows only while it is in the light.
    fn dust(&self, space: &mut Space) {
        for n in 0..40 {
            let share = 0.1 + 0.85 * hash(n, 31);
            let angle = TAU * hash(n, 32) + self.q;
            let r = FIELD * share * hash(n, 33).sqrt();
            let (x, y) = (r * angle.cos(), r * angle.sin());
            let grown = share / SHADED;
            let shaded = share > SHADED
                && (x - grown * self.swing.0).hypot(y - grown * self.swing.1) < grown * SHADE;
            let glint = 0.5 + 0.5 * (TAU * (fract(self.q / TAU * 2.) + hash(n, 34))).sin();
            let a = if shaded { 0. } else { 0.9 * glint };
            space.dot(self.off(x, y, share), 1.6, a, Ink::Muted);
        }
    }

    /// Driven hard, the lamp burns white: light streams down the bench round the
    /// shade, and strikes at it.
    fn strain(&self, space: &mut Space) {
        let t = self.q / TAU;
        space.lamp(add(LAMP, [0., 0., 16.]), 26., 0.8 * self.load, Ink::Muted);
        strain::flung(space, t, 1.5 * self.load, 64, |ray, gone| {
            let share = 0.08 + 0.9 * gone;
            let angle = TAU * ray.seed(1);
            // None of it passes where the shade could stand.
            let r = FIELD * share * (0.55 + 0.42 * ray.seed(2));
            self.off(r * angle.cos(), r * angle.sin(), share)
        });
        strain::arcs(space, t, self.load, |strike| {
            (LAMP, self.cast(SHADE, TAU * strike.seed(1), SHADED))
        });
    }
}

#[cfg(test)]
mod tests;
