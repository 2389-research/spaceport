//! Orchard: one old fruit tree on an island of soil hung in the night, with a
//! lantern in its crown for each agent the fleet lists and its roots hanging bare
//! below.
//!
//! Once a loop a gust crosses it. The near boughs lean first and the far ones
//! after, the lanterns swing, and the tree springs back past upright and settles
//! while the petals it lost stream away and fall.

use super::super::{
    draw::{G, Ink, Part},
    space::{Finish, Pose, Space, V3, add, scale, sub},
    stage::{TAU, clamp, fract, hash},
};
use super::{
    bench::Bench,
    stand::{Lot, deck, finish, hold, lots, token},
    support::{ink, stars},
};
use spaceport_client::protocol::AgentStatus;

/// The room one tree is composed for, and the most a gap earns.
const LOT: (f32, f32) = (262., 620.);
const MOST: f32 = 4.;
/// The angle a plant sets one bough from the next by.
const GOLDEN: f32 = 2.399_963;
/// How many lanterns fill a crown.
const CROWDED: usize = 20;
const BOUGHS: usize = 8;
/// The points a bough is drawn through.
const JOINTS: usize = 6;
/// When the gust reaches the panel, and how long it takes to cross.
const GUST: (f32, f32) = (0.24, 0.34);

pub(super) fn plot(b: &Bench, g: &mut G) {
    let few = 1. + (b.x * b.y / 28_000.).min(2.);
    stars(b, g, (26. * few) as usize, -b.y, b.y);
    let lots = lots(b, LOT, MOST);
    let trees = lots.len();
    for lot in lots {
        let tree = Tree::at(g.t, b.load, &lot);
        let boughs: Vec<[V3; JOINTS]> = (0..BOUGHS).map(|n| tree.bough(n)).collect();
        let mut space = Space::behind(Vec::new());
        tree.island(&mut space);
        tree.wood(&mut space, &boughs);
        space.part(Part::Plate, |space| {
            tree.leaves(space, &boughs, lot.c.total() * trees)
        });
        tree.lanterns(&mut space, &boughs, &lot);
        tree.gale(&mut space);
        b.within(lot.at, 1.).show(g, space);
    }
}

/// The tree at one instant. It is laid out standing still and straight on, and
/// [`Tree::blown`] carries every point of it to where the wind and the slow turn
/// of the island have it.
struct Tree {
    t: f32,
    load: f32,
    root: Pose,
    /// Half the gap's height, the soil's level and the crown's middle and half
    /// size.
    high: f32,
    soil: f32,
    crown: (f32, f32),
    wide: f32,
}

impl Tree {
    fn at(t: f32, load: f32, lot: &Lot) -> Self {
        let t = fract(t + 0.3 * lot.i as f32);
        let high = lot.half.1.min(300.);
        Self {
            t,
            load,
            root: Pose::FRONT.turned([0., 1., 0.], 0.24 * (TAU * t).sin()),
            high,
            soil: 0.52 * high,
            crown: (-0.36 * high, 0.55 * high),
            wide: 88.,
        }
    }

    /// How hard the gust leans on what stands at `x`, and how far it is still
    /// swinging back after it.
    fn wind(&self, x: f32) -> (f32, f32) {
        let across = (x / self.wide + 1.) / 2.;
        let arrives = GUST.0 + GUST.1 * (0.15 + 0.7 * across);
        let since = self.t - arrives;
        let push = (-(since / 0.055).powi(2)).exp();
        let swing = if since > 0. {
            (-since * 9.).exp() * (since * TAU * 6.).sin()
        } else {
            0.
        };
        (push, swing)
    }

    /// Where a point of the still tree is now.
    fn blown(&self, p: V3) -> V3 {
        let up = clamp((self.soil - p[1]) / (1.4 * self.high));
        let (push, swing) = self.wind(p[0]);
        let idle = (TAU * self.t + 0.02 * p[1]).sin();
        let lean = up.powf(1.4) * (34. * push - 20. * swing + 2.6 * idle);
        self.root
            .place([p[0] + lean, p[1] + 0.22 * lean.abs(), p[2]])
    }

    /// The trunk's own line, `up` of the way from the soil into the crown.
    fn trunk(&self, up: f32) -> V3 {
        let (middle, half) = self.crown;
        let top = middle - 0.35 * half;
        let y = self.soil + (top - self.soil) * up;
        [
            13. * (up * 4.6 - 0.4).sin() * (0.3 + 0.7 * up),
            y,
            10. * (up * 3.4).sin() - 4.,
        ]
    }

