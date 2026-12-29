//! Hypercage: a cage in four dimensions, with a stone shut in one of its eight
//! rooms. As the cage turns through the fourth, that room slides out from the
//! middle to one side, swells until it is the whole outside of the cage with
//! every other room inside it, and comes back in from the far side. The stone
//! never crosses a wall. It starts in the smallest room and ends up holding it.
//!
//! The corners are turned in four dimensions, seen from a point out along the
//! fourth to give a solid in three, and that solid is lit and drawn as any other
//! is. Nearer in the fourth is larger, and so are the struts and the corners
//! there. The camera and the light are [`space`](super::super::space)'s.

use super::super::strain;
use super::super::{
    draw::{G, Ink, Part},
    space::{Cover, Finish, Pose, Space, V3, add, dot, scale, sub},
    stage::{TAU, fract, hash, ramp},
};
use core::f32::consts::PI;

/// A point in four dimensions: across, down, toward the viewer, and the fourth.
type V4 = [f32; 4];

/// The corners of the cage, and the axes its struts run along.
const CORNERS: usize = 16;
const AXES: usize = 4;
/// The axis the stone's room lies out along, and the corners of that room are
/// the ones on its far side.
const ROOM: usize = 3;
/// How far out along the fourth axis the cage is seen from, and how large it is
/// drawn.
const VIEW: f32 = 2.5;
const SIZE: f32 = 75.;
/// The middle of the cage on the stage, and the level its shadow falls on.
const MIDDLE: V3 = [0., -12., 0.];
const GROUND: f32 = 96.;
/// The pieces a strut is drawn in, so its depth changes along it, and the bars
/// ruled across each wall of the room.
const PIECES: usize = 3;
const RULES: usize = 5;
/// The rooms the stone's room has just been in, still glowing, and how far
/// apart they are in the loop.
const ECHOES: usize = 4;
const ECHO: f32 = 0.011;
/// The lines ruled each way across the ground.
const GRID: i32 = 5;
const MOTES: usize = 60;

pub(super) fn plot(g: &mut G) {
    let cage = Cage::at(g.t, g.m, g.mood.load);
    let mut space = Space::behind(cage.covers());
    cage.ground(&mut space);
    cage.struts(&mut space);
    cage.corners(&mut space);
    cage.room(&mut space);
    cage.stone(&mut space);
    cage.motes(&mut space);
    cage.strain(&mut space);
    space.draw(g);
}

/// The cage at one instant.
struct Cage {
    t: f32,
    /// How hard the machines are working.
    load: f32,
    q: f32,
    /// The review control, which leans the cage in the fourth dimension.
    m: f32,
    /// How the solid the cage is seen as is held up to the viewer.
    stand: Pose,
    corners: [Seen; CORNERS],
}

/// A point of the cage as it is seen in three dimensions: where, and how much
/// larger or smaller than life it is there.
#[derive(Clone, Copy, Debug)]
struct Seen {
    at: V3,
    size: f32,
}

impl Cage {
    /// `t` of the way through the loop, with the review control at `m` and the
    /// machines under `load`.
    fn at(t: f32, m: f32, load: f32) -> Self {
        let q = TAU * t;
        let stand = Pose::FRONT
            .moved(MIDDLE)
            .turned([1., 0., 0.], -0.36 - 0.05 * q.cos())
            .turned([0., 1., 0.], 0.52 + 0.2 * (q + 0.5).sin());
        let blank = Seen {
            at: MIDDLE,
            size: 1.,
        };
        let mut cage = Self {
            t,
            load,
            q,
            m,
            stand,
            corners: [blank; CORNERS],
        };
        cage.corners = core::array::from_fn(|n| {
            let mut seen = cage.see(corner(n), t);
            // Under load the corners strain at their struts.
            let pull =
                |k: f32, phase: f32| 17. * load * seen.size * (k * q + phase * n as f32).sin();
            seen.at = add(seen.at, [pull(9., 2.1), pull(11., 1.3), pull(10., 0.7)]);
            seen
        });
        cage
    }

    /// Where the cage's own point `p` is seen, with the cage turned as it is
    /// `t` of the way through the loop.
    fn see(&self, p: V4, t: f32) -> Seen {
        let [x, y, z, w] = turned(p, t, self.m);
        let size = 1. / (VIEW - w);
        Seen {
            at: self.stand.place(scale([x, y, z], SIZE * size)),
            size,
        }
    }

    /// The stone hides what is behind it, and so does every corner.
    fn covers(&self) -> Vec<Cover> {
        let stone = self.held();
        self.corners
            .iter()
            .map(|corner| Cover::Ball {
                at: corner.at,
                r: knob(corner.size),
            })
            .chain([Cover::Ball {
                at: stone.at,
                r: 0.8 * stone_size(stone.size),
            }])
            .collect()
    }

