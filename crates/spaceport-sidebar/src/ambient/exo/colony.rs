//! Colony: a dish of living cells grows from its middle. Each cell is a column
//! standing in the ground its neighbours leave it. The queen in the middle
//! swells, her nucleus draws out along a spindle, and she divides; the older
//! half sinks back among the rest, a wave runs out through the colony, and the
//! whole field moves over until a cell at the rim is crowded off it.
//!
//! The nuclei lie on a golden-angle spiral, and in one loop every cell moves
//! out to the next one's place. So the colony that has gained a cell in the
//! middle and lost one at the rim is the colony it was, and the loop has no
//! seam. Anything a cell keeps of its own is read from its place in the spiral,
//! never from its number, for the same reason. The ground is a weighted Voronoi
//! diagram, cut one half-plane at a time by [`clip`]; the camera and the light
//! are [`space`](super::super::space)'s.

use super::super::{
    draw::{G, Ink, Part},
    space::{Cover, Finish, Pose, Space, V3, add, cross, scale, sub, unit},
    stage::{TAU, fract, hash, pulse, ramp},
    strain,
};
use core::f32::consts::PI;

/// The cells in the dish between one division and the next, and the golden
/// angle between two of them, so no two ever line up.
const CELLS: usize = 32;
const GOLDEN: f32 = 2.399_963;
/// Half the dish's width and its length, and the sides its edge is cut to.
const DISH: (f32, f32) = (92., 112.);
const EDGE: usize = 32;
/// How deep the dish is, and how far its wall stands above its floor.
const FLOOR: f32 = -15.;
const WALL: f32 = 3.;
/// The ground the queen claims over her neighbours, and what the review control
/// and her own swelling add to it.
const CLAIM: f32 = 560.;
const CLAIM_SWING: f32 = 420.;
const SWELLS: f32 = 420.;
/// How much ground is taken from a cell that is not there yet, or has gone.
const GONE: f32 = 1_300.;
/// How far out the spiral reaches in the dish, and how far the two halves of a
/// dividing queen push each other: the new one and the old.
const REACH: f32 = 0.97;
const PUSH: (f32, f32) = (0.2, 0.16);
/// When the queen starts to divide, and when the colony has settled round it.
const DIVIDES: (f32, f32) = (0.3, 0.74);
/// The share of its ground a cell stands on, and of that its flat top takes.
const STANDS: f32 = 0.93;
const TOP: f32 = 0.68;
const SPORES: usize = 40;

pub(super) fn plot(g: &mut G) {
    let colony = Colony::at(g.t, g.m, g.mood.load);
    let mut space = Space::behind(colony.covers());
    colony.dish(&mut space);
    for cell in colony.cells() {
        colony.column(&mut space, &cell);
    }
    colony.nuclei(&mut space);
    colony.spores(&mut space);
    colony.strain(&mut space);
    space.draw(g);
}

/// The colony at one instant.
struct Colony {
    t: f32,
    /// How hard the machines are working.
    load: f32,
    m: f32,
    /// The dish: its Z axis stands up out of it.
    dish: Pose,
    /// How far the division has got, and with it every cell's move outward.
    grown: f32,
    nuclei: Vec<Nucleus>,
}

/// One cell's nucleus and what is particular to the cell now.
#[derive(Clone, Copy, Debug)]
struct Nucleus {
    /// Its place in the spiral, which rises by one over the loop.
    place: f32,
    at: (f32, f32),
    /// The ground it claims beyond a plain cell's.
    claim: f32,
    /// How much of a queen it is.
    queen: f32,
    /// How much of it is there: less while it is being born or crowded out.
    alive: f32,
}

/// One cell's ground, with its nucleus.
struct Cell {
    nucleus: Nucleus,
    ground: Vec<(f32, f32)>,
}

impl Colony {
    fn at(t: f32, m: f32, load: f32) -> Self {
        let q = TAU * t;
        let dish = Pose::FRONT
            .moved([0., 5., -8.])
            .turned([0., 0., 1.], 0.09 * (q + 1.).sin())
            .turned(
                [1., 0., 0.],
                0.7 + 0.13 * q.cos() + 0.025 * load * (13. * q).sin(),
            );
        let grown = ramp(DIVIDES.0, DIVIDES.1, t);
        let mut colony = Self {
            t,
            load,
            m,
            dish,
            grown,
            nuclei: Vec::with_capacity(CELLS + 1),
        };
        // The one being born comes first, in the middle of the spiral.
        if grown > 0. {
            colony.nuclei.push(colony.nucleus(None));
        }
        for n in 0..CELLS {
            colony.nuclei.push(colony.nucleus(Some(n)));
        }
        colony
    }

