//! Rainfall: a city block on its own slab of street, seen from the air in a
//! storm, with one lit apartment for each agent the fleet lists.
//!
//! The rain falls harder as the fleet takes up work. Halfway through the loop the
//! storm finds the tallest mast: the block goes white, every idle window goes
//! dark, and the lights climb back floor by floor. The agents' apartments never
//! lose power, so the blackout is when they read best. A blocked apartment also
//! lights the beacon on its own roof.

use super::super::{
    draw::{G, Ink, Part},
    space::{Cover, Pose, Space, V3, add, scale},
    stage::{TAU, fract, hash, ramp},
};
use super::{
    bench::Bench,
    stand::{Lot, deck, finish, hoop, lots, token, wall, walls},
    support::{SIDES, ink},
};
use core::f32::consts::PI;
use spaceport_client::protocol::AgentStatus;

/// The room one block is composed for, and the most a gap earns.
const LOT: (f32, f32) = (290., 420.);
const MOST: f32 = 4.;
/// Each tower's place on the slab, and its height as a share of the tallest's:
/// the tall ones stand behind, so no wall hides another's apartments.
const TOWERS: [(f32, f32, f32); 5] = [
    (4., -36., 1.),
    (-47., -30., 0.8),
    (55., -26., 0.7),
    (-27., 29., 0.5),
    (31., 33., 0.39),
];
/// Half a tower's width, and half the slab's.
const HALF: f32 = 18.;
const SLAB: (f32, f32) = (86., 60.);
/// The height of a storey, and of an apartment's own bay.
const STOREY: f32 = 13.;
/// When the lightning strikes, and when the last floor is lit again.
const STRIKE: f32 = 0.5;
const RELIT: f32 = 0.86;
const DROPS: f32 = 64.;

pub(super) fn plot(b: &Bench, g: &mut G) {
    for lot in lots(b, LOT, MOST) {
        let city = City::at(g.t, b.load, &lot);
        let mut space = Space::behind(city.covers());
        city.slab(&mut space);
        for n in 0..TOWERS.len() {
            city.tower(&mut space, n);
        }
        city.apartments(&mut space, &lot);
        city.tram(&mut space);
        city.bolt(&mut space);
        city.rain(&mut space);
        city.cloud(&mut space);
        b.within(lot.at, 1.).show(g, space);
    }
}

/// The block at one instant.
struct City {
    t: f32,
    load: f32,
    ground: Pose,
    /// The tallest tower's height, which the others are shares of.
    top: f32,
    /// How bright the lightning is, in 0..1.
    flash: f32,
}

impl City {
    fn at(t: f32, load: f32, lot: &Lot) -> Self {
        // Two blocks in one gap are half a storm apart.
        let t = fract(t + 0.5 * lot.i as f32);
        let high = lot.half.1.min(262.);
        let tilt = 0.5 - 0.2 * ramp(120., 240., high);
        let foot = high - 66. - 24. * ramp(120., 240., high);
        Self {
            t,
            load,
            ground: deck([0., foot, -34.], tilt, 0.52 + 0.17 * (TAU * t).sin()),
            top: (foot + high - 0.36 * high) / (1.08 * tilt.cos()),
            flash: flash(t),
        }
    }

    fn tall(&self, n: usize) -> f32 {
        self.top * TOWERS[n].2
    }

    fn covers(&self) -> Vec<Cover> {
        (0..TOWERS.len())
            .flat_map(|n| {
                let (x, y, _) = TOWERS[n];
                let half = self.tall(n) / 2.;
                walls(&self.ground, [x, y, half], [HALF, HALF, half])
            })
            .collect()
    }

    /// The street the block stands on: a cut slab with the lanes ruled on it, the
    /// rain's ripples, and the runoff falling from its edges.
    fn slab(&self, space: &mut Space) {
        let (wide, deep) = SLAB;
        space.part(Part::Plate, |space| {
            let base = self.ground.moved([0., 0., -5.]);
            let lit = finish(Ink::Primary, 0.16 + 0.05 * self.flash, 0.44, 1.1);
            space.block(&base, [wide, deep, 5.], lit);
            for lane in [-3., 3.] {
                let across = [[-wide, lane, 0.2], [wide, lane, 0.2]];
                let along = [[-20. + lane, -deep, 0.2], [-20. + lane, deep, 0.2]];
                for rule in [across, along] {
                    space.line(&rule.map(|p| self.ground.place(p)), 0.3, 0.9, Ink::Muted);
                }
            }
            let bored = finish(Ink::Primary, 0.08, 0.24, 0.8);
            for (x, y) in [(-60., 34.), (0., 40.), (60., 34.)] {
                space.block(&self.ground.moved([x, y, -20.]), [5., 5., 10.], bored);
            }
        });
        space.part(Part::Atmosphere, |space| {
            for n in 0..18 {
                let age = fract(3. * self.t + hash(n, 3));
                let at = [
                    wide * (2. * hash(n, 4) - 1.),
                    deep * (2. * hash(n, 5) - 1.),
                    0.3,
                ];
                let pose = self.ground.moved(at);
                hoop(
                    space,
                    &pose,
                    (1. + 8. * age, 0.),
                    0.5 * (1. - age),
                    0.8,
                    Ink::Muted,
                );
            }
            for n in 0..30 {
                let gone = fract(2. * self.t + hash(n, 6));
                let x = 2. * hash(n, 7) - 1.;
                // Two in three run off the long edge the viewer faces.
                let lip = if n % 3 == 0 {
                    [wide, deep * x]
                } else {
                    [wide * x, deep]
                };
                let z = -10. - 74. * gone * gone;
                let fall = [z, z - 3. - 9. * gone].map(|z| self.ground.place([lip[0], lip[1], z]));
                space.line(&fall, 0.42 * (1. - gone), 0.9, Ink::Muted);
            }
        });
    }

