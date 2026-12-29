//! Carillon: a great bell swings in its tower, seen from the floor below it.
//!
//! The bell rocks toward the viewer until its open mouth shows, and away until
//! only its shoulder does. Its clapper runs ahead and meets the lip at the end
//! of every swing. Each stroke throws a hoop of sound that widens as it falls
//! down the tower, and the small bells hung on the tiers below swing as it
//! passes them. The harder the fleet works, the higher the great bell is rung.
//!
//! Each counted agent is one of the small bells, its mark on the tag that hangs
//! from the clapper, blocked first on the nearest tier.

use super::deck::{Berth, berths, crew, finish};
use super::depth::mix;
use crate::ambient::{
    bench::Bench,
    draw::{G, Ink, Part},
    space::{Cover, Pose, Space, V3, round},
    stage::{TAU, clamp, fract, hash, ramp},
};
use core::f32::consts::PI;

/// The great bell from crown to lip: its radius and how far under the pivot.
const PROFILE: [(f32, f32); 9] = [
    (3., 11.),
    (17., 12.),
    (27., 19.),
    (31., 34.),
    (33.5, 52.),
    (38., 68.),
    (45., 80.),
    (53., 90.),
    (55., 97.),
];
const PANELS: usize = 20;
/// Whole swings of the great bell in a loop, and when its clapper first meets
/// the lip, as a share of the loop. It does so twice a swing.
const SWINGS: f32 = 2.;
const STROKE: f32 = 0.125;
/// How far the clapper leans when it lies against the lip.
const LIP: f32 = 0.54;
/// How long one stroke's hoop takes to fall, as a share of the loop.
const FALL: f32 = 0.3;
/// Half the tower across and in depth.
const WIDE: f32 = 95.;
const DEEP: f32 = 44.;

pub(super) fn plot(g: &mut G, bench: Bench) {
    let across = if bench.narrow() { 2 } else { 4 };
    for berth in berths(bench, (330., 236.), (2, across), (232., 232.)) {
        Tower::at(g.t, bench.load() as f32, &berth).draw(g, &berth);
    }
}

/// One tower and its bells at one instant.
struct Tower {
    t: f32,
    load: f32,
    i: usize,
    /// Half the tower's height.
    tall: f32,
    /// How large the great bell is cast.
    cast: f32,
    /// How many small bells hang, and the tiers they hang on.
    n: usize,
    tiers: usize,
    /// Whether the towers of the panel hang a crowd between them.
    crowded: bool,
    pose: Pose,
}

impl Tower {
    fn at(t: f32, load: f32, berth: &Berth) -> Self {
        let q = TAU * t + 1.3 * berth.i as f32;
        let tall = 0.86 * berth.half.1;
        let n = berth.marks.len();
        let cast = (tall / 152.).clamp(0.66, 1.2);
        // A tier for every row of bells the room below the great one will take.
        let room = 2. * tall - 132. * cast;
        let most = ((room / 36.) as usize).max(1);
        let tiers = ((n as f32 * room / 330.).sqrt().round() as usize).clamp(1, most.min(n.max(1)));
        Self {
            t: fract(t + 0.13 * berth.i as f32),
            load,
            i: berth.i,
            tall,
            cast,
            n,
            tiers,
            crowded: berth.bench.marks().len() > 24,
            pose: Pose::FRONT
                .turned([1., 0., 0.], 0.2 + 0.05 * (q + 0.7).sin())
                .turned([0., 1., 0.], 0.3 * q.sin()),
        }
    }

    fn draw(&self, g: &mut G, berth: &Berth) {
        let bell = self.bell();
        let mut space = Space::behind(vec![Cover::Ball {
            at: bell.place([0., 0., 58. * self.cast]),
            r: 34. * self.cast,
        }]);
        self.motes(&mut space);
        self.frame(&mut space);
        self.wheel(&mut space);
        self.great(&mut space, &bell);
        self.sound(&mut space);
        for j in 0..self.n {
            self.small(&mut space, j);
        }
        let r = if self.n > 24 { 3. } else { 4.2 };
        crew(g, berth.bench, space, berth.marks, r, |j| self.tag(j));
    }

    /// The height of the pivot the great bell turns on.
    fn beam(&self) -> f32 {
        -self.tall + 13.
    }

    /// How far the great bell has swung toward the viewer, in radians.
    fn swing(&self) -> f32 {
        mix(0.5, 1.02, self.load) * (SWINGS * TAU * self.t).sin()
    }

