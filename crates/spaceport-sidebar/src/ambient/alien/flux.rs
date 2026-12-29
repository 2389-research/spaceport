//! Flux Stack: a reactor that assembles itself, burns and flies apart. Six
//! heavy decks hang in the air round a suspended core, turning against each
//! other. They drop together from the middle out, each landing with a shower of
//! sparks, and as the last two land the breaks in all six line up into one
//! window. Through it the core is seen to burn. The stack then blows its heat
//! out of both ends and springs open.
//!
//! A deck makes whole turns between flying apart and landing, so every break
//! comes round to the window and the loop has no seam. The camera and the light
//! are [`space`](super::super::space)'s.

use super::super::strain;
use super::super::{
    draw::{G, Ink, Part},
    space::{Cover, Finish, Pose, Sector, Space, V3, add, round},
    stage::{TAU, clamp, fract, hash, pulse, ramp},
};
use core::f32::consts::PI;

/// The decks, the lowest first, and the radius and whole turns of each.
const DECKS: usize = 6;
const RADII: [f32; DECKS] = [58., 70., 77., 77., 70., 58.];
const TURNS: [f32; DECKS] = [1., -1., 1., -1., 1., -1.];
/// Half a deck's height, how thick its wall is, and the blocks round it. The
/// first two places are left open: the window.
const HALF_HEIGHT: f32 = 6.6;
const WALL: f32 = 17.;
const BLOCKS: usize = 9;
const WINDOW: usize = 2;
/// The way the window faces, round the stack.
const FRONT: f32 = PI / 2.;
/// How far apart two decks stand when they are shut, and how much further when
/// they are open.
const SHUT: f32 = 14.4;
const OPEN: f32 = 24.;
/// When each gap shuts and when it opens, from the middle one outward.
const LANDS: [f32; 3] = [0.24, 0.33, 0.42];
const PARTS: [f32; 3] = [0.79, 0.76, 0.73];
/// How long a gap takes to shut and to open.
const FALLING: f32 = 0.13;
const SPRINGING: f32 = 0.2;
/// When the core lights, and when the stack blows.
const LIGHTS: f32 = 0.45;
const BLOWS: f32 = 0.7;

/// The core's radius, the ring its rods stand in, and the rods.
const CORE: f32 = 23.;
const ROD_RING: f32 = 37.;
const RODS: usize = 7;
/// The rails outside the stack: their ring, how far they reach past the end
/// decks, and how many.
const RAIL_RING: f32 = 89.;
const RAIL_REACH: f32 = 20.;
const RAILS: usize = 5;
const SPARKS: usize = 14;
const EMBERS: usize = 28;

pub(super) fn plot(g: &mut G) {
    let stack = Stack::at(g.t, g.m, g.mood.load);
    let mut space = Space::behind(stack.covers());
    stack.rails(&mut space);
    stack.decks(&mut space);
    stack.caps(&mut space);
    stack.within(&mut space);
    stack.landings(&mut space);
    stack.blast(&mut space);
    stack.embers(&mut space);
    stack.strain(&mut space);
    space.draw(g);
}

/// The reactor at one instant.
struct Stack {
    t: f32,
    /// How hard the machines are working.
    load: f32,
    q: f32,
    /// The stack's frame, its Z axis up the stack.
    frame: Pose,
    /// How high each deck stands, and how far it has turned.
    heights: [f32; DECKS],
    turns: [f32; DECKS],
    /// How far open the window is, and how hard the core burns.
    window: f32,
    burn: f32,
}

