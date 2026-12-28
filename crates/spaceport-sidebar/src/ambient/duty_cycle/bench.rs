//! The space a Duty Cycle figure is drawn in — `core.js`'s "isotropic optical
//! bench": one scale on both axes, and the drawing calls the handoff's
//! instruments are written in.
//!
//! A stage scales across with the panel's width and down with the room, so a
//! figure composed for a tall panel is stretched across a shallow gap. The
//! handoff draws its instruments in one scale instead, `U`, a little larger in a
//! shallow gap where the margins a tall figure leaves are spent on the figure
//! itself. [`Unit`] is that scale; [`Bench`] is the handoff's `g` laid on it.
//!
//! The bench is isotropic and the stage under it is not, so a curve is sampled
//! here, in local units as the handoff samples it, and each point is carried
//! into the unit space before [`G`] lays it out. That is why the bench draws its
//! own arcs and lamps rather than handing them to [`G`]'s: the same circle would
//! come out an oval through two scales. Every opacity, cap and hairline stays
//! [`G`]'s — nothing here applies a gain or a clamp.

use super::super::{
    census::Unit,
    draw::{G, Ink, Part, Sweep, arc_points},
    space::Space,
    stage::{TAU, ramp},
};

/// The room's height at which the panel's fine detail starts to show, and the
/// height at which it shows at full strength: a cramped panel keeps the coarse
/// strokes alone.
const FINE_ROOM: (f32, f32) = (88., 188.);

/// The panel's width at which that detail starts to show, and the width at which
/// it shows at full strength.
const FINE_ACROSS: (f32, f32) = (76., 175.);

/// The steps an arc is sampled in when a study does not name its own: the
/// handoff's default.
const ARC_STEPS: usize = 36;

/// The steps a lamp's rings are sampled in, and the four nested rings it is made
/// of — the spread of each against the lamp's radius and the share of the lamp's
/// opacity it carries. [`G::light`] draws the same lamp for the families whose
/// stages are isotropic; here the rings have to be placed point by point.
const LIGHT_STEPS: usize = 14;
const LIGHT: [(f32, f32); 4] = [(2., 0.045), (1., 0.1), (0.52, 0.21), (0.24, 0.49)];

/// One frame of one study's drawing surface: the unit space its stage allows,
/// the detail the panel has room for, and the loop and control it reads.
///
/// Positions are the handoff's own local units, measured from the middle of the
/// gap and carried into the unit space as each draw is made, so a study's
/// figure keeps its shape wherever the rows leave the room.
pub(super) struct Bench<'a, 'g> {
    /// Half the panel's width in local units — `core.js`'s `X`: how far a wing
    /// reaches.
    pub(super) across: f32,
    /// Half the room's height in local units — `core.js`'s `Y`: how far a pole's
    /// readout reaches.
    pub(super) down: f32,
    /// How much of the panel's fine detail shows, from 0 to 1: the coarse
    /// strokes are drawn at full strength either way, and the fine ribs, hatch
    /// and ticks fade with it.
    pub(super) fine: f32,
    g: &'a mut G<'g>,
    /// The study's index in the handoff's order, which picks the shape of its
    /// margins' instruments as well as its figure.
    pub(super) index: usize,
    /// How far through the loop this frame is, as an angle: one full turn per
    /// loop.
    pub(super) q: f32,
    /// The local points a curve is sampled into before they are carried into
    /// the unit space: one buffer for the whole frame.
    scratch: Vec<(f32, f32)>,
    /// The scale both axes of this figure are drawn at.
    unit: Unit,
}

impl<'a, 'g> Bench<'a, 'g> {
    /// The bench for the frame `g` is drawing.
    pub(super) fn of(g: &'a mut G<'g>) -> Self {
        let stage = g.stage;
        let (index, q) = (g.i, g.q);
        let unit = Unit::new(stage.scale_x, stage.scale_y, stage.span, stage.room);
        Self {
            across: stage.x / unit.u,
            down: stage.room / (2. * unit.u),
            fine: ramp(FINE_ROOM.0, FINE_ROOM.1, stage.room)
                * ramp(FINE_ACROSS.0, FINE_ACROSS.1, 2. * stage.x),
            g,
            index,
            q,
            scratch: Vec::new(),
            unit,
        }
    }