    /// Bough `n`, from where it leaves the trunk to its tip at the crown's edge.
    fn bough(&self, n: usize) -> [V3; JOINTS] {
        let rank = n as f32 / (BOUGHS - 1) as f32;
        let from = self.trunk(0.46 + 0.52 * rank);
        let angle = 0.5 + n as f32 * 2.55;
        let (middle, half) = self.crown;
        let side = if n.is_multiple_of(2) { 1. } else { -1. };
        let climb = 0.62 - 1.45 * rank;
        let reach = (1. - (0.75 * climb).powi(2)).max(0.1).sqrt();
        let tip = [
            0.93 * self.wide * reach * side,
            middle + half * climb,
            14. * angle.cos() - 20.,
        ];
        core::array::from_fn(|k| {
            let s = k as f32 / (JOINTS - 1) as f32;
            let way = add(from, scale(sub(tip, from), s));
            // A bough climbs as it leaves the trunk and droops toward its tip.
            let arch = -0.2 * half * (s * (1. - s) * 4.) * (1. - 0.4 * rank);
            let kink = 5. * (7. * s + n as f32 * 1.9).sin() * s;
            add(way, [0.4 * kink, arch + kink, kink])
        })
    }

    /// The island: a dish of soil with its stones under it and grass on it.
    fn island(&self, space: &mut Space) {
        let at = self.root.place([0., self.soil, 0.]);
        // It hangs below the eye, so it is tipped back to show its face at a glance.
        let ground = deck(at, 0.32 - self.soil / 380., 0.24 * (TAU * self.t).sin());
        let deep = (0.24 * self.high).min(50.);
        let soil = finish(Ink::Primary, 0.4, 0.62, 1.1);
        let dish = [
            (12., -deep),
            (42., -0.72 * deep),
            (66., -0.34 * deep),
            (78., -3.),
            (80., 0.),
        ];
        space.lathe(&ground, &dish, 11, soil);
        let top: [V3; 20] = core::array::from_fn(|n| {
            let (sin, cos) = (TAU * n as f32 / 20.).sin_cos();
            ground.place([80. * cos, 80. * sin, 0.])
        });
        space.face(&top, ground.facing(), 0.6, Ink::Primary);
        space.part(Part::Plate, |space| {
            for n in 0..24 {
                let r = 74. * hash(n, 81).sqrt();
                let (sin, cos) = (TAU * hash(n, 82)).sin_cos();
                let (x, y) = (r * cos, r * sin);
                let (push, swing) = self.wind(x);
                let tall = 4. + 6. * hash(n, 83);
                let lean = 7. * push - 4. * swing + (TAU * self.t + x).sin();
                let blade = [
                    [x, y, 0.],
                    [x + 0.3 * lean, y, 0.6 * tall],
                    [x + lean, y, tall],
                ];
                let blade = blade.map(|p| ground.place(p));
                space.line(&blade, 0.42, 1., Ink::Primary);
            }
        });
    }

    /// The trunk, the boughs and the roots that hang out of the island.
    fn wood(&self, space: &mut Space, boughs: &[[V3; JOINTS]]) {
        let bark = finish(Ink::Primary, 0.62, 0.72, 1.1);
        let trunk: Vec<V3> = (0..=7)
            .map(|n| self.blown(self.trunk(n as f32 / 7.)))
            .collect();
        let girth = 0.045 * self.high.min(250.);
        space.pipe(
            &trunk,
            |s| girth * (1.05 - 0.75 * s + 0.9 * (1. - s).powi(8)),
            7,
            bark,
        );
        for bough in boughs {
            let bough = bough.map(|p| self.blown(p));
            space.pipe(&bough, |s| 0.4 * girth * (1. - 0.75 * s) + 0.5, 4, bark);
        }
        let deep = 0.95 * self.high - self.soil;
        for n in 0..6 {
            let seed = |j: i32| hash(n, j);
            let angle = TAU * (n as f32 + 0.4 * seed(84)) / 6.;
            let (from, long) = (16. + 26. * seed(85), deep * (0.62 + 0.38 * seed(86)));
            let root: Vec<V3> = (0..6)
                .map(|k| {
                    let s = k as f32 / 5.;
                    let r = from * (1. + 0.6 * s);
                    let drift = 5. * s * (TAU * self.t + 5. * s + n as f32).sin();
                    let curl = 6. * (6. * s + 3. * seed(87)).sin();
                    let at = [r * angle.cos() + curl + drift, r * 0.5 * angle.sin()];
                    let low = self.soil + 0.26 * deep + (long - 0.26 * deep) * s;
                    self.root.place([at[0], low, at[1]])
                })
                .collect();
            space.pipe(&root, |s| 2.6 * (1. - 0.85 * s) + 0.3, 4, bark);
        }
    }

