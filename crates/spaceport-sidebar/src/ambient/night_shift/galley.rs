//! Galley: the stockpots of a night kitchen seen from over the cook's shoulder,
//! with one dumpling in the broth for each agent the fleet lists.
//!
//! The ladle stirs and the whole pot goes round with it, once a loop. Late in
//! the turn the cook lifts a ladleful to taste, lets it drip back and stirs on.
//! The fire burns higher the harder the fleet works, and a pot with a blocked
//! dumpling in it rattles its lid.

use super::super::{
    draw::{G, Ink, Part},
    space::{Finish, Pose, Space, V3, add},
    stage::{TAU, fract, hash, ramp},
};
use super::{
    bench::Bench,
    stand::{Lot, deck, finish, hold, hoop, lots, share, token},
    support::{SIDES, ink},
};
use core::f32::consts::PI;
use spaceport_client::protocol::AgentStatus;

/// The room one range is composed for, and the most a gap earns.
const LOT: (f32, f32) = (262., 640.);
const MOST: f32 = 4.;
/// A pot's radius and depth, and how far under its rim the broth stands.
const WIDE: f32 = 84.;
const DEEP: f32 = 58.;
const BROTH: f32 = -13.;
/// The room a pot is composed for: a shorter one is drawn smaller.
const TALL: f32 = 232.;
/// The angle one dumpling is set from the next by, a plant's own.
const GOLDEN: f32 = 2.399_963;
/// When the cook lifts the ladle to taste, and when it is back in the broth.
const TASTE: (f32, f32) = (0.58, 0.68);
const BACK: (f32, f32) = (0.78, 0.88);

pub(super) fn plot(b: &Bench, g: &mut G) {
    for lot in lots(b, LOT, MOST) {
        let pots = if lot.half.1 > 175. { 2 } else { 1 };
        let slots = lot.c.slots();
        let mut space = Space::behind(Vec::new());
        for n in 0..pots {
            let pot = Pot::at((g.t, b.load), &lot, (n, pots));
            pot.stove(&mut space);
            pot.tub(&mut space);
            pot.broth(&mut space);
            let mine = &slots[share(slots.len(), pots, n)];
            for (j, &status) in mine.iter().enumerate() {
                pot.dumpling(&mut space, pot.floats(j, mine.len()), status);
            }
            pot.lid(&mut space, mine.contains(&AgentStatus::Blocked));
            pot.ladle(&mut space);
            pot.steam(&mut space);
        }
        b.within(lot.at, 1.).show(g, space);
    }
}

/// One pot at one instant.
struct Pot {
    t: f32,
    load: f32,
    /// The plane of its rim, whose Z rises out of the pot.
    rim: Pose,
    /// How large it is drawn, and which pot of the range it is.
    size: f32,
    n: usize,
}

impl Pot {
    /// Pot `n` of `of` on a lot's range. The first stands nearest the viewer.
    fn at((t, load): (f32, f32), lot: &Lot, (n, of): (usize, usize)) -> Self {
        let t = fract(t + 0.3 * lot.i as f32 + 0.5 * n as f32);
        let room = 2. * lot.half.1.min(290.) / of as f32;
        let row = (of as f32 - 1.) / 2. - n as f32;
        let y = room * (row - 0.02);
        let sway = (TAU * t).sin();
        Self {
            t,
            load,
            // Each pot is tipped to the eye, so the far one shows its broth too.
            rim: deck(
                [0., y, 22. * row],
                0.8 - y / 330. + 0.05 * sway,
                0.16 * (TAU * t + 1.).sin(),
            ),
            size: (room / TALL).min(1.12),
            n,
        }
    }

    /// A point of the pot in its own measure, the rim's middle its origin.
    fn put(&self, p: V3) -> V3 {
        self.rim.place(p.map(|x| x * self.size))
    }

    fn turned(&self, r: f32, angle: f32, z: f32) -> V3 {
        self.put([r * angle.cos(), r * angle.sin(), z])
    }

    /// How far round the stirring has carried the broth.
    fn swirl(&self) -> f32 {
        let q = TAU * self.t;
        q + 0.35 * (q - 1.2).sin()
    }

    /// A shape turned about the pot's upright, in the pot's own measure.
    fn lathe(&self, space: &mut Space, profile: &[(f32, f32)], sides: usize, finish: Finish) {
        let profile: Vec<(f32, f32)> = profile
            .iter()
            .map(|&(r, z)| (r * self.size, z * self.size))
            .collect();
        space.lathe(&self.rim, &profile, sides, finish);
    }

