//! The draw stream a study produces and the helpers it produces it with — the
//! handoff's `core.js` `g` and `paint.js`'s contract as Rust data.
//!
//! A [`Frame`] is a stage and an ordered list of [`Draw`]s. The first draw is
//! always the floor over the whole panel; every draw after it is cut to the
//! frame's [`Clip`], so nothing a study draws can reach the rows. Positions are
//! laid out in the stage's local units and converted to the panel's pixels
//! here, once, as each draw is made; nothing downstream moves a point, and the
//! painter only adds the panel's own origin.

use super::{
    census::Census,
    fleet::Mood,
    momentum::Whirl,
    stage::{Stage, TAU, phase, sample},
};
use spaceport_client::protocol::AgentStatus;
use spaceport_settings::AmbientOrnaments;

/// The least a stroke is drawn at, in panel pixels: a hairline that survives a
/// cramped panel, whatever the scale.
const HAIRLINE: f32 = 0.42;

/// The most a fill shows however bright its study, before [`GAIN`]: 0.2212 ×
/// 1.13 stays under the 0.25 a broad wash may show, which is what keeps the rows
/// over it readable. It is the handoff's own polygon cap, and the fleet scenes
/// hold their fills to the same value through the census.
const FILL_CEILING: f32 = 0.2212;

/// The share every alpha is lifted by before the cap: the shapes sit over a
/// washed panel, not a black one.
const GAIN: f32 = 1.13;

/// Which of the panel's inks a draw uses: `paint.js`'s `c` index into the
/// theme's inks, and the one the fleet group adds for the state it reports.
/// Distinct from [`crate::ambient::Ink`], which holds the colours themselves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ink {
    /// The theme's primary accent: the figure itself.
    Primary,
    /// The theme's muted colour: the marks that frame it.
    Muted,
    /// The status colour the theme draws a blocked agent in: the blocked
    /// beacon's one mark, a blocked creature of the fleet garden and a blocked
    /// node of the fleet weather, so the scene's red means what a blocked row's
    /// dot means.
    Blocked,
    /// The status colours the fleet garden draws a creature in and the fleet
    /// weather a node, from the same source the rows draw their own marks from:
    /// a working agent's, an idle one's, a finished one's, and one whose state
    /// the daemon has not named.
    Idle,
    Working,
    Done,
    Unknown,
}

/// Which group of a frame a draw belongs to: the floor every frame opens with,
/// the figure the study draws, and the ornamentals the handoff's instruments
/// draw around it. `[sidebar] ambient_ornaments = "none"` drops the
/// ornamentals once the frame is built and keeps the floor and the figure, so a
/// scene draws its own shape and none of the furniture about it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// The glow over the whole panel that every frame opens with.
    Floor,
    /// The study's own figure, and the fleet's marks in the fleet's three
    /// scenes: what a frame is about, and what it keeps whatever the config
    /// says.
    Figure,
    /// The scale of bars down both edges of the panel.
    EdgeCues,
    /// The rings and vanes behind the figure.
    Backlight,
    /// The glyph run, the bar run and the rule at each end of the panel.
    EdgeRows,
    /// The branches that carry the figure's marks toward each edge.
    Bus,
    /// The channel above and the one below the figure, and the rails along a
    /// tall gap.
    Channels,
    /// The indexed runs a generous gap earns out in the margins.
    Margins,
    /// The haze an instrument lays over its own room, where a study draws one:
    /// the atmosphere behind its figure rather than the figure itself.
    Atmosphere,
    /// The bed an instrument sits its figure on, where a study draws one: the
    /// framed panel under the shapes rather than the shapes.
    Plate,
    /// The readout an instrument overlays on its figure, where a study draws
    /// one: the marks about the shapes rather than the shapes.
    Hud,
}

