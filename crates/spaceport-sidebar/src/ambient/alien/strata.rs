//! Strata: a block of ground cut out whole, with a city on top and something
//! old at the bottom. A survey sheet crosses the block and reads it. Then the
//! layers draw apart like a drawer of trays, each sliding further than the one
//! below, and a drill goes down through all of them to the stone buried in the
//! lowest. The stone lights, and the ground closes over it again.
//!
//! Every layer's top is the next one's underside, so the block has no gaps when
//! it is shut and each tray carries the print of the one above. The review
//! control raises the gain of the relief, and the city stands on the same
//! ground. The camera and the light are [`space`](super::super::space)'s.

use super::super::strain;
use super::super::{
    draw::{G, Ink, Part},
    space::{Cover, Finish, Pose, Space, V3, add, scale, sub},
    stage::{TAU, clamp, fract, hash, pulse, ramp},
};
use core::f32::consts::PI;

/// The layers of the ground, from the top one down, and the edge each starts
/// from: how far below the middle of the block it lies at rest.
const LAYERS: usize = 5;
const EDGES: [f32; LAYERS + 1] = [-37., -24., -8., 6., 22., 40.];
/// Half the block's width and its depth, and the cells across its ground.
const WIDE: f32 = 62.;
const DEEP: f32 = 48.;
const CELLS: usize = 8;
/// How far each layer draws up from its place when the block is open, less the
/// share that keeps the whole about its middle, and how far each slides along
/// the block past the one below. The gap over the lowest is the widest: it is
/// the one with something in it.
const LIFTS: [f32; LAYERS] = [-46., -29., -12., 5., 35.];
const SLIDE: f32 = 8.;
/// The city's plots each way across the top.
const PLOTS: usize = 5;
/// Where the stone is buried, across and into the block, and its reach.
const BURIED: [f32; 2] = [-12., 20.];
const STONE: f32 = 15.;
const MOTES: usize = 34;

pub(super) fn plot(g: &mut G) {
    let ground = Ground::at(g.t, g.m, g.mood.load);
    let mut space = Space::behind(ground.covers());
    ground.frame(&mut space);
    for layer in (0..LAYERS).rev() {
        ground.layer(&mut space, layer);
    }
    ground.city(&mut space);
    ground.stone(&mut space);
    ground.drill(&mut space);
    ground.survey(&mut space);
    ground.motes(&mut space);
    ground.strain(&mut space);
    space.draw(g);
}

/// The block at one instant.
struct Ground {
    t: f32,
    /// How hard the machines are working.
    load: f32,
    q: f32,
    /// The gain of the relief, which the review control sets.
    gain: f32,
    /// How far the layers have drawn apart, and how far the drill is down.
    open: f32,
    bore: f32,
    pose: Pose,
}

impl Ground {
    /// `t` of the way through the loop, with the review control at `m` and the
    /// machines under `load`.
    fn at(t: f32, m: f32, load: f32) -> Self {
        let q = TAU * t;
        let pose = Pose::FRONT
            .moved([0., 16., 0.])
            .turned([1., 0., 0.], -0.52 + 0.06 * q.cos())
            .turned([0., 1., 0.], 0.62 + 0.24 * (q + 0.4).sin());
        Self {
            t,
            load,
            q,
            gain: 1. + 0.5 * m,
            open: ramp(0.24, 0.42, t) * (1. - ramp(0.8, 0.97, t)),
            bore: ramp(0.42, 0.55, t) * (1. - ramp(0.7, 0.79, t)),
            pose,
        }
    }

    /// Where `layer` has moved to from its place in the shut block. The lowest
    /// goes down as the others rise, so the block opens about its middle.
    fn moved(&self, layer: usize) -> V3 {
        let up = (LAYERS - 1 - layer) as f32;
        let middle = 0.5 * (LAYERS - 1) as f32;
        // Under load the layers slip on one another.
        let slip = |k: f32| 3.2 * self.load * (k * self.q + 1.9 * up).sin();
        [
            SLIDE * (up - middle) * self.open + slip(9.),
            LIFTS[layer] * self.open,
            slip(11.),
        ]
    }