impl Stack {
    /// `t` of the way through the loop, with the review control at `m` and the
    /// machines under `load`.
    fn at(t: f32, m: f32, load: f32) -> Self {
        let q = TAU * t;
        // Shut, the stack is half as tall, so it comes forward to fill the room.
        let open = apart(t, 1);
        let frame = Pose::FRONT
            .moved([0., 4., 44. - 62. * open])
            .turned([0., 0., 1.], 0.06 * (q + 0.4).sin())
            .turned([1., 0., 0.], 1.02 + 0.09 * (q + 2.6).cos());
        let gaps: [f32; 3] = core::array::from_fn(|gap| {
            SHUT + (OPEN + 5. * m) * apart(t, gap) * if gap == 0 { 1.3 } else { 1. }
        });
        // The middle gap parts the two inner decks evenly, and each one further
        // out stands on the gaps inside it.
        let up = [
            gaps[0] / 2.,
            gaps[0] / 2. + gaps[1],
            gaps[0] / 2. + gaps[1] + gaps[2],
        ];
        let lit = ramp(LIGHTS, LIGHTS + 0.05, t) * (1. - ramp(BLOWS, BLOWS + 0.12, t));
        let beat = 0.5 - 0.5 * (TAU * (t - LIGHTS) / 0.0625).cos();
        let rest = [-up[2], -up[1], -up[0], up[0], up[1], up[2]];
        // Under load it burns through the whole loop, and the decks rattle on it.
        let forced = 0.8 * load * (0.8 + 0.2 * (8. * q).cos());
        Self {
            t,
            load,
            q,
            frame,
            heights: core::array::from_fn(|deck| {
                rest[deck] + 1.8 * load * (11. * q + 2.1 * deck as f32).sin()
            }),
            turns: core::array::from_fn(|deck| TAU * TURNS[deck] * spun(t, rank(deck))),
            window: ramp(LANDS[2] - 0.05, LANDS[2], t) * (1. - ramp(PARTS[2], PARTS[2] + 0.06, t)),
            burn: (lit * (0.72 + 0.28 * beat)).max(forced),
        }
    }

    /// The pose of deck `deck`, turned as far as it has turned.
    fn deck(&self, deck: usize) -> Pose {
        self.frame
            .moved([0., 0., self.heights[deck]])
            .turned([0., 0., 1.], self.turns[deck])
    }

    /// Each deck hides what it stands over, and the core what is behind it.
    fn covers(&self) -> Vec<Cover> {
        let mut covers: Vec<Cover> = (0..DECKS)
            .map(|deck| Cover::Ring {
                pose: self.deck(deck),
                inner: RADII[deck] - WALL,
                outer: RADII[deck],
            })
            .collect();
        covers.push(Cover::Ball {
            at: self.frame.place([0.; 3]),
            r: CORE,
        });
        covers
    }

    /// The rails the decks ride: posts round the stack, with a scale on each,
    /// and the ring that joins them at each end.
    fn rails(&self, space: &mut Space) {
        space.part(Part::Plate, |space| {
            let reach = self.heights[DECKS - 1] + RAIL_REACH;
            for end in [-reach, reach] {
                space.arc(
                    &self.frame,
                    (RAIL_RING, end),
                    (0., TAU),
                    0.4,
                    1.,
                    Ink::Primary,
                );
                for tick in 0..36 {
                    let p = TAU * tick as f32 / 36.;
                    let long = tick % 9 == 0;
                    let ends = [RAIL_RING - 6., RAIL_RING + if long { 5. } else { 0. }]
                        .map(|r| self.frame.place(round(r, p, end)));
                    let ink = if long { Ink::Muted } else { Ink::Primary };
                    space.line(&ends, if long { 0.5 } else { 0.24 }, 0.9, ink);
                }
            }
            for rail in 0..RAILS {
                // None stands before the window.
                let p = FRONT + TAU * (rail as f32 + 0.5) / RAILS as f32;
                let at = |f: f32| self.frame.place(round(RAIL_RING, p, reach * (2. * f - 1.)));
                space.curve((8, 1), at, 0.3, 1.4, Ink::Primary);
                for (&z, &rim) in self.heights.iter().zip(&RADII) {
                    let arm = [rim, RAIL_RING].map(|r| self.frame.place(round(r, p, z)));
                    space.line(&arm, 0.26, 1.2, Ink::Primary);
                    space.dot(arm[1], 3.4, 0.55, Ink::Muted);
                }
            }
        });
    }

