//! Snowpack: a mountain cut out of the range like a slice of cake, its winters
//! showing as layers down the two cut faces.
//!
//! Wind loads the slope until a crack runs across it. The slab lets go, breaks
//! into blocks that slide down the mountain and off its cut edge, and powder
//! boils up after them. Snow then falls until the slope is loaded again, so the
//! loop closes on the slab it began with. A plow works its way across below the
//! summit, waits while the slope runs, and comes back to clear it.
//!
//! A stake stands along the cut edges for each counted agent, its mark at the
//! top. The harder the fleet works, the more the wind carries.

use super::{
    depth::{badge, fitted, glow, mix},
    support::{Bay, bays},
};
use crate::ambient::{
    bench::{Bench, show},
    draw::{G, Ink, Part},
    space::{Cover, Finish, Pose, Space, V3, add, cross, dot, scale, sub, unit},
    stage::{TAU, clamp, fract, hash, ramp},
};
use core::f32::consts::PI;

/// Half the slice's footprint, and how deep its cut faces run below its edge.
const WIDE: f32 = 74.;
const DEEP: f32 = 56.;
/// The summit, as shares of the footprint from its middle.
const SUMMIT: (f32, f32) = (-0.55, -0.6);
/// The cells the slope is cut into each way, and the layers down a cut face.
const CELLS: usize = 15;
const LAYERS: usize = 6;
/// The slab: how far down from the summit it starts and ends, and how far it
/// spreads either side of the fall line, in radians.
const SLAB: (f32, f32) = (0.46, 1.16);
const SPREAD: f32 = 0.56;
const BLOCKS: (usize, usize) = (6, 3);
/// The slab's thickness when it is fully loaded.
const LOAD: f32 = 9.;
/// When the crack starts, when the slab lets go, when the last of it is gone and
/// when the snow has built it up again.
const CRACK: f32 = 0.34;
const RELEASE: f32 = 0.42;
const CLEAR: f32 = 0.66;
const LOADED: f32 = 0.97;
const FLAKES: usize = 70;
/// The slices the longest gap holds: each is a lot of mountain to draw.
const RANGE: usize = 2;

pub(super) fn plot(g: &mut G, bench: Bench) {
    for bay in bays(bench, 330., RANGE) {
        let size = fitted(bench, &bay, (216., 280.));
        let vertical = bench.down() >= bench.across();
        let room = if vertical {
            bay.step
        } else {
            2. * bench.down()
        } / size;
        // Each bay is a winter of its own, a while behind the last.
        let t = fract(g.t + 0.37 * bay.i as f32);
        let slice = Slice::at(t, bench.load() as f32, room as f32);
        slice.draw(g, bench.inset((bay.x, bay.y), size), bay);
    }
}

/// The slice of mountain at one instant.
struct Slice {
    t: f32,
    load: f32,
    /// How high the summit stands over the edge, which a taller bay raises.
    relief: f32,
    pose: Pose,
    /// The stage's height of the edge's own level.
    foot: f32,
    room: f32,
}

impl Slice {
    fn at(t: f32, load: f32, room: f32) -> Self {
        let q = TAU * t;
        let relief = (0.72 * room - 64.).clamp(96., 270.);
        Self {
            t,
            load,
            relief,
            pose: Pose::FRONT
                .turned([1., 0., 0.], -0.52 - 0.05 * (q + 1.).sin())
                .turned([0., 1., 0.], -0.74 + 0.17 * q.sin()),
            foot: 0.46 * relief - 32.,
            room,
        }
    }

    /// How deep the snow of the slab lies now, from 0 where it has run.
    fn depth(&self) -> f32 {
        if self.t < RELEASE {
            LOAD
        } else {
            LOAD * ramp(CLEAR, LOADED, self.t)
        }
    }

    /// The height of the slope over the edge at a point of the footprint.
    fn rise(&self, u: f32, v: f32) -> f32 {
        let (du, dv) = (u - SUMMIT.0, v - SUMMIT.1);
        let away = du.hypot(dv);
        let round = dv.atan2(du);
        // Ribs run down from the summit, deepest half way.
        let rib = 0.075 * (5. * round + 0.6).cos() + 0.04 * (9. * round).sin();
        let peak = (1. - clamp(away / 1.95)).powf(1.5);
        let roll = 2.5 * (5. * u + 1.).sin() * (4. * v).cos();
        self.relief * (peak + rib * ramp(0.05, 0.5, away) * peak.sqrt()) + roll
    }