    /// A point of the ground on the edge above `layer`, `x` across the block
    /// and `z` into it, carried with `with`.
    fn surface(&self, edge: usize, with: usize, x: f32, z: f32) -> V3 {
        let y = EDGES[edge] - self.gain * relief(edge, x, z);
        self.pose.place(add([x, y, z], self.moved(with)))
    }

    /// Each layer hides what is behind it.
    fn covers(&self) -> Vec<Cover> {
        (0..LAYERS)
            .map(|layer| {
                let middle = 0.5 * (EDGES[layer] + EDGES[layer + 1]);
                Cover::Panel {
                    pose: self
                        .pose
                        .moved(add([0., middle, 0.], self.moved(layer)))
                        .turned([1., 0., 0.], PI / 2.),
                    half: (0.94 * WIDE, 0.94 * DEEP),
                }
            })
            .collect()
    }

    /// How brightly the survey sheet lights the ground `x` across the block.
    fn read(&self, x: f32) -> f32 {
        self.sheet().map_or(0., |(at, a)| {
            // What it has passed stays lit for a while; what it has not is dark.
            let behind = at - x;
            a * pulse(behind / if behind > 0. { 34. } else { 7. })
        })
    }

    /// Where the survey sheet stands across the block, and how much it shows,
    /// while it is crossing.
    fn sheet(&self) -> Option<(f32, f32)> {
        let along = (self.t - 0.01) / 0.23;
        (0. ..1.).contains(&along).then(|| {
            let a = ramp(0., 0.12, along) * (1. - ramp(0.86, 1., along));
            (1.16 * WIDE * (2. * ramp(0., 1., along) - 1.), a)
        })
    }

    /// How brightly the stone burns once the drill has found it.
    fn found(&self) -> f32 {
        let drilled = ramp(0.53, 0.58, self.t) * (1. - ramp(0.78, 0.93, self.t));
        // Under load it is awake before the drill comes near it.
        drilled.max(0.7 * self.load)
    }

    /// One layer of the ground: its top, the walls on the sides that face the
    /// viewer, and the marks its own kind of ground shows in the cut.
    fn layer(&self, space: &mut Space, layer: usize) {
        // The tops below the first are shut in until the block opens.
        if layer == 0 || self.open > 0.02 {
            self.top(space, layer);
        }
        let ink = if layer.is_multiple_of(2) {
            Ink::Primary
        } else {
            Ink::Muted
        };
        let glow = if layer == LAYERS - 1 {
            self.found()
        } else {
            0.
        };
        for side in 0..4 {
            let (_, _, out) = rim(side, 0.);
            let normal = self.pose.aim(out);
            let at = |edge: usize, f: f32| {
                let (x, z, _) = rim(side, f);
                self.surface(edge, layer, x, z)
            };
            if !space.sees(at(layer, 0.5), normal) {
                continue;
            }
            for cell in 0..CELLS {
                let (f, g) = (cell as f32 / CELLS as f32, (cell + 1) as f32 / CELLS as f32);
                let wall = [
                    at(layer, f),
                    at(layer, g),
                    at(layer + 1, g),
                    at(layer + 1, f),
                ];
                let lit = self.read(rim(side, 0.5 * (f + g)).0);
                space.face(
                    &wall,
                    normal,
                    0.2 + 0.05 * (layer % 2) as f32 + 0.1 * lit,
                    ink,
                );
            }
            for (edge, a) in [(layer, 0.56), (layer + 1, 0.3)] {
                space.curve((CELLS, 2), |f| at(edge, f), a + 0.1 * glow, 1.2, ink);
            }
            space.line(&[at(layer, 0.), at(layer + 1, 0.)], 0.5, 1.1, ink);
            space.line(&[at(layer, 1.), at(layer + 1, 1.)], 0.5, 1.1, ink);
            for mark in 0..12 {
                self.vein(space, (layer, side, mark), ink);
            }
        }
    }

