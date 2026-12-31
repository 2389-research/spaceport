//! A small 3D stage for the studies: solids, lines and lamps placed in depth,
//! seen by one camera, and handed to [`G`] as the flat shapes it already draws.
//!
//! The painter has no depth buffer and every shape is translucent, so depth is
//! told four ways. A face turned from the camera is dropped, and one that stays
//! is lit by the way it faces. A mark is drawn smaller and fainter with
//! distance. A mark behind a registered [`Cover`] is dimmed, as if seen through
//! glass. Everything is drawn from the far side forward.
//!
//! X runs right, Y down and Z toward the viewer, in the stage's local units, so
//! a figure sits at the same scale as a flat one. Nothing here reads the clock.

use super::{
    draw::{G, Ink, Part, RUNE_POINTS, RUNE_STROKES},
    momentum::Mote,
    stage::{TAU, clamp, ramp},
};
use spaceport_client::protocol::AgentStatus;

/// A point or a direction.
pub(super) type V3 = [f32; 3];

/// How far the camera stands from the middle of the stage. A mark halfway to it
/// is drawn twice as large.
pub(super) const EYE: f32 = 340.;
/// The nearest a mark may come to the camera before it is dropped.
const NEAR: f32 = 60.;
/// The depth either side of the middle over which marks fade.
const HAZE: f32 = 105.;
/// The share of its opacity a mark at the far end of the haze keeps.
const FAR_SHARE: f32 = 0.3;
/// The share a mark keeps for each cover in front of it.
const COVERED: f32 = 0.24;
/// How far in front of a mark a cover has to be to hide it, so a solid never
/// covers its own surface.
const CLEARANCE: f32 = 6.;
/// Where the light comes from: above the viewer's left shoulder.
const LIGHT: V3 = [-0.442, -0.663, 0.604];
/// The widest a curve runs before it is cut, in radians, so its depth and its
/// covers change along it.
const PIECE: f32 = 0.42;

pub(super) fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

pub(super) fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub(super) fn scale(a: V3, by: f32) -> V3 {
    [a[0] * by, a[1] * by, a[2] * by]
}

pub(super) fn dot(a: V3, b: V3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub(super) fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

pub(super) fn unit(a: V3) -> V3 {
    let length = dot(a, a).sqrt();
    if length > 0. {
        scale(a, 1. / length)
    } else {
        a
    }
}

/// The point `r` out at `angle` round the Z axis, `z` along it.
pub(super) fn round(r: f32, angle: f32, z: f32) -> V3 {
    [r * angle.cos(), r * angle.sin(), z]
}

/// Where a solid stands and which way it faces: its own three axes, as the
/// stage sees them, and its middle.
#[derive(Clone, Copy, Debug)]
pub(super) struct Pose {
    axes: [V3; 3],
    pub(super) at: V3,
}

impl Pose {
    /// Square to the viewer, in the middle of the stage.
    pub(super) const FRONT: Self = Self {
        axes: [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]],
        at: [0., 0., 0.],
    };

    /// This pose turned `angle` radians about `axis`, a unit direction in the
    /// solid's own axes: a gimbal hung in another takes the outer one's pose and
    /// turns about its own hinge.
    pub(super) fn turned(self, axis: V3, angle: f32) -> Self {
        let (sin, cos) = angle.sin_cos();
        let turn = |v: V3| {
            let along = scale(axis, dot(axis, v) * (1. - cos));
            add(add(scale(v, cos), scale(cross(axis, v), sin)), along)
        };
        Self {
            axes: [
                self.aim(turn([1., 0., 0.])),
                self.aim(turn([0., 1., 0.])),
                self.aim(turn([0., 0., 1.])),
            ],
            at: self.at,
        }
    }

    /// This pose with its middle at the stage's own point `at`.
    pub(super) fn standing_at(self, at: V3) -> Self {
        Self { at, ..self }
    }

    /// This pose with its middle at the solid's own point `p`.
    pub(super) fn moved(self, p: V3) -> Self {
        Self {
            at: self.place(p),
            ..self
        }
    }

    /// The stage's direction for the solid's own direction `v`.
    pub(super) fn aim(&self, v: V3) -> V3 {
        add(
            add(scale(self.axes[0], v[0]), scale(self.axes[1], v[1])),
            scale(self.axes[2], v[2]),
        )
    }

    /// The stage's point for the solid's own point `p`.
    pub(super) fn place(&self, p: V3) -> V3 {
        add(self.at, self.aim(p))
    }

    /// Where `ray` from `eye` meets this pose's own plane, from its middle, if it
    /// does before `last` of the way along.
    fn pierced(&self, eye: V3, ray: V3, last: f32) -> Option<V3> {
        let slope = dot(self.facing(), ray);
        if slope.abs() < 1e-4 {
            return None;
        }
        let along = dot(self.facing(), sub(self.at, eye)) / slope;
        (along > 0. && along < last).then(|| sub(add(eye, scale(ray, along)), self.at))
    }

    /// The way the solid's own Z axis points.
    pub(super) fn facing(&self) -> V3 {
        self.axes[2]
    }
}

