//! The drawing bench the Nearfield and the Far Reach studies share: the handoff's
//! unit space, where one local unit is the same number of panel pixels on both
//! axes, so a keyway's bow stays round and a circle stays circular in a gap
//! shallower than the span a study is composed for; and the status mark every one of
//! them lays down for a counted agent.
//!
//! Every draw a study makes is placed through here, and every opacity it passes
//! is the census's, so the fleet lifts the figure exactly once. `core.js` maps a
//! local point through one isotropic scale `U`; the [`Unit`] the census measures
//! with gives that scale, and a study's own x and y are carried into it by
//! [`Bench::point`] before the stage lays them out.
//!
//! A bench nests: [`Bench::inset`] is the handoff's `inset()`, which lays a bay
//! out at its own origin and scale inside the one it sits in, so a study that
//! opens several modules — or draws one body within another — writes each
//! frame's geometry once.
//!
//! Everything here is measured in `f64` and rounded to the painter's `f32` only
//! as a shape is pushed, so a mark carried through several nested frames lands
//! where its own numbers put it.
//!
//! The marks are the fleet's: one per counted agent, in the ink the rows draw
//! that state in, and each carries a structural keyline so a single-ink panel
//! still tells a blocked agent from a working one by shape. The solids a study
//! stands them on come from [`space`](super::space) through [`show`].

use super::{
    census::{Census, Unit},
    draw::{G, Ink},
    space::Space,
};
use spaceport_client::protocol::AgentStatus;

pub(super) mod solid;

/// A full turn in radians: `core.js`'s `T`. Every angle in a study is a share of
/// it, so the loop closes without a seam.
pub(super) const TURN: f64 = std::f64::consts::TAU;

/// The two directions a figure is drawn to both sides of its centre line in, left
/// and right or up and down: `core.js`'s `sign`, the pair every mirrored or
/// symmetric mark of the handoff is drawn in.
pub(super) const SIGN: [f64; 2] = [-1., 1.];

/// The census a frame reads and the bench it draws on.
///
/// The bench is a value, not a borrow: a study passes it down to its helpers and
/// an inset figure builds its own from it, exactly as `core.js`'s studies pass
/// `g` and `inset()` copies it.
#[derive(Clone, Copy)]
pub(super) struct Bench<'a> {
    /// The fleet counted: the marks a figure lays out, and the glow its
    /// structure takes from how hard the fleet is working.
    census: &'a Census,
    /// The one scale a local unit is worth in the panel.
    unit: Unit,
    /// The gap's half-width and half-height in local units: the handoff's `X`
    /// and `Y`, which every count and every layout reads.
    half: (f64, f64),
    /// How much of the panel's own detail the room and the width admit, in 0..1:
    /// `core.js`'s `fine`, which thins a study's close-set detail in a cramped
    /// gap or a narrow panel. It is an opacity and nothing else.
    fine: f64,
    /// Where the frame a study is drawing in sits in the gap's own local units.
    at: (f64, f64),
    /// How large that frame's unit is, against the gap's.
    scale: f64,
}

impl<'a> Bench<'a> {
    /// The bench a frame is drawn on: `census` counted, laid out in `unit`, in a
    /// gap whose half-width and half-height are `half` local units, with `fine`
    /// of the panel's own detail showing.
    pub(super) fn new(census: &'a Census, unit: Unit, half: (f64, f64), fine: f64) -> Self {
        Self {
            census,
            unit,
            half,
            fine,
            at: (0., 0.),
            scale: 1.,
        }
    }

    /// This bench carried to a frame `at` local units from the gap's middle and
    /// `scale` times its size: how a study draws one bay, or one body, in the
    /// numbers it was drawn to. Only the geometry moves — the marks, the sway
    /// and the census are the gap's whichever frame a figure sits in.
    pub(super) fn inset(self, at: (f64, f64), scale: f64) -> Self {
        Self { at, scale, ..self }
    }

