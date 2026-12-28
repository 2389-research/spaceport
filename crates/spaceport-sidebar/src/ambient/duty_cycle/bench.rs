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
    draw::{G, Ink},
    space::Space,
    stage::ramp,
};

/// The room's height at which the panel's fine detail starts to show, and the
/// height at which it shows at full strength: a cramped panel keeps the coarse
/// strokes alone.
const FINE_ROOM: (f32, f32) = (88., 188.);

/// The panel's width at which that detail starts to show, and the width at which
/// it shows at full strength.
const FINE_ACROSS: (f32, f32) = (76., 175.);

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

    /// The solids of `space` drawn in the bench's own frame.
    #[allow(
        dead_code,
        reason = "2026-12-28: the families still to be rebuilt in 3D draw through this"
    )]
    pub(super) fn show(&mut self, space: Space) {
        let unit = self.unit;
        space.draw_through(self.g, |(x, y)| (unit.x(x), unit.y(y)), unit.width(1.));
    }
}