    /// The great bell's own axes: its Z runs down it from the pivot.
    fn bell(&self) -> Pose {
        self.pose
            .moved([-6., self.beam(), 0.])
            .turned([1., 0., 0.], -PI / 2. + self.swing())
    }

    /// How far the clapper leans off the bell's own axis: thrown across while
    /// the bell turns, and lying on the lip from each stroke until it does.
    fn clapper(&self) -> f32 {
        let late = STROKE - 0.0938 / SWINGS;
        LIP * (1.8 * (SWINGS * TAU * (self.t - late)).sin()).clamp(-1., 1.)
    }

    /// How long ago the bell last spoke, as a share of the time between strokes.
    fn since(&self, delay: f32) -> f32 {
        fract(2. * SWINGS * (self.t - STROKE - delay))
    }

    /// The great bell: its shell, its bands, the dark of its mouth and the
    /// clapper in it.
    fn great(&self, space: &mut Space, bell: &Pose) {
        let c = self.cast;
        let profile = PROFILE.map(|(r, z)| (c * r, c * z));
        space.lathe(bell, &profile, PANELS, finish(Ink::Primary, 0.25, 0., 1.));
        // The inside of the wall shows wherever the mouth is turned this way.
        for pair in profile[3..].windows(2) {
            for side in 0..PANELS {
                let turn = |side: usize| TAU * side as f32 / PANELS as f32;
                let wall = [
                    bell.place(round(0.95 * pair[0].0, turn(side), pair[0].1)),
                    bell.place(round(0.95 * pair[0].0, turn(side + 1), pair[0].1)),
                    bell.place(round(0.95 * pair[1].0, turn(side + 1), pair[1].1)),
                    bell.place(round(0.95 * pair[1].0, turn(side), pair[1].1)),
                ];
                let inward = bell.aim(round(-1., turn(side) + PI / PANELS as f32, 0.));
                space.face(&wall, inward, 0.25, Ink::Muted);
            }
        }
        space.inside(|space| {
            for (band, a, width) in [
                (2, 0.5, 1.2),
                (3, 0.36, 0.9),
                (5, 0.42, 1.),
                (6, 0.55, 1.3),
                (7, 0.4, 1.),
            ] {
                self.band(space, bell, profile[band], a, width);
            }
            let (r, z) = profile[8];
            let ring = 1. - self.since(0.);
            space.arc(bell, (r, z), (0., TAU), 0.6, 1.9 + ring, Ink::Primary);
            space.arc(bell, (0.9 * r, z), (0., TAU), 0.4, 1., Ink::Muted);
        });
        self.ribs(space, bell, &profile);
        let hung = bell
            .moved([0., 0., 22. * c])
            .turned([1., 0., 0.], self.clapper());
        let rod = [hung.at, hung.place([0., 0., 70. * c])];
        space.pipe(&rod, |_| 2.2 * c, 5, finish(Ink::Muted, 0.24, 0.5, 1.));
        let ball = hung.moved([0., 0., 73. * c]);
        space.ball(&ball, 8.5 * c, 8, finish(Ink::Muted, 0.25, 0.5, 1.));
        let struck = (1. - 6. * self.since(0.)).max(0.);
        space.lamp(ball.at, 12. + 22. * struck, 0.3 + 0.3 * struck, Ink::Muted);
    }

    /// The part of a band round the bell that the camera sees.
    fn band(&self, space: &mut Space, bell: &Pose, (r, z): (f32, f32), a: f32, width: f32) {
        const CUTS: usize = 24;
        for n in 0..CUTS {
            let p = |k: f32| TAU * (n as f32 + k) / CUTS as f32;
            let points = [0., 0.5, 1.].map(|k| bell.place(round(r, p(k), z)));
            if space.sees(points[1], bell.aim(round(1., p(0.5), 0.))) {
                space.line(&points, a, width, Ink::Primary);
            }
        }
    }

    /// Lines cast down the shell, where the camera sees them.
    fn ribs(&self, space: &mut Space, bell: &Pose, profile: &[(f32, f32)]) {
        for rib in 0..10 {
            let turn = TAU * rib as f32 / 10.;
            for pair in profile[1..].windows(2) {
                let [a, b] = [pair[0], pair[1]].map(|(r, z)| bell.place(round(r, turn, z)));
                let out = bell.aim(round(0.94, turn, -0.34));
                if space.sees(a, out) {
                    space.line(&[a, b], 0.36, 1., Ink::Primary);
                }
            }
        }
    }

