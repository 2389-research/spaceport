//! The ground Auger bores through: its seams on the cut face and round the wall
//! behind the screw, and the pocket of crystal that lies in it.

use super::{
    BORE, Finish, Ink, PI, Part, Pose, Space, TAU, THROUGH, V3, Works, add, clamp, fract, hash,
    mix, round, sub, unit,
};

/// Where each seam lies in the ground that passes in a loop, how brightly its
/// rock shows, and what is bedded in it.
const SEAMS: [(f32, f32, Bed); 9] = [
    (0., 0.3, Bed::Plain),
    (0.08, 0.15, Bed::Pebbles),
    (0.2, 0.24, Bed::Shale),
    (0.29, 0.12, Bed::Plain),
    (0.41, 0.33, Bed::Pebbles),
    (0.5, 0.17, Bed::Shale),
    (0.63, 0.27, Bed::Plain),
    (0.71, 0.13, Bed::Shells),
    (0.86, 0.22, Bed::Shale),
];

/// What a seam is made of.
#[derive(Clone, Copy, PartialEq)]
enum Bed {
    Plain,
    Pebbles,
    Shale,
    Shells,
}

impl Works {
    /// The height of the ground that passes in one loop.
    fn passes(&self) -> f32 {
        1.4 * self.room
    }

    /// Where the seam at `share` of the ground is now.
    fn risen(&self, share: f32) -> f32 {
        self.passes() * (fract(share - Self::bored(self.t)) - 0.54)
    }

    /// The middle of the pocket. Its roof meets the bit as the bit breaks in.
    pub(super) fn hollow(&self) -> f32 {
        let met = self.tip() + 0.86 * self.tall();
        self.risen(met / self.passes() + 0.54 + Self::bored(THROUGH))
    }

    /// The pocket's half height.
    fn tall(&self) -> f32 {
        (0.12 * self.room).min(62.)
    }

    /// How far the empty space reaches from the axis at `y`: the bore above the
    /// bit, and the pocket.
    pub(super) fn open(&self, y: f32) -> f32 {
        let up = (self.tip() + 2. - y) / (0.08 * self.room);
        let bore = BORE * clamp(up).sqrt();
        let off = (y - self.hollow()) / self.tall();
        let pocket = 66. * (1. - off * off).max(0.).sqrt();
        bore.max(pocket)
    }

    /// How far a seam's bed rises and falls away from level.
    fn dip(seed: usize, x: f32, z: f32) -> f32 {
        let own = TAU * hash(seed as i32, 31);
        0.09 * x + 0.05 * z + 3.6 * (0.045 * x + own).sin()
    }

    /// The seams on the cut face and round the wall of the bore.
    pub(super) fn ground(&self, space: &mut Space) {
        let count = SEAMS.len();
        let edge = 0.62 * self.room;
        for (k, &(share, a, bed)) in SEAMS.iter().enumerate() {
            let next = SEAMS.get(k + 1).map_or(1., |seam| seam.0);
            let thick = (next - share) * self.passes();
            let y = self.risen(share);
            // The seam that is leaving at the top is also arriving at the foot.
            for top in [y, y - self.passes()] {
                if top > edge || top + thick < -edge {
                    continue;
                }
                let below = (k + 1) % count;
                self.cut(space, (k, top), (below, top + thick), a);
                self.wall(space, (k, top), (below, top + thick), a);
                space.part(Part::Plate, |space| {
                    self.bedded(space, (k, top), thick, bed)
                });
            }
        }
        // The lip of the empty space, where the cut opens it.
        for side in [-1., 1.] {
            let at = |n: usize| mix(-0.6, 0.62, n as f32 / 68.) * self.room;
            for n in (0..68).step_by(4) {
                let rows: Vec<f32> = (n..=n + 4).map(at).collect();
                // Solid ground parts the bore from a pocket not yet reached.
                for run in rows.split(|&y| self.open(y) <= 0.) {
                    let run: Vec<V3> = run
                        .iter()
                        .map(|&y| self.view.place([side * self.open(y), y, 0.]))
                        .collect();
                    if run.len() > 1 {
                        space.line(&run, 0.66, 1.6, Ink::Primary);
                    }
                }
            }
        }
        space.part(Part::Hud, |space| self.gauge(space));
    }