    /// `body` with every draw it makes carrying `part`, so a study tags its own
    /// dressing a group at a time rather than a shape at a time.
    pub(super) fn part<F>(&mut self, part: Part, body: F)
    where
        F: FnOnce(&mut Bench<'_, '_>),
    {
        self.g.part(part, |g| body(&mut Bench::of(g)));
    }

    /// The local points `p` as a stroke `width` wide or, with no width, a fill.
    pub(super) fn path(&mut self, p: &[(f32, f32)], a: f32, width: f32, ink: Ink) {
        if a <= 0.001 || p.len() < 2 {
            return;
        }
        let unit = self.unit;
        let mut placed = core::mem::take(&mut self.scratch);
        placed.clear();
        placed.extend(p.iter().map(|&(x, y)| (unit.x(x), unit.y(y))));
        self.g.path(&placed, a, unit.width(width), ink);
        self.scratch = placed;
    }

    /// The local points `p` as a filled area, which closes them.
    pub(super) fn fill(&mut self, p: &[(f32, f32)], a: f32, ink: Ink) {
        self.path(p, a, 0., ink);
    }

    /// One straight stroke from `from` to `to`.
    pub(super) fn line(&mut self, from: (f32, f32), to: (f32, f32), a: f32, width: f32, ink: Ink) {
        self.path(&[from, to], a, width, ink);
    }

    /// A rectangle `size` across from `at`, held to the panel and the gap.
    pub(super) fn rect(&mut self, at: (f32, f32), size: (f32, f32), a: f32, ink: Ink) {
        let unit = self.unit;
        self.g.rect(
            (unit.x(at.0), unit.y(at.1)),
            (unit.x(size.0), unit.y(size.1)),
            a,
            ink,
        );
    }

    /// A square `r` across centred on `at`: a return, a node, a stud.
    pub(super) fn dot(&mut self, at: (f32, f32), r: f32, a: f32, ink: Ink) {
        self.rect((at.0 - r / 2., at.1 - r / 2.), (r, r), a, ink);
    }

    /// An arc `r` about `at`, in [`ARC_STEPS`] steps: the handoff's own arc. A
    /// call that names its own step count samples [`arc_points`] itself and
    /// draws it through [`Bench::path`].
    pub(super) fn arc(
        &mut self,
        at: (f32, f32),
        r: f32,
        sweep: Sweep,
        a: f32,
        width: f32,
        ink: Ink,
    ) {
        let points = arc_points(
            at.0,
            at.1,
            r,
            sweep.start,
            sweep.span,
            ARC_STEPS,
            sweep.aspect,
        );
        self.path(&points, a, width, ink);
    }

    /// A lamp `r` across at `at`: the four nested fills and the bright stud the
    /// handoff draws a glow with.
    pub(super) fn light(&mut self, at: (f32, f32), r: f32, a: f32, ink: Ink) {
        for (spread, share) in LIGHT {
            let ring = arc_points(at.0, at.1, r * spread, 0., TAU, LIGHT_STEPS, 1.);
            self.fill(&ring, a * share, ink);
        }
        self.dot(at, (r * 0.25).max(1.4), a, ink);
    }

    /// The solids of `space` drawn in the bench's own frame.
    #[allow(
        dead_code,
        reason = "2026-12-28: the families still to be rebuilt in 3D draw through this"
    )]
    pub(super) fn show(&mut self, space: Space) {
        let unit = self.unit;
        space.draw_through(self.g, |(x, y)| (unit.x(x), unit.y(y)), unit.width(1.));
    }

    /// A beam through `p`: a wide faint shaft, a narrower one, and the line
    /// itself, all along the same points.
    pub(super) fn ray(&mut self, p: &[(f32, f32)], a: f32, width: f32, ink: Ink) {
        self.path(p, a * 0.09, width * 8., ink);
        self.path(p, a * 0.23, width * 3., ink);
        self.path(p, a, width, ink);
    }
}