    /// Cell `n` of the spiral, or the one being born in the middle of it.
    fn nucleus(&self, n: Option<usize>) -> Nucleus {
        let born = ramp(0.02, 0.4, self.grown);
        let (place, queen, alive) = match n {
            None => (0., born, born),
            Some(n) => {
                let place = n as f32 + self.grown;
                let last = if n + 1 == CELLS { self.grown } else { 0. };
                (place, ramp(1., 0.6, place), 1. - ramp(0., 0.8, last))
            }
        };
        // The spiral turns by one golden angle a loop, so each place is taken up
        // by the cell before it.
        let turn = (n.unwrap_or(0) as f32 + self.t) * GOLDEN;
        // The two halves of the queen push each other off before they settle.
        let push = (PI * self.grown).sin();
        let r = match n {
            None => -PUSH.0 * push,
            Some(0) => (place / CELLS as f32).sqrt() * REACH + PUSH.1 * push,
            Some(_) => (place / CELLS as f32).sqrt() * REACH,
        };
        let sway = 2.6 * ramp(0., 3., place);
        let q = TAU * self.t;
        let at = (
            DISH.0 * r * turn.cos() + sway * (2. * q + 9. * r).sin(),
            DISH.1 * r * turn.sin() + sway * (q + 7. * r).cos(),
        );
        let swell = SWELLS * self.swollen();
        Nucleus {
            place,
            at,
            claim: queen * (CLAIM + CLAIM_SWING * self.m + swell) - GONE * (1. - alive),
            queen,
            alive,
        }
    }

    /// How swollen the queen is: she draws herself up before she divides.
    fn swollen(&self) -> f32 {
        ramp(0.12, 0.31, self.t) * (1. - ramp(0.36, 0.52, self.t))
    }

    /// The queen's dome hides what is behind it.
    fn covers(&self) -> Vec<Cover> {
        vec![Cover::Ball {
            at: self.dish.place([0., 0., 6.]),
            r: 25.,
        }]
    }

    /// Every cell with some ground left to stand on.
    fn cells(&self) -> Vec<Cell> {
        (0..self.nuclei.len())
            .map(|index| Cell {
                nucleus: self.nuclei[index],
                ground: self.ground(index),
            })
            .filter(|cell| cell.ground.len() > 2)
            .collect()
    }

    /// The ground cell `index` holds: the dish, cut back by every other cell's
    /// claim.
    fn ground(&self, index: usize) -> Vec<(f32, f32)> {
        let own = self.nuclei[index];
        let (x, y) = own.at;
        let mut ground: Vec<(f32, f32)> = (0..EDGE).map(|n| rim(n, 1.)).collect();
        for (n, other) in self.nuclei.iter().enumerate() {
            let (u, v) = other.at;
            let normal = (u - x, v - y);
            // Two nuclei in one place have no line between them yet, and the
            // stronger holds all of it.
            let close = normal.0 * normal.0 + normal.1 * normal.1 < 1e-4;
            if n == index || (close && own.claim >= other.claim) {
                continue;
            }
            if close || ground.is_empty() {
                return Vec::new();
            }
            let offset = (u * u + v * v - x * x - y * y + own.claim - other.claim) / 2.;
            ground = clip(&ground, normal, offset);
        }
        ground
    }

    /// How tall the cell at `nucleus` stands: its own height, the queen's, and
    /// the wave that runs out from a division.
    fn height(&self, nucleus: &Nucleus) -> f32 {
        let (x, y) = nucleus.at;
        let r = (x / DISH.0).hypot(y / DISH.1);
        let hum = 2.6 * (2. * TAU * self.t - 8. * r).sin();
        let own = 5. + 11. * drawn(nucleus.place, 7) + hum;
        let royal = 27. + 11. * self.swollen();
        (own + (royal - own) * nucleus.queen + 17. * self.wave(r)) * (0.25 + 0.75 * nucleus.alive)
    }

    /// The wave at `r` of the way out to the rim: it leaves the middle as the
    /// two halves part.
    fn wave(&self, r: f32) -> f32 {
        // Under load waves run out one after another.
        let train = 0.7 * self.load * strain::beats(1.4 * r - 6. * self.t, 4);
        let gone = (self.t - 0.5) / 0.3;
        if !(0. ..1.).contains(&gone) {
            return train;
        }
        let parted = pulse((r - 1.25 * gone) / 0.17) * ramp(0., 0.12, gone) * ramp(1., 0.75, gone);
        parted.max(train)
    }