    /// The top of `layer`: the relief as lit ground, with a line along each row
    /// of it.
    fn top(&self, space: &mut Space, layer: usize) {
        const ROWS: usize = 6;
        let at = |i: usize, j: usize| {
            let x = WIDE * (2. * i as f32 / CELLS as f32 - 1.);
            let z = DEEP * (2. * j as f32 / ROWS as f32 - 1.);
            self.surface(layer, layer, x, z)
        };
        let ink = if layer.is_multiple_of(2) {
            Ink::Primary
        } else {
            Ink::Muted
        };
        for i in 0..CELLS {
            let x = WIDE * (2. * (i as f32 + 0.5) / CELLS as f32 - 1.);
            let lit = if layer == 0 { self.read(x) } else { 0. };
            for j in 0..ROWS {
                let cell = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
                let ink = if lit > 0.4 { Ink::Muted } else { ink };
                space.sheet(&cell, 0.2 + 0.12 * lit, ink);
            }
        }
        for j in 0..=ROWS {
            let a = if j % ROWS == 0 { 0.5 } else { 0.2 };
            let row: Vec<V3> = (0..=CELLS).map(|i| at(i, j)).collect();
            for piece in row.windows(3).step_by(2) {
                space.line(piece, a, 1., ink);
            }
        }
    }

    /// One mark in the cut face of a layer, `(layer, side, mark)`: roots in the
    /// soil, beds in the clay, pebbles, slanted slate, and cracks in the rock.
    fn vein(&self, space: &mut Space, (layer, side, mark): (usize, usize, i32), ink: Ink) {
        let seed = |k: i32| hash(mark + 40 * layer as i32, k + 7 * side as i32);
        let f = (mark as f32 + 0.2 + 0.6 * seed(1)) / 12.;
        let deep = 0.2 + 0.6 * seed(2);
        let at = |f: f32, deep: f32| {
            let (x, z, _) = rim(side, clamp(f));
            let (top, foot) = (
                self.surface(layer, layer, x, z),
                self.surface(layer + 1, layer, x, z),
            );
            add(top, scale(sub(foot, top), deep))
        };
        let a = 0.34;
        match layer {
            0 => space.line(&[at(f, 0.), at(f + 0.015, 0.3 + 0.5 * seed(3))], a, 1., ink),
            1 => space.line(&[at(f - 0.05, deep), at(f + 0.06, deep)], a, 1., ink),
            2 => space.dot(at(f, deep), 2. + 2.4 * seed(3), a, ink),
            3 => space.line(&[at(f - 0.03, 0.9), at(f + 0.03, 0.1)], a, 1., ink),
            _ => {
                let crack = [
                    at(f - 0.02, 0.1),
                    at(f + 0.02, 0.35 + 0.2 * seed(3)),
                    at(f - 0.01, 0.9),
                ];
                space.line(&crack, a, 1., ink);
            }
        }
    }

    /// The city on the top layer: a tower on every plot, as tall as the ground
    /// under it lets it be, lighting up as the survey passes.
    fn city(&self, space: &mut Space) {
        for (x, z) in plots() {
            let tall = self.gain * tower(x, z);
            let foot = add(
                [x, EDGES[0] - self.gain * relief(0, x, z), z],
                self.moved(0),
            );
            let pose = self.pose.moved(add(foot, [0., -0.5 * tall, 0.]));
            let lit = self.read(x);
            let finish = Finish {
                ink: if lit > 0.3 { Ink::Muted } else { Ink::Primary },
                face: 0.24,
                edge: 0.44 + 0.16 * lit,
                width: 0.9,
            };
            space.block(&pose, [5.4, 0.5 * tall, 4.4], finish);
            if tall > 24. {
                let tip = pose.place([0., -0.5 * tall - 5., 0.]);
                space.line(
                    &[pose.place([0., -0.5 * tall, 0.]), tip],
                    0.5,
                    0.9,
                    Ink::Primary,
                );
                let blink = 0.5 + 0.5 * (4. * self.q + x).sin();
                space.dot(tip, 2.2, 0.3 + 0.3 * blink, Ink::Muted);
            }
        }
    }

