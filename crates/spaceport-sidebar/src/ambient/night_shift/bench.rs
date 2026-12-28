//! The optical bench a Night Shift study draws on: the handoff's unit space,
//! where one local unit is the same number of panel pixels on both axes, so a
//! circle stays round and a mark keeps its proportions whatever the panel's
//! shape. Every draw a study makes is placed through here, and every opacity it
//! passes is the census's, so the fleet lifts the figure exactly once.
//!
//! A bench nests: [`Bench::within`] is the handoff's `inset`, which lays a bay
//! or a pot out at its own origin and scale inside the one it sits in, so a
//! study that opens several modules writes each module's geometry once.

use super::super::{
    census::{Census, Unit},
    draw::{self, G, Ink},
    space::Space,
    stage::{self, TAU},
};

/// The steps a lamp's rings are sampled in: `core.js` draws every glow at the
/// same resolution, which is part of the study's geometry rather than the
/// painter's choice.
const GLOW_STEPS: usize = 14;

/// The shares of a lamp's light its four rings show, and how far out each is
/// filled: a glow, not a disc.
const GLOW: [(f32, f32); 4] = [(2., 0.045), (1., 0.1), (0.52, 0.21), (0.24, 0.49)];

/// The least a lamp's stud is drawn at, in the bench's own units: a light a few
/// pixels across reads as a glow rather than a dot whatever its ring was.
const STUD: f32 = 1.4;

/// The gap's height a study's fine detail is faded in over, and the panel width
/// it is faded in over: `core.js`'s own two ramps on `fine`, so a study keeps
/// its close-set hatching only where the panel can show it.
const FINE_ROOM: (f32, f32) = (88., 188.);
const FINE_WIDTH: (f32, f32) = (76., 175.);

/// An arc a study draws: where it starts, how far it runs, how far its circle is
/// squashed across, and how many steps it is sampled in. The sample count is
/// part of the study's geometry — the handoff passes it with the arc — so it
/// stays with the arc rather than with the painter.
#[derive(Clone, Copy, Debug)]
pub(super) struct Arc {
    start: f32,
    span: f32,
    aspect: f32,
    steps: usize,
}

impl Arc {
    /// A whole ring in `steps`.
    pub(super) fn ring(steps: usize) -> Self {
        Self {
            start: 0.,
            span: TAU,
            aspect: 1.,
            steps,
        }
    }

    /// A round arc `span` radians long from `start`, in `steps`.
    pub(super) fn of(start: f32, span: f32, steps: usize) -> Self {
        Self {
            start,
            span,
            ..Self::ring(steps)
        }
    }
}

/// The unit space one frame is drawn in, the census it reads and the part of the
/// figure it currently addresses: `core.js`'s `g`, as a study's own coordinates.
#[derive(Clone, Copy)]
pub(super) struct Bench<'c> {
    /// The fleet counted by status: the marks a study lays out and the load its
    /// structure is drawn at.
    pub(super) c: &'c Census,
    /// How much of the panel's own detail the room and the width admit, in 0..1:
    /// `core.js`'s `fine`, which thins a study's close-set hatching in a cramped
    /// gap or a narrow panel. It is an opacity and nothing else, so it is read
    /// from the panel rather than from the bench's own unit space.
    pub(super) fine: f32,
    /// How hard the fleet is working, in 0..1.
    pub(super) load: f32,
    /// The loop's angle: one full turn per turn of the loop.
    pub(super) q: f32,
    /// Half the panel's width in bench units.
    pub(super) x: f32,
    /// Half the gap's height in bench units.
    pub(super) y: f32,
    /// The panel pixels one bench unit is worth, and the factors that carry a
    /// bench coordinate into the frame's own local units.
    unit: Unit,
    /// The origin of the part currently addressed, in bench units.
    at: (f32, f32),
    /// How many bench units one unit of the part currently addressed is worth.
    scale: f32,
}