    /// The dish: its wall, the floor under the colony and the scale on its lip.
    fn dish(&self, space: &mut Space) {
        let at = |n: usize, by: f32, z: f32| {
            let (x, y) = rim(n, by);
            self.dish.place([x, y, z])
        };
        for n in 0..EDGE {
            let wall = [
                at(n, 1.05, FLOOR),
                at(n + 1, 1.05, FLOOR),
                at(n + 1, 1.05, WALL),
                at(n, 1.05, WALL),
            ];
            let out = unit(cross(sub(wall[1], wall[0]), sub(wall[3], wall[0])));
            space.face(&wall, out, 0.24, Ink::Primary);
            if space.sees(wall[0], out) {
                space.line(&wall[..2], 0.5, 1.1, Ink::Primary);
            }
            let lip = [
                at(n, 1.05, WALL),
                at(n + 1, 1.05, WALL),
                at(n + 1, 1.01, WALL),
                at(n, 1.01, WALL),
            ];
            space.sheet(&lip, 0.3, Ink::Muted);
            space.line(&lip[..2], 0.6, 1.4, Ink::Muted);
            space.part(Part::Plate, |space| {
                let long = n % 4 == 0;
                let ends = [
                    at(n, 1.09, FLOOR),
                    at(n, if long { 1.17 } else { 1.13 }, FLOOR),
                ];
                let ink = if long { Ink::Muted } else { Ink::Primary };
                space.line(&ends, if long { 0.56 } else { 0.32 }, 1., ink);
            });
        }
        let floor: Vec<V3> = (0..EDGE).map(|n| at(n, 1.05, FLOOR)).collect();
        space.face(&floor, self.dish.facing(), 0.1, Ink::Primary);
    }

    /// One cell: a column with a bevelled top, and its nucleus glowing under it.
    fn column(&self, space: &mut Space, cell: &Cell) {
        let nucleus = &cell.nucleus;
        let tall = self.height(nucleus);
        let middle = centre(&cell.ground);
        let ring = |by: f32, z: f32| -> Vec<V3> {
            let shrunk = cell.ground.iter().map(|&(x, y)| {
                let x = middle.0 + (x - middle.0) * by;
                let y = middle.1 + (y - middle.1) * by;
                self.dish.place([x, y, z])
            });
            shrunk.collect()
        };
        let (foot, shoulder) = (ring(STANDS, FLOOR), ring(STANDS, tall));
        let crown = ring(TOP * STANDS, tall + 3.5 + 7. * nucleus.queen);
        let ink = if nucleus.queen > 0.5 {
            Ink::Muted
        } else {
            Ink::Primary
        };
        let (x, y) = nucleus.at;
        let wave = self.wave((x / DISH.0).hypot(y / DISH.1));
        let lit = nucleus.queen.max(wave);
        let shown = nucleus.alive;
        let count = foot.len();
        for n in 0..count {
            let next = (n + 1) % count;
            for (low, high, a) in [(&foot, &shoulder, 0.24), (&shoulder, &crown, 0.34)] {
                let wall = [low[n], low[next], high[next], high[n]];
                let out = unit(cross(sub(wall[1], wall[0]), sub(wall[3], wall[0])));
                space.face(&wall, out, (a + 0.08 * lit) * shown, ink);
            }
            let edge = [shoulder[n], shoulder[next]];
            space.line(&edge, (0.44 + 0.16 * lit) * shown, 1.2 + 0.5 * lit, ink);
            let edge = [crown[n], crown[next]];
            space.line(&edge, (0.2 + 0.3 * lit) * shown, 0.8, ink);
        }
        space.face(&crown, self.dish.facing(), 0.26 * shown, ink);
        if nucleus.queen < 0.3 {
            let beat = 0.5 + 0.5 * (2. * TAU * (self.t + drawn(nucleus.place, 3))).sin();
            let at = self.dish.place([middle.0, middle.1, tall + 4.5]);
            let r = 3.4 + 2.6 * beat + 5. * wave;
            space.lamp(at, r, (0.36 + 0.24 * beat) * shown, Ink::Primary);
        }
    }

    /// The queen's nucleus: a cut stone above her that becomes two, with the
    /// spindle that draws them apart.
    fn nuclei(&self, space: &mut Space) {
        let royal = self.nuclei.iter().filter(|nucleus| nucleus.queen > 0.02);
        let stones: Vec<(V3, f32)> = royal
            .map(|nucleus| {
                let tall = self.height(nucleus) + 17.;
                let (x, y) = nucleus.at;
                ([x, y, tall], nucleus.queen)
            })
            .collect();
        for (n, &(at, share)) in stones.iter().enumerate() {
            let pose = self
                .dish
                .moved(at)
                .turned([0., 0., 1.], TAU * self.t)
                .turned([1., 0., 0.], 2. * TAU * self.t);
            let r = 10. * share.sqrt() * (1. + 0.2 * self.swollen());
            space.gem(
                &pose,
                r,
                Finish {
                    ink: Ink::Muted,
                    face: 0.32,
                    edge: 0.56,
                    width: 1.,
                },
            );
            space.lamp(self.dish.place(at), 1.7 * r, 0.5 * share, Ink::Muted);
            let Some(&(other, _)) = stones.get(n + 1) else {
                continue;
            };
            // The spindle holds until the older half has gone too far to reach.
            let taut = ramp(0.02, 0.2, self.grown) * (1. - ramp(0.55, 0.75, self.grown));
            const THREADS: usize = 9;
            for thread in 0..THREADS {
                let (sin, cos) = (TAU * thread as f32 / THREADS as f32 + TAU * self.t).sin_cos();
                let bow = |f: f32| {
                    let along = add(scale(at, 1. - f), scale(other, f));
                    let out = 9. * (PI * f).sin();
                    // Bowed across the way the two are parting.
                    let way = unit(sub(other, at));
                    let side = [-way[1] * cos * out, way[0] * cos * out, sin * out];
                    self.dish.place(add(along, side))
                };
                space.curve((8, 4), bow, 0.56 * taut, 1.1, Ink::Muted);
            }
        }
    }