/// Something solid enough to dim what is behind it.
#[derive(Clone, Copy, Debug)]
pub(super) enum Cover {
    /// A ball about a stage point.
    Ball { at: V3, r: f32 },
    /// A flat ring about a pose's Z axis, between two radii. A disc's inner
    /// radius is 0.
    Ring { pose: Pose, inner: f32, outer: f32 },
    /// A flat panel square to a pose's Z axis, `half` its size either way.
    Panel { pose: Pose, half: (f32, f32) },
}

impl Cover {
    /// Whether this stands between the camera and `p`.
    fn hides(&self, p: V3) -> bool {
        let eye = [0., 0., EYE];
        let ray = sub(p, eye);
        let length = dot(ray, ray).sqrt();
        if length <= CLEARANCE {
            return false;
        }
        let last = 1. - CLEARANCE / length;
        match *self {
            Self::Ball { at, r } => {
                let along = dot(sub(at, eye), ray) / (length * length);
                let miss = sub(add(eye, scale(ray, along)), at);
                let half = r * r - dot(miss, miss);
                // The near surface, not the ball's middle, has to be in front.
                half > 0. && along - half.sqrt() / length < last && along > 0.
            }
            Self::Ring { pose, inner, outer } => {
                let hit = pose.pierced(eye, ray, last);
                hit.is_some_and(|hit| (inner * inner..=outer * outer).contains(&dot(hit, hit)))
            }
            Self::Panel { pose, half } => pose.pierced(eye, ray, last).is_some_and(|hit| {
                dot(hit, pose.axes[0]).abs() <= half.0 && dot(hit, pose.axes[1]).abs() <= half.1
            }),
        }
    }
}

/// A block bent round a pose's Z axis: a rotor segment, a bolt, a shutter rim.
#[derive(Clone, Copy, Debug)]
pub(super) struct Sector {
    pub inner: f32,
    pub outer: f32,
    /// Where its two flat faces sit along the axis, the lower first.
    pub z: (f32, f32),
    pub start: f32,
    pub span: f32,
}

/// How a solid is drawn: its ink, and how much its faces and its edges show.
#[derive(Clone, Copy, Debug)]
pub(super) struct Finish {
    pub ink: Ink,
    pub face: f32,
    pub edge: f32,
    pub width: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Shape {
    Face,
    Line { width: f32 },
    Dot { r: f32 },
    Lamp { r: f32 },
}

/// One flat shape, waiting for its turn in depth. Its projected points are a
/// run of the space's one list.
#[derive(Clone, Copy, Debug)]
struct Mark {
    depth: f32,
    points: (usize, usize),
    alpha: f32,
    ink: Ink,
    part: Part,
    shape: Shape,
}

/// The solids of one frame. A study registers its covers, adds its marks and
/// hands the lot to [`Space::draw`].
pub(super) struct Space {
    covers: Vec<Cover>,
    marks: Vec<Mark>,
    points: Vec<(f32, f32)>,
    part: Part,
    /// Where the agents' marks were set, how large, and their states.
    agents: Vec<((f32, f32), f32, AgentStatus)>,
}

impl Space {
    /// An empty stage behind `covers`, which dim every mark added after.
    pub(super) fn behind(covers: Vec<Cover>) -> Self {
        Self {
            covers,
            marks: Vec::new(),
            points: Vec::new(),
            part: Part::Figure,
            agents: Vec::new(),
        }
    }

    /// Notes that the mark of an agent in `status` stands at `at`, `r` out.
    pub(super) fn agent(&mut self, at: V3, r: f32, status: AgentStatus) {
        self.agents.push((project(at), r * near(at[2]), status));
    }

