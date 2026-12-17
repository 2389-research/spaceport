//! The handoff's `core.js` as Rust data: the gap a study is given between the
//! sidebar's occupied bands, and the ordered command list one study draws at
//! one instant.
//!
//! A frame is a pure function of the panel's size, the occupied bands, the
//! loop's time and the review control, so a test can pin the geometry instead
//! of the pixels, and the app can derive the same frame again on reveal without
//! restarting anything. Positions are laid out from the middle of the gap in
//! local units and converted to window pixels here, once, as each command is
//! emitted; nothing downstream moves a point.

use crate::ambient::{FLOOR, MAX_ALPHA};

use super::math::{TAU, arc_points, ramp};

/// Pixels kept clear on each side of an occupied band, so no mark of a study
/// touches a row's text.
const PROTECTION: f32 = 12.;

/// A gap the panel's next band leaves is taken over the one held so far unless
/// it is more than this much shorter: within two pixels the later gap wins, so
/// a split that lands in one place stops flickering between two.
const TIE: f32 = 2.;

/// Room at or under which only the floor shows: there is no figure to draw.
pub const QUIET_ROOM: f32 = 56.;

/// Room a study needs before it draws at full strength. Between this and
/// [`QUIET_ROOM`] it fades with the room it has.
const SOLID_ROOM: f32 = 169.;

/// How many times the panel's own width the room has to reach for the wide
/// layout: below this the panel is crowded, and its figure is drawn closer.
const WIDE_RATIO: f32 = 1.52;

/// The width the studies are composed at, in logical pixels: [`Stage::scale`]
/// is the panel's width against it, capped by the room.
const BASE_WIDTH: f32 = 232.;

/// The smallest scale a stage is drawn at, so a flat gap still yields finite
/// local units.
const MIN_SCALE: f32 = 0.001;

/// The height each study is composed for, in logical pixels, in the review
/// app's order — Phase Lock, Xenotype, Fold Engine, Rosetta, Intercept, Flux
/// Stack, Sideband, Hypercage, Mind Map, Strata. A taller reserve draws the
/// study larger, up to the width's own scale.
const SPANS: [f32; 10] = [232., 318., 245., 274., 240., 318., 239., 236., 300., 263.];

/// The steps a second of the loop is measured in. A frame's phase is a whole
/// number of these, so the same instant always gives the same geometry
/// however the clock reached it.
const PHASE_TICKS: f64 = 1e8;

/// The steps one loop is measured in, taken from the ambient layer's loop so a
/// study's period cannot drift from the animation's.
const PHASE_STEPS: f64 = crate::ambient::LOOP as f64 * PHASE_TICKS;

/// Which of the panel's two inks a command draws in: `paint.js`'s `c` index
/// into the theme's inks. Distinct from [`crate::ambient::Ink`], which holds
/// the two colours themselves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ink {
    /// The theme's primary accent: the figure itself.
    Primary,
    /// The theme's muted colour: the marks that frame it.
    Muted,
}

/// One shape a study draws, in window pixels, in the order the painter draws
/// it. A stroke carries its width `d`; a fill closes its points and has none.
#[derive(Clone, Debug, PartialEq)]
pub enum Command {
    /// An axis-aligned rectangle, already inside the panel and the gap.
    Quad {
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        c: Ink,
        a: f32,
    },
    /// A round-joined polyline `d` pixels wide through `p`.
    Stroke {
        p: Vec<(f32, f32)>,
        d: f32,
        c: Ink,
        a: f32,
    },
    /// The area `p` encloses.
    Fill { p: Vec<(f32, f32)>, c: Ink, a: f32 },
}

/// How a study is laid out in the gap the sidebar leaves it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StageKind {
    /// Ambient off: the panel draws nothing at all.
    Off,
    /// [`QUIET_ROOM`] or less: only the floor.
    Quiet,
    /// Under `SOLID_ROOM`: the central figure, with the extra channels faded.
    Dimmed,
    /// The room is at least `WIDE_RATIO` times the panel's width tall: the
    /// figure has space round it.
    Wide,
    /// The room is shorter than that, so the figure sits close to its width.
    Close,
}

