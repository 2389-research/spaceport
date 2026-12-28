//! The drawing bench the Nearfield and the Far Reach studies share: the handoff's
//! unit space, where one local unit is the same number of panel pixels on both
//! axes, so a keyway's bow stays round and a circle stays circular in a gap
//! shallower than the span a study is composed for; the status mark every one of
//! them lays down for a counted agent; and the dressing the handoff draws about a
//! figure.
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
//! as a shape is pushed, as the handoff's own frames are: a study's angles run
//! through a whole loop and a cut is placed on a ratio of the room, so rounding
//! either before its sine would move a mark. The doubles reach further than the
//! sines: a study's angles run to hundreds of radians by the end of a loop, and a
//! pennon reads its own tangent off the difference of two phases a thousandth of
//! the loop apart, which the `f32` a census crosses at would move by a hundredth
//! of a pixel.
//!
//! The marks are the fleet's: one per counted agent, in the ink the rows draw
//! that state in, and each carries a structural keyline so a single-ink panel
//! still tells a blocked agent from a working one by shape. The dressing — the
//! haze behind a figure, the bed it sits on, the marks about it — is tagged with
//! the part the config can drop, so a panel with ornaments off keeps the figure
//! and the marks and none of the furniture.
//!
//! Each family carried a copy of this vocabulary, and the copies had drifted
//! apart: one `count` snapped a bound a rounding error off a whole number and the
//! other did not, one read a mark's status straight out of the census and the
//! other read it as absent where the census lists nobody, and each named its arc
//! constructors after the shapes its own studies draw. Here there is one of each:
//! [`count`] snaps, [`Bench::slot`] answers with the status the census lists at
//! that place or with none, and [`Arc`] carries every constructor either family
//! drew with. The Nearfield's `fine` term is a field of [`Bench`] because it is
//! an opacity like any other; the Far Reach reads none of it and passes the
//! panel's own detail.

use super::{
    census::{Census, Unit},
    draw::{G, Ink, Part},
    space::Space,
    stage,
};
use spaceport_client::protocol::AgentStatus;

/// A full turn in radians: `core.js`'s `T`. Every angle in a study is a share of
/// it, so the loop closes without a seam.
pub(super) const TURN: f64 = std::f64::consts::TAU;

/// The two directions a figure is drawn to both sides of its centre line in, left
/// and right or up and down: `core.js`'s `sign`, the pair every mirrored or
/// symmetric mark of the handoff is drawn in.
pub(super) const SIGN: [f64; 2] = [-1., 1.];

/// How many steps an arc is sampled in when a study names none: `core.js`'s own
/// default, which every ring and rim in the handoff is cut into unless it says
/// otherwise.
const ARC_STEPS: usize = 36;

/// The steps the halo round a lamp is cut into: `core.js`'s own fourteen, small
/// enough that the nested fills read as a glow rather than a ring.
const LIGHT_STEPS: usize = 14;