    /// The leaves: sprays along the outer half of each bough, that show their
    /// undersides as the gust goes through.
    fn leaves(&self, space: &mut Space, boughs: &[[V3; JOINTS]], hung: usize) {
        // Crowns full of lanterns, in one tree or shared by a row, have less room
        // for leaves.
        let spray = if hung > CROWDED { 8 } else { 17 };
        for (n, bough) in boughs.iter().enumerate() {
            for k in 0..spray {
                let seed = |j: i32| hash((n * 31 + k) as i32, j);
                let s = (0.24 + 0.76 * k as f32 / (spray - 1) as f32) * (JOINTS - 1) as f32;
                let joint = (s as usize).min(JOINTS - 2);
                let stem = add(
                    bough[joint],
                    scale(sub(bough[joint + 1], bough[joint]), s - joint as f32),
                );
                let (sin, cos) = (TAU * seed(88)).sin_cos();
                let long = 12. + 10. * seed(89);
                let (push, swing) = self.wind(stem[0]);
                let flutter = 0.35 * (3. * TAU * self.t + TAU * seed(90)).sin();
                let roll = flutter + 1.6 * push - 0.9 * swing;
                let out = [cos, 0.8 * sin - 0.2, seed(91) - 0.5];
                let side = [-sin * roll.cos(), cos * roll.cos(), roll.sin()];
                let at = |along: f32, across: f32| {
                    let off = add(scale(out, long * along), scale(side, long * across));
                    self.blown(add(stem, off))
                };
                let blade = [at(0.12, 0.), at(0.5, 0.32), at(1.15, 0.), at(0.5, -0.32)];
                space.sheet(&blade, 0.62, Ink::Primary);
                space.line(&[at(0., 0.), blade[2]], 0.5, 0.9, Ink::Primary);
            }
        }
    }

    /// Where lantern `j` of `n` hangs in the still crown, and how large it is: a
    /// plant's own spiral, so any number of them share the crown evenly.
    fn hung(&self, j: usize, n: usize) -> (V3, f32) {
        let out = ((j as f32 + 0.5) / n as f32).sqrt();
        let (sin, cos) = (j as f32 * GOLDEN + 0.9).sin_cos();
        let (middle, half) = self.crown;
        let (wide, tall) = (0.82 * self.wide, 0.88 * half);
        let deep = if j.is_multiple_of(2) { 44. } else { 16. };
        let room = (wide * tall * 3.2 / n as f32).sqrt();
        let at = [
            wide * out * cos,
            middle + tall * out * sin,
            deep * (1. - 0.5 * out * out),
        ];
        (at, (0.38 * room).clamp(5.8, 16.))
    }

    /// The lanterns, each on a twig from the bough nearest to it.
    fn lanterns(&self, space: &mut Space, boughs: &[[V3; JOINTS]], lot: &Lot) {
        let n = lot.c.total();
        for (j, &status) in lot.c.slots().iter().enumerate() {
            let (at, r) = self.hung(j, n);
            let neck = add(at, [0., -1.5 * r, 0.]);
            let far = |p: &V3| {
                let d = sub(*p, neck);
                d[0] * d[0] + d[1] * d[1] + 0.3 * d[2] * d[2]
            };
            let near = boughs
                .iter()
                .flat_map(|bough| &bough[1..])
                .copied()
                .min_by(|a, b| far(a).total_cmp(&far(b)))
                .unwrap_or(neck);
            let (push, swing) = self.wind(at[0]);
            let swung = 0.5 * push - 0.7 * swing + 0.05 * (2. * TAU * self.t + j as f32).sin();
            let hook = self.blown(neck);
            let bend = add(scale(add(near, neck), 0.5), [0., -0.35 * r, 0.]);
            let drop = |down: f32| {
                add(
                    hook,
                    [
                        1.5 * r * down * swung.sin(),
                        1.5 * r * down * swung.cos(),
                        0.,
                    ],
                )
            };
            let twig = [self.blown(near), self.blown(bend), hook, drop(0.36)];
            space.line(&twig, 0.6, 1.3, Ink::Primary);
            self.lantern(space, drop(1.), (r, swung), status);
        }
    }