    /// The six decks: blocks bent round the stack, one of them keyed in the
    /// second ink, with cooling slots down their outer walls.
    fn decks(&self, space: &mut Space) {
        for (deck, &r) in RADII.iter().enumerate() {
            let pose = self.deck(deck);
            let step = TAU / BLOCKS as f32;
            for block in WINDOW..BLOCKS {
                let start = FRONT + (block as f32 - 0.5 * WINDOW as f32) * step + 0.025;
                let span = step - 0.05;
                let keyed = block == WINDOW + deck;
                let ink = if keyed { Ink::Muted } else { Ink::Primary };
                space.sector(
                    &pose,
                    &Sector {
                        inner: r - WALL,
                        outer: r,
                        z: (-HALF_HEIGHT, HALF_HEIGHT),
                        start,
                        span,
                    },
                    Finish {
                        ink,
                        face: 0.24,
                        edge: 0.56,
                        width: 1.2,
                    },
                );
                self.slots(space, &pose, (r, start, span), ink);
            }
            // The core's light runs round the inside of every deck.
            if self.burn > 0. {
                let level = (r - WALL - 1., 0.);
                let a = 0.5 * self.burn;
                space.arc(&pose, level, (0., TAU), a, 2., Ink::Muted);
            }
        }
    }

    /// The outer wall of one block: its lower edge and the slots cut in it, and
    /// a stud on its top.
    fn slots(&self, space: &mut Space, pose: &Pose, (r, start, span): (f32, f32, f32), ink: Ink) {
        const SLOTS: usize = 4;
        let out = |p: f32| pose.aim(round(1., p, 0.));
        for slot in 0..SLOTS {
            let p = start + span * (slot as f32 + 0.5) / SLOTS as f32;
            let ends = [-0.6, 0.6].map(|z| pose.place(round(r + 0.3, p, z * HALF_HEIGHT)));
            if space.sees(ends[0], out(p)) {
                space.line(&ends, 0.34, 1.3, ink);
            }
            let edge = [-0.5, 0.5].map(|half| {
                let p = p + half * span / SLOTS as f32;
                pose.place(round(r, p, -HALF_HEIGHT))
            });
            if space.sees(edge[0], out(p)) {
                space.line(&edge, 0.44, 1., ink);
            }
        }
        let mid = start + span / 2.;
        let stud = pose.place(round(r - WALL / 2., mid, HALF_HEIGHT + 0.3));
        space.dot(stud, 2.6, 0.5, Ink::Muted);
        let rule = [r - WALL + 3., r - 3.];
        for side in [-0.32, 0.32] {
            let ends = rule.map(|r| pose.place(round(r, mid + side * span, HALF_HEIGHT + 0.3)));
            space.line(&ends, 0.26, 0.9, ink);
        }
    }

    /// The two caps over the ends of the stack, each a nozzle that rides the
    /// outermost deck.
    fn caps(&self, space: &mut Space) {
        for (side, deck) in [(-1., 0), (1., DECKS - 1)] {
            let lift = 9. + 15. * apart(self.t, 2);
            let base = self.heights[deck] + side * (HALF_HEIGHT + lift);
            let profile = [
                (45., base),
                (40., base + side * 6.),
                (20., base + side * 12.),
                (24., base + side * 21.),
            ];
            let finish = Finish {
                ink: Ink::Primary,
                face: 0.22,
                edge: 0.46,
                width: 1.1,
            };
            space.lathe(&self.frame, &profile, 14, finish);
        }
    }

    /// What the stack holds. The covers are whole rings, with no window in them,
    /// so once the window starts to open it is drawn past them, from about as
    /// dim as one cover leaves it up to all of its light.
    fn within(&self, space: &mut Space) {
        if self.window <= 0. {
            self.rods(space, 1.);
            self.core(space, 1.);
            return;
        }
        let share = 0.26 + 0.74 * self.window;
        space.inside(|space| {
            self.rods(space, share);
            self.core(space, share);
            self.shine(space);
        });
    }

