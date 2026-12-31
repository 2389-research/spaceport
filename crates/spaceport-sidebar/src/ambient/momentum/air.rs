//! The garden's air: a grid of wind the hand drags along, grass that leans on
//! springs in it, and leaves it lifts and drops.

use super::{Feel, Hand};
use crate::ambient::{
    space::{V3, add, scale},
    stage::{TAU, hash},
};

/// The places across the gap and down it.
const COLS: usize = 16;
const ROWS: usize = 14;
const LEAVES: usize = 26;
/// How far round the hand the air goes with it, in pixels.
const PALM: f32 = 34.;
/// The fastest wind, in pixels a second, and the farthest grass leans, in pixels.
const GALE: f32 = 900.;
const FLAT: f32 = 24.;
/// The wind that lifts a leaf, and how high one goes.
const LIFT: f32 = 70.;
const CEILING: f32 = 70.;
/// The motion too small to see: hundredths of a pixel of lean, and wind to match.
const REST: f32 = 0.05;

/// What the wind has done to the garden, for one frame.
#[derive(Clone, Debug, PartialEq)]
pub struct Air {
    half: (f32, f32),
    lean: Vec<[f32; 2]>,
    pub(in crate::ambient) leaves: Vec<Leaf>,
}

impl Air {
    /// How far the grass leans at a place `at` pixels from the garden's middle:
    /// across, and toward the viewer.
    pub(in crate::ambient) fn lean(&self, at: (f32, f32)) -> [f32; 2] {
        mixed(&self.lean, cell(at, self.half), |lean| *lean)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Leaf {
    /// Across and down the gap in pixels from its middle, and off the ground.
    pub(in crate::ambient) at: V3,
    speed: V3,
    pub(in crate::ambient) angle: f32,
}

/// One place in the garden: the wind there, and how its grass leans.
#[derive(Clone, Copy, Debug, Default)]
struct Blade {
    wind: [f32; 2],
    lean: [f32; 2],
    pace: [f32; 2],
}

pub(super) struct Weather {
    feel: Feel,
    half: (f32, f32),
    field: Vec<Blade>,
    /// The field as the step before left it.
    before: Vec<Blade>,
    leaves: Vec<Leaf>,
    still: bool,
}

impl Weather {
    pub(super) fn new(feel: Feel) -> Self {
        let half = (116., 200.);
        let leaf = |n: usize| {
            let seed = |k: i32| hash(n as i32, k + 500);
            Leaf {
                at: [
                    half.0 * (1.9 * seed(1) - 0.95),
                    half.1 * (1.9 * seed(2) - 0.95),
                    0.,
                ],
                speed: [0.; 3],
                angle: TAU * seed(3),
            }
        };
        Self {
            feel,
            half,
            field: vec![Blade::default(); COLS * ROWS],
            before: Vec::new(),
            leaves: (0..LEAVES).map(leaf).collect(),
            still: true,
        }
    }

    /// Lays the garden out in a gap with half the size `half`, its leaves kept at
    /// the same share of the way across and down.
    pub(super) fn fit(&mut self, half: (f32, f32)) {
        if half == self.half || half.0 <= 0. || half.1 <= 0. {
            return;
        }
        for leaf in &mut self.leaves {
            leaf.at[0] *= half.0 / self.half.0;
            leaf.at[1] *= half.1 / self.half.1;
        }
        self.half = half;
    }

    pub(super) fn at_rest(&self) -> bool {
        self.still
    }

    pub(super) fn air(&self) -> Air {
        Air {
            half: self.half,
            lean: self.field.iter().map(|blade| blade.lean).collect(),
            leaves: self.leaves.clone(),
        }
    }

    pub(super) fn step(&mut self, dt: f32, hand: Option<Hand>) {
        self.blow(dt, hand);
        self.drift(dt);
        let small = |v: &[f32]| v.iter().all(|v| v.abs() < REST);
        self.still = hand.is_none()
            && self
                .leaves
                .iter()
                .all(|leaf| small(&leaf.speed) && leaf.at[2] < REST)
            && self
                .field
                .iter()
                .all(|b| small(&b.lean) && small(&b.pace) && small(&b.wind.map(|w| w / 20.)));
        if self.still {
            self.field.fill(Blade::default());
        }
    }

    /// Carries the wind along, spreads it and slows it, and bends the grass in it.
    fn blow(&mut self, dt: f32, hand: Option<Hand>) {
        let Feel {
            weight,
            friction,
            loose,
        } = self.feel;
        let (wide, tall) = (
            2. * self.half.0 / (COLS - 1) as f32,
            2. * self.half.1 / (ROWS - 1) as f32,
        );
        self.before.clone_from(&self.field);
        let before = &self.before;
        let slow = 1. - (0.08 + 0.11 * friction) * dt;
        let give = 25.3 / (1. + 0.35 * weight);
        let stiff = 420. / loose;
        for (index, blade) in self.field.iter_mut().enumerate() {
            let (row, col) = (index / COLS, index % COLS);
            // The wind here came from upwind a step ago.
            let upwind = (
                (col as f32 - blade.wind[0] * dt / wide).clamp(0., (COLS - 1) as f32),
                (row as f32 - blade.wind[1] * dt / tall).clamp(0., (ROWS - 1) as f32),
            );
            let carried = mixed(before, upwind, |b| b.wind);
            let around = [
                (row, col.saturating_sub(1)),
                (row, (col + 1).min(COLS - 1)),
                (row.saturating_sub(1), col),
                ((row + 1).min(ROWS - 1), col),
            ]
            .map(|(row, col)| before[row * COLS + col].wind);
            // The hand drags the air, and the grass, along where it passes.
            let touch = hand.map_or([0.; 2], |hand| {
                let x = col as f32 * wide - self.half.0 - hand.at.0;
                let y = row as f32 * tall - self.half.1 - hand.at.1;
                let share = (-(x * x + y * y) / (2. * PALM * PALM)).exp();
                [share * hand.moved.0, share * hand.moved.1]
            });
            for axis in 0..2 {
                let mean = 0.25 * around.iter().map(|wind| wind[axis]).sum::<f32>();
                let spread = carried[axis] + (mean - carried[axis]) * 0.8 * dt;
                let wind = (spread * slow + touch[axis] * give).clamp(-GALE, GALE);
                blade.wind[axis] = wind;
                let force = stiff * (0.075 * wind - blade.lean[axis])
                    - 0.24 * stiff.sqrt() * blade.pace[axis];
                blade.pace[axis] += force * dt + touch[axis] * 9.;
                blade.lean[axis] += blade.pace[axis] * dt;
                // Flat on the ground is as far as a blade goes.
                if blade.lean[axis].abs() > FLAT {
                    blade.lean[axis] = blade.lean[axis].clamp(-FLAT, FLAT);
                    blade.pace[axis] *= -0.2;
                }
            }
        }
    }

    /// Lifts the leaves where it blows hard, and lets them down where it does not.
    fn drift(&mut self, dt: f32) {
        let half = self.half;
        for leaf in &mut self.leaves {
            let wind = mixed(&self.field, cell((leaf.at[0], leaf.at[1]), half), |b| {
                b.wind
            });
            let blown = wind[0].hypot(wind[1]);
            if leaf.at[2] > 0.5 || blown > LIFT {
                for (speed, wind) in leaf.speed.iter_mut().zip(wind) {
                    *speed += (0.8 * wind - *speed) * 3.2 * dt;
                }
                let gust = 0.6 + 0.4 * (0.05 * leaf.at[0] + leaf.angle).sin();
                leaf.speed[2] += (1.15 * blown.min(260.) * gust - 95. - 1.8 * leaf.speed[2]) * dt;
                leaf.angle += (0.12 * leaf.speed[0] + 0.08 * leaf.speed[2]) * dt;
            } else {
                // Too low to fly: it settles the rest of the way down.
                leaf.speed = scale(leaf.speed, 1. - 7. * dt);
                leaf.at[2] *= 1. - 7. * dt;
            }
            leaf.at = add(leaf.at, scale(leaf.speed, dt));
            if leaf.at[2] <= 0. {
                leaf.at[2] = 0.;
                leaf.speed[2] = (-0.3 * leaf.speed[2]).max(0.);
                if leaf.speed[2] < 3. {
                    leaf.speed[2] = 0.;
                }
            }
            leaf.at[2] = leaf.at[2].min(CEILING);
            // One blown out of the garden comes in again on the other side.
            for (at, half) in leaf.at.iter_mut().zip([half.0, half.1]) {
                let edge = half + 8.;
                if at.abs() > edge {
                    *at = -edge * at.signum();
                }
            }
        }
    }
}

/// Where `at`, in pixels from the middle of a gap with half the size `half`, falls
/// on the grid.
fn cell(at: (f32, f32), half: (f32, f32)) -> (f32, f32) {
    let on = |at: f32, half: f32, count: usize| {
        let most = (count - 1) as f32;
        ((at / half.max(1.) + 1.) / 2. * most).clamp(0., most)
    };
    (on(at.0, half.0, COLS), on(at.1, half.1, ROWS))
}

/// What the four places round `at` on the grid come to there.
fn mixed<T>(field: &[T], at: (f32, f32), of: impl Fn(&T) -> [f32; 2]) -> [f32; 2] {
    let (x, y) = ((at.0 as usize).min(COLS - 2), (at.1 as usize).min(ROWS - 2));
    let (fx, fy) = (at.0 - x as f32, at.1 - y as f32);
    let near = |row: usize, col: usize| of(&field[row * COLS + col]);
    let across = |row: usize| {
        let (left, right) = (near(row, x), near(row, x + 1));
        [0, 1].map(|axis| left[axis] + (right[axis] - left[axis]) * fx)
    };
    let (above, below) = (across(y), across(y + 1));
    [0, 1].map(|axis| above[axis] + (below[axis] - above[axis]) * fy)
}