    /// One tower: its shaft, the crown set back on it, its windows and its mast.
    fn tower(&self, space: &mut Space, n: usize) {
        let (x, y, _) = TOWERS[n];
        let tall = self.tall(n);
        let shell = finish(
            Ink::Primary,
            0.2 + 0.06 * self.flash,
            0.5 + 0.1 * self.flash,
            1.2,
        );
        let foot = self.ground.moved([x, y, 0.]);
        space.block(
            &foot.moved([0., 0., tall / 2.]),
            [HALF, HALF, tall / 2.],
            shell,
        );
        space.block(&foot.moved([0., 0., tall + 4.]), [11., 11., 4.], shell);
        let mast = [[0., 0., tall + 8.], [0., 0., tall + 26.]].map(|p| foot.place(p));
        space.line(&mast, 0.5, 1.3, Ink::Muted);
        for step in 1..=2 {
            let ring = foot.moved([0., 0., tall + 10. + 5. * step as f32]);
            hoop(space, &ring, (5. - step as f32, 0.), 0.4, 0.8, Ink::Primary);
        }
        self.windows(space, n);
    }

    /// The windows nobody the fleet lists is behind: two walls of them, dark from
    /// the strike until their own floor is reached again.
    fn windows(&self, space: &mut Space, n: usize) {
        let (x, y, _) = TOWERS[n];
        let tall = self.tall(n);
        let storeys = (tall / STOREY) as usize;
        for (side, angle) in [(0, 0.), (1, -PI / 2.)] {
            let face = wall(&self.ground, [x, y, 0.], angle).moved([0., 0., HALF + 0.3]);
            for storey in 1..storeys {
                let up = -(storey as f32) * STOREY;
                let sill = [face.place([-HALF, up, 0.]), face.place([HALF, up, 0.])];
                space.line(&sill, 0.13 + 0.2 * self.flash, 0.7, Ink::Primary);
                let power = powered(self.t, storey as f32 / storeys as f32);
                for column in 0..3 {
                    let seed = (100 * n + 40 * side + 4 * storey + column) as i32;
                    if hash(seed, 9) < 0.52 {
                        continue;
                    }
                    let left = -HALF + 4. + 10.5 * column as f32;
                    let pane = [
                        face.place([left, up - 5.5, 0.]),
                        face.place([left + 5., up - 5.5, 0.]),
                    ];
                    let a = (0.26 + 0.2 * hash(seed, 8)) * power;
                    space.line(&pane, a, 2.6, Ink::Muted);
                }
            }
        }
    }

    /// The apartments: one bay standing out from a wall for each counted agent,
    /// hung from the top floors down, and a beacon over each blocked one's roof.
    fn apartments(&self, space: &mut Space, lot: &Lot) {
        for (j, &status) in lot.c.slots().iter().enumerate() {
            let (n, k) = (j % TOWERS.len(), j / TOWERS.len());
            let (x, y, _) = TOWERS[n];
            let up = self.tall(n) - 11. - 16. * (k / 2) as f32;
            let across = if k % 2 == 0 { -9. } else { 9. };
            let bay = wall(&self.ground, [x, y, up], 0.).moved([across, 0., HALF + 2.2]);
            space.block(&bay, [8.4, 7., 2.2], finish(Ink::Primary, 0.2, 0.56, 1.));
            let pane = [[-7.6, -6.2], [7.6, -6.2], [7.6, 6.2], [-7.6, 6.2]]
                .map(|[x, y]| bay.place([x, y, 2.4]));
            space.face(&pane, bay.facing(), 0.28, ink(status));
            token(space, &bay.moved([0., 0., 2.6]), 5.2, status, 1.);
            if status == AgentStatus::Blocked && k == 0 {
                let beat = 0.5 + 0.5 * (4. * TAU * self.t).cos();
                let at = self.ground.place([x, y, self.tall(n) + 27.]);
                space.lamp(at, 9. + 5. * beat, 0.4 + 0.2 * beat, Ink::Blocked);
            }
        }
    }