    /// One seam on the cut face, either side of the empty space.
    fn cut(&self, space: &mut Space, top: (usize, f32), foot: (usize, f32), a: f32) {
        for side in [-1., 1.] {
            let bed = |(seed, y): (usize, f32), f: f32| {
                let x = side * mix(self.open(y), self.reach, f);
                [x, y + Self::dip(seed, x, 0.), 0.]
            };
            let over: Vec<V3> = (0..=6).map(|n| bed(top, n as f32 / 6.)).collect();
            let mut face = over.clone();
            face.extend((0..=6).rev().map(|n| bed(foot, n as f32 / 6.)));
            let (from, to) = (bed(foot, 0.)[1], bed(top, 0.)[1]);
            face.extend((1..10).map(|n| {
                let y = mix(from, to, n as f32 / 10.);
                [side * self.open(y), y, 0.]
            }));
            let face: Vec<V3> = face.into_iter().map(|p| self.view.place(p)).collect();
            space.face(&face, self.view.facing(), 1.5 * a, Ink::Primary);
            let line: Vec<V3> = over.into_iter().map(|p| self.view.place(p)).collect();
            space.line(&line[..4], 0.5, 1.1, Ink::Primary);
            space.line(&line[3..], 0.5, 1.1, Ink::Primary);
        }
    }

    /// The same seam where the empty space cuts it behind the screw.
    fn wall(&self, space: &mut Space, top: (usize, f32), foot: (usize, f32), a: f32) {
        const SIDES: usize = 7;
        const ROWS: usize = 2;
        let at = |side: usize, f: f32| {
            let angle = PI + PI * side as f32 / SIDES as f32;
            let y = mix(top.1, foot.1, f);
            let r = self.open(y);
            let [x, z, _] = round(r, angle, 0.);
            let dip = mix(Self::dip(top.0, x, z), Self::dip(foot.0, x, z), f);
            ([x, y + dip, z], r)
        };
        for row in 0..ROWS {
            let (f, g) = (row as f32 / ROWS as f32, (row + 1) as f32 / ROWS as f32);
            for side in 0..SIDES {
                let corners = [at(side, f), at(side + 1, f), at(side + 1, g), at(side, g)];
                if corners.iter().all(|(_, r)| *r < 1.) {
                    continue;
                }
                let cell = corners.map(|(p, _)| self.view.place(p));
                space.sheet(&cell, 1.5 * a + 0.3 * self.shine * a, Ink::Primary);
            }
        }
        if self.open(top.1) > 1. {
            let rim: Vec<V3> = (0..=SIDES).map(|n| self.view.place(at(n, 0.).0)).collect();
            space.line(&rim[..4], 0.5, 1., Ink::Primary);
            space.line(&rim[3..5], 0.5, 1., Ink::Primary);
            space.line(&rim[4..], 0.5, 1., Ink::Primary);
        }
    }