    /// The stone in the lowest layer, half out of the ground it was left in,
    /// and the rings it throws over that ground when the drill finds it.
    fn stone(&self, space: &mut Space) {
        if self.open < 0.02 {
            return;
        }
        let deepest = LAYERS - 1;
        let [x, z] = BURIED;
        let at = add(
            self.surface(deepest, deepest, x, z),
            self.pose.aim([0., -4., 0.]),
        );
        let found = self.found();
        let pose = Pose::FRONT
            .moved(at)
            .turned([0.2, 0.97, 0.], 2. * self.q)
            .turned([1., 0., 0.], 0.5);
        let finish = Finish {
            ink: Ink::Muted,
            face: 0.24 * self.open,
            edge: (0.44 + 0.16 * found) * self.open,
            width: 1.3,
        };
        space.gem(&pose, STONE, finish);
        space.lamp(
            at,
            18. + 6. * found,
            0.18 * self.open + 0.4 * found,
            Ink::Muted,
        );
        for ring in 0..3 {
            let f = fract(5. * self.t + ring as f32 / 3.);
            let over = |p: f32| {
                let r = STONE + 34. * f;
                let (sin, cos) = (TAU * p).sin_cos();
                let (x, z) = (
                    (x + r * cos).clamp(-WIDE, WIDE),
                    (z + r * sin).clamp(-DEEP, DEEP),
                );
                self.surface(deepest, deepest, x, z)
            };
            space.curve((12, 2), over, 0.55 * found * (1. - f), 1.4, Ink::Muted);
        }
    }

    /// Driven hard, the ground quakes: fire shows in the seams between the layers
    /// and is thrown up through the city.
    fn strain(&self, space: &mut Space) {
        for side in 0..4 {
            let (_, _, out) = rim(side, 0.);
            for seam in 1..LAYERS {
                let at = |f: f32| {
                    let (x, z, _) = rim(side, f);
                    self.surface(seam, seam, x, z)
                };
                if !space.sees(at(0.5), self.pose.aim(out)) {
                    continue;
                }
                for cell in 0..CELLS {
                    let ends = [cell, cell + 1].map(|n| at(n as f32 / CELLS as f32));
                    let beat = (3. * self.q + 1.3 * cell as f32 + 2.1 * (seam + side) as f32).sin();
                    let a = self.load * (0.36 + 0.24 * beat);
                    space.line(&ends, 0.3 * a, 6., Ink::Muted);
                    space.line(&ends, a, 1.9, Ink::Muted);
                }
            }
        }
        const THROWN: usize = 26;
        for n in 0..THROWN {
            let seed = |k: i32| hash(n as i32, k + 290);
            let gone = fract(3. * self.t + seed(1));
            let (x, z) = (WIDE * (1.6 * seed(2) - 0.8), DEEP * (1.6 * seed(3) - 0.8));
            let from = self.surface(0, 0, x, z);
            let at = |gone: f32| {
                let up = (60. + 70. * seed(4)) * 4. * gone * (1. - gone);
                add(from, self.pose.aim([22. * (seed(5) - 0.5) * gone, -up, 0.]))
            };
            let a = 0.6 * self.load * (1. - gone) * ramp(0., 0.06, gone);
            space.line(&[at((gone - 0.07).max(0.)), at(gone)], a, 1.7, Ink::Muted);
        }
        strain::arcs(space, self.t, self.load, |strike| {
            let post = self
                .pose
                .place([-1.2 * WIDE, -80. + 60. * strike.seed(1), -1.2 * DEEP]);
            let (x, z) = plots()
                .nth(strike.pick(2, PLOTS * PLOTS))
                .unwrap_or_default();
            let y = EDGES[0] - self.gain * (relief(0, x, z) + tower(x, z));
            (post, self.pose.place(add([x, y, z], self.moved(0))))
        });
    }