/// The room a study is given between the sidebar's occupied bands, and how it
/// scales into it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stage {
    /// The top of the gap, in window pixels from the panel's top edge.
    pub top: f32,
    /// The bottom of the gap, in the same pixels.
    pub bottom: f32,
    /// The gap's height: `bottom - top`.
    pub room: f32,
    /// How strongly a study shows there, from 0 to 1: the room's height
    /// ramped from [`QUIET_ROOM`] to `SOLID_ROOM`. Every alpha is scaled by
    /// it, so a cramped panel fades rather than crowds.
    pub strength: f32,
    /// Which layout the room admits.
    pub kind: StageKind,
    /// Window pixels per local unit of a study's own coordinates.
    pub scale: f32,
    /// The height the study is composed for, in local pixels.
    pub span: f32,
    /// Whether the panel is worth drawing a study in at all.
    pub animate: bool,
    /// The gap's middle across the panel: the local origin's column.
    pub x: f32,
    /// The gap's middle down the panel: the local origin's row.
    pub y: f32,
}

/// The gap the sidebar's occupied `rows` leave in a `w` by `h` panel, and how
/// study `i` fills it. `rows` are the occupied bands as `(top, bottom)` pairs,
/// in panel order from the top down; `off` asks for the layout an off ambient
/// layer would have, whose kind is [`StageKind::Off`] and which never animates.
///
/// The gap is the largest run between bands, each side held `PROTECTION`
/// pixels clear of them and clipped to the panel, and a near tie goes to the
/// later run.
pub fn layout(i: usize, w: f32, h: f32, rows: &[(f32, f32)], off: bool) -> Stage {
    let (mut top, mut bottom) = (0., 0.);
    let mut last = 0.;
    for (lo, hi) in rows.iter().copied().chain([(h, h)]) {
        // A band's own top edge leaves room above it, but the panel's foot
        // does not: the sentinel that closes the walk has no band below it.
        let clear = if lo < h { PROTECTION } else { 0. };
        let end = (lo - clear).min(h).max(0.);
        if end >= last && end - last >= bottom - top - TIE {
            top = last;
            bottom = end;
        }
        last = (hi + PROTECTION).max(last).min(h);
    }
    let room = bottom - top;
    let strength = ramp(QUIET_ROOM, SOLID_ROOM, room);
    let kind = if off {
        StageKind::Off
    } else if room <= QUIET_ROOM {
        StageKind::Quiet
    } else if room < SOLID_ROOM {
        StageKind::Dimmed
    } else if room >= w * WIDE_RATIO {
        StageKind::Wide
    } else {
        StageKind::Close
    };
    let span = SPANS[i];
    Stage {
        top,
        bottom,
        room,
        strength,
        kind,
        scale: (w / BASE_WIDTH).min(room / span).max(MIN_SCALE),
        span,
        animate: !off && room > QUIET_ROOM,
        x: w / 2.,
        y: (top + bottom) / 2.,
    }
}

/// How far through the loop `time` seconds are, in 0..1: rounded to a step
/// first, so a frame is the same at the same instant however it was reached,
/// and wrapped, so the loop has no seam at its end.
pub fn phase(time: f32) -> f32 {
    let step = (f64::from(time) * 1e8).round();
    let wrapped = ((step % PHASE_STEPS) + PHASE_STEPS) % PHASE_STEPS;
    (wrapped / PHASE_STEPS) as f32
}

/// Every shape study `i` draws in a `w` by `h` panel, `time` seconds into the
/// loop, for the sidebar's occupied `rows` and the review control `tune` in
/// 0..1. Off, or a panel with no area, draws nothing; otherwise the first
/// command is always the floor over the whole panel, and a panel too short for
/// a figure keeps only that.
///
/// Nothing here reads the clock: the caller passes the phase in seconds, and
/// the same arguments always give the same commands.
pub fn commands(
    i: usize,
    w: f32,
    h: f32,
    time: f32,
    rows: &[(f32, f32)],
    tune: f32,
    off: bool,
) -> Vec<Command> {
    if off || w <= 0. || h <= 0. {
        return Vec::new();
    }
    // Off has already returned, so the stage is the animating one.
    let stage = layout(i, w, h, rows, false);
    let floor = Command::Quad {
        x: 0.,
        y: 0.,
        w,
        h,
        c: Ink::Primary,
        a: FLOOR,
    };
    if !stage.animate {
        return vec![floor];
    }
    let t = phase(time);
    let mut g = G {
        i,
        t,
        q: TAU * t,
        m: tune * 2. - 1.,
        unit_w: w / stage.scale,
        unit_h: stage.room / stage.scale,
        stage,
        w,
        out: vec![floor],
    };
    super::preamble::draw(&mut g);
    super::plots::plot(i, &mut g);
    g.out
}