impl Part {
    /// The ornamental parts, in the vocabulary's order: every part a config can
    /// leave out, which is every one but the floor and the figure.
    pub const ORNAMENTALS: &[Self] = &[
        Self::EdgeCues,
        Self::Backlight,
        Self::EdgeRows,
        Self::Bus,
        Self::Channels,
        Self::Margins,
        Self::Atmosphere,
        Self::Plate,
        Self::Hud,
    ];

    /// Whether a draw of this part survives `ornaments`: the floor and the
    /// figure always do, and an ornamental only while the config wants every
    /// part.
    pub fn shows(self, ornaments: AmbientOrnaments) -> bool {
        ornaments == AmbientOrnaments::All || !Self::ORNAMENTALS.contains(&self)
    }
}

/// One shape a study draws, in panel pixels, in the order the painter draws
/// it. A path with no width is a fill, which closes its points; with a width it
/// is a round-joined stroke.
#[derive(Clone, Debug, PartialEq)]
pub enum Draw {
    /// An axis-aligned rectangle, already inside the panel and the gap.
    Quad {
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        ink: Ink,
        alpha: f32,
        part: Part,
    },
    /// A line through `points`, `width` pixels wide, or the area they enclose
    /// when `width` is 0.
    Path {
        points: Vec<(f32, f32)>,
        width: f32,
        ink: Ink,
        alpha: f32,
        part: Part,
    },
}

impl Draw {
    /// The group of the frame this shape belongs to.
    pub fn part(&self) -> Part {
        match self {
            Self::Quad { part, .. } | Self::Path { part, .. } => *part,
        }
    }
}

/// The rectangle a frame's draws after the floor are cut to, in panel pixels:
/// `paint.js`'s clip, which is the gap the stage found.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Clip {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

/// One instant of one study: the stage it was given and the draws it made
/// there, the floor first.
#[derive(Clone, Debug, PartialEq)]
pub struct Frame {
    pub stage: Stage,
    pub draws: Vec<Draw>,
}

impl Frame {
    /// The rectangle every draw but the floor is cut to: the whole panel across,
    /// and the gap down.
    pub fn clip(&self) -> Clip {
        Clip {
            x: 0.,
            y: self.stage.top,
            w: self.stage.x * 2.,
            h: self.stage.room,
        }
    }

    /// Keeps the draws whose part `ornaments` shows, so a config that turns the
    /// ornamentals off leaves the floor and the figure alone. The caller makes
    /// this the last step before the painter cuts the frame to its clip, so a
    /// dropped shape never reaches the canvas; `all` keeps every draw exactly
    /// as the study made it.
    pub fn retain_parts(&mut self, ornaments: AmbientOrnaments) {
        if ornaments == AmbientOrnaments::All {
            return;
        }
        self.draws.retain(|draw| draw.part().shows(ornaments));
    }
}

/// The helpers one study draws with — `core.js`'s `g`. It holds the loop's
/// phase, the review control, the room's local unit space and the drawing calls
/// the studies share; a study is a function from it to the draws it makes, and
/// the calls below are the ones the original instruments are written in.
///
/// Positions are local, measured from the middle of the gap, so a study's
/// figure does not depend on where the sidebar's rows left the room. Each call
/// converts its points to panel pixels as it pushes its draw, and drops what
/// cannot show rather than folding it against an edge.
pub struct G<'a> {
    /// Where the study sits in the review app's order.
    pub i: usize,
    /// How far through the loop this frame is, in 0..1.
    pub t: f32,
    /// The same as an angle: one full turn per loop.
    pub q: f32,
    /// The review control, from -1 to 1: the control doubled about its middle.
    pub m: f32,
    /// The panel's width in local units: a readout at a share of it lands at
    /// the same share across whichever panel the study is drawn in.
    pub unit_w: f32,
    /// The gap's height in local units.
    pub unit_h: f32,
    pub stage: Stage,
    /// What the figure may react to beside the loop.
    pub mood: Mood,
    /// How a hand has set the figure turning, for the studies that can be thrown.
    pub whirl: Whirl,
    /// The marks of each state still to be drawn, by the state's own number: see
    /// [`G::hear`].
    left: [usize; 5],
    /// The panel's width in panel pixels, which a rect is clipped against.
    w: f32,
    /// The part every draw made right now carries, which [`G::part`] sets for
    /// the length of a scope.
    part: Part,
    out: &'a mut Vec<Draw>,
    /// The local points a curve is sampled into before they are converted: one
    /// buffer for the whole frame, so a study's arcs and glyphs are collected
    /// once each rather than twice.
    scratch: Vec<(f32, f32)>,
}

