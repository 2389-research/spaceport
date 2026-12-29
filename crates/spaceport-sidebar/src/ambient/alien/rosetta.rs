//! Rosetta: one heap of beams that is three different words. Ten beams hang in
//! space with nothing between them in common, until the heap turns to the one
//! side from which they line up, and a single ideograph stands there. It holds,
//! comes apart, turns over, and lines up again as the next word. Two drums of
//! smaller glyphs turn above and below it, slowing while a word is held.
//!
//! A word is only a word from where the viewer stands. Each beam's two ends lie
//! at depths of their own along the lines of sight through the glyph's corners,
//! so a corner two beams share is one point to the eye and two in space. The
//! camera and the light are [`space`](super::super::space)'s.

use super::super::strain;
use super::super::{
    draw::{G, Ink, Part},
    space::{Cover, Finish, Pose, Space, V3, add, dot, round, scale, sub},
    stage::{TAU, clamp, fract, hash, pulse, ramp},
};
use core::f32::consts::PI;

/// The words, and the beams each one is made of.
const WORDS: usize = 3;
const BEAMS: usize = 10;
/// One stroke of a word: where it starts and ends, as shares of the word's half
/// size across and down.
type Stroke = [[f32; 2]; 2];

/// The three words: the seal, the eye in its gate, and the glass.
const SCRIPT: [[Stroke; BEAMS]; WORDS] = [
    [
        [[0., -1.], [0.8, -0.62]],
        [[0.8, -0.62], [0., -0.26]],
        [[0., -0.26], [-0.8, -0.62]],
        [[-0.8, -0.62], [0., -1.]],
        [[0., -1.], [0., 1.]],
        [[0., 1.], [0.8, 0.5]],
        [[0.8, 0.5], [0.8, -0.12]],
        [[0.8, -0.12], [-0.8, 0.66]],
        [[-0.8, 0.66], [-0.8, 0.1]],
        [[-0.8, 0.1], [0., -0.26]],
    ],
    [
        [[0., -1.], [0.8, -0.42]],
        [[0.8, -0.42], [0.8, 1.]],
        [[-0.8, 1.], [-0.8, -0.42]],
        [[-0.8, -0.42], [0., -1.]],
        [[0., 0.42], [0., 1.]],
        [[0., -0.46], [0.44, 0.]],
        [[0.44, 0.], [0., 0.42]],
        [[0., 0.42], [-0.44, 0.]],
        [[-0.44, 0.], [0., -0.46]],
        [[-0.8, 1.], [0.8, 1.]],
    ],
    [
        [[-0.8, -1.], [0.8, -1.]],
        [[0.8, -1.], [0., 0.]],
        [[0., 0.], [-0.8, -1.]],
        [[-0.8, 0.12], [-0.8, -0.46]],
        [[0., 0.], [0., 0.6]],
        [[0.8, 0.46], [0.8, -0.12]],
        [[0.8, 1.], [0., 0.]],
        [[0., 0.], [-0.8, 1.]],
        [[-0.8, 1.], [0.8, 1.]],
        [[0., -0.6], [0., -1.]],
    ],
];
/// The axis the heap turns over about on its way out of each word.
const AXES: [V3; WORDS] = [[0., 1., 0.], [0.8, 0.6, 0.], [-0.6, 0.8, 0.]];
/// Half a word's size on the stage, half a beam's thickness, and how far before
/// or behind the middle a beam's end may stand.
const HALF: (f32, f32) = (76., 68.);
const THICK: f32 = 4.2;
const DEPTH: f32 = 64.;
/// How far the camera stands from the middle of the stage: what a line of sight
/// is measured along.
const EYE: f32 = 340.;
/// How much of the loop a word is held either side of its middle.
const HOLD: f32 = 0.07;

/// The drums: their radius, how far each stands from the middle, and the
/// tablets round one.
const DRUM: f32 = 88.;
const LEVEL: f32 = 95.;
const TABLETS: usize = 18;
/// The glyphs rising behind the heap.
const RISING: usize = 46;