    /// The night tram: a lit car on a ring round the block, behind the towers for
    /// half of its run and in front of them for the other half.
    fn tram(&self, space: &mut Space) {
        let up = 0.27 * self.top;
        let at = |angle: f32| [92. * angle.cos(), 66. * angle.sin(), up];
        let q = -TAU * self.t;
        space.part(Part::Plate, |space| {
            space.curve(
                (48, 2),
                |share| self.ground.place(at(TAU * share)),
                0.3,
                1.,
                Ink::Muted,
            );
        });
        let (way, here) = (q + PI / 2., at(q));
        let heading = (0.72 * way.sin()).atan2(way.cos());
        let car = self.ground.moved(here).turned([0., 0., 1.], heading);
        space.block(&car, [13., 4.4, 4.2], finish(Ink::Muted, 0.22, 0.58, 1.2));
        for s in SIDES {
            let pane = [[-10., 4.6 * s, 0.6], [10., 4.6 * s, 0.6]].map(|p| car.place(p));
            space.line(&pane, 0.5, 2.4, Ink::Primary);
        }
        space.lamp(car.place([-14., 0., 0.]), 7., 0.5, Ink::Muted);
    }

    /// The strike: a forked bolt from the cloud to the tallest mast.
    fn bolt(&self, space: &mut Space) {
        if self.flash <= 0.01 {
            return;
        }
        let (x, y, _) = TOWERS[0];
        let foot = self.ground.place([x, y, self.top + 26.]);
        let head = add(foot, [34., -78., -30.]);
        let point = |share: f32, seed: i32| {
            let n = (share * 8.).round() as i32;
            let kink = 13. * (4. * share * (1. - share));
            let along = add(scale(head, 1. - share), scale(foot, share));
            add(along, [kink * (2. * hash(n, seed) - 1.), 0., 0.])
        };
        let trunk: Vec<V3> = (0..=8).map(|n| point(n as f32 / 8., 31)).collect();
        for (a, width) in [(0.1, 13.), (0.26, 5.), (0.6, 1.8)] {
            space.line(&trunk, a * self.flash, width, Ink::Primary);
        }
        for (from, way) in [(3, -1.), (5, 1.)] {
            let start = trunk[from];
            let fork = [
                start,
                add(start, [16. * way, 13., 0.]),
                add(start, [21. * way, 30., 0.]),
                add(start, [36. * way, 41., 0.]),
            ];
            space.line(&fork, 0.5 * self.flash, 1.1, Ink::Muted);
        }
        space.lamp(foot, 26., 0.4 * self.flash, Ink::Primary);
    }

    /// The rain: streaks through the whole volume, so some fall behind a tower
    /// and are lost and some cross in front of it.
    fn rain(&self, space: &mut Space) {
        let count = (DROPS * (0.8 + 0.9 * self.load)) as i32;
        let sky = self.top + 34.;
        space.part(Part::Atmosphere, |space| {
            for n in 0..count {
                let falls = 4. + (n % 3) as f32;
                let gone = fract(falls * self.t + hash(n, 11));
                let (x, y) = (
                    118. * (2. * hash(n, 12) - 1.),
                    80. * (2. * hash(n, 13) - 1.),
                );
                let z = sky * (1. - gone);
                let long = 13. + 9. * hash(n, 14);
                let drop = [
                    self.ground.place([x + 0.14 * z, y, z]),
                    self.ground.place([x + 0.14 * (z + long), y, z + long]),
                ];
                let show = ramp(0., 0.12, gone) * (0.34 + 0.24 * self.flash);
                let ink = if n % 4 == 0 { Ink::Muted } else { Ink::Primary };
                space.line(&drop, show, 0.9, ink);
            }
        });
    }

    /// The storm's own floor, rolling over the block and lit from inside when it
    /// strikes.
    fn cloud(&self, space: &mut Space) {
        let q = TAU * self.t;
        let glow = 0.13 + 0.09 * self.flash;
        space.part(Part::Atmosphere, |space| {
            space.drape(
                (9, 3),
                |across, back| {
                    let x = 250. * (across - 0.5);
                    let roll = (0.05 * x + q).sin() + (0.03 * x - q + 5. * back).cos();
                    self.ground
                        .place([x, 90. * (back - 0.6), self.top + 44. + 6. * roll])
                },
                finish(Ink::Primary, glow, glow, 0.8),
            );
        });
    }
}

/// How bright the lightning is at `t`: a stroke, a gap and a second stroke.
fn flash(t: f32) -> f32 {
    let stroke = |at: f32, last: f32| ramp(at - 0.008, at, t) * (1. - ramp(at, at + last, t));
    stroke(STRIKE, 0.022).max(0.8 * stroke(STRIKE + 0.032, 0.07))
}

/// How much of its light a window `up` of the way up its tower has at `t`.
fn powered(t: f32, up: f32) -> f32 {
    let back = STRIKE + 0.08 + (RELIT - STRIKE - 0.12) * up;
    1. - 0.92 * ramp(STRIKE, STRIKE + 0.012, t) * (1. - ramp(back, back + 0.03, t))
}

#[cfg(test)]
mod tests;