impl<'a> G<'a> {
    /// The helper set for one frame of study `i`, in a `w` wide panel `seconds`
    /// into the loop at the review `control` in 0..1, drawing in `stage` and
    /// appending to `out`.
    pub fn new(
        i: usize,
        w: f32,
        seconds: f32,
        control: f32,
        stage: Stage,
        out: &'a mut Vec<Draw>,
    ) -> Self {
        let t = phase(seconds);
        Self {
            i,
            t,
            q: TAU * t,
            m: control * 2. - 1.,
            unit_w: w / stage.scale_x,
            unit_h: stage.room / stage.scale_y,
            stage,
            mood: Mood::default(),
            whirl: Whirl::default(),
            left: [0; 5],
            w,
            part: Part::Figure,
            out,
            scratch: Vec::new(),
        }
    }

    /// Has the figure react to `mood`, with `census` the marks it will draw.
    pub(super) fn hear(&mut self, mood: Mood, census: &Census) {
        self.mood = mood;
        self.left = [0; 5];
        for &status in census.slots() {
            self.left[status as usize] += 1;
        }
    }

    /// Told of each agent's mark as it is drawn, in `status`: the seconds since its
    /// change when it is the mark of an agent that just changed. The last mark of
    /// a state is its latest change, the one before it the change before.
    pub(super) fn heard(&mut self, status: AgentStatus) -> Option<f32> {
        let left = &mut self.left[status as usize];
        *left = left.checked_sub(1)?;
        self.mood.news.of(status).nth(*left)
    }

    /// `body` with every draw it makes carrying `part`, so a study or a
    /// preamble tags a group of its shapes once rather than each shape. Scopes
    /// nest, and the part in force is the one it was before `body` returns.
    pub fn part(&mut self, part: Part, body: impl FnOnce(&mut Self)) {
        let tagged = core::mem::replace(&mut self.part, part);
        body(self);
        self.part = tagged;
    }

    /// `a` as a draw's opacity: lifted by [`GAIN`], capped at the ambient
    /// layer's ceiling, and scaled by how strongly the stage draws.
    pub fn alpha(&self, a: f32) -> f32 {
        (a * GAIN).min(crate::ambient::MAX_ALPHA) * self.stage.strength
    }

    /// `r` from `at` at `angle` radians from the positive x axis, in local
    /// units.
    pub fn polar(&self, at: (f32, f32), r: f32, angle: f32) -> (f32, f32) {
        polar(at.0, at.1, r, angle)
    }

    /// The local points `p` as a stroke `width` wide or, with no width, a fill.
    /// Nothing under 0.001 shows, and neither does a single point.
    pub fn path(&mut self, p: &[(f32, f32)], a: f32, width: f32, ink: Ink) {
        if a <= 0.001 || p.len() < 2 {
            return;
        }
        let points = p.iter().map(|&(x, y)| self.place(x, y)).collect();
        self.push(points, a, width, ink);
    }

    /// The panel point a local `(x, y)` lands on: the stage's scale across the
    /// panel for `x`, its own down the gap for `y`.
    fn place(&self, x: f32, y: f32) -> (f32, f32) {
        (
            self.stage.x + self.stage.scale_x * x,
            self.stage.y + self.stage.scale_y * y,
        )
    }