    /// The solid's own point over a place of the footprint, `over` the slope.
    fn ground(&self, (u, v): (f32, f32), over: f32) -> V3 {
        [WIDE * u, self.foot - self.rise(u, v) - over, WIDE * v]
    }

    /// A place on the slope `away` from the summit, `turn` off the fall line.
    fn below(away: f32, turn: f32) -> (f32, f32) {
        let angle = 0.25 * PI + turn;
        (SUMMIT.0 + away * angle.cos(), SUMMIT.1 + away * angle.sin())
    }

    /// Where a point of the slab stands once it has run `gone` down the slope:
    /// on the snow until the cut edge, and falling past it.
    fn run(&self, away: f32, turn: f32, gone: f32, over: f32) -> V3 {
        let (u, v) = Self::below(away + gone, turn);
        let past = (u.max(v) - 1.).max(0.);
        let edge = self.ground((u.clamp(-1., 1.), v.clamp(-1., 1.)), over);
        let fallen = 210. * past * past + 30. * past;
        [WIDE * u, edge[1] + fallen, WIDE * v]
    }

    /// The way a piece of the slope faces: up and out of the mountain, whichever
    /// way round its corners run.
    fn normal(&self, quad: &[V3; 4]) -> V3 {
        let across = unit(cross(sub(quad[2], quad[0]), sub(quad[3], quad[1])));
        if dot(across, self.pose.aim([0., -1., 0.])) < 0. {
            scale(across, -1.)
        } else {
            across
        }
    }

    /// How far block `(i, j)` has slid. The lowest go first and each has its own
    /// start, so the slab opens as it runs.
    fn slid(&self, i: usize, j: usize) -> f32 {
        let wait = 0.018 * (BLOCKS.1 - 1 - j) as f32 + 0.022 * hash(i as i32, j as i32 + 5);
        let since = (self.t - RELEASE - wait).max(0.);
        if self.t > CLEAR {
            0.
        } else {
            58. * since * since
        }
    }

    fn draw(&self, g: &mut G, bench: Bench, bay: Bay) {
        let mut space = Space::behind(vec![Cover::Ball {
            at: self
                .pose
                .place([WIDE * SUMMIT.0, self.foot - 0.2 * self.relief, 0.1 * WIDE]),
            r: 0.5 * WIDE,
        }]);
        self.sun(&mut space);
        self.slope(&mut space);
        self.faces(&mut space);
        self.slab(&mut space);
        self.powder(&mut space);
        self.plow(&mut space);
        self.plume(&mut space);
        self.flakes(&mut space);
        let n = bay.marks.len();
        let r = if n > 24 { 2.9 } else { 4. };
        let beat = 0.5 + 0.5 * (4. * TAU * self.t).sin();
        for j in 0..n {
            let (foot, top) = self.stake(j, n);
            space.line(&[foot, top], 0.6, 1.5, Ink::Muted);
            glow(&mut space, top, r, bay.marks.get(j), beat);
        }
        show(g, bench, space);
        for j in 0..n {
            badge(g, bench, self.stake(j, n).1, r, bay.marks.get(j));
        }
    }

    /// The foot and the top of agent `j`'s stake, from the near corner out along
    /// both cut edges, so the blocked ones stand nearest. The run shakes the
    /// ones it passes.
    fn stake(&self, j: usize, n: usize) -> (V3, V3) {
        let side = if j.is_multiple_of(2) { 1. } else { -1. };
        let along = side * (j.div_ceil(2) as f32 + 0.25) / (n / 2 + 1) as f32;
        let place = if along < 0. {
            (0.96 + 1.92 * along, 0.96)
        } else {
            (0.96, 0.96 - 1.92 * along)
        };
        let near = ramp(RELEASE + 0.03, RELEASE + 0.09, self.t) * (1. - ramp(0.56, 0.68, self.t));
        let shake = 2.6 * near * (60. * TAU * self.t + 2. * j as f32).sin();
        let tall = 17. + if n > 9 { 12. * (j / 2 % 2) as f32 } else { 0. };
        let foot = self.ground(place, 0.);
        let top = add(foot, [shake, -tall, 0.]);
        (self.pose.place(foot), self.pose.place(top))
    }