/// The helpers one study draws with — `core.js`'s `g`. It holds the loop's
/// phase, the review control, the room's local unit space and the drawing calls
/// the studies share; a plot is a function from it to the commands it emits,
/// and the calls below are the ones the original instruments are written in.
///
/// Positions are local, measured from the middle of the gap, so a study's
/// figure is independent of where the sidebar's rows left the room. Each call
/// converts its points to window pixels as it emits its command, and drops what
/// cannot show rather than folding it against an edge.
pub struct G {
    /// Where the study sits in the review app's order.
    pub i: usize,
    /// How far through the loop this frame is, in 0..1.
    pub t: f32,
    /// The same as an angle: one full turn per loop.
    pub q: f32,
    /// The review control, from -1 to 1: `tune` doubled about its middle.
    pub m: f32,
    /// The panel's width in local units.
    pub unit_w: f32,
    /// The gap's height in local units.
    pub unit_h: f32,
    pub stage: Stage,
    /// The panel's width in window pixels, which a rect is clipped against.
    w: f32,
    out: Vec<Command>,
}

/// The least a stroke is drawn at, in window pixels: a hairline that survives a
/// cramped panel, whatever the scale.
const HAIRLINE: f32 = 0.42;

/// The most a fill shows however bright its study: a filled area is broad, and
/// the rows over it have to keep their contrast.
const FILL_CEILING: f32 = 0.25;

/// The share every alpha is lifted by before the cap: the shapes sit over a
/// washed panel, not a black one.
const GAIN: f32 = 1.13;

impl G {
    /// `a` as a command's opacity: lifted by [`GAIN`], capped at the ambient
    /// layer's ceiling, and scaled by how strongly the stage draws.
    fn alpha(&self, a: f32) -> f32 {
        (a * GAIN).min(MAX_ALPHA) * self.stage.strength
    }

    /// The local points `p` as a stroke `d` wide or, with no width, a fill.
    /// Nothing under 0.001 shows, and neither does a single point.
    pub fn path(&mut self, p: &[(f32, f32)], a: f32, d: f32, c: Ink) {
        if a <= 0.001 || p.len() < 2 {
            return;
        }
        let (scale, ox, oy) = (self.stage.scale, self.stage.x, self.stage.y);
        let points = p
            .iter()
            .map(|&(x, y)| (ox + scale * x, oy + scale * y))
            .collect();
        self.out.push(if d > 0. {
            Command::Stroke {
                p: points,
                d: (scale * d).max(HAIRLINE),
                c,
                a: self.alpha(a),
            }
        } else {
            Command::Fill {
                p: points,
                c,
                a: self.alpha(a.min(FILL_CEILING)),
            }
        });
    }

    /// One straight stroke from `from` to `to`.
    pub fn line(&mut self, from: (f32, f32), to: (f32, f32), a: f32, d: f32, c: Ink) {
        self.path(&[from, to], a, d, c);
    }

    /// A rectangle `size` across from `at`, clipped to the panel and the gap:
    /// a rect that ends up wholly outside them is dropped rather than folded
    /// onto a border, which would pile shapes along the edge.
    pub fn rect(&mut self, at: (f32, f32), size: (f32, f32), a: f32, c: Ink) {
        if a <= 0.001 {
            return;
        }
        let (scale, ox, oy) = (self.stage.scale, self.stage.x, self.stage.y);
        let left = (ox + scale * at.0).max(0.);
        let top = (oy + scale * at.1).max(self.stage.top);
        let right = (ox + scale * (at.0 + size.0)).min(self.w);
        let bottom = (oy + scale * (at.1 + size.1)).min(self.stage.bottom);
        if right > left && bottom > top {
            self.out.push(Command::Quad {
                x: left,
                y: top,
                w: right - left,
                h: bottom - top,
                c,
                a: self.alpha(a),
            });
        }
    }