    /// The gap's half-width in local units: the handoff's `X`.
    pub(super) fn across(self) -> f64 {
        self.half.0
    }

    /// The gap's half-height in local units: the handoff's `Y`.
    pub(super) fn down(self) -> f64 {
        self.half.1
    }

    /// Whether the panel is as narrow as a sidebar, whose frames have half a wide
    /// panel's budget: a figure that repeats across opens fewer of itself in one.
    pub(super) fn narrow(self) -> bool {
        2. * self.half.0 * f64::from(self.unit.u) < 400.
    }

    /// How much of the panel's own detail it admits, in 0..1: `core.js`'s
    /// `fine`.
    pub(super) fn fine(self) -> f64 {
        self.fine
    }

    /// How hard the fleet is working, in 0..1.
    pub(super) fn load(self) -> f64 {
        f64::from(self.census.load())
    }

    /// Every mark the census lays out, blocked first and forty at most.
    pub(super) fn marks(self) -> Slice<'a> {
        Slice::part(self.census, 0, 1)
    }

    /// The `i`th of `n` modules' marks: `core.js`'s `partition()`, which hands
    /// module `i` of `n` every `n`th mark from `i` on, so the modules' shares are
    /// disjoint and an empty one draws nothing rather than repeating a
    /// neighbour's agents. It is how a study that opens several modules gives each
    /// one a share of the fleet of its own.
    pub(super) fn partition(self, i: usize, n: usize) -> Slice<'a> {
        Slice::part(self.census, i, n)
    }

    /// How many agents the fleet reports in `status`, over the whole fleet: what
    /// a study reads to light a warning mark its margins have room for.
    pub(super) fn count(self, status: AgentStatus) -> usize {
        self.census.count(status)
    }

    /// Every agent the fleet lists, however many of them the census draws a mark
    /// for.
    pub(super) fn population(self) -> usize {
        self.census.total()
    }

    /// A local `(x, y)` as the frame it is drawn in has it, carried into the
    /// bench's own units and ready for the stage.
    pub(super) fn point(self, at: (f64, f64)) -> (f32, f32) {
        let x = self.at.0 + at.0 * self.scale;
        let y = self.at.1 + at.1 * self.scale;
        (self.unit.x(x as f32), self.unit.y(y as f32))
    }

    /// A positive local `width` in the same units as [`Bench::point`], which the
    /// stage then scales, so a stroke thickens with the figure it draws.
    fn width(self, width: f64) -> f32 {
        self.unit.width((width * self.scale) as f32)
    }

    /// A local `size` as [`G::shaded_rect`] takes one: both extents in the item
    /// space the stage scales, so a square of the gap's own units lands square
    /// whichever axis it is laid out along.
    pub(super) fn size(self, size: (f64, f64)) -> (f32, f32) {
        (
            self.unit.x((size.0 * self.scale) as f32),
            self.unit.y((size.1 * self.scale) as f32),
        )
    }
}

/// A share of the census's marks: `core.js`'s `partition`, which hands module `i`
/// of `n` every `n`th mark from `i` on, so the modules' shares are disjoint and
/// an empty one draws nothing rather than repeating a neighbour's agents.
#[derive(Clone, Copy)]
pub(super) struct Slice<'a> {
    slots: &'a [AgentStatus],
    at: usize,
    stride: usize,
}

impl<'a> Slice<'a> {
    /// Every `stride`th mark from `at`.
    fn part(census: &'a Census, at: usize, stride: usize) -> Self {
        Self {
            slots: census.slots(),
            at,
            stride: stride.max(1),
        }
    }

    /// How many marks the share holds.
    pub(super) fn len(self) -> usize {
        self.slots
            .len()
            .saturating_sub(self.at)
            .div_ceil(self.stride)
    }

    /// The `j`th mark of the share.
    pub(super) fn get(self, j: usize) -> AgentStatus {
        self.slots[self.at + j * self.stride]
    }
}