    /// What lies in a seam's cut face: stones, bedding planes or shells.
    fn bedded(&self, space: &mut Space, (k, top): (usize, f32), thick: f32, bed: Bed) {
        let count = if bed == Bed::Plain { 6 } else { 10 };
        for n in 0..count {
            let own = |salt| hash(40 * k as i32 + n, salt);
            let side = if n % 2 == 0 { -1. } else { 1. };
            let y = top + thick * mix(0.2, 0.8, own(41));
            let open = self.open(y) + 7.;
            // A stone keeps its place in the rock, so the bore can take it.
            let x = 12. + (self.reach - 16.) * own(43);
            if x < open {
                continue;
            }
            let x = side * x;
            let at = |dx: f32, dy: f32| {
                let y = y + Self::dip(k, x + dx, 0.) + dy;
                self.view.place([x + dx, y, 0.4])
            };
            match bed {
                Bed::Plain => space.dot(at(0., 0.), 1.8, 0.4, Ink::Primary),
                Bed::Pebbles => {
                    let r = mix(2., 4.6, own(45));
                    let stone: Vec<V3> = (0..=7)
                        .map(|m| {
                            let [dx, dy, _] = round(r, TAU * m as f32 / 7., 0.);
                            at(1.3 * dx, 0.85 * dy)
                        })
                        .collect();
                    space.sheet(&stone, 0.4, Ink::Muted);
                    space.line(&stone, 0.42, 1., Ink::Muted);
                }
                Bed::Shale => {
                    let long = mix(5., 13., own(47));
                    space.line(
                        &[at(-long, 0.), at(0., 0.6), at(long, 0.)],
                        0.34,
                        1.,
                        Ink::Primary,
                    );
                }
                Bed::Shells => {
                    let turn = TAU * own(49);
                    let shell: Vec<V3> = (0..=14)
                        .map(|m| {
                            let f = m as f32 / 14.;
                            let [dx, dy, _] = round(6. * (1. - 0.85 * f), turn + 11. * f, 0.);
                            at(dx, dy)
                        })
                        .collect();
                    space.line(&shell, 0.55, 1., Ink::Muted);
                }
            }
        }
    }

    /// A scale down the right of the cut face, fixed to the ground.
    fn gauge(&self, space: &mut Space) {
        const TICKS: usize = 24;
        for n in 0..TICKS {
            let y = self.risen(n as f32 / TICKS as f32);
            let long = if n.is_multiple_of(4) { 11. } else { 5. };
            let at = |x: f32| self.view.place([x, y, 0.8]);
            space.line(&[at(107. - long), at(107.)], 0.5, 1.1, Ink::Muted);
        }
    }

    /// The pocket: crystals grown in from its wall, and its light once the bit
    /// lets it out.
    pub(super) fn pocket(&self, space: &mut Space) {
        const CRYSTALS: usize = 14;
        let (middle, tall) = (self.hollow(), self.tall());
        if middle.abs() > 0.62 * self.room + tall {
            return;
        }
        let glass = Finish {
            ink: Ink::Muted,
            face: 1.1 + 0.9 * self.shine,
            edge: 0.7 + 0.4 * self.shine,
            width: 1.1,
        };
        for n in 0..CRYSTALS {
            let own = |salt| hash(n as i32, salt);
            let angle = PI + PI * (n as f32 + 0.5) / CRYSTALS as f32;
            let level = 0.82 * (2. * fract(0.618 * n as f32 + 0.2) - 1.);
            // The bit takes the ones in its way.
            let y = middle + tall * level;
            let r = 66. * (1. - level * level).sqrt();
            let [x, z, _] = round(r, angle, 0.);
            let long = mix(14., 30., own(51));
            let root = [x, y, z];
            let inward = unit(sub([0., middle + 6. * (own(53) - 0.5), 0.], root));
            let tip = add(root, inward.map(|v| v * long));
            let pose = Pose::along(self.view.place(root), self.view.place(tip));
            let wide = mix(3.2, 5.6, own(55));
            space.lathe(
                &pose,
                &[(0.8 * wide, 0.), (wide, 0.68 * long), (0.2, long)],
                5,
                glass,
            );
        }
        let twinkle = 0.85 + 0.15 * (6. * TAU * self.t).sin();
        let heart = self.view.place([0., middle, -20.]);
        // The light is not hidden by the shaft that stands in it.
        space.inside(|space| {
            let (r, a) = (46. + 40. * self.shine, 0.2 + 0.5 * self.shine);
            space.lamp(heart, r, a * twinkle, Ink::Muted);
        });
    }
}