    /// The light that pours out of the window while the core burns: a fan to
    /// each deck, fainter as it widens, with sparks running down it.
    fn shine(&self, space: &mut Space) {
        const BANDS: usize = 5;
        const CUTS: usize = 6;
        const RAYS: usize = 5;
        const REACH: f32 = 84.;
        for (&z, &rim) in self.heights.iter().zip(&RADII) {
            let at =
                |r: f32, side: f32| self.frame.place(round(r, FRONT + 0.62 * side, z * r / rim));
            for band in 0..BANDS {
                let r = |n: usize| CORE + REACH * n as f32 / BANDS as f32;
                let arc = |r: f32, back: bool| {
                    (0..=CUTS).map(move |n| {
                        let n = if back { CUTS - n } else { n };
                        (r, 2. * n as f32 / CUTS as f32 - 1.)
                    })
                };
                let piece: Vec<V3> = arc(r(band), false)
                    .chain(arc(r(band + 1), true))
                    .map(|(r, side)| at(r, side))
                    .collect();
                let left = 1. - band as f32 / BANDS as f32;
                space.sheet(&piece, 0.17 * self.burn * left * left, Ink::Muted);
            }
            for ray in 0..RAYS {
                let side = 2. * ray as f32 / (RAYS - 1) as f32 - 1.;
                let f = fract(5. * self.t + hash(ray as i32, rim as i32));
                let from = CORE + (REACH - 14.) * f;
                let a = 0.55 * self.burn * (PI * f).sin();
                let spark = [at(from, side), at(from + 14., side)];
                space.line(&spark, a, 1.3, Ink::Muted);
            }
        }
    }

    /// The fuel rods round the core, at `share` of their light, with the fuel
    /// running in along them from both ends.
    fn rods(&self, space: &mut Space, share: f32) {
        let reach = self.heights[DECKS - 1] + 8.;
        for rod in 0..RODS {
            let p = TAU * rod as f32 / RODS as f32 + self.q;
            // The rods bow in toward the core as they pass it.
            let at = |z: f32| {
                let bow = 7. * pulse(z / 26.);
                self.frame.place(round(ROD_RING - bow, p, z))
            };
            let points: [V3; 7] = core::array::from_fn(|n| at(reach * (n as f32 / 3. - 1.)));
            let finish = Finish {
                ink: Ink::Primary,
                face: 0.2 * share,
                edge: (0.3 + 0.2 * self.burn) * share,
                width: 0.9,
            };
            space.pipe(&points, |_| 2.2, 4, finish);
            for pellet in 0..3 {
                let f = fract(4. * self.t + pellet as f32 / 3. + 0.29 * rod as f32);
                for side in [-1., 1.] {
                    let a = 0.6 * share * (PI * f).sin();
                    space.dot(at(side * reach * (1. - f)), 3., a, Ink::Muted);
                }
            }
        }
    }

    /// The suspended core, at `share` of its light: a ball in three hoops of its
    /// own, with a hotter one inside it as it burns.
    fn core(&self, space: &mut Space, share: f32) {
        let ball = self
            .frame
            .turned([0., 0., 1.], -2. * self.q)
            .turned([1., 0., 0.], 0.4);
        for (size, heat) in [(1., 1.), (0.72, self.burn), (0.46, self.burn)] {
            let finish = Finish {
                ink: Ink::Muted,
                face: 0.24 * heat * share,
                edge: if size == 1. { 0.34 * share } else { 0. },
                width: 0.9,
            };
            let r = CORE * size * (0.86 + 0.14 * self.burn);
            space.ball(&ball, r, 10, finish);
        }
        let heart = add(self.frame.place([0.; 3]), [0., 0., CORE + 2.]);
        let lit = (0.3 + 0.3 * self.burn) * share;
        space.lamp(heart, 15., lit, Ink::Muted);
        for (r, a) in [(1.35, 0.13), (1.9, 0.08), (2.6, 0.05)] {
            let halo: [V3; 28] =
                core::array::from_fn(|n| add(heart, round(r * CORE, TAU * n as f32 / 28., -4.)));
            space.face(&halo, [0., 0., 1.], a * self.burn * share, Ink::Muted);
        }
        for (n, axis) in [[1., 0., 0.], [0., 1., 0.], [0.7, 0.7, 0.]]
            .into_iter()
            .enumerate()
        {
            let hoop = self.frame.turned(axis, (n as f32 + 1.) * self.q + 0.9);
            let start = 3. * self.q + n as f32;
            let a = 0.55 * share;
            space.arc(&hoop, (29., 0.), (start, 4.4), a, 1.3, Ink::Primary);
        }
        // Rings of light climb and fall along the axis while it burns.
        for ring in 0..4 {
            let f = fract(6. * self.t + ring as f32 / 4.);
            for side in [-1., 1.] {
                let level = (10. + 9. * f, side * (CORE + 34. * f));
                let a = 0.55 * self.burn * share * (1. - f);
                space.arc(&self.frame, level, (0., TAU), a, 1.6, Ink::Muted);
            }
        }
    }

