//! What the garden makes of how its creatures came to be as they are.
//!
//! A change of state is a moment: the creature jumps, the bed bends away from it
//! and something goes up in its new colour. Then time tells. The longer one
//! dozes, the lower it sinks and the more the grass grows round it; finished work
//! nobody has looked at comes into bloom; and one left blocked calls for help.
//!
//! The machines' load is the wind.

use super::bed::Bed;
use crate::ambient::{
    draw::Ink,
    fleet::{NEWS, Turn},
    space::{Space, V3, add},
    stage::{TAU, clamp, fract, hash, ramp},
};
use spaceport_client::protocol::AgentStatus;

/// How fast a moment runs out over the bed, in panel pixels a second, and how
/// wide its front is.
const FRONT: f32 = 62.;
const WIDTH: f32 = 15.;
/// The petals or clods a moment throws up, and the most the bed throws up at once:
/// creatures that change together share them, down to a few each.
const THROWN: usize = 16;
const THROWN_AT_ONCE: usize = 128;
const THROWN_LEAST: usize = 4;
/// The leaves the wind carries when it is strongest.
const LEAVES: usize = 14;

/// A gust from a creature that just changed: where it stands and how long ago.
pub(super) type Gust = (V3, f32);

/// How far a creature is into a long stay, from 0 at `from` seconds to 1 at
/// `to`. Minutes count for more at first than they do later.
fn stay(turn: Option<Turn>, from: f32, to: f32) -> f32 {
    turn.map_or(0., |turn| ramp(from.ln(), to.ln(), turn.age.max(1.).ln()))
}

/// How deeply an idle creature sleeps: from two minutes to three hours.
pub(super) fn drowse(turn: Option<Turn>) -> f32 {
    stay(turn, 120., 10_800.)
}

/// How far finished work has bloomed: from a minute to half an hour.
pub(super) fn bloom(turn: Option<Turn>) -> f32 {
    stay(turn, 60., 1_800.)
}

/// How loudly a blocked creature calls: at once, then again after two minutes.
fn call(turn: Option<Turn>) -> f32 {
    let news = turn
        .and_then(Turn::news)
        .map_or(0., |age| 1. - ramp(NEWS - 1., NEWS, age));
    news.max(0.8 * stay(turn, 120., 300.))
}

/// How much of a sprout is up: all of it, unless it is only now growing.
pub(super) fn grown(turn: Option<Turn>) -> f32 {
    turn.and_then(Turn::news)
        .map_or(1., |age| ramp(0.2, 1.8, age))
}

/// How high a creature that just changed is off the ground: three bounces, each
/// lower than the last.
pub(super) fn bounce(turn: Option<Turn>) -> f32 {
    turn.and_then(Turn::news).map_or(0., |age| {
        11. * (4.2 * age).sin().abs() * (1. - ramp(0.2, 2.2, age))
    })
}

impl Bed {
    /// How the gusts lean something at `at`, and how hard, from -1 to 1.
    pub(super) fn gusts(&self, at: V3) -> f32 {
        self.gusts
            .iter()
            .map(|&(from, age)| {
                let (dx, dz) = (at[0] - from[0], (at[2] - from[2]) / 1.4);
                let off = (dx.hypot(dz) - FRONT * age) / WIDTH;
                (-off * off).exp() * (1. - ramp(1.2, 3., age)) * dx.signum()
            })
            .sum::<f32>()
            .clamp(-1., 1.)
    }

    /// What goes up about a creature the moment it changes.
    pub(super) fn moment(
        &self,
        space: &mut Space,
        foot: V3,
        status: AgentStatus,
        turn: Option<Turn>,
    ) {
        if status == AgentStatus::Blocked {
            self.call_out(space, foot, call(turn));
        }
        let Some(age) = turn.and_then(Turn::news) else {
            return;
        };
        let ink = match status {
            AgentStatus::Blocked => Ink::Blocked,
            AgentStatus::Working => Ink::Working,
            AgentStatus::Idle => Ink::Idle,
            AgentStatus::Done => Ink::Done,
            AgentStatus::Unknown => Ink::Unknown,
        };
        for ring in 0..2 {
            let f = (age - 0.35 * ring as f32) / 1.3;
            if (0. ..1.).contains(&f) {
                let wide = 7. + 30. * f;
                Self::hoop(space, foot, wide, (0.6 * (1. - f), 1.6), ink);
            }
        }
        match status {
            AgentStatus::Done => self.petals(space, foot, age),
            AgentStatus::Working => self.clods(space, foot, age),
            _ => {}
        }
    }

    /// How many petals or clods each creature that just changed throws up.
    fn thrown(&self) -> usize {
        (THROWN_AT_ONCE / self.gusts.len().max(1)).clamp(THROWN_LEAST, THROWN)
    }

