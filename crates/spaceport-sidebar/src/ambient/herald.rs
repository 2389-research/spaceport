//! The moment an agent changes state, on the mark a study draws it as: rings go
//! out from the mark in its new ink, and work that finished or began throws
//! sparks. A study marks a count and never a particular agent, so the moment is
//! shown on the last marks of the state the agents came to, which are the ones the
//! changes added. Each state's changes are marked apart, so work that finishes
//! never hides an agent that blocks.
//!
//! It is drawn where the mark is, over the figure, and says nothing the mark
//! does not say already.

use super::{
    draw::Ink,
    stage::{TAU, hash, ramp},
};
use spaceport_client::protocol::AgentStatus;

/// How long a ring and a spark last, in seconds.
const RING: f32 = 1.5;
const SPARK: f32 = 1.3;
/// How far past the mark they go, in the study's own units.
const REACH: f32 = 27.;
const SPARKS: usize = 9;

/// One stroke of the moment: its points, how strong it is and how wide.
pub(super) struct Stroke {
    pub points: Vec<(f32, f32)>,
    pub a: f32,
    pub width: f32,
    pub ink: Ink,
}

/// How much larger than itself a mark stands `age` seconds after its change.
pub(super) fn swell(age: f32) -> f32 {
    1. + 0.9 * ramp(0., 0.12, age) * (1. - ramp(0.25, 1.1, age))
}

/// Everything about a mark `r` out at `at`, `age` seconds after its agent came to
/// `status`.
pub(super) fn strokes(at: (f32, f32), r: f32, status: AgentStatus, age: f32) -> Vec<Stroke> {
    let ink = super::bench::status_ink(status);
    let round = |r: f32, turn: f32| (at.0 + r * turn.cos(), at.1 + r * turn.sin());
    // Blocked asks for something, so it alone rings three times.
    let rings = if status == AgentStatus::Blocked { 3 } else { 2 };
    let mut out: Vec<Stroke> = (0..rings)
        .filter_map(|n| {
            let f = (age - 0.4 * n as f32) / RING;
            (0. ..1.).contains(&f).then(|| Stroke {
                points: (0..=20)
                    .map(|k| round(r + REACH * (1. - (1. - f).powi(2)), TAU * k as f32 / 20.))
                    .collect(),
                a: 0.58 * (1. - f),
                width: 1.9 - 0.8 * f,
                ink,
            })
        })
        .collect();
    let f = age / SPARK;
    if !matches!(status, AgentStatus::Done | AgentStatus::Working) || !(0. ..1.).contains(&f) {
        return out;
    }
    for n in 0..SPARKS {
        let turn = TAU * (n as f32 + 0.6 * hash(n as i32, 401)) / SPARKS as f32;
        let far = r + REACH * (0.7 + 0.6 * hash(n as i32, 402)) * (1. - (1. - f).powi(3));
        // Finished work goes up and falls; work that began runs straight out.
        let fall = if status == AgentStatus::Done {
            16. * f * f
        } else {
            0.
        };
        let ends = [far - 5. * (1. - f), far].map(|r| {
            let (x, y) = round(r, turn);
            (x, y + fall)
        });
        out.push(Stroke {
            points: ends.to_vec(),
            a: 0.58 * (1. - ramp(0.5, 1., f)),
            width: 1.7,
            ink,
        });
    }
    out
}