/// The share of its slow harmonic a sway keeps at no load: the census's own,
/// read in the doubles a study's geometry is measured in.
const SWAY: f64 = 0.22;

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

    /// How much of the panel's own detail it admits, in 0..1: `core.js`'s
    /// `fine`.
    pub(super) fn fine(self) -> f64 {
        self.fine
    }

    /// How hard the fleet is working, in 0..1.
    pub(super) fn load(self) -> f64 {
        f64::from(self.census.load())
    }

    /// The sway a figure's phase crosses to as the fleet takes up work, at the
    /// loop's angle `q`: [`Census::sway`]'s own reading of the fleet, crossed in
    /// the doubles a study measures its geometry in. `turns` is a whole number of
    /// turns in the loop, so the sway closes with it.
    ///
    /// A phase is carried through a sine of a large radius, and a pennon reads
    /// its own tangent off the difference of two of them a thousandth of the
    /// loop apart: the `f32` a census crosses at would move a mark there by a
    /// hundredth of a pixel.
    pub(super) fn sway(self, q: f64, bias: f64, turns: u32) -> f64 {
        let load = self.load();
        SWAY * (1. - load) * (q + bias).sin() + load * (turns as f64 * q + bias).sin()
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

    /// How many marks the census lays out: what a study sizes its layout from,
    /// never the whole fleet's count.
    pub(super) fn mark_count(self) -> usize {
        self.census.slots().len()
    }

    /// The status of mark `j`, blocked first, or `None` where the census lists
    /// no agent at that place. The handoff indexes a slot its fleet does not fill
    /// and reads it as no status at all, which is how a station with no agent in
    /// it draws its machinery bare.
    pub(super) fn slot(self, j: usize) -> Option<AgentStatus> {
        self.census.slots().get(j).copied()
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

    /// How many of the share's agents stand in `status`: `core.js`'s `c.n` read
    /// on a partition, which a module sizes its own machinery from and a study
    /// asks when it lights a warning only for the room its own module holds.
    pub(super) fn count(self, status: AgentStatus) -> usize {
        (0..self.len()).filter(|&j| self.get(j) == status).count()
    }
}

/// A number in 0..1 for `i` and `j`, hashed from them alone: every launch
/// scatters the same field, and a test can name a mark's place.
///
/// The handoff's scatter is `n / 10000` in doubles, so the steps are divided here
/// rather than carried through the `f32` [`stage::hash()`] hands the other
/// families: a study lays a mark on the step its own count multiplies, and one
/// step's width of `f32` noise moves that mark a pixel.
pub(super) fn seed(i: i32, j: i32) -> f64 {
    f64::from(stage::hash_units(i, j)) / 10_000.
}

/// How far through the loop the frame is, as an angle: `core.js`'s `q`, in the
/// arithmetic the geometry is measured in.
pub(super) fn turn(g: &G) -> f64 {
    TURN * f64::from(g.t)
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

/// How many whole numbers lie under `limit`, which is how many times
/// `core.js`'s `for (j = 0; j < limit; j++)` runs.
///
/// A study derives its bound from the gap's own extents, and those carry the
/// stage's `f32` scales, so a bound the handoff measures as a whole number can
/// land a millionth above it here. A bound that close to a whole number counts
/// as that number: the alternative is one extra hairline in a gap whose ratio
/// happens to make the count exact.
pub(super) fn under(limit: f64) -> usize {
    let whole = limit.round();
    let snap = if (limit - whole).abs() <= limit.abs() * 3e-7 {
        whole
    } else {
        limit
    };
    if snap <= 0. { 0 } else { snap.ceil() as usize }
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

/// A spike that peaks at 1 where its argument is zero: the kernel a mote's breath,
/// a spark's flash, a storm band and a firefly's glow are all drawn with.
pub(super) fn peak(x: f64) -> f64 {
    (0.5 + 0.5 * x.cos()).powi(5)
}

/// `n` steps from 0 to 1 inclusive, each with its index: a curve as the list of
/// points a study draws. One step still gives one point.
pub(super) fn sample(n: usize, at: impl Fn(f64, usize) -> (f64, f64)) -> Vec<(f64, f64)> {
    let n = n.max(1);
    (0..=n).map(|i| at(i as f64 / n as f64, i)).collect()
}

/// `n` steps along an arc of `r` about `at`, from `start` through `span` radians,
/// with the sine term scaled by `aspect`: a projected ring, sampled as the
/// handoff samples one.
pub(super) fn arc_points(
    at: (f64, f64),
    r: f64,
    start: f64,
    span: f64,
    aspect: f64,
    n: usize,
) -> Vec<(f64, f64)> {
    sample(n, |f, _| {
        let angle = start + span * f;
        (at.0 + r * angle.cos(), at.1 + r * aspect * angle.sin())
    })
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
#[allow(
    dead_code,
    reason = "2026-12-28: the families still to be rebuilt in 3D draw through this"
)]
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

/// The area `points` enclose, at `a`.
pub(super) fn fill(g: &mut G, bench: Bench, points: &[(f64, f64)], a: f64, ink: Ink) {
    path(g, bench, points, a, 0., ink);
}

/// `points` with its first point repeated at the end, so a stroke closes the shape
/// it traces: `core.js`'s `closed()`.
pub(super) fn closed(points: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let mut edge = Vec::with_capacity(points.len() + 1);
    edge.extend_from_slice(points);
    if let Some(&first) = points.first() {
        edge.push(first);
    }
    edge
}

/// The filled bar between the two stations `across` and the two `along` the
/// machine: `core.js`'s `bar()`, the sleeve a piston runs in.
pub(super) fn bar(
    g: &mut G,
    bench: Bench,
    stock: Stock,
    across: (f64, f64),
    along: (f64, f64),
    a: f64,
    ink: Ink,
) {
    fill(
        g,
        bench,
        &[
            stock.at(across.0, along.0),
            stock.at(across.1, along.0),
            stock.at(across.1, along.1),
            stock.at(across.0, along.1),
        ],
        a,
        ink,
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

/// An arc as the handoff samples it: the circle it runs on, the part of that
/// circle drawn, and the steps it is cut into. `core.js`'s `arc()` takes the four
/// numbers and a step count, and every study names its own.
#[derive(Clone, Copy)]
pub(super) struct Arc {
    at: (f64, f64),
    r: f64,
    start: f64,
    span: f64,
    aspect: f64,
    steps: usize,
}

impl Arc {
    /// The whole ring a bow, a wheel, a body or a rim is drawn round, in the
    /// handoff's own thirty-six steps.
    pub(super) fn ring(at: (f64, f64), r: f64) -> Self {
        Self {
            at,
            r,
            start: 0.,
            span: TURN,
            aspect: 1.,
            steps: ARC_STEPS,
        }
    }

    /// The arc of `span` radians from `start`, with its sine term scaled by
    /// `aspect`: the sector a fan is cut on, and how a ring is drawn in
    /// perspective. Named `sector` beside `sweep`, the method that re-cuts a ring.
    pub(super) fn sector(at: (f64, f64), r: f64, start: f64, span: f64, aspect: f64) -> Self {
        Self {
            at,
            r,
            start,
            span,
            aspect,
            steps: ARC_STEPS,
        }
    }

    /// The part of the ring of `r` about `at` from `start` through `span` radians:
    /// [`Arc::ring`] and [`Arc::sweep`] in one, for a study that builds a rim
    /// without drawing the whole ring first.
    pub(super) fn of(at: (f64, f64), r: f64, start: f64, span: f64) -> Self {
        Self::ring(at, r).sweep(start, span)
    }

    /// The same arc squashed `aspect` across, as a projected ring is.
    pub(super) fn squashed(self, aspect: f64) -> Self {
        Self { aspect, ..self }
    }

    /// The same arc cut into `steps` segments: a small turned ring is cut coarser
    /// than a bow and a rim seen at a distance coarser than a lit body, and the
    /// handoff says which.
    pub(super) fn steps(self, steps: usize) -> Self {
        Self { steps, ..self }
    }

    /// The part of the same circle from `start` through `span` radians: the rim
    /// of a dial, which is drawn round a share of the turn rather than all of it.
    pub(super) fn sweep(self, start: f64, span: f64) -> Self {
        Self {
            start,
            span,
            ..self
        }
    }
}

/// The arc `arc` drawn as one stroke `width` wide, or as the area it encloses when
/// `width` is zero.
pub(super) fn arc(g: &mut G, bench: Bench, arc: Arc, a: f64, width: f64, ink: Ink) {
    path(
        g,
        bench,
        &arc_points(arc.at, arc.r, arc.start, arc.span, arc.aspect, arc.steps),
        a,
        width,
        ink,
    );
}

/// A body with a structural outline: the area `points` enclose filled at `a`, the
/// outline drawn at `b` in `ink` and, for a status ink, the same outline in the
/// primary ink underneath, so a pale state against a light panel still reads as a
/// separate shape.
pub(super) fn plate(
    g: &mut G,
    bench: Bench,
    points: &[(f64, f64)],
    a: f64,
    b: f64,
    ink: Ink,
    width: f64,
) {
    fill(g, bench, points, a, ink);
    let edge = closed(points);
    if ink != Ink::Primary && ink != Ink::Muted {
        path(g, bench, &edge, 0.55, width + 1.23, Ink::Primary);
    }
    path(g, bench, &edge, b, width, ink);
}

/// The least a lamp's stud is drawn across, in the gap's own units: a lamp at the
/// back of a bay drawn smaller than the gap keeps its bright eye rather than
/// shrinking it away.
const STUD: f64 = 1.4;

/// A lamp `r` across at `at`: four nested fills of falling opacity and a bright
/// stud, so it reads as a glow rather than a disc. `core.js`'s `light()`.
pub(super) fn light(g: &mut G, bench: Bench, at: (f64, f64), r: f64, a: f64, ink: Ink) {
    for (spread, share) in [(2., 0.045), (1., 0.1), (0.52, 0.21), (0.24, 0.49)] {
        fill(
            g,
            bench,
            &arc_points(at, r * spread, 0., TURN, 1., LIGHT_STEPS),
            a * share,
            ink,
        );
    }
    // The handoff's inset scales a lamp's radius before the floor applies, so a
    // bay's stud is the gap's own floor rather than the bay's share of it: a light
    // is drawn at the size it was composed at however far the frame it sits in was
    // scaled down.
    let stud = (STUD / bench.scale).max(r * 0.25);
    dot(g, bench, at, stud, a, ink);
}

/// A glint at `at`: a lamp, then a star of four long tapered rays. The rays are
/// sampled at the eight points a turn divides into, so the shape closes on
/// itself without a blend mode. `core.js`'s `glint()`.
pub(super) fn glint(g: &mut G, bench: Bench, at: (f64, f64), r: f64, e: f64, ink: Ink) {
    if e < 0.005 {
        return;
    }
    light(g, bench, at, r * 0.62, 0.6 * e, ink);
    let star = sample(8, |t, i| {
        let ray = if i % 2 == 0 { r } else { 0.145 * r };
        let angle = t * TURN;
        (at.0 + ray * angle.cos(), at.1 + ray * angle.sin() * 0.76)
    });
    fill(g, bench, &star, 0.22 * e, ink);
    path(g, bench, &star, 0.59 * e, 1.72, ink);
}

/// The stroke through `points` drawn three times over — a wide faint halo, a
/// narrow middle and the bright line itself — so a single chord reads as a beam.
/// `core.js`'s `ray()`.
pub(super) fn ray(g: &mut G, bench: Bench, points: &[(f64, f64)], a: f64, width: f64, ink: Ink) {
    path(g, bench, points, a * 0.09, width * 8., ink);
    path(g, bench, points, a * 0.23, width * 3., ink);
    path(g, bench, points, a, width, ink);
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

/// The mark `loc` places for each of `marks`, `r` out: one per counted agent,
/// spread evenly along whatever run the frame has room for. `loc` may draw as it
/// places — a coupling or a stake under a mark is part of the figure — so it is
/// handed the frame it draws in.
pub(super) fn ticks(
    g: &mut G,
    bench: Bench,
    marks: Slice<'_>,
    r: f64,
    mut loc: impl FnMut(&mut G, Bench, f64, usize) -> (f64, f64),
) {
    let n = marks.len();
    for j in 0..n {
        let at = loc(g, bench, (j as f64 + 0.5) / n as f64, j);
        mark(g, bench, at, r, marks.get(j), 1.);
    }
}

/// The haze a scene lays behind its figure: `n` motes scattered over the gap by a
/// fixed salt, each breathing on the loop and drifting as the fleet takes up
/// work, with a rule through every twenty-first one.
pub(super) fn dust(g: &mut G, bench: Bench, n: usize, salt: i32) {
    let (across, down) = (bench.across(), bench.down());
    let (q, load) = (turn(g), bench.load());
    g.part(Part::Atmosphere, |g| {
        for j in 0..n {
            let j = j as i32;
            let drift = f64::from(j) * 1.42 + q;
            let at = (
                (2. * seed(j, salt) - 1.) * (across - 3.) + 3. * drift.sin(),
                (2. * seed(j, salt + 1) - 1.) * (down - 4.) + 4. * drift.cos(),
            );
            let r = if j % 17 != 0 { 1.15 } else { 2.4 };
            let a = 0.13 + (0.16 + 0.24 * load) * peak(f64::from(j) * 2. - q * 2.);
            let ink = if j % 7 != 0 { Ink::Primary } else { Ink::Muted };
            dot(g, bench, at, r, a, ink);
            if j % 21 == 0 {
                line(
                    g,
                    bench,
                    (at.0 - 3., at.1),
                    (at.0 + 3., at.1),
                    0.4,
                    0.8,
                    Ink::Muted,
                );
            }
        }
    });
}

/// The point `r` from `at` at `angle` radians from the positive x axis, in local
/// units: `core.js`'s `polar()`.
pub(super) fn polar(at: (f64, f64), r: f64, angle: f64) -> (f64, f64) {
    (at.0 + r * angle.cos(), at.1 + r * angle.sin())
}

/// The bench's own axes: the lengthwise machines turn as a unit, and a positive
/// `s` is the feed along them. `core.js`'s `stock()`.
#[derive(Clone, Copy)]
pub(super) struct Stock {
    /// The machine's half-length along the gap's long axis, and half-width across
    /// it, in local units, each held a hair inside the gap.
    pub(super) len: f64,
    pub(super) wide: f64,
    vertical: bool,
}

impl Stock {
    /// The axes of the bench's gap.
    pub(super) fn of(bench: Bench) -> Self {
        Self {
            len: bench.across().max(bench.down()) - 9.,
            wide: bench.across().min(bench.down()) - 8.,
            vertical: bench.down() >= bench.across(),
        }
    }

    /// The local point `across` out from the machine's axis and `s` along it: the
    /// lengthwise machines lay their numbers out along the long axis whichever
    /// way the gap runs.
    pub(super) fn at(self, across: f64, s: f64) -> (f64, f64) {
        if self.vertical {
            (across, s)
        } else {
            (s, -across)
        }
    }
}
