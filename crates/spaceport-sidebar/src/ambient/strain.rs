//! What the instruments share when the machines are under load: the light
//! that jumps between two places of a figure driven too hard, and what it throws
//! off.
//!
//! Each figure says for itself what else gives. All of them answer load with how
//! far things go and how bright they are, never with how fast the loop runs, so
//! a change of load moves nothing out of its place in the loop, and at no load
//! each is exactly the figure it was.

use crate::ambient::{
    draw::Ink,
    space::{Space, V3, add, dot, scale, sub},
    stage::{TAU, fract, hash, ramp},
};
use core::f32::consts::PI;

/// The arcs that may stand at once, the points along each, and how often in a
/// loop each strikes: three strikes a second between them, which is as often as
/// anything may safely flash.
const ARCS: usize = 3;
const KINKS: usize = 7;
const STRIKES: f32 = 12.;

/// One strike of an arc: which of the loop's it is, which arc makes it, and
/// numbers from 0 to 1 that are its own.
pub(in crate::ambient) struct Strike {
    pub(in crate::ambient) beat: usize,
    pub(in crate::ambient) arc: usize,
}

impl Strike {
    pub(in crate::ambient) fn seed(&self, k: i32) -> f32 {
        hash((self.beat * 11 + self.arc) as i32, k + 140)
    }

    /// One of `n` things, by seed `k`.
    pub(in crate::ambient) fn pick(&self, k: i32, n: usize) -> usize {
        ((self.seed(k) * n as f32) as usize).min(n.saturating_sub(1))
    }
}

/// Arcs `t` of the way through the loop, past a third of the way up the load,
/// between the two places `ends` names for each strike. Seeds 1 to 4 are left
/// for it to choose them by.
pub(in crate::ambient) fn arcs(
    space: &mut Space,
    t: f32,
    load: f32,
    ends: impl Fn(&Strike) -> (V3, V3),
) {
    let strength = ramp(0.35, 1., load);
    for arc in 0..ARCS {
        let along = STRIKES * t + arc as f32 / ARCS as f32;
        let strike = Strike {
            beat: along as usize % STRIKES as usize,
            arc,
        };
        if strike.seed(0) > strength {
            continue;
        }
        let (from, to) = ends(&strike);
        let way = sub(to, from);
        let wide = (0.4 * dot(way, way).sqrt()).min(15.);
        let points: [V3; KINKS] = core::array::from_fn(|k| {
            let f = k as f32 / (KINKS - 1) as f32;
            let off = wide * (PI * f).sin();
            let kick = |axis: i32| off * (strike.seed(5 + 3 * k as i32 + axis) - 0.5);
            add(add(from, scale(way, f)), [kick(0), kick(1), kick(2)])
        });
        let a = strength * (1. - fract(along)).powi(2);
        space.line(&points, 0.35 * a, 3.4, Ink::Primary);
        space.line(&points, 0.6 * a, 1.3, Ink::Muted);
        space.lamp(to, 9., 0.6 * a, Ink::Muted);
    }
}

/// A train of beats, a whole one to each 1 of `along`: 1 on each, and nearly
/// nothing between them the `sharper` they are. It closes with the loop when
/// `along` takes in a whole number of loops.
pub(in crate::ambient) fn beats(along: f32, sharper: i32) -> f32 {
    (0.5 + 0.5 * (TAU * along).cos()).powi(sharper)
}

/// One of the things a figure throws off, with numbers from 0 to 1 of its own.
pub(in crate::ambient) struct Fleck {
    pub(in crate::ambient) n: usize,
}

impl Fleck {
    pub(in crate::ambient) fn seed(&self, k: i32) -> f32 {
        hash(self.n as i32, k + 290)
    }
}

/// `count` streaks of light that a figure under `load` throws off or sends round
/// itself, each flying three times in a loop along the way `path` gives it, from
/// 0 where it sets out to 1 where it is gone.
pub(in crate::ambient) fn flung(
    space: &mut Space,
    t: f32,
    load: f32,
    count: usize,
    path: impl Fn(&Fleck, f32) -> V3,
) {
    if load <= 0. {
        return;
    }
    for n in 0..count {
        let fleck = Fleck { n };
        let gone = fract(3. * t + fleck.seed(0));
        let trail = [0.12, 0.06, 0.].map(|back| path(&fleck, (gone - back).max(0.)));
        let a = 0.6 * load * ramp(0., 0.1, gone) * ramp(1., 0.55, gone);
        space.line(&trail, a, 2., Ink::Muted);
    }
}