    /// The sparks two decks throw as they meet, and the ring of the blow.
    fn landings(&self, space: &mut Space) {
        for (gap, &lands) in LANDS.iter().enumerate() {
            let gone = (self.t - lands) / 0.085;
            if !(0. ..1.).contains(&gone) {
                continue;
            }
            let left = 1. - gone;
            // The middle gap has one seam, and each of the others two.
            let seams: &[(usize, usize)] = match gap {
                0 => &[(2, 3)],
                1 => &[(1, 2), (3, 4)],
                _ => &[(0, 1), (4, 5)],
            };
            for &(low, high) in seams {
                let z = 0.5 * (self.heights[low] + self.heights[high]);
                let r = RADII[low].max(RADII[high]);
                let level = (r + 26. * gone, z);
                space.arc(&self.frame, level, (0., TAU), 0.6 * left, 1.8, Ink::Muted);
                for n in 0..SPARKS {
                    let seed = |k: i32| hash(n as i32 + 20 * low as i32, k);
                    let p = TAU * (n as f32 + seed(1)) / SPARKS as f32;
                    let at = |gone: f32| {
                        let fall = -30. * gone * gone + 14. * gone * (seed(3) - 0.3);
                        let far = r + (16. + 26. * seed(2)) * gone;
                        self.frame.place(round(far, p, z + fall))
                    };
                    let trail = [at((gone - 0.22).max(0.)), at(gone)];
                    space.line(&trail, 0.6 * left, 1.2, Ink::Muted);
                }
            }
        }
    }

    /// The heat blown out of both ends as the stack lets go: rings that widen
    /// as they leave and streaks between them.
    fn blast(&self, space: &mut Space) {
        for (side, deck) in [(-1., 0), (1., DECKS - 1)] {
            let mouth = self.heights[deck] + side * 30.;
            for ring in 0..5 {
                let gone = (self.t - BLOWS - 0.018 * ring as f32) / 0.17;
                if !(0. ..1.).contains(&gone) {
                    continue;
                }
                let out = 1. - (1. - gone).powi(2);
                let level = (16. + 40. * out, mouth + side * 74. * out);
                let ink = if ring % 2 == 0 {
                    Ink::Muted
                } else {
                    Ink::Primary
                };
                let a = 0.6 * (1. - gone);
                space.arc(&self.frame, level, (0., TAU), a, 2.4 - 1.4 * gone, ink);
            }
            let blown = ramp(BLOWS, BLOWS + 0.015, self.t) * (1. - ramp(BLOWS, 0.86, self.t));
            if blown <= 0. {
                continue;
            }
            for streak in 0..12 {
                let p = TAU * streak as f32 / 12. + self.q;
                let at = |f: f32| {
                    let r = 12. + 26. * f;
                    self.frame.place(round(r, p, mouth + side * 82. * f))
                };
                for (from, to, share) in [(0., 0.3, 1.), (0.3, 0.62, 0.6), (0.62, 1., 0.25)] {
                    let a = 0.5 * blown * share;
                    space.line(&[at(from), at(to)], a, 1.6, Ink::Muted);
                }
            }
            let throat = self.frame.place([0., 0., mouth]);
            space.lamp(throat, 24., 0.55 * blown, Ink::Muted);
        }
    }

