//! The optical bench a Night Shift study draws on: the handoff's unit space,
//! where one local unit is the same number of panel pixels on both axes, so a
//! circle stays round and a mark keeps its proportions whatever the panel's
//! shape. Every draw a study makes is placed through here, and every opacity it
//! passes is the census's, so the fleet lifts the figure exactly once.
//!
//! A bench nests: [`Bench::within`] is the handoff's `inset`, which lays a
//! lot out at its own origin and scale, so a study that fills a roomy gap with
//! several figures writes each one's geometry once.

use super::super::{
    census::{Census, Unit},
    draw::{G, Ink},
    herald,
    space::Space,
};

/// The unit space one frame is drawn in, the census it reads and the part of the
/// figure it currently addresses: `core.js`'s `g`, as a study's own coordinates.
#[derive(Clone, Copy)]
pub(super) struct Bench<'c> {
    /// The fleet counted by status: the marks a study lays out and the load its
    /// structure is drawn at.
    pub(super) c: &'c Census,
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
    /// The bench of one frame of `g`, reading `c`.
    pub(super) fn new(g: &G, c: &'c Census) -> Self {
        let stage = g.stage;
        let unit = Unit::new(stage.scale_x, stage.scale_y, stage.span, stage.room);
        Self {
            c,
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

    /// A square `r` across centred on `at`: a star.
    pub(super) fn dot(&self, g: &mut G, at: (f32, f32), r: f32, a: f32, ink: Ink) {
        self.rect(g, (at.0 - r / 2., at.1 - r / 2.), (r, r), a, ink);
    }

    /// The solids of `space` drawn in this bench's frame, at the opacity the
    /// fleet's load leaves them: how a study in 3D sits in a bay.
    pub(super) fn show(&self, g: &mut G, mut space: Space) {
        let agents = space.take_agents();
        space
            .relit(|a, ink, face| {
                if face {
                    self.c.fill(a, ink)
                } else {
                    self.c.opacity(a, ink)
                }
            })
            .draw_through(g, |at| self.pt(at), self.wide(1.));
        for (at, r, status) in agents {
            let Some(age) = g.heard(status) else {
                continue;
            };
            for stroke in herald::strokes(at, r, status, age) {
                let (a, ink) = (stroke.a, stroke.ink);
                self.push(
                    g,
                    &stroke.points,
                    a,
                    self.c.opacity(a, ink),
                    stroke.width,
                    ink,
                );
            }
        }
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