    /// `n` steps from 0 to 1 along `at`'s local points, drawn as one path
    /// exactly as [`G::path`] draws the points a study collects itself: the same
    /// samples, converted the same way, but collected in the frame's own buffer.
    pub fn trace(
        &mut self,
        n: usize,
        a: f32,
        width: f32,
        ink: Ink,
        at: impl Fn(f32, usize) -> (f32, f32),
    ) {
        if a <= 0.001 {
            return;
        }
        let n = n.max(1);
        self.collect((0..=n).map(|i| at(i as f32 / n as f32, i)), a, width, ink);
    }

    /// `points`, in local units, sampled through the frame's buffer and pushed
    /// as one draw.
    fn collect(&mut self, points: impl Iterator<Item = (f32, f32)>, a: f32, width: f32, ink: Ink) {
        let mut local = core::mem::take(&mut self.scratch);
        local.clear();
        local.extend(points);
        let panel = local.iter().map(|&(x, y)| self.place(x, y)).collect();
        self.push(panel, a, width, ink);
        self.scratch = local;
    }

    /// [`G::path`] without the guard on `a`, for a family that asks the
    /// handoff's guard of a shape's own opacity before the fleet lifts it: the
    /// glow can take a mark the handoff still drew under the threshold, and
    /// dropping it would drop a draw the handoff's own frame holds.
    pub fn shaded(&mut self, p: &[(f32, f32)], a: f32, width: f32, ink: Ink) {
        let points = p.iter().map(|&(x, y)| self.place(x, y)).collect();
        self.push(points, a, width, ink);
    }

    /// `points`, already in panel pixels, pushed as one draw: the opacity, the
    /// stroke width and the ink a study's shape carries. A stroke keeps the
    /// stage's vertical scale: a short gap already stretches every shape across,
    /// and drawing the lines wider by the same share would thicken the figure
    /// with the panel instead of stretching it.
    fn push(&mut self, points: Vec<(f32, f32)>, a: f32, width: f32, ink: Ink) {
        let alpha = if width > 0. {
            self.alpha(a)
        } else {
            self.alpha(a.min(FILL_CEILING))
        };
        self.out.push(Draw::Path {
            points,
            width: if width > 0. {
                (self.stage.scale_y * width).max(HAIRLINE)
            } else {
                0.
            },
            ink,
            alpha,
            part: self.part,
        });
    }

    /// One straight stroke from `from` to `to`.
    pub fn line(&mut self, from: (f32, f32), to: (f32, f32), a: f32, width: f32, ink: Ink) {
        self.path(&[from, to], a, width, ink);
    }

    /// A rectangle `size` across from `at`, clipped to the panel and the gap: a
    /// rect that ends up wholly outside them is dropped rather than folded onto
    /// a border, which would pile shapes along the edge.
    pub fn rect(&mut self, at: (f32, f32), size: (f32, f32), a: f32, ink: Ink) {
        if a <= 0.001 {
            return;
        }
        self.shaded_rect(at, size, a, ink);
    }

    /// [`G::rect`] without the guard on `a`, for a family that asks the
    /// handoff's guard of a shape's own opacity before the fleet lifts it: the
    /// glow can take a mark the handoff still drew under the threshold, and
    /// dropping it would drop a draw the handoff's own frame holds.
    pub(super) fn shaded_rect(&mut self, at: (f32, f32), size: (f32, f32), a: f32, ink: Ink) {
        let (left, top) = self.place(at.0, at.1);
        let (right, bottom) = self.place(at.0 + size.0, at.1 + size.1);
        self.quad((left, top), (right - left, bottom - top), a, ink);
    }

    /// A rectangle already in panel pixels, clipped to the panel and the gap.
    fn quad(&mut self, at: (f32, f32), size: (f32, f32), a: f32, ink: Ink) {
        let (left, top) = (at.0.max(0.), at.1.max(self.stage.top));
        let (right, bottom) = (
            (at.0 + size.0).min(self.w),
            (at.1 + size.1).min(self.stage.bottom),
        );
        if right > left && bottom > top {
            self.out.push(Draw::Quad {
                x: left,
                y: top,
                w: right - left,
                h: bottom - top,
                ink,
                alpha: self.alpha(a),
                part: self.part,
            });
        }
    }