    /// The headstock, the wheel that turns with the bell and the rope that runs
    /// from its rim to the floor.
    fn wheel(&self, space: &mut Space) {
        let c = self.cast;
        let oak = finish(Ink::Muted, 0.22, 0.5, 1.1);
        let stock = self
            .pose
            .moved([0., self.beam(), 0.])
            .turned([1., 0., 0.], self.swing());
        space.block(&stock, [WIDE - 6., 4.5 * c, 5. * c], oak);
        space.block(
            &stock.moved([-6., 7. * c, 0.]),
            [12. * c, 5. * c, 9. * c],
            oak,
        );
        let hub = stock.moved([72., 0., 0.]).turned([0., 1., 0.], PI / 2.);
        let r = 40. * c;
        for (z, a) in [(-2.5, 0.45), (2.5, 0.58)] {
            space.arc(&hub, (r, z), (0., TAU), a, 1.6, Ink::Muted);
        }
        space.arc(&hub, (0.86 * r, 0.), (0., TAU), 0.34, 1., Ink::Muted);
        for spoke in 0..8 {
            let turn = TAU * spoke as f32 / 8.;
            let run = [
                hub.place(round(5., turn, 0.)),
                hub.place(round(r, turn, 0.)),
            ];
            space.line(&run, 0.46, 1.3, Ink::Muted);
        }
        // The rope leaves the rim at the back and is drawn down as it turns.
        let drawn = 26. * c * self.swing();
        let from = self.pose.place([72., self.beam(), -r]);
        let foot = self.pose.place([72., self.tall - 16. + drawn, -r]);
        let at = |f: f32| [0, 1, 2].map(|k| mix(from[k], foot[k], f));
        space.curve((8, 4), at, 0.45, 1.2, Ink::Muted);
        for knot in 0..4 {
            let f = 0.94 - 0.02 * knot as f32;
            space.dot(at(f), 4., 0.55, Ink::Muted);
        }
    }

    /// The tower: four posts, the frame at its head and its foot, and a brace
    /// across each side.
    fn frame(&self, space: &mut Space) {
        let tall = self.tall;
        let wood = finish(Ink::Primary, 0.16, 0.42, 1.);
        for x in [-1., 1.] {
            for z in [-1., 1.] {
                // Cut in lengths, so each is dimmed by what stands before it.
                for part in 0..4 {
                    let y = tall * (0.5 * part as f32 - 0.75);
                    let post = self.pose.moved([WIDE * x, y, DEEP * z]);
                    space.block(&post, [3.2, 0.25 * tall, 3.2], wood);
                }
            }
            for y in [-tall, tall] {
                let sill = self.pose.moved([WIDE * x, y, 0.]);
                space.block(&sill, [3.2, 3.2, DEEP], wood);
            }
            let brace = [
                [WIDE * x, -tall, -DEEP],
                [WIDE * x, -tall + 1.6 * DEEP, DEEP],
            ];
            space.line(&brace.map(|p| self.pose.place(p)), 0.34, 1.2, Ink::Primary);
        }
        for z in [-1., 1.] {
            for y in [-tall, tall] {
                let sill = self.pose.moved([0., y, DEEP * z]);
                space.block(&sill, [WIDE, 3.2, 3.2], wood);
            }
        }
        for tier in 0..self.tiers {
            let (y, z) = self.tier(tier);
            let rail = self.pose.moved([0., y, z]);
            space.block(
                &rail,
                [WIDE - 2., 1.9, 1.9],
                finish(Ink::Muted, 0.2, 0.46, 1.),
            );
            for side in [-1., 1.] {
                let arm = [[side * WIDE, y, z], [side * WIDE, y, DEEP]];
                space.line(&arm.map(|p| self.pose.place(p)), 0.4, 1.4, Ink::Muted);
            }
        }
    }

    /// The height and the depth of tier `k`, the lowest first and nearest.
    fn tier(&self, k: usize) -> (f32, f32) {
        let head = self.beam() + 116. * self.cast;
        let room = self.tall - 8. - head;
        if self.tiers < 2 {
            return (head + 0.24 * room, 10.);
        }
        let step = room / self.tiers as f32;
        let up = k as f32 / (self.tiers - 1) as f32;
        (self.tall - 4. - step * (k as f32 + 1.), mix(34., -26., up))
    }

    /// The tier small bell `j` hangs on, its place along it and how large it is.
    fn place(&self, j: usize) -> (usize, f32, f32) {
        let tier = j % self.tiers;
        let on = (self.n - tier).div_ceil(self.tiers);
        let step = (2. * WIDE - 16.) / on as f32;
        let x = (j / self.tiers) as f32 - (on as f32 - 1.) / 2.;
        let low = self.tier(0).0;
        let (drop, most) = if self.tiers > 1 {
            (low - self.tier(1).0, 13.)
        } else {
            (self.tall - low, 19.)
        };
        (tier, x * step, (0.4 * step).min(0.23 * drop).min(most))
    }