    /// The middle of the stone's room.
    fn held(&self) -> Seen {
        let mut middle = [0.; 4];
        middle[ROOM] = -1.;
        self.see(middle, self.t)
    }

    /// The struts: tapered bars from corner to corner, the room's own in the
    /// second ink, with light running down each.
    fn struts(&self, space: &mut Space) {
        for (from, to) in struts() {
            let (a, b) = (self.corners[from], self.corners[to]);
            let mine = in_room(from) && in_room(to);
            let ink = if mine { Ink::Muted } else { Ink::Primary };
            let along = |f: f32| add(a.at, scale(sub(b.at, a.at), f));
            let points: [V3; PIECES + 1] =
                core::array::from_fn(|n| along(n as f32 / PIECES as f32));
            let finish = Finish {
                ink,
                face: 0.24,
                edge: if mine { 0.6 } else { 0.42 },
                width: 1.,
            };
            let thick = |f: f32| 5.4 * (a.size + (b.size - a.size) * f);
            space.pipe(&points, thick, 4, finish);
            let f = fract(2. * self.t + hash(from as i32, to as i32));
            space.dot(along(f), 3., 0.6 * (PI * f).sin(), Ink::Muted);
        }
    }

    /// A cut knob at every corner, larger where the fourth dimension brings it
    /// nearer.
    fn corners(&self, space: &mut Space) {
        for (n, corner) in self.corners.iter().enumerate() {
            let ink = if in_room(n) { Ink::Muted } else { Ink::Primary };
            let pose = Pose::FRONT
                .moved(corner.at)
                .turned([0., 1., 0.], self.q)
                .turned([1., 0., 0.], 0.4);
            let r = knob(corner.size);
            let finish = Finish {
                ink,
                face: 0.24,
                edge: 0.5,
                width: 0.9,
            };
            space.gem(&pose, r, finish);
            space.lamp(corner.at, 1.7 * r, 0.3, ink);
        }
    }

    /// The stone's room: six walls of glass, ruled across, and the shapes the
    /// room has just had, fading behind it.
    fn room(&self, space: &mut Space) {
        for (face, wall) in walls().enumerate() {
            let [a, b, c, d] = wall.map(|n| self.corners[n].at);
            let across = |from: V3, to: V3, f: f32| add(from, scale(sub(to, from), f));
            for strip in 0..RULES {
                let (near, far) = (
                    strip as f32 / RULES as f32,
                    (strip + 1) as f32 / RULES as f32,
                );
                let pane = [
                    across(a, d, near),
                    across(b, c, near),
                    across(b, c, far),
                    across(a, d, far),
                ];
                space.sheet(&pane, 0.13, Ink::Muted);
                if strip > 0 && face % 2 == 0 {
                    space.line(&pane[..2], 0.2, 0.8, Ink::Muted);
                }
            }
        }
        space.part(Part::Hud, |space| {
            for echo in 1..=ECHOES {
                let fade = 1. - echo as f32 / (ECHOES + 1) as f32;
                let then = |n: usize| self.see(corner(n), self.t - ECHO * echo as f32).at;
                // A room that is hardly moving leaves nothing behind it.
                let gone = sub(then(0), self.corners[0].at);
                let moved = ramp(1., 7., dot(gone, gone).sqrt());
                for (from, to) in struts().filter(|&(from, to)| in_room(from) && in_room(to)) {
                    let ends = [then(from), then(to)];
                    space.line(&ends, 0.34 * fade * moved, 0.9, Ink::Muted);
                }
            }
        });
    }

    /// The stone shut in the room, as large as the room it is in.
    fn stone(&self, space: &mut Space) {
        let held = self.held();
        let r = stone_size(held.size);
        let pose = Pose::FRONT
            .moved(held.at)
            .turned([0.28, 0.96, 0.], 2. * self.q)
            .turned([1., 0., 0.], self.q);
        let finish = Finish {
            ink: Ink::Muted,
            face: 0.24,
            edge: 0.6,
            width: 1.3,
        };
        space.inside(|space| {
            space.gem(&pose, r, finish);
            let beat = 0.5 + 0.5 * (4. * self.q).cos();
            space.lamp(held.at, 12. + 0.5 * r, 0.42 + 0.16 * beat, Ink::Muted);
        });
    }

    /// Driven hard, the cage shakes at its corners, more light runs down every
    /// strut, and the stone strikes at the walls of its room.
    fn strain(&self, space: &mut Space) {
        for (from, to) in struts() {
            let (a, b) = (self.corners[from].at, self.corners[to].at);
            let at = |f: f32| add(a, scale(sub(b, a), f));
            let f = fract(5. * self.t + hash(from as i32, to as i32 + 60));
            let lit = 0.6 * self.load * (PI * f).sin();
            space.line(&[at((f - 0.22).max(0.)), at(f)], lit, 3.4, Ink::Muted);
        }
        let held = self.held();
        let glare = 0.5 * self.load;
        space.lamp(
            held.at,
            22. + 0.6 * stone_size(held.size),
            glare,
            Ink::Muted,
        );
        strain::arcs(space, self.t, self.load, |strike| {
            // The room's corners are the first eight.
            (held.at, self.corners[strike.pick(1, CORNERS / 2)].at)
        });
    }