/// `n` with its fraction dropped, held between `lo` and `hi`: the handoff's
/// `count`, which every layout derives its station, column, row and module counts
/// with.
///
/// A study derives its bound from the gap's own extents, and those carry the
/// stage's `f32` scales, so a bound the handoff measures as a whole number can
/// land a millionth either side of it here. A bound that close to a whole number
/// counts as that number: the alternative is one extra station in a gap whose
/// ratio happens to make the count exact.
pub(super) fn count(n: f64, lo: usize, hi: usize) -> usize {
    let whole = n.round();
    let snap = if (n - whole).abs() <= n.abs() * 3e-7 {
        whole
    } else {
        n
    };
    (snap.floor().max(lo as f64).min(hi as f64)) as usize
}

/// `x` held between 0 and 1.
pub(super) fn clamp(x: f64) -> f64 {
    x.clamp(0., 1.)
}

/// A smoothstep: 0 at or below `a`, 1 at or above `b`, and level at both ends.
pub(super) fn ramp(a: f64, b: f64, x: f64) -> f64 {
    let x = clamp((x - a) / (b - a));
    x * x * (3. - 2. * x)
}

/// `n` steps from 0 to 1 inclusive, each with its index: a curve as the list of
/// points a study draws. One step still gives one point.
pub(super) fn sample(n: usize, at: impl Fn(f64, usize) -> (f64, f64)) -> Vec<(f64, f64)> {
    let n = n.max(1);
    (0..=n).map(|i| at(i as f64 / n as f64, i)).collect()
}

/// A closed shape of `n` sides about `at`, `r` out, turned `angle` radians: a
/// diamond at four — the handoff's done mark and a reed's head.
pub(super) fn polygon(at: (f64, f64), r: f64, n: usize, angle: f64) -> Vec<(f64, f64)> {
    sample(n, |f, _| {
        let turn = angle + TURN * f;
        (at.0 + r * turn.cos(), at.1 + r * turn.sin())
    })
}

/// The local `points` drawn as one stroke `width` wide, or as the area they
/// enclose when `width` is zero, at the opacity the fleet's load leaves them:
/// [`G::shaded`]'s draw, reached through the bench's units and the census's glow.
pub(super) fn path(g: &mut G, bench: Bench, points: &[(f64, f64)], a: f64, width: f64, ink: Ink) {
    // The handoff drops a shape this faint before it reaches the painter, so a
    // near-zero term costs nothing either way.
    if a <= 0.001 || points.len() < 2 {
        return;
    }
    let alpha = if width > 0. {
        bench.census.opacity(a as f32, ink)
    } else {
        bench.census.fill(a as f32, ink)
    };
    let drawn = points.iter().map(|&at| bench.point(at)).collect::<Vec<_>>();
    // The handoff's floor is on a shape's own opacity, which the guard above
    // already asked; the painter's own floor on the lit alpha would drop a faint
    // mark the handoff's frame still holds (snowpack at the 60 px gap).
    g.shaded(
        &drawn,
        alpha,
        if width > 0. { bench.width(width) } else { 0. },
        ink,
    );
}

/// The solids of `space` drawn in the bench's own frame, at the opacity the
/// fleet's load leaves them: how a study in 3D sits in a bay.
pub(super) fn show(g: &mut G, bench: Bench, space: Space) {
    let census = bench.census;
    space
        .relit(|a, ink, face| {
            if face {
                census.fill(a, ink)
            } else {
                census.opacity(a, ink)
            }
        })
        .draw_through(
            g,
            |(x, y)| bench.point((f64::from(x), f64::from(y))),
            bench.width(1.),
        );
}

/// One straight stroke from `from` to `to`.
pub(super) fn line(
    g: &mut G,
    bench: Bench,
    from: (f64, f64),
    to: (f64, f64),
    a: f64,
    width: f64,
    ink: Ink,
) {
    path(g, bench, &[from, to], a, width, ink);
}