    /// Driven hard, the stack vents from both ends and arcs from its decks to the
    /// rails.
    fn strain(&self, space: &mut Space) {
        const JETS: usize = 14;
        for (side, deck) in [(-1., 0), (1., DECKS - 1)] {
            let mouth = self.heights[deck] + side * 30.;
            for jet in 0..JETS {
                let seed = |k: i32| hash(jet as i32 + 40 * deck as i32, k + 210);
                let p = TAU * (jet as f32 + seed(1)) / JETS as f32;
                let f = fract(6. * self.t + seed(2));
                let at = |f: f32| {
                    let r = 9. + 34. * f * (0.5 + seed(3));
                    self.frame.place(round(r, p, mouth + side * 66. * f))
                };
                let a = 0.6 * self.load * (1. - f) * ramp(0., 0.1, f);
                space.line(&[at((f - 0.16).max(0.)), at(f)], a, 2., Ink::Muted);
            }
            let throat = self.frame.place([0., 0., mouth]);
            space.lamp(throat, 20., 0.5 * self.load, Ink::Muted);
        }
        strain::arcs(space, self.t, self.load, |strike| {
            let deck = strike.pick(1, DECKS);
            let p = FRONT + TAU * (strike.pick(2, RAILS) as f32 + 0.5) / RAILS as f32;
            let z = self.heights[deck];
            let to = z + 40. * (strike.seed(3) - 0.5);
            let at = |r: f32, z: f32| self.frame.place(round(r, p, z));
            (at(RADII[deck], z), at(RAIL_RING, to))
        });
    }

    /// Embers drifting up round the stack.
    fn embers(&self, space: &mut Space) {
        space.part(Part::Atmosphere, |space| {
            for n in 0..EMBERS {
                let seed = |k: i32| hash(n as i32, k + 30);
                let turns = if n % 3 == 0 { 2. } else { 1. };
                let up = fract(seed(1) + turns * self.t);
                let r = 30. + 72. * seed(2);
                let at = |back: f32| {
                    let p = TAU * seed(3) + self.q - 4. * back;
                    self.frame.place(round(r, p, 300. * (up - back) - 150.))
                };
                let a = (PI * up).sin() * (0.26 + 0.3 * seed(4));
                let ink = if n % 3 == 0 { Ink::Muted } else { Ink::Primary };
                space.line(&[at(0.022), at(0.)], 0.5 * a, 0.8, ink);
                space.dot(at(0.), 1.2 + 1.2 * seed(5), a, ink);
            }
        });
    }
}

/// How far out from the middle deck `deck` is, which is the gap it closes.
fn rank(deck: usize) -> usize {
    if deck < DECKS / 2 {
        DECKS / 2 - 1 - deck
    } else {
        deck - DECKS / 2
    }
}

/// How far gap `gap` stands open, `t` of the way through the loop: it falls
/// shut faster and faster and stops dead, and springs past open as it parts.
fn apart(t: f32, gap: usize) -> f32 {
    let falls = clamp((t - LANDS[gap] + FALLING) / FALLING);
    let shut = 1. - falls * falls * falls;
    let gone = clamp((t - PARTS[gap]) / SPRINGING);
    let sprung = 1. - (1. - gone).powi(3) * (1. + 0.2 * (3. * PI * gone).sin());
    let settled = sprung + 0.11 * (2. * PI * gone).sin().min(0.).abs() * (1. - gone);
    if t < PARTS[gap] { shut } else { settled }
}

/// How much of its turn the deck at `rank` has made: all of it by the time it
/// lands, and none until its gap parts.
fn spun(t: f32, rank: usize) -> f32 {
    let took = LANDS[rank] + 1. - PARTS[rank];
    ramp(0., 1., clamp(fract(t - PARTS[rank]) / took))
}

#[cfg(test)]
mod tests;