    /// The burner under the pot, its flames and the iron the pot stands on.
    fn stove(&self, space: &mut Space) {
        let foot = -DEEP - 13.;
        space.part(Part::Plate, |space| {
            for (r, a) in [(WIDE + 16., 0.5), (WIDE - 20., 0.4)] {
                let ring = (r * self.size, foot * self.size);
                space.arc(&self.rim, ring, (0., TAU), a, 1.4, Ink::Primary);
            }
            for n in 0..12 {
                let angle = TAU * n as f32 / 12.;
                let bar = [WIDE - 20., WIDE + 16.].map(|r| self.turned(r, angle, foot));
                space.line(&bar, 0.42, 1.6, Ink::Primary);
            }
        });
        for n in 0..16 {
            // Only the near half of the ring of fire shows under the pot.
            let angle = PI * (n as f32 + 0.5) / 16.;
            let lick = (TAU * (3. * self.t + hash(n, 111))).sin()
                + 0.6 * (TAU * (5. * self.t + hash(n, 112))).sin();
            let tall = (15. + 19. * self.load) * (1. + 0.28 * lick);
            let r = WIDE - 8.;
            let half = 0.085;
            let tongue = [
                self.turned(r, angle - half, foot + 1.),
                self.turned(r + 2., angle + 0.03 * lick, foot + tall),
                self.turned(r, angle + half, foot + 1.),
            ];
            space.sheet(&tongue, 1.8, Ink::Muted);
            space.line(&tongue, 0.4 + 0.2 * self.load, 1.1, Ink::Muted);
        }
    }

    /// The pot itself: a banded wall over a rounded foot, the inside of it above
    /// the broth, its rolled rim and its two handles.
    fn tub(&self, space: &mut Space) {
        let steel = finish(Ink::Primary, 0.6, 0.75, 1.3);
        let wall = [
            (WIDE - 26., -DEEP - 6.),
            (WIDE - 6., -DEEP + 6.),
            (WIDE, -DEEP + 22.),
            (WIDE, -16.),
            (WIDE, 0.),
        ];
        self.lathe(space, &wall, 18, steel);
        // The far half of the inside shows over the broth.
        space.drape(
            (12, 1),
            |across, down| self.turned(WIDE, PI * (1. + across), BROTH * down),
            finish(Ink::Primary, 0.42, 0., 1.),
        );
        let rim = ((WIDE + 3.) * self.size, 0.);
        space.arc(&self.rim, rim, (0., TAU), 1., 2., Ink::Primary);
        for side in SIDES {
            let grip: [V3; 6] = core::array::from_fn(|k| {
                let bow = PI * k as f32 / 5.;
                self.put([side * (WIDE + 14. * bow.sin()), -17. * bow.cos(), -13.])
            });
            space.pipe(&grip, |_| 2.6 * self.size, 5, steel);
        }
    }

    /// The broth: its surface, the streaks the ladle draws through it and the
    /// bubbles that swell and burst.
    fn broth(&self, space: &mut Space) {
        let edge: [V3; 26] =
            core::array::from_fn(|n| self.turned(WIDE - 1., TAU * n as f32 / 26., BROTH));
        space.face(&edge, self.rim.facing(), 0.7, Ink::Muted);
        for arm in 0..5 {
            let start = self.swirl() + TAU * arm as f32 / 5.;
            let at = |s: f32| self.turned(20. + 60. * s, start - 1.7 * s, BROTH + 0.4);
            space.curve((12, 4), at, 0.42, 1.2, Ink::Muted);
        }
        let boil = 7 + (9. * self.load) as i32;
        for n in 0..boil {
            let seed = |j: i32| hash(n + 40 * self.n as i32, j);
            let age = fract(3. * self.t + seed(113));
            let r = (3. + 4. * seed(114)) * ramp(0., 0.7, age) * self.size;
            let burst = ramp(0.76, 1., age);
            let angle = TAU * seed(115) + self.swirl();
            let at = self.turned(WIDE * (0.3 + 0.64 * seed(116)), angle, BROTH + 0.6);
            let a = 0.6 * ramp(0., 0.2, age) * (1. - burst);
            let ring = Pose::FRONT.moved(at);
            hoop(
                space,
                &ring,
                (r * (1. + 0.7 * burst), 0.),
                a,
                1.1,
                Ink::Muted,
            );
        }
    }

    /// Where dumpling `j` of `n` floats and how large it is: a spiral out from the
    /// ladle that turns as one with the broth.
    fn floats(&self, j: usize, n: usize) -> (V3, f32) {
        const HOLE: f32 = 0.1;
        let out = (HOLE + (1. - HOLE) * (j as f32 + 0.5) / n as f32).sqrt();
        let room = (PI * WIDE * WIDE * (1. - HOLE) / n as f32).sqrt();
        let r = (0.36 * room).clamp(6.4, 17.);
        let angle = j as f32 * GOLDEN + self.swirl();
        let bob = 1.6 * (2. * TAU * self.t + 1.7 * j as f32).sin();
        let reach = (WIDE - r - 3.) * out;
        ([reach * angle.cos(), reach * angle.sin(), BROTH + bob], r)
    }