impl<'c> Bench<'c> {
    /// The bench of one frame of `g`, reading `c`, in a `w` wide panel.
    pub(super) fn new(g: &G, c: &'c Census, w: f32) -> Self {
        let stage = g.stage;
        let unit = Unit::new(stage.scale_x, stage.scale_y, stage.span, stage.room);
        Self {
            c,
            fine: stage::ramp(FINE_ROOM.0, FINE_ROOM.1, stage.room)
                * stage::ramp(FINE_WIDTH.0, FINE_WIDTH.1, w),
            load: c.load(),
            q: g.q,
            x: stage.x / unit.u,
            y: stage.room / (2. * unit.u),
            unit,
            at: (0., 0.),
            scale: 1.,
        }
    }

    /// The bench of a part of the figure drawn from `at` at `scale` bench units
    /// to the unit: the handoff's `inset`, which keeps a bay's own coordinates
    /// and proportions while its origin moves into the gap.
    pub(super) fn within(&self, at: (f32, f32), scale: f32) -> Self {
        Self {
            at: (self.at.0 + at.0 * self.scale, self.at.1 + at.1 * self.scale),
            scale: self.scale * scale,
            ..*self
        }
    }

    /// The frame's own local point for the bench point `p`: the bench's unit
    /// space carried into the one [`G`] places its shapes in.
    fn pt(&self, p: (f32, f32)) -> (f32, f32) {
        (
            self.unit.x(self.at.0 + p.0 * self.scale),
            self.unit.y(self.at.1 + p.1 * self.scale),
        )
    }

    /// A frame-local stroke width for the bench width `w`.
    fn wide(&self, w: f32) -> f32 {
        self.unit.width(w * self.scale)
    }

    /// The fleet's sway at the loop's angle: `bias` radians round, and `turns`
    /// times as fast once the fleet is fully busy. `turns` is a whole number of
    /// turns in the loop, so the sway closes with it.
    pub(super) fn sway(&self, bias: f32, turns: u32) -> f32 {
        self.c.sway(self.q, bias, turns)
    }

    /// The bench points `p` as a stroke `width` wide, or — through [`Self::fill`]
    /// — the area they enclose, both at the opacity `a` in `ink`.
    pub(super) fn path(&self, g: &mut G, p: &[(f32, f32)], a: f32, width: f32, ink: Ink) {
        self.push(g, p, a, self.c.opacity(a, ink), width, ink);
    }

    /// The area the bench points `p` enclose, filled at the opacity `a`.
    pub(super) fn fill(&self, g: &mut G, p: &[(f32, f32)], a: f32, ink: Ink) {
        self.push(g, p, a, self.c.fill(a, ink), 0., ink);
    }

    /// The same shape in the figure's own ink, drawn outside the fleet's glow:
    /// the ink `core.js` leaves empty for a slot with no agent in it, which its
    /// opacity rule holds still at any load.
    pub(super) fn bare_path(&self, g: &mut G, p: &[(f32, f32)], a: f32, width: f32) {
        self.push(g, p, a, a, width, Ink::Primary);
    }

    /// The area the bench points `p` enclose, filled in the figure's own ink
    /// outside the fleet's glow, as [`Self::bare_path`] draws a stroke.
    pub(super) fn bare_fill(&self, g: &mut G, p: &[(f32, f32)], a: f32) {
        self.push(g, p, a, a, 0., Ink::Primary);
    }

    /// A rectangle in the figure's own ink outside the fleet's glow, as
    /// [`Self::bare_path`] draws a stroke.
    pub(super) fn bare_rect(&self, g: &mut G, at: (f32, f32), size: (f32, f32), a: f32) {
        self.place_rect(g, at, size, a, a, Ink::Primary);
    }

    /// The bench point a rectangle `at` its top left corner, `size` across, is
    /// drawn as: clipped to the panel and the gap by the frame itself.
    pub(super) fn rect(&self, g: &mut G, at: (f32, f32), size: (f32, f32), a: f32, ink: Ink) {
        let drawn = self.c.opacity(a, ink);
        self.place_rect(g, at, size, a, drawn, ink);
    }