    /// The agents' marks noted so far.
    pub(super) fn take_agents(&mut self) -> Vec<((f32, f32), f32, AgentStatus)> {
        core::mem::take(&mut self.agents)
    }

    /// `body` with every mark it adds carrying `part`, as [`G::part`] tags a
    /// flat study's draws.
    pub(super) fn part(&mut self, part: Part, body: impl FnOnce(&mut Self)) {
        let tagged = core::mem::replace(&mut self.part, part);
        body(self);
        self.part = tagged;
    }

    /// A flat face through `corners`, looking along `normal`, drawn only when it
    /// looks toward the camera. One nearly edge-on catches a rim of light.
    pub(super) fn face(&mut self, corners: &[V3], normal: V3, a: f32, ink: Ink) {
        let middle = middle(corners);
        let toward = dot(normal, unit(sub([0., 0., EYE], middle)));
        if toward <= 0. {
            return;
        }
        let lit = 0.14 + 0.86 * dot(normal, LIGHT).max(0.).powf(1.3) + 0.35 * (1. - toward).powi(3);
        self.push(corners, middle, a * lit, ink, Shape::Face);
    }

    /// A flat piece of a thin sheet, which shows from either side: the light
    /// falls on whichever one the camera sees.
    pub(super) fn sheet(&mut self, corners: &[V3], a: f32, ink: Ink) {
        let [first, second, third, ..] = corners else {
            return;
        };
        let last = corners[corners.len() - 1];
        let across = cross(sub(*third, *first), sub(last, *second));
        // A triangle's last corner is its third, which leaves its own two sides.
        let normal = unit(if corners.len() > 3 {
            across
        } else {
            cross(sub(*second, *first), sub(*third, *first))
        });
        let seen = self.sees(middle(corners), normal);
        self.face(
            corners,
            if seen { normal } else { scale(normal, -1.) },
            a,
            ink,
        );
    }

    /// `body` with every mark it adds shown through the covers: what a clear
    /// solid holds inside it.
    pub(super) fn inside(&mut self, body: impl FnOnce(&mut Self)) {
        let covers = core::mem::take(&mut self.covers);
        body(self);
        self.covers = covers;
    }

    /// A cut stone of twenty faces, `r` from its middle to each corner.
    pub(super) fn gem(&mut self, pose: &Pose, r: f32, finish: Finish) {
        for [a, b, c] in facets() {
            let corners = [a, b, c].map(|p| pose.place(scale(p, r)));
            let normal = pose.aim(unit(add(add(a, b), c)));
            if self.sees(corners[0], normal) {
                self.face(&corners, normal, finish.face, finish.ink);
                let [a, b, c] = corners;
                self.line(&[a, b, c, a], finish.edge, finish.width, finish.ink);
            }
        }
    }

    /// A line through `points`, thinner and fainter with distance.
    pub(super) fn line(&mut self, points: &[V3], a: f32, width: f32, ink: Ink) {
        let middle = middle(points);
        let width = width * near(middle[2]);
        self.push(points, middle, a, ink, Shape::Line { width });
    }

    /// The part of a circle `r` about `pose`'s Z axis from `start` through
    /// `span` radians, `z` along it, cut so its near side reads nearer.
    pub(super) fn arc(
        &mut self,
        pose: &Pose,
        (r, z): (f32, f32),
        (start, span): (f32, f32),
        a: f32,
        width: f32,
        ink: Ink,
    ) {
        let pieces = (span.abs() / PIECE).ceil().max(1.) as usize;
        for piece in 0..pieces {
            let from = start + span * piece as f32 / pieces as f32;
            let points: [V3; 5] = core::array::from_fn(|n| {
                let along = span / pieces as f32 * n as f32 / 4.;
                pose.place(round(r, from + along, z))
            });
            self.line(&points, a, width, ink);
        }
    }

    /// A square stud facing the viewer.
    pub(super) fn dot(&mut self, at: V3, r: f32, a: f32, ink: Ink) {
        let r = r * near(at[2]);
        self.push(&[at], at, a, ink, Shape::Dot { r });
    }