    /// The axes of small bell `j`: its Z runs down it. It swings when the hoop
    /// of the last stroke reaches its tier, and dies away.
    fn hung(&self, j: usize) -> Pose {
        let (tier, x, r) = self.place(j);
        let (y, z) = self.tier(tier);
        let down = (y - self.beam()) / (2. * self.tall);
        let since = self.since(FALL * down);
        let rung = ramp(0., 0.06, since) * (1. - since).powi(3) * mix(0.35, 0.75, self.load);
        let lean = rung * (3. * TAU * since + 0.4 * j as f32).sin();
        self.pose
            .moved([x, y + 0.16 * r, z])
            .turned([1., 0., 0.], -PI / 2. + lean)
    }

    /// Where agent `j`'s mark hangs: on the tag under its bell.
    fn tag(&self, j: usize) -> V3 {
        let (_, _, r) = self.place(j);
        self.hung(j).place([0., 0., 2.75 * r + 2.])
    }

    /// One small bell, and the cord its tag hangs by.
    fn small(&self, space: &mut Space, j: usize) {
        let (_, _, r) = self.place(j);
        let pose = self.hung(j);
        let cup = [(0.34, 0.12), (0.62, 0.38), (0.74, 1.05), (1.05, 1.72)];
        let sides = if self.n > 16 { 6 } else { 9 };
        let cast = cup.map(|(out, down)| (r * out, r * down));
        space.lathe(&pose, &cast, sides, finish(Ink::Primary, 0.24, 0.5, 1.));
        let cord = [pose.place([0., 0., 1.6 * r]), self.tag(j)];
        space.line(&cord, 0.46, 1., Ink::Muted);
        // In a crowd the loop it hangs by is too small to see.
        if !self.crowded {
            let hanger = [pose.at, pose.place([0., 0., -0.16 * r])];
            space.line(&hanger, 0.5, 1.6, Ink::Muted);
        }
    }

    /// The hoops each stroke throws down the tower, widening as they fall.
    fn sound(&self, space: &mut Space) {
        let level = self.pose.turned([1., 0., 0.], PI / 2.);
        let strokes = (2. * SWINGS) as usize;
        for stroke in 0..strokes {
            for echo in 0..3 {
                let late = 0.018 * echo as f32;
                let gone = fract(self.t - STROKE - stroke as f32 / strokes as f32 - late) / FALL;
                if gone >= 1. {
                    continue;
                }
                let y = mix(self.beam() + 88. * self.cast, self.tall, gone);
                let r = mix(46. * self.cast, 104., 1. - (1. - gone).powi(2));
                let a = 0.9 * mix(0.6, 1., self.load) * ramp(0., 0.08, gone) * (1. - gone).sqrt();
                let a = a / (1. + 0.7 * echo as f32);
                space.arc(&level, (r, -y), (0., TAU), a, 1.8, Ink::Primary);
            }
        }
    }

    /// Dust shaken from the beams at every stroke, and the light it hangs in.
    fn motes(&self, space: &mut Space) {
        space.part(Part::Atmosphere, |space| {
            let motes = if self.crowded { 14 } else { 34 };
            for n in 0..motes {
                let seed = |k: i32| hash(n + 50 * self.i as i32, k + 3);
                let fall = fract(seed(1) + self.t);
                let at = [
                    2. * WIDE * (seed(2) - 0.5) + 5. * (TAU * (self.t + seed(3))).sin(),
                    2. * self.tall * (fall - 0.5),
                    2.6 * DEEP * (seed(4) - 0.5),
                ];
                let a = (0.3 + 0.3 * seed(5)) * clamp(6. * fall) * clamp(6. * (1. - fall));
                space.dot(self.pose.place(at), 1.2 + 1.5 * seed(6), a, Ink::Primary);
            }
            for beam in 0..4 {
                let x = -WIDE + 26. * beam as f32;
                let lean = 0.55 * self.tall;
                let light = [
                    [x, -self.tall, -DEEP],
                    [x + 15., -self.tall, -DEEP],
                    [x + 32. + lean, self.tall, DEEP],
                    [x + lean, self.tall, DEEP],
                ];
                let pose = self.pose;
                let breath = 0.75 + 0.25 * (TAU * self.t + beam as f32).sin();
                space.sheet(&light.map(|p| pose.place(p)), 0.07 * breath, Ink::Primary);
            }
        });
    }
}

#[cfg(test)]
mod tests;