    /// The drill: a rod let down through every layer to the stone, a collar
    /// where it goes through each, and light running up it once it is there.
    fn drill(&self, space: &mut Space) {
        if self.bore <= 0.01 {
            return;
        }
        let [x, z] = BURIED;
        let over = add([x, 0., z], self.moved(LAYERS - 1));
        let (top, foot) = (-128., EDGES[LAYERS - 1] + LIFTS[LAYERS - 1] - 22.);
        let tip = top + (foot - top) * self.bore;
        let at = |y: f32| self.pose.place([over[0], y, over[2]]);
        const PIECES: usize = 12;
        for piece in 0..PIECES {
            let ends = [piece, piece + 1].map(|n| at(top + (tip - top) * n as f32 / PIECES as f32));
            space.line(&ends, 0.58, 2.6, Ink::Muted);
            space.line(&ends, 0.14, 8., Ink::Muted);
        }
        let bit = self
            .pose
            .moved([over[0], tip, over[2]])
            .turned([1., 0., 0.], PI / 2.)
            .turned([0., 0., 1.], 6. * self.q);
        let finish = Finish {
            ink: Ink::Muted,
            face: 0.24,
            edge: 0.56,
            width: 1.,
        };
        space.lathe(&bit, &[(0.5, -9.), (5., 0.), (3., 6.)], 6, finish);
        for (layer, level) in EDGES.iter().enumerate().take(LAYERS - 1) {
            let moved = self.moved(layer);
            let (x, z) = (over[0] - moved[0], over[2]);
            let y = level - self.gain * relief(layer, x, z) + moved[1];
            let through = ramp(y - 4., y + 6., tip);
            let collar = self
                .pose
                .moved([over[0], y - 1., over[2]])
                .turned([1., 0., 0.], PI / 2.);
            space.arc(
                &collar,
                (7., 0.),
                (0., TAU),
                0.58 * through,
                1.3,
                Ink::Muted,
            );
        }
        for bead in 0..4 {
            let f = fract(8. * self.t + bead as f32 / 4.);
            let a = 0.6 * self.found() * (PI * f).sin();
            space.lamp(at(tip + (top - tip) * f), 8., a, Ink::Muted);
        }
    }

    /// The survey sheet crossing the block, and the section it reads: the
    /// skyline of the ground where it cuts it.
    fn survey(&self, space: &mut Space) {
        let Some((x, a)) = self.sheet() else {
            return;
        };
        let (high, low, deep) = (-98., 50., 1.14 * DEEP);
        let at = |y: f32, z: f32| self.pose.place([x, y, z]);
        let sheet = [
            at(high, -deep),
            at(high, deep),
            at(low, deep),
            at(low, -deep),
        ];
        space.inside(|space| {
            space.sheet(&sheet, 0.2 * a, Ink::Muted);
            let [b, c, d, e] = sheet;
            space.line(&[b, c, d, e, b], 0.5 * a, 1.2, Ink::Muted);
        });
        if x.abs() < WIDE {
            let trace = |f: f32| {
                let z = DEEP * (2. * f - 1.);
                self.surface(0, 0, x, z)
            };
            space.curve((CELLS, 2), trace, 0.6 * a, 2., Ink::Muted);
            let down = |f: f32| {
                self.pose
                    .place([x, EDGES[0] + (EDGES[LAYERS] - EDGES[0]) * f, DEEP])
            };
            space.curve((LAYERS, 1), down, 0.6 * a, 1.8, Ink::Muted);
        }
    }