    /// One lantern: a faceted fruit in its agent's colour, with the
    /// mark on the side the viewer sees.
    fn lantern(&self, space: &mut Space, at: V3, (r, swung): (f32, f32), status: AgentStatus) {
        let hung = Pose::FRONT.moved(at).turned([0., 0., 1.], -swung);
        let upright = hung.turned([1., 0., 0.], TAU / 4. - 0.2);
        let busy = status == AgentStatus::Working;
        let beat = 0.5 + 0.5 * (2. * TAU * self.t + at[0]).sin();
        let glow = if busy { 0.2 * beat * self.load } else { 0. };
        let skin = Finish {
            face: 0.85 + glow,
            edge: 0.,
            ..finish(ink(status), 0., 0., 1.)
        };
        let fruit =
            [(0.45, -1.), (1., -0.35), (0.98, 0.35), (0.4, 1.)].map(|(x, z)| (x * r, z * r));
        // A small one is turned with two bands rather than three.
        let (bands, sides) = if r > 11.5 { (0..4, 7) } else { (0..3, 5) };
        space.lathe(&upright, &fruit[bands], sides, skin);
        let outline: [V3; 9] = core::array::from_fn(|n| {
            let (sin, cos) = (TAU * n as f32 / 8.).sin_cos();
            hung.place([1.02 * r * cos, 1.02 * r * sin, 0.])
        });
        space.line(&outline, 0.6, 1.2, Ink::Primary);
        token(space, &hung.moved([0., 0., r]), 0.55 * r, status, 1.);
        if busy {
            let (sin, cos) = (TAU * (2. * self.t) + at[1]).sin_cos();
            let fly = hung.place([1.5 * r * cos, 0.7 * r * sin, 1.5 * r * sin]);
            space.dot(fly, 2.4, 0.3 + 0.3 * self.load, Ink::Muted);
        }
    }

    /// The gust itself, seen by what it carries: long streaks at its front, and
    /// the petals it takes off the crown.
    fn gale(&self, space: &mut Space) {
        let front = (self.t - GUST.0) / GUST.1;
        let blows = hold(self.t, (GUST.0 - 0.06, GUST.0 + 0.06), (0.54, 0.66));
        let (middle, half) = self.crown;
        if blows > 0. {
            for n in 0..6 {
                let y = middle + half * (0.36 * n as f32 - 0.95);
                let lag = 0.24 * hash(n, 92);
                let z = 60. * (hash(n, 93) - 0.4);
                let at = |s: f32| {
                    let x = self.wide * (3.2 * (front - lag) - 2.4 + 1.1 * s);
                    [x, y + 6. * (0.035 * x + n as f32).sin(), z]
                };
                space.curve((12, 3), at, 0.46 * blows, 1.3, Ink::Muted);
            }
        }
        for n in 0..42 {
            let seed = |j: i32| hash(n, j);
            let (sin, cos) = (TAU * seed(94)).sin_cos();
            let out = seed(95).sqrt();
            let from = [
                self.wide * out * cos,
                middle + half * out * sin,
                50. * (seed(96) - 0.4),
            ];
            let across = (from[0] / self.wide + 1.) / 2.;
            let leaves = GUST.0 + GUST.1 * (0.15 + 0.7 * across) + 0.05 * seed(97);
            let gone = (self.t - leaves) / (0.26 + 0.12 * seed(98));
            if !(0. ..1.).contains(&gone) {
                continue;
            }
            let drift = 96. * (1. - (1. - gone).powi(2)) + 14. * (9. * gone + 6. * seed(99)).sin();
            let fall = (30. + 0.55 * self.high) * gone * gone - 14. * gone;
            let at = add(from, [drift, fall, 24. * gone]);
            let turn = Pose::FRONT
                .moved(self.root.place(at))
                .turned([0., 0., 1.], 9. * gone + TAU * seed(100))
                .turned([1., 0., 0.], 13. * gone);
            let petal = [[-3.4, 0., 0.], [0., -2., 0.], [3.4, 0., 0.], [0., 2., 0.]];
            let a = hold(gone, (0., 0.08), (0.7, 1.));
            space.sheet(&petal.map(|p| turn.place(p)), 2.4 * a, Ink::Muted);
        }
    }
}

#[cfg(test)]
mod tests;