    /// A square `r` across centred on `at`: a return, a node, a stud.
    pub fn dot(&mut self, at: (f32, f32), r: f32, a: f32, ink: Ink) {
        self.rect((at.0 - r / 2., at.1 - r / 2.), (r, r), a, ink);
    }

    /// An arc `r` about `at`, cut into segments `sweep` and `r` make worth
    /// drawing: at most sixteen to the radian, and never fewer than five.
    pub fn arc(&mut self, at: (f32, f32), r: f32, sweep: Sweep, a: f32, width: f32, ink: Ink) {
        let steps = (sweep.span.abs() * (4. + r.sqrt()).min(16.)).ceil().max(5.);
        self.trace(
            steps as usize,
            a,
            width,
            ink,
            arc_trace(at.0, at.1, r, sweep.start, sweep.span, sweep.aspect),
        );
    }

    /// A lamp `r` across at `at`: four nested fills of falling opacity and a
    /// bright stud, so it reads as a glow rather than a disc.
    pub fn light(&mut self, at: (f32, f32), r: f32, a: f32, ink: Ink) {
        for (spread, share) in [(2., 0.045), (1., 0.1), (0.52, 0.21), (0.24, 0.49)] {
            self.trace(
                14,
                a * share,
                0.,
                ink,
                arc_trace(at.0, at.1, r * spread, 0., TAU, 1.),
            );
        }
        self.dot(at, (r * 0.25).max(1.4), a, ink);
    }

    /// A beam through `p`: a wide faint shaft, a narrower one, and the line
    /// itself, all along the same points.
    pub fn ray(&mut self, p: &[(f32, f32)], a: f32, width: f32, ink: Ink) {
        self.path(p, a * 0.09, 8. * width, ink);
        self.path(p, a * 0.23, 3. * width, ink);
        self.path(p, a, width, ink);
    }

    /// A cross `r` out from `at` equally in both axes: a registration mark.
    pub fn cross(&mut self, at: (f32, f32), r: f32, a: f32, ink: Ink) {
        self.line((at.0 - r, at.1), (at.0 + r, at.1), a, 1., ink);
        self.line((at.0, at.1 - r), (at.0, at.1 + r), a, 1., ink);
    }

    /// The four corner brackets of a rectangle `size` across centred on `at`,
    /// each `r` long: the frame a study's figure sits in.
    pub fn corners(&mut self, at: (f32, f32), size: (f32, f32), r: f32, a: f32, ink: Ink) {
        for side in [-1., 1.] {
            for edge in [-1., 1.] {
                let x = at.0 + side * size.0 * 0.5;
                let y = at.1 + edge * size.1 * 0.5;
                let bracket = [(x - r * side, y), (x, y), (x, y - r * edge)];
                self.path(&bracket, a, 1.2, ink);
            }
        }
    }

    /// A glyph of the studies' own script, `r` across at `at`, built from `id`'s
    /// stroke order on a hexagonal grid and turned by `angle`. The id also
    /// picks whether the glyph carries its stud.
    pub fn rune(&mut self, at: (f32, f32), r: f32, id: i32, a: f32, ink: Ink, angle: f32) {
        let (sin, cos) = angle.sin_cos();
        let place = |[along, across]: [f32; 2]| {
            (
                at.0 + r * (along * cos - across * sin),
                at.1 + r * (along * sin + across * cos),
            )
        };
        let key = RUNE_STROKES[(id.unsigned_abs() % 12) as usize];
        // A glyph is its own points, not a sampled curve: `trace` draws one
        // point per step plus the first, so a glyph of `key`'s length asks for
        // one step fewer.
        self.trace(key.len() - 1, a, (0.11 * r).max(0.76), ink, |_, i| {
            place(RUNE_POINTS[key[i]])
        });
        if id % 3 == 0 {
            return;
        }
        let stud = place(RUNE_POINTS[(id.unsigned_abs() % 6) as usize]);
        self.dot(stud, (0.24 * r).max(0.9), a, ink);
    }
}