pub(super) fn plot(g: &mut G) {
    let heap = Heap::at(g.t, g.m, g.mood.load);
    let mut space = Space::behind(heap.covers());
    heap.rising(&mut space);
    heap.drums(&mut space);
    heap.beams(&mut space);
    heap.word(&mut space);
    heap.strain(&mut space);
    space.draw(g);
}

/// The heap at one instant: both ends of every beam, and how nearly they line
/// up.
struct Heap {
    t: f32,
    /// How hard the machines are working.
    load: f32,
    q: f32,
    /// The word last lined up, or lining up now, and how firmly it is held.
    word: usize,
    held: f32,
    beams: [[V3; 2]; BEAMS],
}

impl Heap {
    /// `t` of the way through the loop, with the review control at `m` and the
    /// machines under `load`.
    fn at(t: f32, m: f32, load: f32) -> Self {
        let q = TAU * t;
        // Each word has a third of the loop, and is held at the middle of it.
        let since = WORDS as f32 * fract(t - 0.5 / WORDS as f32);
        let last = (since as usize).min(WORDS - 1);
        let hold = HOLD * WORDS as f32;
        let gone = clamp((since - last as f32 - hold) / (1. - 2. * hold));
        let next = (last + 1) % WORDS;
        // The heap turns right over between two words, and sways through one so
        // the beams drift in and out of line.
        let over = gone * gone * gone * (gone * (6. * gone - 15.) + 10.);
        let pose = Pose::FRONT
            .turned([0., 1., 0.], 0.07 * (3. * q).sin() + 0.45 * m)
            .turned(AXES[last], TAU * over);
        let beams = core::array::from_fn(|beam| {
            let late = 0.05 * beam as f32;
            let moved = ramp(0.1 + late, 0.45 + late, gone);
            core::array::from_fn(|end| {
                let (from, to) = (sighted(last, beam, end), sighted(next, beam, end));
                let still = pose.place(add(from, scale(sub(to, from), moved)));
                // Under load no beam can be held quite still.
                let shake = |k: f32, phase: f32| {
                    9. * load * (k * q + phase * (2 * beam + end) as f32).sin()
                };
                add(still, [shake(9., 1.9), shake(11., 2.7), shake(10., 1.1)])
            })
        });
        let near = (since - since.round()) / hold;
        Self {
            t,
            load,
            q,
            word: since.round() as usize % WORDS,
            held: 1. - ramp(0.6, 1.15, near.abs()),
            beams,
        }
    }

    /// Every beam hides what is behind the side of it that faces the camera.
    fn covers(&self) -> Vec<Cover> {
        self.beams
            .iter()
            .map(|&[from, to]| {
                let (pose, half) = laid(from, to);
                let (broad, side) = (
                    pose.turned([1., 0., 0.], PI / 2.),
                    pose.turned([0., 1., 0.], PI / 2.),
                );
                let toward = |pose: &Pose| dot(pose.facing(), [0., 0., 1.]).abs();
                if toward(&broad) > toward(&side) {
                    Cover::Panel {
                        pose: broad,
                        half: (THICK, half),
                    }
                } else {
                    Cover::Panel {
                        pose: side,
                        half: (half, THICK),
                    }
                }
            })
            .collect()
    }