    /// A square `r` across centred on `at`: a return, a node, a stud.
    pub fn dot(&mut self, at: (f32, f32), r: f32, a: f32, c: Ink) {
        self.rect((at.0 - r / 2., at.1 - r / 2.), (r, r), a, c);
    }

    /// An arc `r` about `at`, cut into segments `sweep` and `r` make worth
    /// drawing: at most sixteen to the radian, and never fewer than five.
    pub fn arc(&mut self, at: (f32, f32), r: f32, sweep: Sweep, a: f32, d: f32, c: Ink) {
        let steps = (sweep.span.abs() * (4. + r.sqrt()).min(16.)).ceil().max(5.);
        let points = arc_points(
            at.0,
            at.1,
            r,
            sweep.start,
            sweep.span,
            steps as usize,
            sweep.aspect,
        );
        self.path(&points, a, d, c);
    }

    /// A lamp `r` across at `at`: four nested fills of falling opacity and a
    /// bright stud, so it reads as a glow rather than a disc.
    pub fn light(&mut self, at: (f32, f32), r: f32, a: f32, c: Ink) {
        for (spread, share) in [(2., 0.045), (1., 0.1), (0.52, 0.21), (0.24, 0.49)] {
            let ring = arc_points(at.0, at.1, r * spread, 0., TAU, 14, 1.);
            self.path(&ring, a * share, 0., c);
        }
        self.dot(at, (r * 0.25).max(1.4), a, c);
    }

    /// A beam through `p`: a wide faint shaft, a narrower one, and the line
    /// itself, all along the same points.
    pub fn ray(&mut self, p: &[(f32, f32)], a: f32, d: f32, c: Ink) {
        self.path(p, a * 0.09, 8. * d, c);
        self.path(p, a * 0.23, 3. * d, c);
        self.path(p, a, d, c);
    }

    /// A cross `r` out from `at` equally in both axes: a registration mark.
    pub fn cross(&mut self, at: (f32, f32), r: f32, a: f32, c: Ink) {
        self.line((at.0 - r, at.1), (at.0 + r, at.1), a, 1., c);
        self.line((at.0, at.1 - r), (at.0, at.1 + r), a, 1., c);
    }

    /// The four corner brackets of a rectangle `size` across centred on `at`,
    /// each `r` long: the frame a study's figure sits in.
    pub fn corners(&mut self, at: (f32, f32), size: (f32, f32), r: f32, a: f32, c: Ink) {
        for side in [-1., 1.] {
            for edge in [-1., 1.] {
                let x = at.0 + side * size.0 * 0.5;
                let y = at.1 + edge * size.1 * 0.5;
                let bracket = [(x - r * side, y), (x, y), (x, y - r * edge)];
                self.path(&bracket, a, 1.2, c);
            }
        }
    }

    /// A glyph of the studies' own script, `r` across at `at`, built from
    /// `id`'s stroke order on a hexagonal grid and turned by `angle`. The id
    /// also picks whether the glyph carries its stud.
    pub fn rune(&mut self, at: (f32, f32), r: f32, id: i32, a: f32, c: Ink, angle: f32) {
        let (sin, cos) = angle.sin_cos();
        let place = |[along, across]: [f32; 2]| {
            (
                at.0 + r * (along * cos - across * sin),
                at.1 + r * (along * sin + across * cos),
            )
        };
        let key = RUNE_STROKES[(id.unsigned_abs() % 12) as usize];
        let glyph: Vec<(f32, f32)> = key.iter().map(|&point| place(RUNE_POINTS[point])).collect();
        self.path(&glyph, a, (0.11 * r).max(0.76), c);
        if id % 3 == 0 {
            return;
        }
        let stud = place(RUNE_POINTS[(id.unsigned_abs() % 6) as usize]);
        self.dot(stud, (0.24 * r).max(0.9), a, c);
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
const RUNE_POINTS: [[f32; 2]; 9] = [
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
const RUNE_STROKES: [&[usize]; 12] = [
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