    /// The table the block stands over, its corners marked, and the depth rule
    /// beside it.
    fn frame(&self, space: &mut Space) {
        space.part(Part::Plate, |space| {
            let floor = 96.;
            for (reach, a) in [(1.08, 0.44), (1.2, 0.22)] {
                let (x, z) = (reach * WIDE, reach * DEEP);
                let corners = [[-x, -z], [x, -z], [x, z], [-x, z], [-x, -z]];
                for side in corners.windows(2) {
                    let ends = [side[0], side[1]].map(|[x, z]| self.pose.place([x, floor, z]));
                    space.line(&ends, a, 1., Ink::Primary);
                }
            }
            let post =
                [floor, floor - 176.].map(|y| self.pose.place([-1.2 * WIDE, y, -1.2 * DEEP]));
            space.line(&post, 0.4, 1., Ink::Primary);
            for tick in 0..=16 {
                let y = floor - 11. * tick as f32;
                let long = tick % 4 == 0;
                let from = [-1.2 * WIDE, y, -1.2 * DEEP];
                let ends = [from, add(from, [if long { 11. } else { 5. }, 0., 0.])];
                let ink = if long { Ink::Muted } else { Ink::Primary };
                space.line(
                    &ends.map(|p| self.pose.place(p)),
                    if long { 0.5 } else { 0.3 },
                    1.,
                    ink,
                );
            }
        });
    }

    /// Dust shaken from between the layers, falling only while they are apart.
    fn motes(&self, space: &mut Space) {
        space.part(Part::Atmosphere, |space| {
            for n in 0..MOTES {
                let seed = |k: i32| hash(n as i32, k + 140);
                let f = fract(seed(1) + 2. * self.t);
                let layer = n % LAYERS;
                let (x, z) = (WIDE * (2. * seed(2) - 1.), DEEP * (2. * seed(3) - 1.));
                let from = self.surface(layer + 1, layer, x, z);
                let at = add(from, self.pose.aim([0., 26. * f, 0.]));
                let still = 0.12 + 0.4 * self.open;
                let ink = if n % 3 == 0 { Ink::Muted } else { Ink::Primary };
                space.dot(at, 1.1 + 1.2 * seed(4), still * (PI * f).sin(), ink);
            }
        });
    }
}

/// How high the ground on `edge` stands over its own level, `x` across the
/// block and `z` into it. The underside of the lowest layer is flat.
fn relief(edge: usize, x: f32, z: f32) -> f32 {
    let (n, x, z) = (edge as f32, x / WIDE, z / DEEP);
    match edge {
        LAYERS => 0.,
        0 => 11. * pulse(1.2 * (x + 0.2)) * pulse(1.1 * (z - 0.1)) + 2. * (4. * x + 3. * z).sin(),
        _ => 3. * (2.6 * x + 1.7 * n).sin() + 1.8 * (3.1 * z + 2.3 * n).cos(),
    }
}

/// The middle of every plot of the city, across the block and into it.
fn plots() -> impl Iterator<Item = (f32, f32)> {
    let along = |n: usize, half: f32| half * (2. * (n as f32 + 0.5) / PLOTS as f32 - 1.);
    (0..PLOTS).flat_map(move |i| (0..PLOTS).map(move |j| (along(i, WIDE), along(j, DEEP))))
}

/// How tall the tower at `x`, `z` stands: highest in the middle of the city.
fn tower(x: f32, z: f32) -> f32 {
    let middle = pulse((x + 6.) / 34.) * pulse((z + 4.) / 28.);
    4. + 7. * hash(x as i32, z as i32) + 46. * middle
}

/// A point `f` of the way along one of the block's four sides, across it and
/// into it, with the way that side faces.
fn rim(side: usize, f: f32) -> (f32, f32, V3) {
    let along = 2. * f - 1.;
    match side {
        0 => (along * WIDE, DEEP, [0., 0., 1.]),
        1 => (WIDE, -along * DEEP, [1., 0., 0.]),
        2 => (-along * WIDE, -DEEP, [0., 0., -1.]),
        _ => (-WIDE, along * DEEP, [-1., 0., 0.]),
    }
}

#[cfg(test)]
mod tests;
