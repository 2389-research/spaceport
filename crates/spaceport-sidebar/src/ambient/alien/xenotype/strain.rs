//! What the machine's load does to the specimen: its wings flutter and its
//! tendrils thrash, more light runs down its cord, and past a third of the way
//! up the rig begins to arc into it.
//!
//! Load changes how far things go and how bright they are, never how fast the
//! loop runs, so a change of load moves nothing out of its place in the loop.

use super::super::super::strain;
use super::{RIG, RIG_END, Specimen, WINGS, level, rail_angle};
use crate::ambient::{
    draw::{Ink, Part},
    space::{Space, round},
    stage::{TAU, fract, hash},
};
use core::f32::consts::PI;

/// The spores the strain shakes loose.
const LOOSE: usize = 26;

impl Specimen {
    /// The quick beat that rides on the wings' slow one.
    pub(super) fn flutter(&self, wing: usize, f: f32) -> f32 {
        0.2 * self.load * f * (9. * self.q - 4. * f - wing as f32).sin()
    }

    /// How far a tendril is thrown aside `f` of the way along it.
    pub(super) fn thrash(&self, n: usize, f: f32) -> f32 {
        9. * self.load * f * (7. * self.q - 8. * f + 1.7 * n as f32).sin()
    }

    /// Everything the strain adds to the picture.
    pub(super) fn strain(&self, space: &mut Space) {
        if self.load <= 0. {
            return;
        }
        self.arcs(space);
        self.surge(space);
        space.part(Part::Atmosphere, |space| self.loose(space));
    }

    /// Light jumping from the scanner's blocks to the wings.
    fn arcs(&self, space: &mut Space) {
        let plane = level(&self.rig, self.scan);
        strain::arcs(space, self.t, self.load, |strike| {
            let rail = rail_angle((strike.beat + strike.arc) % 4);
            let side = if strike.seed(1) < 0.5 { -1. } else { 1. };
            let out = 0.55 + 0.45 * strike.seed(3);
            let tip = self.wing(side, strike.pick(2, WINGS), out, strike.seed(4));
            (plane.place(round(RIG - 8., rail, 0.)), self.place(tip))
        });
    }

    /// The rails and the cord carrying more current the harder it is driven.
    fn surge(&self, space: &mut Space) {
        for rail in 0..4 {
            let p = rail_angle(rail);
            for n in 0..3 {
                let f = fract(5. * self.t + n as f32 / 3. + 0.21 * rail as f32);
                let at = |f: f32| {
                    let y = 118. * (1. - 2. * f);
                    self.rig.place([RIG * p.cos(), y, RIG * p.sin()])
                };
                let a = 0.6 * self.load * (PI * f).sin();
                space.line(&[at((f - 0.07).max(0.)), at(f)], a, 2.2, Ink::Muted);
            }
        }
    }

    /// Spores shaken loose, rising faster and further out than the rest.
    fn loose(&self, space: &mut Space) {
        for n in 0..LOOSE {
            let shown = (self.load * LOOSE as f32 - n as f32).clamp(0., 1.);
            if shown <= 0. {
                return;
            }
            let seed = |k: i32| hash(n as i32, k + 170);
            let rise = fract(seed(1) + 3. * self.t);
            let p = TAU * (seed(2) + 0.35 * rise);
            let r = 20. + 84. * seed(3) * (0.6 + 0.4 * rise);
            let at = |rise: f32| {
                let y = RIG_END * (0.9 - 1.8 * rise);
                self.rig.place([r * p.cos(), y, r * p.sin()])
            };
            let a = 0.55 * shown * (PI * rise).sin();
            space.line(&[at((rise - 0.035).max(0.)), at(rise)], a, 1.1, Ink::Muted);
        }
    }
}