    /// The cage's shadow on the ruled ground below it: the shadow of a shadow.
    fn ground(&self, space: &mut Space) {
        space.part(Part::Plate, |space| {
            let floor = Pose::FRONT
                .moved([0., GROUND, 0.])
                .turned([0., 1., 0.], 0.52);
            let reach = 71.;
            for rule in -GRID..=GRID {
                let off = reach * rule as f32 / GRID as f32;
                let edge = rule.abs() == GRID;
                let a = if edge { 0.42 } else { 0.16 };
                for turn in [false, true] {
                    let at = |f: f32| {
                        let along = reach * (2. * f - 1.);
                        let (x, z) = if turn { (off, along) } else { (along, off) };
                        floor.place([x, 0., z])
                    };
                    space.curve((4, 1), at, a, 0.9, Ink::Primary);
                }
            }
            let fall = |p: V3| [0.72 * p[0], GROUND - 0.5, 0.72 * p[2]];
            for (from, to) in struts() {
                let mine = in_room(from) && in_room(to);
                let ends = [from, to].map(|n| fall(self.corners[n].at));
                let ink = if mine { Ink::Muted } else { Ink::Primary };
                space.line(&ends, if mine { 0.36 } else { 0.24 }, 1.8, ink);
            }
        });
    }

    /// Dust fixed in the four dimensions the cage turns in, so it streams
    /// inside out along with it.
    fn motes(&self, space: &mut Space) {
        space.part(Part::Atmosphere, |space| {
            for n in 0..MOTES {
                let seed = |k: i32| hash(n as i32, k + 100);
                let (a, b) = (TAU * seed(1), TAU * seed(2));
                let (r, s) = (0.5 + 0.8 * seed(3), 0.5 + 0.8 * seed(4));
                let p = [r * a.cos(), s * b.cos(), s * b.sin(), r * a.sin()];
                let at = |back: f32| self.see(p, self.t - back);
                let now = at(0.);
                let a = 0.25 + 0.35 * seed(5);
                let ink = if n % 4 == 0 { Ink::Muted } else { Ink::Primary };
                let trail = [at(0.012).at, at(0.006).at, now.at];
                space.line(&trail, 0.5 * a, 0.8, ink);
                space.dot(now.at, 0.8 + 2.4 * now.size, a, ink);
            }
        });
    }
}

/// Corner `n` of the cage: each of its bits says which side it is on of one
/// axis.
fn corner(n: usize) -> V4 {
    core::array::from_fn(|axis| if n & (1 << axis) == 0 { -1. } else { 1. })
}

/// Whether corner `n` is one of the eight of the stone's room.
fn in_room(n: usize) -> bool {
    n & (1 << ROOM) == 0
}

/// Every strut, as the corners at its two ends: they differ along one axis.
fn struts() -> impl Iterator<Item = (usize, usize)> {
    (0..CORNERS).flat_map(|n| {
        (0..AXES)
            .map(move |axis| (n, n ^ (1 << axis)))
            .filter(|(from, to)| from < to)
    })
}

/// The six walls of the stone's room, each its four corners in turn. Its
/// corners are the eight that keep the fourth bit clear.
fn walls() -> impl Iterator<Item = [usize; 4]> {
    (0..ROOM).flat_map(|axis| {
        let (u, v) = (1 << ((axis + 1) % ROOM), 1 << ((axis + 2) % ROOM));
        [0, 1 << axis].map(|side| [side, side | u, side | u | v, side | v])
    })
}

/// `p` turned in the fourth dimension as the cage is, `t` of the way through
/// the loop. Two turns at once, in planes with nothing in common, which only
/// four dimensions have room for: one carries the rooms through the fourth axis
/// and lingers as each comes square, and one rolls the cage about its length.
fn turned([x, y, z, w]: V4, t: f32, m: f32) -> V4 {
    let q = TAU * t;
    let through = q - 0.2 * (4. * q).sin() + 0.5 * m;
    let roll = q - 0.2 * (4. * q).sin();
    let (sin, cos) = through.sin_cos();
    let (rise, run) = roll.sin_cos();
    [
        x * cos - w * sin,
        y * run - z * rise,
        y * rise + z * run,
        x * sin + w * cos,
    ]
}

/// How far a corner's knob reaches where the cage is seen `size` as large.
fn knob(size: f32) -> f32 {
    2. + 7.5 * size
}

/// How far the stone reaches where its room is seen `size` as large.
fn stone_size(size: f32) -> f32 {
    0.46 * SIZE * size
}

#[cfg(test)]
mod tests;