    /// Sparks in flight over `floor`, whose Z axis points up, from `rim` up it: each
    /// a short streak the way it came.
    pub(super) fn motes(&mut self, floor: &Pose, rim: f32, motes: &[Mote]) {
        for mote in motes {
            let head = add(mote.at, [0., 0., rim]);
            let tail = add(head, scale(mote.speed, -0.045));
            let streak = [floor.place(tail), floor.place(head)];
            self.line(&streak, 0.6 * mote.light().sqrt(), 2., Ink::Muted);
        }
    }

    /// A glow about a bright stud, as [`G::light`] draws one.
    pub(super) fn lamp(&mut self, at: V3, r: f32, a: f32, ink: Ink) {
        let r = r * near(at[2]);
        self.push(&[at], at, a, ink, Shape::Lamp { r });
    }

    /// Every face of `sector` the camera can see, with the edges of its flat
    /// ones.
    pub(super) fn sector(&mut self, pose: &Pose, sector: &Sector, finish: Finish) {
        let Sector {
            inner,
            outer,
            z: (low, high),
            start,
            span,
        } = *sector;
        const CUTS: usize = 5;
        let at = |r: f32, step: usize, z: f32| {
            pose.place(round(r, start + span * step as f32 / CUTS as f32, z))
        };
        for (z, side) in [(low, -1.), (high, 1.)] {
            let normal = scale(pose.facing(), side);
            let corners: [V3; 2 * (CUTS + 1)] = core::array::from_fn(|n| {
                if n <= CUTS {
                    at(outer, n, z)
                } else {
                    at(inner, 2 * CUTS + 1 - n, z)
                }
            });
            if self.sees(middle(&corners), normal) {
                self.face(&corners, normal, finish.face, finish.ink);
                // The outer edge catches the light; the inner one sits in shade.
                self.line(&corners[..=CUTS], finish.edge, finish.width, finish.ink);
                self.line(
                    &corners[CUTS + 1..],
                    0.6 * finish.edge,
                    0.8 * finish.width,
                    finish.ink,
                );
            }
        }
        for step in 0..CUTS {
            let mid = start + span * (step as f32 + 0.5) / CUTS as f32;
            for (r, side) in [(outer, 1.), (inner, -1.)] {
                let wall = [
                    at(r, step, low),
                    at(r, step + 1, low),
                    at(r, step + 1, high),
                    at(r, step, high),
                ];
                let normal = pose.aim(round(side, mid, 0.));
                self.face(&wall, normal, finish.face, finish.ink);
            }
        }
        for (step, turn) in [(0, -TAU / 4.), (CUTS, TAU / 4.)] {
            let cap = [
                at(inner, step, low),
                at(outer, step, low),
                at(outer, step, high),
                at(inner, step, high),
            ];
            let angle = start + span * step as f32 / CUTS as f32;
            let normal = pose.aim(round(1., angle + turn, 0.));
            self.face(&cap, normal, finish.face, finish.ink);
        }
    }

    /// Glyph `id` of the studies' script, engraved on the plane through
    /// `pose`'s own point `at` and turned by `angle` in it.
    pub(super) fn rune(
        &mut self,
        pose: &Pose,
        at: V3,
        (r, angle): (f32, f32),
        id: usize,
        a: f32,
        ink: Ink,
    ) {
        let (sin, cos) = angle.sin_cos();
        let strokes: Vec<V3> = RUNE_STROKES[id % RUNE_STROKES.len()]
            .iter()
            .map(|&stop| {
                let [x, y] = RUNE_POINTS[stop];
                pose.place(add(
                    at,
                    [r * (x * cos - y * sin), r * (x * sin + y * cos), 0.],
                ))
            })
            .collect();
        self.line(&strokes, a, (0.11 * r).max(0.76), ink);
    }

    /// Whether a face at `at` looking along `normal` is turned to the camera.
    pub(super) fn sees(&self, at: V3, normal: V3) -> bool {
        dot(normal, sub([0., 0., EYE], at)) > 0.
    }

    /// Hands every mark to `g`, the farthest first. One that has flown clear of
    /// the gap is dropped here, since the painter's clip would only waste it.
    pub(super) fn draw(self, g: &mut G) {
        self.draw_through(g, |at| at, 1.);
    }

    /// The same marks with each one's opacity put through `shade`, which is told
    /// the ink and whether the mark is a filled face: how a fleet's census lifts
    /// a figure as the fleet takes up work.
    pub(super) fn relit(mut self, shade: impl Fn(f32, Ink, bool) -> f32) -> Self {
        for mark in &mut self.marks {
            mark.alpha = shade(mark.alpha, mark.ink, mark.shape == Shape::Face);
        }
        self
    }