    /// The ten beams: square bars, banded near each end, brighter while they
    /// spell something.
    fn beams(&self, space: &mut Space) {
        for (n, &[from, to]) in self.beams.iter().enumerate() {
            let (pose, half) = laid(from, to);
            if half < 0.5 {
                continue;
            }
            let ink = if n % 5 == 4 { Ink::Muted } else { Ink::Primary };
            let bar = [THICK, THICK, half];
            let finish = Finish {
                ink,
                face: 0.22,
                edge: 0.44 + 0.16 * self.held,
                width: 1.2,
            };
            space.block(&pose, bar, finish);
            for end in [-1., 1.] {
                let band = pose.moved([0., 0., end * (half - 7.)]);
                let collar = [THICK + 1.2, THICK + 1.2, 1.6];
                let ink = if ink == Ink::Primary {
                    Ink::Muted
                } else {
                    Ink::Primary
                };
                let finish = Finish {
                    ink,
                    face: 0.2,
                    edge: 0.4,
                    width: 0.8,
                };
                space.block(&band, collar, finish);
            }
            let ends = [pose.place([0., 0., -half]), pose.place([0., 0., half])];
            for end in ends {
                space.lamp(end, 5. + 4. * self.held, 0.2 + 0.36 * self.held, Ink::Muted);
            }
            // Loose, each beam trails light along its own line.
            let loose = 1. - self.held;
            let way = sub(ends[1], ends[0]);
            let f = fract(3. * self.t + 0.37 * n as f32);
            let spark = add(ends[0], scale(way, f));
            space.lamp(spark, 6., 0.5 * loose * (PI * f).sin(), ink);
        }
    }

    /// Driven hard, the beams will not line up, light races along every one of
    /// them, and arcs jump the gaps between.
    fn strain(&self, space: &mut Space) {
        for (n, &[from, to]) in self.beams.iter().enumerate() {
            let at = |f: f32| add(from, scale(sub(to, from), f));
            for run in 0..2 {
                let f = fract(5. * self.t + 0.5 * run as f32 + 0.23 * n as f32);
                let a = 0.6 * self.load * (PI * f).sin();
                space.line(&[at((f - 0.2).max(0.)), at(f)], a, 3.4, Ink::Muted);
            }
        }
        strain::arcs(space, self.t, self.load, |strike| {
            let from = strike.pick(1, BEAMS);
            let to = (from + 1 + strike.pick(2, BEAMS - 1)) % BEAMS;
            let end = |beam: usize, k: i32| self.beams[beam][strike.pick(k, 2)];
            (end(from, 3), end(to, 4))
        });
    }

    /// The word itself, burning through the beams while they are in line.
    fn word(&self, space: &mut Space) {
        if self.held <= 0. {
            return;
        }
        let gone = clamp(0.5 + 0.5 * (3. * self.q).sin());
        space.inside(|space| {
            for (n, &stroke) in SCRIPT[self.word].iter().enumerate() {
                let line = stroke.map(|[x, y]| on_sight([x * HALF.0, y * HALF.1], DEPTH));
                let lit = self.held * (0.75 + 0.25 * (3. * self.q + n as f32).cos());
                space.line(&line, 0.1 * lit, 13., Ink::Primary);
                space.line(&line, 0.55 * lit, 1.8, Ink::Primary);
            }
            // A reading line crosses the word once while it is held.
            let y = HALF.1 * 1.25 * (2. * gone - 1.);
            let across = [-1., 1.].map(|side| on_sight([side * 0.95 * HALF.0, y], DEPTH));
            space.line(&across, 0.5 * self.held, 1.4, Ink::Muted);
            space.line(&across, 0.1 * self.held, 7., Ink::Muted);
            let glint = on_sight([0., y], DEPTH);
            space.lamp(glint, 7., 0.5 * self.held, Ink::Muted);
        });
    }

    /// The two drums of glyphs, one over the heap and one under it, turning
    /// against each other.
    fn drums(&self, space: &mut Space) {
        // Quick while the heap is loose, and nearly still while a word is held.
        let turn = self.q + 0.29 * (3. * self.q).sin();
        for (drum, side) in [-1., 1.].into_iter().enumerate() {
            let ring = Pose::FRONT
                .moved([0., side * LEVEL, 0.])
                .turned([1., 0., 0.], PI / 2.);
            space.part(Part::Plate, |space| {
                for (r, a) in [(DRUM - 5., 0.3), (DRUM + 5., 0.42)] {
                    let level = (r, side * 9.);
                    space.arc(&ring, level, (0., TAU), a, 1., Ink::Primary);
                }
                for tick in 0..TABLETS * 2 {
                    let p = TAU * tick as f32 / (TABLETS * 2) as f32;
                    let ends = [DRUM - 5., DRUM + 5.].map(|r| ring.place(round(r, p, side * 9.)));
                    space.line(&ends, 0.3, 0.8, Ink::Primary);
                }
            });
            space.part(Part::Hud, |space| {
                for n in 0..TABLETS {
                    // Half a tablet round, so one faces the viewer dead on as each word
                    // is held.
                    let p = side * turn + TAU * (n as f32 + 0.5) / TABLETS as f32;
                    self.tablet(space, side * LEVEL, p, 5 * n + 7 * drum);
                }
            });
        }
    }

