//! What every Night Shift study shares beyond the bench: the arithmetic the
//! handoff's studies all use, the status mark, the star field, and the bays a
//! roomy gap earns a study that opens more than one module.

use super::super::{
    census::Census,
    draw::{self, G, Ink, Part},
    stage::{self, TAU},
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

/// `p` with its first point repeated at the end: the outline a study lists once
/// round, closed so its stroke meets itself.
pub(super) fn closed(p: &[(f32, f32)]) -> Vec<(f32, f32)> {
    let mut out = Vec::with_capacity(p.len() + 1);
    out.extend_from_slice(p);
    out.extend(p.first().copied());
    out
}

/// A regular polygon of `n` sides `r` across from `at`, its first point turned
/// by `a` and its last repeating it: the handoff's `polygon`, which walks a
/// whole turn in `n` steps rather than in a turn a step.
pub(super) fn polygon(at: (f32, f32), r: f32, n: usize, a: f32) -> Vec<(f32, f32)> {
    stage::sample(n, |step, _| draw::polar(at.0, at.1, r, a + TAU * step))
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

/// The mark one counted agent is drawn as, `r` across at `at`: a pair of bars
/// for blocked, a chevron for working, a dash for idle, a diamond for done and a
/// square for unknown.
///
/// Each is drawn twice — a structural keyline in the figure's own ink and the
/// status ink over it — so the five stay apart in a single-ink theme, where the
/// row colours carry no meaning. The mark stands for a counted agent and never
/// for a particular one.
pub(super) fn mark(b: &Bench, g: &mut G, at: (f32, f32), r: f32, status: AgentStatus, a: f32) {
    let (x, y) = at;
    match status {
        AgentStatus::Blocked => {
            for s in SIDES {
                b.rect(
                    g,
                    (x + (s * 0.43 - 0.21) * r - 0.78, y - r - 0.75),
                    (0.42 * r + 1.56, r * 2. + 1.5),
                    0.58 * a,
                    Ink::Primary,
                );
            }
        }
        AgentStatus::Working => {
            let chevron = [
                (x - r * 0.55, y - r),
                (x + r * 0.6, y),
                (x - r * 0.55, y + r),
            ];
            b.path(g, &chevron, 0.56 * a, 3.35, Ink::Primary);
        }
        AgentStatus::Idle => {
            b.line(g, (x - r, y), (x + r, y), a * 0.6, 3.55, Ink::Primary);
        }
        AgentStatus::Done => {
            let diamond = polygon(at, r, 4, 0.);
            b.path(g, &diamond, a * 0.59, 2.94, Ink::Primary);
        }
        AgentStatus::Unknown => {
            b.dot(g, at, r * 1.3 + 1.9, a * 0.57, Ink::Primary);
        }
    }
    let tint = ink(status);
    match status {
        AgentStatus::Blocked => {
            for s in SIDES {
                b.rect(
                    g,
                    (x + s * 0.43 * r - r * 0.21, y - r),
                    (0.42 * r, r * 2.),
                    0.6 * a,
                    tint,
                );
            }
        }
        AgentStatus::Working => {
            let chevron = [
                (x - r * 0.55, y - r),
                (x + r * 0.6, y),
                (x - r * 0.55, y + r),
            ];
            b.path(g, &chevron, 0.6 * a, 1.7, tint);
        }
        AgentStatus::Idle => {
            b.line(g, (x - r, y), (x + r, y), a * 0.6, 1.9, tint);
        }
        AgentStatus::Done => {
            let diamond = polygon(at, r, 4, 0.);
            b.path(g, &diamond, a * 0.6, 1.35, tint);
        }
        AgentStatus::Unknown => {
            b.dot(g, at, r * 1.3, a * 0.57, tint);
        }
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

/// One module of a study that fills the gap's major axis with linked bays: where
/// it sits in the bench, how much room the bay is given, and the marks it
/// carries.
pub(super) struct Bay {
    /// The bay's place in the run, taken from the panel's top or left.
    pub(super) i: usize,
    /// How much of the major axis the bay is given.
    pub(super) step: f32,
    /// Whether the run runs down the panel rather than across it.
    pub(super) v: bool,
    /// The bay's origin across the bench.
    pub(super) x: f32,
    /// The bay's origin down the bench.
    pub(super) y: f32,
    /// The marks the bay's own agents are drawn as.
    pub(super) c: Slice,
}

/// The bays a study with `pitch`-tall modules fits along the gap's major axis, up
/// to `max_bays`: a taller room or a wider panel buys another module at a whole
/// threshold, so extra space changes the figure's topology in steps rather than
/// stretching it.
pub(super) fn bays(b: &Bench, pitch: f32, max_bays: f32) -> Vec<Bay> {
    let vertical = b.y >= b.x;
    let across = if vertical { b.y } else { b.x };
    let n = count(2. * across / pitch + 0.42, 1., max_bays) as usize;
    let step = (across * 2. - 14.) / n as f32;
    (0..n)
        .map(|i| {
            let offset = (i as f32 - (n as f32 - 1.) / 2.) * step;
            Bay {
                i,
                step,
                v: vertical,
                x: if vertical { 0. } else { offset },
                y: if vertical { offset } else { 0. },
                c: slice(b.c, i, n),
            }
        })
        .collect()
}

/// The spine between the bays of a study that opens more than one: a bracket
/// across each seam, and the lamp that travels along it as the fleet works.
pub(super) fn connectors(b: &Bench, g: &mut G, bays: &[Bay], span: f32) {
    for bay in bays.iter().skip(1) {
        let gap = bay.step * 0.5;
        let centre = if bay.v { bay.y - gap } else { bay.x - gap };
        let at = |d: f32, h: f32| {
            if bay.v {
                (h, centre + d)
            } else {
                (centre + d, h)
            }
        };
        for s in SIDES {
            let bracket = [
                at(-span, s * 25.),
                at(-span * 0.38, s * 10.),
                at(span * 0.38, s * 10.),
                at(span, s * 25.),
            ];
            b.path(g, &bracket, 0.32, 0.95, Ink::Primary);
            b.line(
                g,
                at(-span, s * 4.),
                at(span, s * 4.),
                0.36,
                1.3,
                Ink::Muted,
            );
        }
        let lamp = at((span - 4.) * b.sway(bay.i as f32, 2), 0.);
        b.light(g, lamp, 4., 0.56, Ink::Muted);
    }
}

/// A shape a fleet mark is drawn with in its own status ink: the ink the mark's
/// row draws, and — because only the figure's two structural inks take the
/// glow — at the opacity the handoff gives a status mark whatever the load.
pub(super) fn tinted_path(
    b: &Bench,
    g: &mut G,
    p: &[(f32, f32)],
    a: f32,
    width: f32,
    k: Option<AgentStatus>,
) {
    match k {
        Some(status) => b.path(g, p, a, width, ink(status)),
        None => b.bare_path(g, p, a, width),
    }
}

/// The area `p` encloses, in the mark's own status ink, as [`tinted_path`] draws
/// a stroke; a place with no agent in it takes the figure's own ink and no glow,
/// which is how `core.js` draws a shape whose slot holds no status.
pub(super) fn tinted_fill(b: &Bench, g: &mut G, p: &[(f32, f32)], a: f32, k: Option<AgentStatus>) {
    match k {
        Some(status) => b.fill(g, p, a, ink(status)),
        None => b.bare_fill(g, p, a),
    }
}

/// A rectangle in the mark's own status ink, clipped to the panel and the gap
/// as every rectangle of the handoff is; a place with no agent in it takes the
/// figure's own ink and no glow.
pub(super) fn tinted_rect(
    b: &Bench,
    g: &mut G,
    at: (f32, f32),
    size: (f32, f32),
    a: f32,
    k: Option<AgentStatus>,
) {
    match k {
        Some(status) => b.rect(g, at, size, a, ink(status)),
        None => b.bare_rect(g, at, size, a),
    }
}
