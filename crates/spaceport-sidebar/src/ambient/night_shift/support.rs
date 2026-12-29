//! What every Night Shift study shares beyond the bench and the stand: the ink a
//! status is drawn in, the star field, and the share of the fleet one figure of
//! several carries.

use super::super::{
    census::Census,
    draw::{G, Ink, Part},
    stage,
};
use super::bench::Bench;
use spaceport_client::protocol::AgentStatus;

/// The two directions a figure is drawn to both sides of its centre line in:
/// `core.js`'s `sign`, which every seal, wing and wake loops over.
pub(super) const SIDES: [f32; 2] = [-1., 1.];

/// `n` rounded down and held between `lo` and `hi`: the handoff's `count`, which
/// turns a share of the room into a whole number of parts so a study gains one
/// at a threshold rather than stretching them all.
pub(super) fn count(n: f32, lo: f32, hi: f32) -> f32 {
    n.floor().clamp(lo, hi)
}

/// How excited `x` phases into a beat is, in 0..1: a narrow crest over a long
/// trough, which is what makes a lamp flash and a bubble rise.
///
/// The angle is taken in f64 and rounded once, because the handoff's own cosine
/// is f64 and a beat is indexed by a long run — a star's place in the canopy, a
/// mote's in the silt — where f32 arithmetic drifts from it by enough to change
/// a mark's alpha in its fourth decimal.
pub(super) fn peak(x: f64) -> f32 {
    (0.5 + 0.5 * x.cos()).powf(5.) as f32
}

/// The row ink an agent's status is drawn in: the same ink the agent's own row
/// draws its dot in, so a mark in the gap means what the dot beside the row
/// means rather than a colour of its own.
pub(super) fn ink(status: AgentStatus) -> Ink {
    match status {
        AgentStatus::Blocked => Ink::Blocked,
        AgentStatus::Working => Ink::Working,
        AgentStatus::Idle => Ink::Idle,
        AgentStatus::Done => Ink::Done,
        AgentStatus::Unknown => Ink::Unknown,
    }
}

/// A canopy of `n` fixed stars between `top` and `bottom` in the bench, only
/// their luminance changing with the loop: the family's own atmosphere, drawn
/// behind every study that shows a sky.
pub(super) fn stars(b: &Bench, g: &mut G, n: usize, top: f32, bottom: f32) {
    let (x_max, q) = (b.x, b.q);
    g.part(Part::Atmosphere, |g| {
        for j in 0..n {
            let j = j as i32;
            let x = (stage::hash(j, 15) * 2. - 1.) * x_max;
            let y = top + (bottom - top) * stage::hash(j, 8);
            let a = 0.1 + 0.32 * peak(2. * f64::from(q) + f64::from(j) * 2.41);
            b.dot(g, (x, y), 1.1 + stage::hash(j, 6) * 1.3, a, Ink::Primary);
            if j % 17 == 1 {
                b.line(g, (x - 3., y), (x + 3., y), a * 0.8, 0.85, Ink::Muted);
            }
        }
    });
}

/// The marks one module of a study draws: every `n`th of the census's, so a
/// study that opens several modules divides the fleet between them with no
/// agent in two places and none left out of the figure altogether.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Slice {
    slots: Vec<AgentStatus>,
}

impl Slice {
    /// The marks the module lists, blocked first as the census holds them.
    pub(super) fn slots(&self) -> &[AgentStatus] {
        &self.slots
    }

    /// The status of the mark at `j`, or `None` where the module holds no agent
    /// at that place.
    pub(super) fn get(&self, j: usize) -> Option<AgentStatus> {
        self.slots.get(j).copied()
    }

    /// How many marks the module lists.
    pub(super) fn total(&self) -> usize {
        self.slots.len()
    }

    /// How many of the module's agents the fleet reports in `status`.
    pub(super) fn count(&self, status: AgentStatus) -> usize {
        self.slots.iter().filter(|held| **held == status).count()
    }

    /// How many of the module's agents are blocked.
    pub(super) fn blocked(&self) -> usize {
        self.count(AgentStatus::Blocked)
    }
}

/// The `i`th of `n` modules' marks of `c`.
pub(super) fn slice(c: &Census, i: usize, n: usize) -> Slice {
    marks(c.slots(), i, n)
}

/// The `i`th of `n` modules of `marks`, so a study that divides each of its
/// columns again between its folds splits the fleet without repeating an agent.
pub(super) fn marks(marks: &[AgentStatus], i: usize, n: usize) -> Slice {
    Slice {
        slots: marks.iter().skip(i).step_by(n.max(1)).copied().collect(),
    }
}