    /// [`Space::draw`] carried through a frame of the study's own: `frame` takes
    /// each flat point to the stage's local units, and `size` is how large one of
    /// the frame's units is there. A study laid out on a bench passes the
    /// bench's point and width, so each bay holds a space of its own.
    pub(super) fn draw_through(
        mut self,
        g: &mut G,
        frame: impl Fn((f32, f32)) -> (f32, f32),
        size: f32,
    ) {
        for point in &mut self.points {
            *point = frame(*point);
        }
        self.marks.sort_by(|a, b| a.depth.total_cmp(&b.depth));
        let edge = (g.unit_w / 2., g.unit_h / 2.);
        for mark in &self.marks {
            let points = &self.points[mark.points.0..mark.points.1];
            if clear_of(points, edge) {
                continue;
            }
            g.part(mark.part, |g| match mark.shape {
                Shape::Face => g.path(points, mark.alpha, 0., mark.ink),
                Shape::Line { width } => g.path(points, mark.alpha, size * width, mark.ink),
                Shape::Dot { r } => g.dot(points[0], size * r, mark.alpha, mark.ink),
                Shape::Lamp { r } => g.light(points[0], size * r, mark.alpha, mark.ink),
            });
        }
    }

    /// One mark at its depth, dimmed by the haze and by what stands before it. A
    /// status mark says what a row's dot says, so neither one dims it.
    fn push(&mut self, points: &[V3], middle: V3, a: f32, ink: Ink, shape: Shape) {
        if a <= 0.001 || points.iter().any(|p| p[2] > EYE - NEAR) {
            return;
        }
        let alpha = match ink {
            Ink::Primary | Ink::Muted => {
                let covers = self.covers.iter().filter(|cover| cover.hides(middle));
                a * haze(middle[2]) * COVERED.powi(covers.count() as i32)
            }
            _ => a,
        };
        let from = self.points.len();
        self.points.extend(points.iter().map(|&p| project(p)));
        self.marks.push(Mark {
            depth: middle[2],
            points: (from, self.points.len()),
            alpha,
            ink,
            part: self.part,
            shape,
        });
    }
}

/// The twenty faces of a cut stone: the caps about its two ends and the belt
/// between them, as corners a unit from its middle.
fn facets() -> impl Iterator<Item = [V3; 3]> {
    let level = 0.2_f32.sqrt();
    let belt = (1. - level * level).sqrt();
    let up = move |i: usize| round(belt, i as f32 * TAU / 5., level);
    let down = move |i: usize| round(belt, (i as f32 + 0.5) * TAU / 5., -level);
    (0..5).flat_map(move |i| {
        [
            [[0., 0., 1.], up(i), up(i + 1)],
            [up(i), up(i + 1), down(i)],
            [down(i), down(i + 1), up(i + 1)],
            [[0., 0., -1.], down(i), down(i + 1)],
        ]
    })
}

/// How much larger than life a mark `z` toward the viewer is drawn.
pub(super) fn near(z: f32) -> f32 {
    EYE / (EYE - z).max(NEAR)
}

/// The share of its opacity a mark `z` toward the viewer keeps.
fn haze(z: f32) -> f32 {
    clamp(FAR_SHARE + (1. - FAR_SHARE) * ramp(-HAZE, 0.7 * HAZE, z))
}

/// Where the camera sees `p`, in the stage's local units: the fleet weather
/// projects a node through the same lens the solids are drawn through, so its
/// ripple measures from the point the frame draws it at.
pub(super) fn project(p: V3) -> (f32, f32) {
    let near = near(p[2]);
    (p[0] * near, p[1] * near)
}

/// Whether all of `points` lie past one same side of a box reaching `edge` from
/// the middle.
fn clear_of(points: &[(f32, f32)], (wide, high): (f32, f32)) -> bool {
    points.iter().all(|p| p.0 < -wide)
        || points.iter().all(|p| p.0 > wide)
        || points.iter().all(|p| p.1 < -high)
        || points.iter().all(|p| p.1 > high)
}

fn middle(points: &[V3]) -> V3 {
    let sum = points.iter().fold([0.; 3], |sum, &p| add(sum, p));
    scale(sum, 1. / points.len().max(1) as f32)
}

mod solids;

#[cfg(test)]
mod tests;