/// The point `r` from (`x`, `y`) at `angle` radians from the positive x axis.
pub fn polar(x: f32, y: f32, r: f32, angle: f32) -> (f32, f32) {
    (x + r * angle.cos(), y + r * angle.sin())
}

/// `n` steps along an arc of `r` about (`x`, `y`), from `start` through `sweep`
/// radians, with the sine term scaled by `aspect`. A squashed arc is how the
/// instruments draw a membrane or a projected ring.
pub fn arc_points(
    x: f32,
    y: f32,
    r: f32,
    start: f32,
    sweep: f32,
    n: usize,
    aspect: f32,
) -> Vec<(f32, f32)> {
    sample(n, arc_trace(x, y, r, start, sweep, aspect))
}

/// The same points [`arc_points`] makes, as the closure [`G::trace`] takes: the
/// arc's formula in one place, so a study's own arcs and the ones it draws
/// through the helper set are sampled alike.
pub fn arc_trace(
    x: f32,
    y: f32,
    r: f32,
    start: f32,
    sweep: f32,
    aspect: f32,
) -> impl Fn(f32, usize) -> (f32, f32) {
    move |f, _| {
        let angle = start + sweep * f;
        (x + r * angle.cos(), y + r * aspect * angle.sin())
    }
}

/// How an arc runs: where it starts, how far it sweeps, and how far its circle
/// is squashed across.
#[derive(Clone, Copy, Debug)]
pub struct Sweep {
    /// Radians from the positive x axis the arc starts at.
    pub start: f32,
    /// Radians it runs through; [`TAU`] is a whole ring.
    pub span: f32,
    /// How far the sine term is scaled: 1 is a circle, more is an oval.
    pub aspect: f32,
}

impl Sweep {
    /// A round arc `span` radians long, starting at `start`.
    pub fn of(start: f32, span: f32) -> Self {
        Self {
            start,
            span,
            aspect: 1.,
        }
    }

    /// The whole ring.
    pub fn ring() -> Self {
        Self::of(0., TAU)
    }

    /// This arc squashed `aspect` across, as the taller studies' rings are.
    pub fn squashed(self, aspect: f32) -> Self {
        Self { aspect, ..self }
    }
}

/// The vertices of the hexagonal grid the studies' script is built on, unit
/// scale, at the top and running clockwise round the ring before the middle.
pub(super) const RUNE_POINTS: [[f32; 2]; 9] = [
    [0., -1.],
    [0.76, -0.52],
    [0.76, 0.52],
    [0., 1.],
    [-0.76, 0.52],
    [-0.76, -0.52],
    [0., 0.],
    [0., 0.52],
    [0., -0.52],
];

/// The stroke orders of the script's twelve glyphs, each a walk over
/// [`RUNE_POINTS`].
pub(super) const RUNE_STROKES: [&[usize]; 12] = [
    &[5, 0, 1, 6, 4, 3],
    &[0, 3, 2, 6, 5],
    &[4, 2, 1, 5, 4, 6, 0],
    &[4, 0, 2, 4],
    &[0, 6, 1, 2, 3, 4],
    &[5, 1, 3, 5, 6, 2],
    &[0, 5, 6, 1, 2, 4],
    &[1, 5, 3, 0, 2],
    &[0, 2, 3, 4, 6, 1],
    &[0, 1, 5, 4, 2, 3],
    &[2, 3, 5, 1, 6, 7],
    &[0, 4, 3, 6, 1, 2],
];

#[cfg(test)]
mod tests;