    /// One dumpling: a pinched dome in its agent's colour with the mark on top. A
    /// blocked one is the one that will not settle.
    fn dumpling(&self, space: &mut Space, (at, r): (V3, f32), status: AgentStatus) {
        let jump = if status == AgentStatus::Blocked {
            3.4 * (4. * TAU * self.t + at[0].signum()).sin().max(0.)
        } else {
            0.
        };
        let r = r * self.size;
        let seat = self
            .rim
            .moved(at.map(|x| x * self.size))
            .moved([0., 0., jump]);
        let dough = Finish {
            edge: 0.,
            ..finish(ink(status), 1., 0., 1.)
        };
        let dome = [(r, -0.1 * r), (0.86 * r, 0.42 * r), (0.2 * r, 0.8 * r)];
        space.lathe(&seat, &dome, 7, dough);
        let foot: [V3; 11] = core::array::from_fn(|n| {
            let (sin, cos) = (TAU * n as f32 / 10.).sin_cos();
            seat.place([1.03 * r * cos, 1.03 * r * sin, 0.])
        });
        space.line(&foot, 0.62, 1.2, Ink::Primary);
        if r > 10. {
            for n in 0..5 {
                let (sin, cos) = (TAU * (n as f32 + 0.25) / 5.).sin_cos();
                let pleat = [(0.95, 0.24), (0.62, 0.62)]
                    .map(|(out, up)| seat.place([out * r * cos, out * r * sin, up * r]));
                space.line(&pleat, 0.5, 1., Ink::Primary);
            }
        }
        let crown = add(seat.place([0., 0., 0.36 * r]), [0., 0., 0.5 * r]);
        token(space, &Pose::FRONT.moved(crown), 0.54 * r, status, 1.);
    }

    /// The lid, propped up behind the pot. It rattles over a blocked dumpling.
    fn lid(&self, space: &mut Space, rattles: bool) {
        let beat = fract(4. * self.t);
        let shake = if rattles {
            (3. * TAU * beat).sin() * (1. - ramp(0.25, 0.6, beat))
        } else {
            0.
        };
        let at = [4. * shake, -WIDE - 6., 24. + 3. * shake.abs()];
        let lid = self
            .rim
            .moved(at.map(|x| x * self.size))
            .turned([1., 0., 0.], 0.72 + 0.05 * shake)
            .turned([0., 1., 0.], 0.07 * shake);
        let steel = finish(Ink::Primary, 0.55, 0.8, 1.3);
        let bell = [
            (60., 0.),
            (57., 5.),
            (34., 13.),
            (7., 16.),
            (5., 21.),
            (9., 25.),
        ];
        let bell = bell.map(|(r, z)| (r * self.size, z * self.size));
        space.lathe(&lid, &bell, 16, steel);
    }

    /// The ladle: it goes twice round the pot a loop, and once it is lifted out,
    /// full, and drips.
    fn ladle(&self, space: &mut Space) {
        let up = hold(self.t, TASTE, BACK);
        let angle = 2. * TAU * self.t;
        let r = 17. * (1. - 0.7 * up);
        let (x, y) = (r * angle.cos(), r * angle.sin());
        let z = BROTH + 3. + 52. * up;
        let steel = finish(Ink::Primary, 0.8, 0.95, 1.2);
        let cup = self.rim.moved([x, y, z].map(|x| x * self.size));
        let bowl = [(4., -8.), (12., -4.), (15., 3.)].map(|(r, z)| (r * self.size, z * self.size));
        space.lathe(&cup, &bowl, 10, steel);
        let full: [V3; 10] = core::array::from_fn(|n| {
            let (sin, cos) = (TAU * n as f32 / 10.).sin_cos();
            cup.place([14. * self.size * cos, 14. * self.size * sin, 2.])
        });
        space.face(&full, cup.facing(), 0.9, Ink::Muted);
        let grip = [
            [x + 13., y - 4., z + 2.],
            [x + 24., y - 10., z + 28.],
            [x + 38., y - 20., z + 74.],
            [x + 45., y - 26., z + 88.],
        ]
        .map(|p| self.put(p));
        space.pipe(&grip, |s| (2.2 - 0.6 * s) * self.size, 5, steel);
        for n in 0..5 {
            let gone = fract(6. * self.t + 0.2 * n as f32);
            let drop = z - 9. - (z - 9. - BROTH) * gone * gone;
            let at = self.put([x + 5. * (hash(n, 117) - 0.5), y, drop]);
            space.dot(at, 2.8, 0.6 * up * (1. - gone), Ink::Muted);
        }
    }

    /// The steam that stands over the broth, thicker the hotter the fire.
    fn steam(&self, space: &mut Space) {
        space.part(Part::Atmosphere, |space| {
            for n in 0..7 {
                let seed = |j: i32| hash(n + 9 * self.n as i32, j);
                let (x, y) = (WIDE * 1.3 * (seed(118) - 0.5), WIDE * (seed(119) - 0.6));
                let climb = 60. + 40. * seed(120);
                let at = |s: f32| {
                    let curl = (9. * s - TAU * 2. * self.t + TAU * seed(121)).sin();
                    self.put([x + 11. * s * curl + 9. * s, y, BROTH + 6. + climb * s])
                };
                for piece in 0..5 {
                    let (from, to) = (piece as f32 / 5., (piece + 1) as f32 / 5.);
                    let line = [from, (from + to) / 2., to].map(at);
                    let a = (0.14 + 0.2 * self.load) * (PI * (from + 0.1)).sin();
                    space.line(&line, a, 2.6, Ink::Muted);
                }
            }
        });
    }
}

#[cfg(test)]
mod tests;