    /// One tablet of a drum, `p` round it at the height `y`, engraved on both
    /// sides. The one passing the viewer lights while a word is held.
    fn tablet(&self, space: &mut Space, y: f32, p: f32, id: usize) {
        let pose = Pose::FRONT
            .moved([DRUM * p.cos(), y, DRUM * p.sin()])
            .turned([0., 1., 0.], PI / 2. - p);
        let front = pulse(2.6 * (p - PI / 2.).cos().acos());
        let lit = front * self.held;
        let ink = if front > 0.5 || id.is_multiple_of(6) {
            Ink::Muted
        } else {
            Ink::Primary
        };
        let finish = Finish {
            ink,
            face: 0.18,
            edge: 0.36 + 0.24 * lit,
            width: 0.9,
        };
        space.block(&pose, [9., 8., 1.4], finish);
        for side in [-1., 1.] {
            let at = [0., 0., side * 1.8];
            if space.sees(pose.place(at), scale(pose.facing(), side)) {
                space.rune(&pose, at, (5.2, 0.), id, 0.5 + 0.1 * front, ink);
            }
        }
        if lit > 0.05 {
            space.lamp(pose.place([0., 0., 3.]), 13., 0.4 * lit, Ink::Muted);
        }
    }

    /// Loose glyphs rising through the room behind the heap and to its sides.
    fn rising(&self, space: &mut Space) {
        space.part(Part::Atmosphere, |space| {
            for n in 0..RISING {
                let seed = |k: i32| hash(n as i32, k + 60);
                let turns = if n % 3 == 0 { 2. } else { 1. };
                let up = fract(seed(1) + turns * self.t);
                let x = 230. * (seed(2) - 0.5);
                let at = [x, 120. - 240. * up, -95. + 70. * seed(3)];
                let pose = Pose::FRONT
                    .moved(at)
                    .turned([0., 1., 0.], 0.8 * (self.q + TAU * seed(4)).sin());
                let a = 0.55 * (PI * up).sin();
                let ink = if n % 4 == 0 { Ink::Muted } else { Ink::Primary };
                space.rune(&pose, [0.; 3], (4. + 2.4 * seed(5), 0.), n, a, ink);
            }
        });
    }
}

/// A beam between two points: its pose about its own middle, its Z axis along
/// it, and half its length.
fn laid(from: V3, to: V3) -> (Pose, f32) {
    let way = sub(to, from);
    let half = 0.5 * dot(way, way).sqrt();
    (Pose::along(from, to).moved([0., 0., half]), half)
}

/// Where end `end` of beam `beam` stands to spell its stroke of word `word`.
fn sighted(word: usize, beam: usize, end: usize) -> V3 {
    let [x, y] = SCRIPT[word][beam][end];
    // One end stands before the middle and the other behind it, so every beam
    // runs through the depth of the heap.
    let side = if end == 0 { 1. } else { -1. };
    let deep = 0.2 + 0.8 * hash((beam * 2 + end) as i32, word as i32 + 5);
    on_sight([x * HALF.0, y * HALF.1], side * DEPTH * deep)
}

/// The point `z` toward the viewer that is seen at the panel's point `(x, y)`.
fn on_sight([x, y]: [f32; 2], z: f32) -> V3 {
    let near = (EYE - z) / EYE;
    [x * near, y * near, z]
}

#[cfg(test)]
mod tests;