    /// Spores that rise off the colony and are gone before they reach the top.
    fn spores(&self, space: &mut Space) {
        space.part(Part::Atmosphere, |space| {
            for n in 0..SPORES {
                let seed = |k: i32| hash(n as i32, k);
                let up = fract(seed(1) + self.t * (1. + (n % 2) as f32));
                let r = seed(2).sqrt();
                let p = TAU * seed(3) + 0.5 * up;
                let at = [
                    DISH.0 * r * p.cos(),
                    DISH.1 * r * p.sin(),
                    16. + (50. + 50. * seed(4)) * up,
                ];
                let a = 0.55 * ramp(0., 0.15, up) * ramp(1., 0.4, up);
                let ink = if n % 4 == 0 { Ink::Muted } else { Ink::Primary };
                space.dot(self.dish.place(at), 1.3 + 1.4 * seed(5), a, ink);
            }
        });
    }

    /// Driven hard, the colony boils: it throws spores up off every part of the
    /// dish, and the queen strikes at her cells.
    fn strain(&self, space: &mut Space) {
        strain::flung(space, self.t, self.load, 44, |spore, gone| {
            let p = TAU * spore.seed(1);
            let r = 0.9 * spore.seed(2).sqrt() * (1. + 0.25 * gone);
            let up = (50. + 60. * spore.seed(3)) * 4. * gone * (1. - gone);
            self.dish
                .place([DISH.0 * r * p.cos(), DISH.1 * r * p.sin(), 16. + up])
        });
        strain::arcs(space, self.t, self.load, |strike| {
            let cell = &self.nuclei[strike.pick(1, self.nuclei.len())];
            let (x, y) = cell.at;
            let top = [x, y, self.height(cell) + 5.];
            (self.dish.place([0., 0., 50.]), self.dish.place(top))
        });
    }
}

/// Corner `n` of the dish's edge, `by` of the way out to it.
fn rim(n: usize, by: f32) -> (f32, f32) {
    let (sin, cos) = (TAU * n as f32 / EDGE as f32).sin_cos();
    (by * DISH.0 * cos, by * DISH.1 * sin)
}

/// A number in 0..1 for a place in the spiral, which runs smoothly from one
/// whole place to the next as a cell moves out.
fn drawn(place: f32, k: i32) -> f32 {
    let from = place.floor();
    let (here, next) = (hash(from as i32, k), hash(from as i32 + 1, k));
    here + (next - here) * (place - from)
}

/// One half-plane cut of `poly`: the part of it where a point stands no further
/// from the cell's own nucleus, weighted, than from the other one's. A corner
/// on the boundary is kept once, and a crossing adds the point where the edge
/// meets it.
fn clip(poly: &[(f32, f32)], normal: (f32, f32), offset: f32) -> Vec<(f32, f32)> {
    let mut out = Vec::with_capacity(poly.len() + 1);
    for k in 0..poly.len() {
        let a = poly[k];
        let c = poly[(k + 1) % poly.len()];
        let here = a.0 * normal.0 + a.1 * normal.1 - offset;
        let next = c.0 * normal.0 + c.1 * normal.1 - offset;
        if here <= 0. {
            out.push(a);
        }
        if (here < 0.) != (next < 0.) && here != next {
            let t = here / (here - next);
            out.push((a.0 + (c.0 - a.0) * t, a.1 + (c.1 - a.1) * t));
        }
    }
    out
}

/// The average of a cell's corners: the middle its column narrows toward.
fn centre(outline: &[(f32, f32)]) -> (f32, f32) {
    let n = outline.len() as f32;
    let sum = outline
        .iter()
        .fold((0., 0.), |(x, y), &(a, b)| (x + a, y + b));
    (sum.0 / n, sum.1 / n)
}

#[cfg(test)]
mod tests;