    /// One straight stroke from `from` to `to`.
    pub(super) fn line(
        &self,
        g: &mut G,
        from: (f32, f32),
        to: (f32, f32),
        a: f32,
        width: f32,
        ink: Ink,
    ) {
        self.push(g, &[from, to], a, self.c.opacity(a, ink), width, ink);
    }

    /// A square `r` across centred on `at`: a window, a stud, a bubble.
    pub(super) fn dot(&self, g: &mut G, at: (f32, f32), r: f32, a: f32, ink: Ink) {
        self.rect(g, (at.0 - r / 2., at.1 - r / 2.), (r, r), a, ink);
    }

    /// An arc `r` about `at`.
    #[allow(
        clippy::too_many_arguments,
        reason = "2026-12-18: an arc is drawn from the handoff's own arguments — its place, radius, opacity, stroke, ink and sweep"
    )]
    pub(super) fn arc(
        &self,
        g: &mut G,
        at: (f32, f32),
        r: f32,
        a: f32,
        width: f32,
        ink: Ink,
        arc: Arc,
    ) {
        let points = draw::arc_points(at.0, at.1, r, arc.start, arc.span, arc.steps, arc.aspect);
        self.path(g, &points, a, width, ink);
    }

    /// A lamp `r` across at `at`: four nested fills of falling opacity and a
    /// bright stud, so it reads as a glow rather than a disc.
    ///
    /// The stud keeps [`STUD`] of the bench's own units whatever part the lamp
    /// is drawn in: the handoff floors the light it is laid out at, and a bay
    /// scales the lamp's radius before that floor applies rather than after it.
    pub(super) fn light(&self, g: &mut G, at: (f32, f32), r: f32, a: f32, ink: Ink) {
        for (spread, share) in GLOW {
            let ring = draw::arc_points(at.0, at.1, r * spread, 0., TAU, GLOW_STEPS, 1.);
            self.fill(g, &ring, a * share, ink);
        }
        let least = STUD / self.scale;
        self.dot(g, at, (r * 0.25).max(least), a, ink);
    }

    /// The solids of `space` drawn in this bench's frame, at the opacity the
    /// fleet's load leaves them: how a study in 3D sits in a bay.
    #[allow(
        dead_code,
        reason = "2026-12-28: the families still to be rebuilt in 3D draw through this"
    )]
    pub(super) fn show(&self, g: &mut G, space: Space) {
        space
            .relit(|a, ink, face| {
                if face {
                    self.c.fill(a, ink)
                } else {
                    self.c.opacity(a, ink)
                }
            })
            .draw_through(g, |at| self.pt(at), self.wide(1.));
    }

    /// `points`, in bench units, pushed as one draw at the opacity already
    /// resolved for it: the handoff's guard is asked of `a`, the opacity the
    /// shape is drawn at before the fleet lifts it, and the resolved `alpha` is
    /// what the painter gains and caps.
    fn push(&self, g: &mut G, points: &[(f32, f32)], a: f32, alpha: f32, width: f32, ink: Ink) {
        if a <= 0.001 || points.len() < 2 {
            return;
        }
        let placed: Vec<(f32, f32)> = points.iter().map(|&p| self.pt(p)).collect();
        g.shaded(&placed, alpha, self.wide(width), ink);
    }

    /// A rectangle `at` its top left corner, `size` across, pushed as one draw
    /// at the opacity already resolved for it, as [`Self::push`] pushes a path.
    fn place_rect(
        &self,
        g: &mut G,
        at: (f32, f32),
        size: (f32, f32),
        a: f32,
        alpha: f32,
        ink: Ink,
    ) {
        if a <= 0.001 {
            return;
        }
        let (left, top) = self.pt(at);
        let (right, bottom) = self.pt((at.0 + size.0, at.1 + size.1));
        g.shaded_rect((left, top), (right - left, bottom - top), alpha, ink);
    }
}