    /// The snow of the slope: every cell the camera can see, and the line of the
    /// slope along each row.
    fn slope(&self, space: &mut Space) {
        let at = |n: usize| 2. * n as f32 / CELLS as f32 - 1.;
        for j in 0..CELLS {
            for i in 0..CELLS {
                let quad = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)]
                    .map(|(i, j)| self.pose.place(self.ground((at(i), at(j)), 0.)));
                let normal = self.normal(&quad);
                if !space.sees(quad[0], normal) {
                    continue;
                }
                space.face(&quad, normal, 0.22, Ink::Primary);
                // Bare rock shows where the slope is steepest.
                space.line(&quad[2..], 0.36, 0.9, Ink::Primary);
                if (i + j) % 3 == 0 {
                    space.line(&quad[1..3], 0.2, 0.8, Ink::Primary);
                }
            }
        }
        // The ribs of the summit, from the top down.
        for rib in 0..5 {
            let turn = (rib as f32 * TAU - 0.6) / 5.;
            let at = |f: f32| {
                let (u, v) = Self::below(0.02 + 0.8 * f, turn);
                self.pose
                    .place(self.ground((u.clamp(-1., 1.), v.clamp(-1., 1.)), 1.))
            };
            space.curve((10, 2), at, 0.55, 1.5, Ink::Primary);
        }
    }

    /// The two cut faces: a layer for each winter, bent as the slope over it is
    /// and flatter the deeper it lies.
    fn faces(&self, space: &mut Space) {
        for side in 0..2 {
            let at = |f: f32, layer: usize| {
                let along = 2. * f - 1.;
                let place = if side == 0 { (along, 1.) } else { (1., along) };
                let top = self.ground(place, 0.);
                let low = self.foot + DEEP;
                let down = layer as f32 / LAYERS as f32;
                let wave = 3.2 * (4. * f + 1.7 * layer as f32).sin() * (PI * down).sin();
                [top[0], mix(top[1], low, down.powf(0.82)) + wave, top[2]]
            };
            let out = self.pose.aim(if side == 0 {
                [0., 0., 1.]
            } else {
                [1., 0., 0.]
            });
            for layer in 0..LAYERS {
                let deep = layer % 2 == 1;
                let ink = if deep { Ink::Muted } else { Ink::Primary };
                for n in 0..CELLS {
                    let f = |n: usize| n as f32 / CELLS as f32;
                    let cell = [
                        at(f(n), layer),
                        at(f(n + 1), layer),
                        at(f(n + 1), layer + 1),
                        at(f(n), layer + 1),
                    ]
                    .map(|p| self.pose.place(p));
                    space.face(&cell, out, if deep { 0.22 } else { 0.17 }, ink);
                }
            }
            for layer in 0..=LAYERS {
                let edge = layer == 0 || layer == LAYERS;
                let (a, width) = if edge { (0.6, 1.6) } else { (0.42, 1.) };
                let line = |f: f32| self.pose.place(at(f, layer));
                space.curve((CELLS, 3), line, a, width, Ink::Primary);
            }
            // Old grains, thickest in the deep layers.
            space.part(Part::Hud, |space| {
                for n in 0..26 {
                    let seed = |k: i32| hash(n + 40 * side, k);
                    let layer = (LAYERS as f32 * seed(1).sqrt()) as usize;
                    let (a, b) = (at(seed(2), layer), at(seed(2), layer + 1));
                    let grain = add(a, scale(sub(b, a), seed(3)));
                    space.dot(self.pose.place(grain), 1.5, 0.4, Ink::Primary);
                }
            });
        }
        for (u, v) in [(-1., 1.), (1., 1.), (1., -1.)] {
            let top = self.ground((u, v), 0.);
            let low = [top[0], self.foot + DEEP, top[2]];
            let post = [self.pose.place(top), self.pose.place(low)];
            space.line(&post, 0.6, 1.5, Ink::Primary);
        }
    }

    /// The slab: whole, then cracked, then blocks on their way down, then snow
    /// building up where it lay.
    fn slab(&self, space: &mut Space) {
        // The blocks keep the depth they broke away with until they are gone.
        let running = (RELEASE..CLEAR).contains(&self.t);
        let depth = if running { LOAD } else { self.depth() };
        let gone = ramp(0.55, CLEAR, self.t) * (1. - ramp(CLEAR, CLEAR + 0.01, self.t));
        let lit = (depth / LOAD) * (1. - gone);
        let edge = |n: usize, of: usize| n as f32 / of as f32;
        for j in 0..BLOCKS.1 {
            for i in 0..BLOCKS.0 {
                let slid = self.slid(i, j);
                let corner = |i: usize, j: usize, over: f32| {
                    let away = mix(SLAB.0, SLAB.1, edge(j, BLOCKS.1));
                    let turn = SPREAD * (2. * edge(i, BLOCKS.0) - 1.);
                    self.pose.place(self.run(away, turn, slid, over))
                };
                let hop = 5. * clamp(3. * slid) * (9. * slid + i as f32).sin().abs();
                let ring = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)];
                let top = ring.map(|(i, j)| corner(i, j, depth + hop));
                let foot = ring.map(|(i, j)| corner(i, j, hop));
                // Loaded snow is one smooth sheet; its joints show as it breaks.
                let joint = (0.14 + 0.46 * clamp(12. * slid)) * lit;
                let ice = Finish {
                    ink: Ink::Muted,
                    face: 0.22 * lit,
                    edge: joint,
                    width: 1.2,
                };
                let normal = self.normal(&top);
                space.plate(&top, normal, ice);
                if j + 1 == BLOCKS.1 || slid > 0. {
                    let wall = [top[3], top[2], foot[2], foot[3]];
                    let out = unit(cross(sub(wall[2], wall[0]), sub(wall[3], wall[1])));
                    let out = if out[2] < 0. { scale(out, -1.) } else { out };
                    space.plate(&wall, out, ice);
                }
            }
        }
        self.crown(space);
    }

    /// The crack that runs across the top of the slab, and the wall it leaves.
    fn crown(&self, space: &mut Space) {
        const STEPS: usize = 20;
        let run = ramp(CRACK, RELEASE - 0.01, self.t);
        let heal = 1. - ramp(CLEAR, LOADED, self.t);
        let a = 0.6 * clamp(12. * run) * heal;
        if a <= 0. {
            return;
        }
        let at = |n: usize, over: f32| {
            let f = 2. * n as f32 / STEPS as f32 - 1.;
            let jag = 0.011 * if n.is_multiple_of(2) { 1. } else { -1. };
            // It opens from the middle toward both ends.
            self.pose
                .place(self.run(SLAB.0 + jag, SPREAD * f * run, 0., over))
        };
        for n in 0..STEPS {
            space.line(&[at(n, LOAD), at(n + 1, LOAD)], a, 2., Ink::Muted);
            if self.t > RELEASE {
                let wall = [at(n, LOAD), at(n + 1, LOAD), at(n + 1, 0.), at(n, 0.)];
                space.sheet(&wall, 0.22 * heal, Ink::Primary);
            }
        }
    }

    /// The powder that boils up behind the blocks and hangs where they fell.
    fn powder(&self, space: &mut Space) {
        for n in 0..56 {
            let seed = |k: i32| hash(n, k + 20);
            let since = self.t - RELEASE - 0.012 - 0.11 * seed(1);
            let age = since / 0.24;
            if !(0. ..1.).contains(&age) {
                continue;
            }
            let ran = 0.62 * (1. - (1. - age).powi(3));
            let up = (10. + 34. * seed(2)) * (1. - (1. - age).powi(2));
            let turn = SPREAD * (2.3 * seed(3) - 1.15);
            let away = mix(SLAB.0 + 0.1, 1.35, seed(1));
            let at = self.pose.place(self.run(away, turn, ran, up));
            let a = ramp(0., 0.14, age) * (1. - age);
            if n % 3 == 0 {
                space.lamp(at, 14. + 26. * age, 0.8 * a, Ink::Primary);
            } else {
                space.dot(at, 1.8 + 1.4 * seed(5), 0.9 * a, Ink::Muted);
            }
        }
    }

    /// How far the plow is off the fall line, and the way it heads.
    fn beat(&self) -> (f32, f32) {
        let over = ramp(0.03, 0.31, self.t);
        let back = ramp(0.7, 0.98, self.t);
        (
            mix(-0.7, 0.7, over - back),
            if self.t < 0.5 { 1. } else { -1. },
        )
    }

    /// The plow: a cab on two tracks behind a wide blade, its lamps lit, with
    /// the snow it turns over curling off the blade.
    fn plow(&self, space: &mut Space) {
        let (turn, way) = self.beat();
        let road = |turn: f32| Self::below(1.46, turn);
        let at = self.pose.place(self.ground(road(turn), 5.));
        let ahead = self.pose.place(self.ground(road(turn + 0.06 * way), 5.));
        // Along the path is its Z; its own up is the way the slope lifts it.
        let path = Pose::along(at, ahead);
        let up = if path.aim([0., 1., 0.])[1] < 0. {
            1.
        } else {
            -1.
        };
        let paint = Finish {
            ink: Ink::Muted,
            face: 0.22,
            edge: 0.6,
            width: 1.1,
        };
        for side in [-1., 1.] {
            space.block(
                &path.moved([5.4 * side, -2. * up, 0.]),
                [1.8, 2.4, 8.5],
                paint,
            );
        }
        space.block(&path.moved([0., 1.6 * up, -1.]), [4.6, 2.6, 7.], paint);
        space.block(&path.moved([0., 6.4 * up, 1.6]), [3.8, 2.6, 3.4], paint);
        space.block(&path.moved([0., -0.6 * up, 11.]), [9., 4., 1.], paint);
        let working = (ramp(0.03, 0.08, self.t) * (1. - ramp(0.27, 0.32, self.t)))
            .max(ramp(0.7, 0.75, self.t) * (1. - ramp(0.93, 0.98, self.t)));
        for n in 0..12 {
            let f = fract(n as f32 / 12. + 14. * self.t);
            let side = if n % 2 == 0 { 1. } else { -1. };
            let curl = [
                side * (8. + 13. * f),
                (1. + 26. * f * (1. - f)) * up,
                11. - 16. * f,
            ];
            let a = 0.6 * working * (1. - f) * ramp(0., 0.1, f);
            space.dot(path.place(curl), 1.6 + 2.4 * f, a, Ink::Primary);
        }
        for side in [-1., 1.] {
            let lamp = path.place([3. * side, 5. * up, 6.]);
            space.lamp(lamp, 7., 0.6, Ink::Muted);
            let cone = [
                path.place([3. * side, 5. * up, 7.]),
                path.place([3. * side - 9., 0., 52.]),
                path.place([3. * side + 9., 0., 52.]),
            ];
            space.sheet(&cone, 0.17, Ink::Muted);
        }
    }

    /// The banner of snow the wind tears off the summit.
    fn plume(&self, space: &mut Space) {
        let reach = mix(34., 92., self.load);
        for n in 0..9 {
            let seed = |k: i32| hash(n, k + 60);
            let top = self.ground(SUMMIT, 1. - 16. * seed(1));
            let start = self.pose.place(top);
            let at = |f: f32| {
                let wave = (TAU * (1.3 * f - 2. * self.t + seed(2))).sin();
                add(
                    start,
                    [
                        reach * f * (0.6 + 0.6 * seed(3)),
                        -14. * f + (4. + 8. * f) * wave * f - 9. * f * f,
                        -20. * f + 12. * f * wave,
                    ],
                )
            };
            const LENGTHS: usize = 6;
            for k in 0..LENGTHS {
                let f = |n: usize| (k * 3 + n) as f32 / (3 * LENGTHS) as f32;
                let a = 0.5 * (1. - k as f32 / LENGTHS as f32);
                space.line(
                    &[at(f(0)), at(f(1)), at(f(2)), at(f(3))],
                    a,
                    1.1,
                    Ink::Primary,
                );
            }
        }
    }

    /// Snow falling at every depth, driven aside by the wind and thickest while
    /// the slope loads.
    fn flakes(&self, space: &mut Space) {
        let storm = 0.45 + 0.55 * ramp(0.6, 0.72, self.t) * (1. - ramp(0.92, 1., self.t));
        let high = 0.5 * self.room;
        space.part(Part::Atmosphere, |space| {
            for n in 0..FLAKES as i32 {
                let seed = |k: i32| hash(n, k + 80);
                let fall = fract(seed(1) + if n % 2 == 0 { 1. } else { 2. } * self.t);
                let drift = 70. * (0.25 + self.load) * (fall - 0.5);
                let at = [
                    112. * (2. * seed(2) - 1.) + drift,
                    mix(-high, high, fall),
                    190. * seed(3) - 110.,
                ];
                let a = storm * (0.35 + 0.3 * seed(4)) * (PI * fall).sin().max(0.).sqrt();
                let tail = add(at, [-2.5 - 7. * self.load, -4., 0.]);
                space.line(&[tail, at], 0.7 * a, 1., Ink::Primary);
                space.dot(at, 1.5 + 1.2 * seed(5), a, Ink::Primary);
            }
        });
    }

    /// The low sun behind the summit, cut into bars.
    fn sun(&self, space: &mut Space) {
        space.part(Part::Plate, |space| {
            let at = [74., self.foot - 0.95 * self.relief, -120.];
            for bar in -7..=7 {
                let y = 5. * bar as f32;
                let half = (38. * 38. - y * y).max(0.).sqrt();
                let ends = [add(at, [-half, y, 0.]), add(at, [half, y, 0.])];
                space.line(&ends, 0.95 - 0.045 * (bar + 7) as f32, 2., Ink::Muted);
            }
        });
    }
}

#[cfg(test)]
mod tests;