    /// Petals thrown up over finished work, which flutter down.
    fn petals(&self, space: &mut Space, foot: V3, age: f32) {
        let thrown = self.thrown();
        for n in 0..thrown {
            let seed = |k: i32| hash(n as i32, k + 320);
            let f = age / (1.7 + 0.9 * seed(1));
            if f >= 1. {
                continue;
            }
            let angle = TAU * (n as f32 + seed(2)) / thrown as f32;
            let out = (12. + 20. * seed(3)) * (1. - (1. - f).powi(2));
            // Up at once, then slowly down.
            let up = 16. + (22. + 14. * seed(4)) * (1. - (1. - 2.4 * f).powi(2)).max(-0.7);
            let sway = 2.5 * (9. * f + TAU * seed(5)).sin();
            let at = Self::over(
                Self::along(foot, out * angle.cos() + sway, out * angle.sin()),
                up.max(1.),
            );
            let spin = TAU * (seed(6) + 1.5 * f);
            let petal = [0., 1., 2., 3.].map(|k: f32| {
                let r = if k % 2. == 0. { 3.1 } else { 1.5 };
                let (sin, cos) = (spin + TAU * k / 4.).sin_cos();
                add(at, [r * cos, r * sin, 0.])
            });
            let a = 1. - ramp(0.7, 1., f);
            let ink = if n.is_multiple_of(3) {
                Ink::Primary
            } else {
                Ink::Done
            };
            space.sheet(&petal, 0.75 * a, ink);
            space.line(&petal, 0.5 * a, 0.8, ink);
        }
    }

    /// Dust kicked out as a creature sets off to work.
    fn clods(&self, space: &mut Space, foot: V3, age: f32) {
        let thrown = self.thrown();
        for n in 0..thrown {
            let seed = |k: i32| hash(n as i32, k + 340);
            let f = age / (0.7 + 0.5 * seed(1));
            if f >= 1. {
                continue;
            }
            let angle = TAU * (n as f32 + seed(2)) / thrown as f32;
            let out = 5. + 22. * f * (0.5 + seed(3));
            let up = 26. * seed(4) * f * (1. - f);
            let at = Self::over(Self::along(foot, out * angle.cos(), out * angle.sin()), up);
            space.dot(at, 1.4 + 1.4 * f, 0.55 * (1. - f), Ink::Working);
        }
    }

    /// The mark a blocked creature raises over its head, `loud` from 0 to 1.
    fn call_out(&self, space: &mut Space, foot: V3, loud: f32) {
        if loud <= 0.01 {
            return;
        }
        let bob = 1.4 * (TAU * 6. * self.t).sin();
        let at = |up: f32| Self::over(foot, 25. + bob + up);
        space.line(&[at(3.4), at(11.)], 0.6 * loud, 2.6, Ink::Blocked);
        space.dot(at(0.), 2., 0.6 * loud, Ink::Blocked);
    }

    /// Grass that has grown round a creature nobody has woken, and at last a
    /// flower.
    pub(super) fn overgrow(&self, space: &mut Space, foot: V3, deep: f32) {
        if deep <= 0. {
            return;
        }
        for n in 0..9 {
            let seed = |k: i32| hash(n, k + 360);
            let shown = clamp(deep * 11. - n as f32);
            let across = 2.2 * (n - 4) as f32 + 1.5 * (seed(1) - 0.5);
            let root = Self::along(foot, across, 5. - 0.35 * across.abs());
            let tall = (6. + 6. * seed(2)) * deep * shown;
            let lean = 0.35 * across + 1.2 * (TAU * (2. * self.t + seed(3))).sin();
            let blade = [0., 0.5, 1.]
                .map(|up: f32| Self::over(add(root, [lean * up * up, 0., 0.]), tall * up));
            space.line(&blade, 0.6 * shown, 1.2, Ink::Primary);
        }
    }

    /// The bloom on a sprout, open from 0 to 1.
    pub(super) fn blossom(space: &mut Space, at: V3, open: f32, light: f32) {
        if open <= 0.01 {
            return;
        }
        for petal in 0..5 {
            let angle = TAU * (petal as f32 / 5. - 0.25);
            let tip = |r: f32, turn: f32| {
                let (sin, cos) = (angle + turn).sin_cos();
                add(at, [open * r * cos, open * r * sin, 0.])
            };
            let leaf = [at, tip(3., -0.5), tip(4.6, 0.), tip(3., 0.5)];
            space.sheet(&leaf, light, Ink::Done);
            space.line(&leaf[1..], light, 0.9, Ink::Done);
        }
    }

    /// Leaves on the wind the machines raise.
    pub(super) fn leaves(&self, space: &mut Space) {
        for n in 0..LEAVES {
            let shown = clamp(self.load * LEAVES as f32 - n as f32);
            if shown <= 0. {
                return;
            }
            let seed = |k: i32| hash(n as i32, k + 380);
            let f = fract(seed(1) + (2 + n % 2) as f32 * self.t);
            let dip = (TAU * (2. * f + seed(3))).sin();
            let at = (
                self.middle.0 + self.half.0 * (2.3 * f - 1.15),
                self.middle.1 + self.half.1 * (1.5 * seed(2) - 0.75 + 0.1 * dip),
            );
            let at = Self::over(self.ground(at), 14. + 7. * dip);
            let (sin, cos) = (TAU * (3. * f + seed(4))).sin_cos();
            let leaf = [(3.6, 0.), (0., 1.5), (-3.6, 0.), (0., -1.5)]
                .map(|(x, y)| add(at, [x * cos - y * sin, x * sin + y * cos, 0.]));
            let a = shown * ramp(0., 0.1, f) * (1. - ramp(0.9, 1., f));
            space.sheet(&leaf, 0.7 * a, Ink::Primary);
            let back = add(at, [-9., 1.5 * dip, 0.]);
            space.line(&[back, at], 0.35 * a, 0.8, Ink::Primary);
        }
    }
}