/// A rectangle `size` across from `at`: one draw, cut to the panel and the gap as
/// the handoff cuts it, and never held under a fill's ceiling — a rect is a mark
/// rather than a broad wash.
pub(super) fn rect(g: &mut G, bench: Bench, at: (f64, f64), size: (f64, f64), a: f64, ink: Ink) {
    if a <= 0.001 {
        return;
    }
    g.shaded_rect(
        bench.point(at),
        bench.size(size),
        bench.census.opacity(a as f32, ink),
        ink,
    );
}

/// A square `r` across centred on `at`: a stud, a bolt, an eye, a return or a
/// node.
pub(super) fn dot(g: &mut G, bench: Bench, at: (f64, f64), r: f64, a: f64, ink: Ink) {
    rect(g, bench, (at.0 - r / 2., at.1 - r / 2.), (r, r), a, ink);
}

/// The mark one counted agent is drawn as, `r` out about `at`: a structural
/// keyline and, over it, the same silhouette in the ink the rows draw that state
/// in, so the shape alone tells a blocked agent from a working one on a
/// single-ink panel.
pub(super) fn mark(g: &mut G, bench: Bench, at: (f64, f64), r: f64, status: AgentStatus, a: f64) {
    let (x, y) = at;
    let side = |s: f64| {
        (
            (x + (s * 0.43 - 0.21) * r - 0.78, y - r - 0.75),
            (0.42 * r + 1.56, r * 2. + 1.5),
        )
    };
    let bare = |s: f64| ((x + s * 0.43 * r - r * 0.21, y - r), (0.42 * r, r * 2.));
    let chevron = [
        (x - r * 0.55, y - r),
        (x + r * 0.6, y),
        (x - r * 0.55, y + r),
    ];
    // The structural keyline: the same silhouette in the primary ink, a little
    // wider, and under the state's own colour rather than over it.
    match status {
        AgentStatus::Blocked => {
            for s in SIGN {
                let (place, size) = side(s);
                rect(g, bench, place, size, 0.58 * a, Ink::Primary);
            }
        }
        AgentStatus::Working => path(g, bench, &chevron, 0.56 * a, 3.35, Ink::Primary),
        AgentStatus::Idle => line(
            g,
            bench,
            (x - r, y),
            (x + r, y),
            a * 0.6,
            3.55,
            Ink::Primary,
        ),
        AgentStatus::Done => path(
            g,
            bench,
            &polygon(at, r, 4, 0.),
            a * 0.59,
            2.94,
            Ink::Primary,
        ),
        AgentStatus::Unknown => dot(g, bench, at, r * 1.3 + 1.9, a * 0.57, Ink::Primary),
    }
    // The same silhouette in the row's own ink, over it.
    match status {
        AgentStatus::Blocked => {
            for s in SIGN {
                let (place, size) = bare(s);
                rect(g, bench, place, size, 0.6 * a, status_ink(status));
            }
        }
        AgentStatus::Working => path(g, bench, &chevron, 0.6 * a, 1.7, status_ink(status)),
        AgentStatus::Idle => line(
            g,
            bench,
            (x - r, y),
            (x + r, y),
            a * 0.6,
            1.9,
            status_ink(status),
        ),
        AgentStatus::Done => path(
            g,
            bench,
            &polygon(at, r, 4, 0.),
            a * 0.6,
            1.35,
            status_ink(status),
        ),
        AgentStatus::Unknown => dot(g, bench, at, r * 1.3, a * 0.57, status_ink(status)),
    }
}

/// The ink one of the rows' five states is drawn in.
pub(super) fn status_ink(status: AgentStatus) -> Ink {
    match status {
        AgentStatus::Blocked => Ink::Blocked,
        AgentStatus::Working => Ink::Working,
        AgentStatus::Idle => Ink::Idle,
        AgentStatus::Done => Ink::Done,
        AgentStatus::Unknown => Ink::Unknown,
    }
}
