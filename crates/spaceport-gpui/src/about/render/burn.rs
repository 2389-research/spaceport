//! Burn Rate: a glowing cage inside a counter-rotating copper encoder, three
//! phased gauges and a waveform of flame — and the furnace the same three
//! solids turn in on the Pixel side.
//!
//! Vector is field.c's `burn` and its `burners`, drawn in the kit's order: five
//! counter-rotating arcs and a 180-tick scale around the encoder, three cages
//! projected out of three dimensions, 134 strokes of the right-hand waveform,
//! 14 beat diamonds, six heater clusters, three gauges and 24 sparks, ahead of
//! the slanted stencil name.
//!
//! A cage is an icosahedron. Its twelve vertices are the cyclic permutations of
//! `(0, ±1, ±1.618034)`, and its edges join every pair whose unrotated dot
//! product reaches one: thirty of them, five to a vertex. That answer never
//! changes with the angle or the clock, so [`EDGES`] is baked once and both
//! treatments read it rather than asking the question again per frame.
//!
//! Pixel is disk.c's `burn`: two layers of terrain scrolled upward through a
//! seven-stop flame ramp, 145 sparks and 35 orbital glints, and then the same
//! three solids about (240,132), each bright edge with a dark one a row below
//! it — the kit's one depth cue in a raster with no depth buffer.
//!
//! Each cage is turned about x and then about y ([`Cage`]), one angle per cage
//! per frame rather than one per vertex, and the pair of angles is what makes
//! the neighbours counter-rotate: `+0.27`, `−0.4`, `+0.27` radians a second.

use super::glyphs::{self, Lettering};
use super::palette::{Ink, rgb};
use super::relay::Point;
use super::vector::Pos;
use super::{Rgba, Surface, blend, mask, math, phase, pixel, relay, residue, score, vector};
use crate::about::model::Receipts;

/// The renderer id the kit draws Burn Rate at: `field.c`'s `case 4`, which is
/// also the family its inks come from, its row in the score's tables, and the
/// row its Pixel plate is set at.
pub(in crate::about) const RENDERER: usize = 4;

/// The scene's tempo: the beat its 14 diamonds and three gauges read.
pub(in crate::about) const BPM: f32 = 150.;

/// The middle of the encoder every arc, cage and heater cluster is measured
/// from.
pub(in crate::about) const CENTRE: Pos = Pos { x: 230., y: 203. };

/// The five arcs around the encoder: where the innermost starts and how far
/// apart they sit, in scene units.
const ARCS: usize = 5;
const ARC_BASE: f32 = 156.;
const ARC_STEP: f32 = 4.;
const ARC_SPAN: f32 = 2.45;
/// The ticks the encoder's scale carries, and the radius they ring.
const SCALE_TICKS: usize = 180;
const SCALE_RADIUS: f32 = 179.;

/// The three cages, and the twelve vertices each of them is drawn from.
const CAGES: usize = 3;
pub(in crate::about) const VERTICES: usize = 12;
/// How many edges an icosahedron has, five to each of its vertices.
pub(in crate::about) const EDGE_COUNT: usize = 30;
/// How many receding copies of each edge the outer cage draws.
const COPIES: usize = 6;

/// The golden ratio the vertices are built from, as field.c spells it.
#[allow(
    clippy::approx_constant,
    reason = "2026-12-19: field.c's own 1.618034, kept verbatim so the cages are its cages"
)]
pub(in crate::about) const PHI: f32 = 1.618_034;

/// The half turn the waveform's envelope rises over, as field.c writes it: a
/// decimal of its own, not a constant this port may round differently.
#[allow(
    clippy::approx_constant,
    reason = "2026-12-19: field.c's own 3.14159, kept verbatim"
)]
const WAVE_HALF_TURN: f32 = 3.14159;

/// The half turn the three gauges' arcs and dials run through, as field.c writes
/// it: `3.14`, which is not the `3.14159` above it.
#[allow(
    clippy::approx_constant,
    reason = "2026-12-19: field.c's own 3.14, kept verbatim"
)]
const GAUGE_HALF_TURN: f32 = 3.14;

/// The cage's twelve vertices in the kit's order: the cyclic permutations of
/// `(0, ±1, ±φ)`, four to each axis.
pub(in crate::about) const CAGE_VERTICES: [Point; VERTICES] = [
    Point {
        x: 0.,
        y: -1.,
        z: -PHI,
    },
    Point {
        x: 0.,
        y: 1.,
        z: -PHI,
    },
    Point {
        x: 0.,
        y: -1.,
        z: PHI,
    },
    Point {
        x: 0.,
        y: 1.,
        z: PHI,
    },
    Point {
        x: -1.,
        y: -PHI,
        z: 0.,
    },
    Point {
        x: 1.,
        y: -PHI,
        z: 0.,
    },
    Point {
        x: -1.,
        y: PHI,
        z: 0.,
    },
    Point {
        x: 1.,
        y: PHI,
        z: 0.,
    },
    Point {
        x: -PHI,
        y: 0.,
        z: -1.,
    },
    Point {
        x: -PHI,
        y: 0.,
        z: 1.,
    },
    Point {
        x: PHI,
        y: 0.,
        z: -1.,
    },
    Point {
        x: PHI,
        y: 0.,
        z: 1.,
    },
];

/// The cage's thirty edges, baked from the unrotated vertices: every pair whose
/// dot product reaches one. The kit asks the question inside its drawing loop;
/// the answer is the icosahedron's and never changes, so it is worked out once.
///
/// A pair is the vertex the kit draws *from* and the one it draws *to*: it walks
/// `i` up from zero and `k` below it, and the glint goes on `i`.
pub(in crate::about) const EDGES: [(usize, usize); EDGE_COUNT] = [
    (1, 0),
    (3, 2),
    (4, 0),
    (4, 2),
    (5, 0),
    (5, 2),
    (5, 4),
    (6, 1),
    (6, 3),
    (7, 1),
    (7, 3),
    (7, 6),
    (8, 0),
    (8, 1),
    (8, 4),
    (8, 6),
    (9, 2),
    (9, 3),
    (9, 4),
    (9, 6),
    (9, 8),
    (10, 0),
    (10, 1),
    (10, 5),
    (10, 7),
    (11, 2),
    (11, 3),
    (11, 5),
    (11, 7),
    (11, 10),
];

/// The right-hand waveform: how many strokes it has, where the first one stands
/// and how far across the drawing they run, and the row they rise from.
const STROKES: usize = 134;
const STROKE_FIRST: f32 = 409.;
const STROKE_SPREAD: f32 = 335.;
const WAVE_ROW: f32 = 306.;
/// The row the strokes' reflection reaches from, and the height of the bead at
/// the top of each stroke.
const REFLECT_ROW: f32 = 307.;
const BEAD_ROW: f32 = 302.;

/// The beat diamonds: how many, where the first sits and how far apart they
/// are.
const DIAMONDS: usize = 14;
const DIAMOND_FIRST: f32 = 421.;
const DIAMOND_STEP: f32 = 24.;
const DIAMOND_ROW: f32 = 121.;

/// The heater clusters around the encoder, their fans and their flares.
const HEATERS: usize = 6;
const FAN: usize = 6;
/// The three gauges down the right of the frame, their rows and bars.
const GAUGES: usize = 3;
const GAUGE_ROW: f32 = 88.;
const GAUGE_BARS: i32 = 11;

/// The sparks that climb the lower right of the frame: 24 of them, launched from a
/// band 267 units wide at row 282, each climbing 58 units over its own turn of the
/// clock and swaying 5 units either way as it goes.
const SPARKS: usize = 24;
pub(in crate::about) const SPARK_LEFT: f32 = 447.;
pub(in crate::about) const SPARK_SPAN: f32 = 267.;
pub(in crate::about) const SPARK_ORIGIN: f32 = 282.;
pub(in crate::about) const SPARK_CLIMB: f32 = 58.;
const SPARK_RATE: f32 = 0.27;
const SPARK_SWAY: f32 = 5.;

/// The spark's own stroke, from where it burns: two units right and five up.
pub(in crate::about) const SPARK_STROKE_X: f32 = 2.;
pub(in crate::about) const SPARK_STROKE_Y: f32 = -5.;

/// Where and how the scene sets its name: 1.39 units a step of the nine-line
/// lattice, in the slanted style, stamped in the stencil face whose boxes skip
/// the figure's middle.
pub(in crate::about) const NAME: Lettering = Lettering {
    face: glyphs::Face::Burn,
    hidden: false,
    origin: Pos { x: 584., y: 192. },
    scale: 1.39,
    style: glyphs::Style::Slant,
};

/// The seven stops the Pixel furnace is ramped through, from its cold violet to
/// the pale top of a flame.
const FLAME: [Rgba; 7] = [
    rgb(0x10051d),
    rgb(0x280627),
    rgb(0x6c072d),
    rgb(0xc01b24),
    rgb(0xff5821),
    rgb(0xffbe2b),
    rgb(0xfff6ab),
];

/// The furnace's embers, its orbital glints and the two ends of the bright edge
/// the solids are drawn in, with the dark one a row below.
const SPARK: Rgba = rgb(0xffac46);

/// The ink a residue spark is drawn in on the Pixel plate, before the palette
/// recolours it: a pale ember of its own, so a mark never paints the colour the
/// furnace has already laid down in the cell it lands in.
const RESIDUE: Rgba = rgb(0xffd6a0);
const GLINT_INK: Rgba = rgb(0xff762d);
const SOLID: [Rgba; 2] = [rgb(0xf0412d), rgb(0xffffae)];
const SOLID_DARK: Rgba = rgb(0x9d1c25);
const SOLID_GLINT: Rgba = rgb(0xffac3b);

/// The furnace's sparks and the rings its glints orbit.
const PIXEL_SPARKS: u32 = 145;
const PIXEL_GLINTS: usize = 35;
const GLINT_CENTRE: (f32, f32) = (240., 132.);
const GLINT_REACH: (f32, f32) = (171., 110.);
/// The Pixel side's own middle, which is the encoder's in the other treatment.
const PIXEL_CENTRE: (f32, f32) = (240., 132.);

/// One of the three cages at an instant: the two angles it was turned by, the
/// vertices as the turn left them, and where each one landed.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::about) struct Cage {
    /// The angle the cage is turned by about the xz plane, before it is turned
    /// about yz: `t × (±.27 or ∓.4) + .48j`.
    pub about_x: f32,
    /// The angle it is then turned by about yz.
    pub about_y: f32,
    /// Where each vertex landed, in the treatment's own units.
    pub projected: [Pos; VERTICES],
    /// Each vertex after the turn, before it was projected: the projected point
    /// is this one scaled about the cage's middle, and its depth is the colour
    /// the Pixel treatment draws the edge in.
    pub turned: [Point; VERTICES],
}

/// The `index`th cage at `t`, turned and projected the way the Vector
/// treatment draws it: `(72 − 20j + kick) / (1 − .08z)` about the encoder's
/// middle.
pub(in crate::about) fn cage(index: usize, t: f32, kick: f32) -> Cage {
    let about_x = t * if index % 2 == 1 { -0.4 } else { 0.27 } + index as f32 * 0.48;
    let about_y = t * 0.31 + index as f32;
    let reach = 72. - 20. * index as f32 + kick;
    let mut cage = Cage {
        about_x,
        about_y,
        projected: [CENTRE; VERTICES],
        turned: [Point {
            x: 0.,
            y: 0.,
            z: 0.,
        }; VERTICES],
    };
    for vertex in 0..VERTICES {
        let turned = turn(CAGE_VERTICES[vertex], about_x, about_y);
        let depth = reach / (1. - turned.z * 0.08);
        cage.projected[vertex] = Pos {
            x: CENTRE.x + turned.x * depth,
            y: CENTRE.y + turned.y * depth,
        };
        cage.turned[vertex] = turned;
    }
    cage
}

/// The `index`th of the same three cages at `t`, turned and projected the way
/// the Pixel treatment draws it: `(67 − 21j + 2pulse) / (1.1 − .09z)` about
/// (240,132), in whole pixels.
pub(in crate::about) fn solid(index: usize, t: f32, pulse: f32) -> Cage {
    let about_x = if index % 2 == 1 { -1. } else { 1. } * t * (index as f32 + 0.83);
    let about_y = t * 0.71 + index as f32;
    let reach = 67. - 21. * index as f32 + 2. * pulse;
    let mut cage = Cage {
        about_x,
        about_y,
        projected: [Pos {
            x: PIXEL_CENTRE.0,
            y: PIXEL_CENTRE.1,
        }; VERTICES],
        turned: [Point {
            x: 0.,
            y: 0.,
            z: 0.,
        }; VERTICES],
    };
    for vertex in 0..VERTICES {
        let turned = relay::turn(CAGE_VERTICES[vertex], about_x, about_y);
        let depth = reach / (1.1 - turned.z * 0.09);
        cage.projected[vertex] = Pos {
            x: PIXEL_CENTRE.0 + turned.x * depth,
            y: PIXEL_CENTRE.1 + turned.y * depth,
        };
        cage.turned[vertex] = turned;
    }
    cage
}

/// The turn of `vertex` about `a` and then `b` in the Vector raster: field.c's
/// `turn`, read through the interpolated phase table. disk.c's — which the
/// Pixel treatment reads — is [`relay::turn`], on the truncated one.
pub(in crate::about) fn turn(vertex: Point, a: f32, b: f32) -> Point {
    let x = vertex.x * phase::cs(a) - vertex.z * phase::sn(a);
    let z = vertex.x * phase::sn(a) + vertex.z * phase::cs(a);
    Point {
        x,
        y: vertex.y * phase::cs(b) - z * phase::sn(b),
        z: vertex.y * phase::sn(b) + z * phase::cs(b),
    }
}

/// One stroke of the right-hand waveform: the column it rises from and how far
/// it reaches.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::about) struct Flame {
    pub rise: f32,
    pub x: f32,
}

/// The `index`th of the 134 strokes at `t`, as high as the clock's three sines,
/// its own fixed scatter and the beat's kick carry it.
pub(in crate::about) fn flame(index: usize, t: f32, kick: f32) -> Flame {
    let place = index as f32 / (STROKES - 1) as f32;
    let envelope = phase::sn(place * WAVE_HALF_TURN);
    let index = index as f32;
    Flame {
        rise: envelope
            * (35.
                + 22. * phase::sn(index * 0.09 + t)
                + 12. * phase::sn(index * 0.31 - t * 2.)
                + 14. * math::sample(index as u32)
                + 7. * kick),
        x: STROKE_FIRST + STROKE_SPREAD * place,
    }
}

/// One pixel of the Pixel furnace at `t`: two layers of warped terrain, read at
/// the depth the row has scrolled to and ramped through the flame.
pub(in crate::about) fn ember(column: usize, row: usize, t: f32, pulse: f32) -> Rgba {
    let (x, y) = (column as f32, row as f32);
    let z = y + t * 92.;
    let warp = x * 0.048 + phase::s(z * 0.07) * 0.5;
    let n = pixel::terrain(warp, z * 0.021) * 0.45 + pixel::terrain(x * 0.12, z * 0.07) * 0.19;
    pixel::ramp(&FLAME, y * 0.005 + n - 0.57 + 0.04 * pulse)
}

/// The Vector treatment at `t`, drawn in `inks`.
pub(in crate::about) fn draw_vector(
    surface: &mut Surface,
    inks: &Ink,
    t: f32,
    lettering: bool,
    receipts: &Receipts,
) {
    let beat = score::beat(t, BPM);
    let kick = score::kick(beat);
    encoder(surface, inks, t);
    for index in 0..CAGES {
        draw_cage(surface, inks, cage(index, t, kick), index);
    }
    waveform(surface, inks, t, kick);
    let accent = (beat as i32).rem_euclid(DIAMONDS as i32);
    for index in 0..DIAMONDS {
        vector::diamond(
            surface,
            Pos {
                x: DIAMOND_FIRST + index as f32 * DIAMOND_STEP,
                y: DIAMOND_ROW,
            },
            3. + if index % 3 == 0 { 1. } else { 0. },
            inks.primary,
            if index as i32 == accent { 1. } else { 0.62 },
        );
    }
    burners(surface, inks, t, beat);
    sparks(surface, inks, receipts);
    glyphs::draw(
        surface,
        Lettering {
            hidden: !lettering,
            ..NAME
        },
        inks,
        t,
    );
}

/// The five arcs and the scale that ring the cages.
fn encoder(surface: &mut Surface, inks: &Ink, t: f32) {
    for arc in 0..ARCS {
        let angle = t * if arc % 2 == 1 { -0.15 } else { 0.08 } + 1.22 * arc as f32;
        let radius = ARC_BASE + ARC_STEP * arc as f32;
        vector::arc(
            surface,
            CENTRE,
            radius,
            angle,
            ARC_SPAN,
            if arc % 2 == 1 { inks.primary } else { inks.hot },
            0.82,
        );
        vector::node(
            surface,
            vector::polar(CENTRE.x, CENTRE.y, radius, angle),
            3.3,
            inks.primary,
            0.9,
        );
    }
    vector::dial(
        surface,
        CENTRE,
        SCALE_RADIUS,
        0.,
        math::TAU,
        SCALE_TICKS,
        inks.primary,
    );
}

/// One cage, vertex by vertex: the edges that end at each vertex, then that
/// vertex's node — which is the kit's own order, and the reason a node is drawn
/// over the edges below it and under the ones above.
fn draw_cage(surface: &mut Surface, inks: &Ink, cage: Cage, index: usize) {
    let ink = match index {
        0 => inks.primary,
        1 => inks.hot,
        _ => inks.third,
    };
    let mut edge = 0;
    for vertex in 0..VERTICES {
        while edge < EDGE_COUNT && EDGES[edge].0 == vertex {
            let (from, to) = EDGES[edge];
            let alpha = 0.65 + 0.21 * (cage.turned[from].z + cage.turned[to].z);
            vector::seg(
                surface,
                cage.projected[from],
                cage.projected[to],
                ink,
                alpha,
            );
            // The outer cage leaves a receding copy of each of its edges: six of
            // them, closing on the encoder's middle.
            if index == 0 {
                for copy in 1..=COPIES {
                    let part = copy as f32 / (COPIES + 1) as f32;
                    vector::seg(
                        surface,
                        towards(cage.projected[from], part),
                        towards(cage.projected[to], part),
                        inks.primary,
                        0.18,
                    );
                }
            }
            edge += 1;
        }
        vector::node(
            surface,
            cage.projected[vertex],
            if index == 0 { 3.9 } else { 2. },
            if index == 0 { inks.third } else { inks.primary },
            0.95,
        );
    }
}

/// The point `part` of the way from `point` back to the encoder's middle.
pub(in crate::about) fn towards(point: Pos, part: f32) -> Pos {
    Pos {
        x: math::lerp(point.x, CENTRE.x, part),
        y: math::lerp(point.y, CENTRE.y, part),
    }
}

/// The waveform: every stroke's rise, its reflection below the row, and the bead
/// at its tip.
fn waveform(surface: &mut Surface, inks: &Ink, t: f32, kick: f32) {
    for index in 0..STROKES {
        let stroke = flame(index, t, kick);
        let top = WAVE_ROW - stroke.rise;
        vector::ln(surface, stroke.x, WAVE_ROW, stroke.x, top, inks.hot, 0.81);
        vector::ln(
            surface,
            stroke.x,
            REFLECT_ROW,
            stroke.x,
            314. + stroke.rise * 0.24,
            inks.primary,
            0.56,
        );
        vector::dot(
            surface,
            stroke.x,
            BEAD_ROW - stroke.rise,
            0.6,
            inks.third,
            0.78,
        );
    }
}

/// The six heater clusters, the three gauges and the 24 sparks.
fn burners(surface: &mut Surface, inks: &Ink, t: f32, beat: f32) {
    for heater in 0..HEATERS {
        let angle = t * 0.16 + heater as f32 * math::TAU / 6.;
        for tick in 0..FAN {
            let fan = angle + tick as f32 * 0.035;
            vector::seg(
                surface,
                vector::polar(CENTRE.x, CENTRE.y, 141., fan),
                vector::polar(CENTRE.x, CENTRE.y, 151., fan),
                if tick == 0 { inks.third } else { inks.hot },
                0.82,
            );
        }
        vector::flare(
            surface,
            vector::polar(CENTRE.x, CENTRE.y, 150., angle),
            4. + 2. * phase::sn(t * 1.4 + heater as f32),
            inks.third,
            inks,
        );
    }
    for gauge in 0..GAUGES {
        let x = 462. + 113. * gauge as f32;
        let needle = math::phase(beat * 0.125 + gauge as f32 / 3.);
        let middle = Pos { x, y: GAUGE_ROW };
        vector::arc(
            surface,
            middle,
            27.,
            -GAUGE_HALF_TURN,
            GAUGE_HALF_TURN,
            inks.primary,
            0.8,
        );
        vector::dial(
            surface,
            middle,
            30.,
            -GAUGE_HALF_TURN,
            GAUGE_HALF_TURN,
            19,
            inks.third,
        );
        let angle = -1.57 + 1.27 * phase::sn(math::TAU * needle);
        vector::seg(
            surface,
            middle,
            vector::polar(x, GAUGE_ROW, 28., angle),
            inks.hot,
            1.,
        );
        vector::node(surface, middle, 3., inks.primary, 0.96);
        for bar in 0..GAUGE_BARS {
            let lit = (bar as f32) < needle * 11.;
            vector::rect(
                surface,
                x - 27. + bar as f32 * 5.2,
                97.,
                3.,
                3.,
                if lit { inks.third } else { inks.primary },
                if lit { 0.86 } else { 0.29 },
            );
        }
    }
    for spark in 0..SPARKS {
        let f = math::phase(SPARK_RATE * t + math::sample(spark as u32));
        let x = SPARK_LEFT + math::sample(spark as u32 + 25) * SPARK_SPAN + sway(t + spark as f32);
        spark_light(
            surface,
            x,
            SPARK_ORIGIN - f * SPARK_CLIMB,
            inks.third,
            0.84 * (1. - f),
        );
    }
}

/// How far a spark stands from its origin `angle` radians into its sway: the
/// scene's own [`SPARK_SWAY`], which a residue spark sways with too.
fn sway(angle: f32) -> f32 {
    SPARK_SWAY * phase::sn(angle)
}

/// One spark of the lower right: the scene's own stroke, two units right and five
/// up from where it burns, at the share of the light the spark is drawn at.
pub(in crate::about) fn spark_light(surface: &mut Surface, x: f32, y: f32, ink: Rgba, alpha: f32) {
    vector::ln(
        surface,
        x,
        y,
        x + SPARK_STROKE_X,
        y + SPARK_STROKE_Y,
        ink,
        alpha,
    );
}

/// The sparks a committed switch into the scene draws: each residue mark burns as
/// a spark of its own, launched from its own origin and climbing its own turn of
/// the clock. The scene's own sparks and heaters are drawn first, so the marks lie
/// over them, and the name is drawn after them.
fn sparks(surface: &mut Surface, inks: &Ink, receipts: &Receipts) {
    for receipt in receipts.iter() {
        spark_light(
            surface,
            receipt.at.x,
            receipt.at.y,
            inks.third,
            receipt.opacity,
        );
    }
}

/// The Pixel treatment at `t`: the furnace, its sparks and glints, the three
/// solids — then the plate wordmark and the palette's recolour of the finished
/// picture.
pub(in crate::about) fn draw_pixel(
    surface: &mut Surface,
    inks: &Ink,
    t: f32,
    lettering: bool,
    plate: &mut mask::Cache,
    receipts: &Receipts,
) {
    let pulse = score::kick(score::beat(t, BPM));
    // The heated field is a row at a time: the noise is a function of the depth
    // a row has scrolled to and nothing else, so each row's depth is worked out
    // once and the row is painted in one pass.
    for row in 0..pixel::HEIGHT {
        let at = row * pixel::WIDTH;
        for (column, drawn) in surface.pixels_mut()[at..at + pixel::WIDTH]
            .iter_mut()
            .enumerate()
        {
            *drawn = ember(column, row, t, pulse);
        }
    }
    for spark in 0..PIXEL_SPARKS {
        let down = math::phase(math::sample(spark) + t * 0.4) * pixel::HEIGHT as f32;
        let across = math::sample(spark + 452) * pixel::WIDTH as f32
            + phase::s(down * 0.04 + spark as f32) * 9.;
        pixel::rect(
            surface,
            across as i32,
            (pixel::HEIGHT as f32 - down) as i32,
            1,
            1 + (spark % 4) as i32,
            SPARK,
        );
    }
    for glint in 0..PIXEL_GLINTS {
        let angle = t * 0.36 + glint as f32 * math::TAU_PIXEL / PIXEL_GLINTS as f32;
        pixel::glint(
            surface,
            (GLINT_CENTRE.0 + GLINT_REACH.0 * phase::c(angle)) as i32,
            (GLINT_CENTRE.1 + GLINT_REACH.1 * phase::s(angle)) as i32,
            if glint % 7 == 0 { 4 } else { 1 },
            GLINT_INK,
        );
    }
    // The residue burns with the furnace's own sparks: over the sparks and the
    // heated field, and under the solids and the plate wordmark.
    residue::cells(surface, receipts, RESIDUE);
    for index in 0..CAGES {
        draw_solid(surface, solid(index, t, pulse));
    }
    if lettering {
        mask::draw(surface, plate, &mask::ARTWORK, RENDERER, t);
    }
    for drawn in surface.pixels_mut() {
        *drawn = inks.recolour(*drawn);
    }
}

/// One of the Pixel solids: each edge drawn dark a row below, then its own
/// colour where the two depths put it on the ramp, with a glint on the vertex
/// the kit draws from.
fn draw_solid(surface: &mut Surface, cage: Cage) {
    for &(from, to) in &EDGES {
        let head = cage.projected[from];
        let tail = cage.projected[to];
        let (x, y) = (head.x as i32, head.y as i32);
        pixel::line(
            surface,
            x,
            (head.y + 1.) as i32,
            tail.x as i32,
            (tail.y + 1.) as i32,
            SOLID_DARK,
        );
        pixel::line(
            surface,
            x,
            y,
            tail.x as i32,
            tail.y as i32,
            blend(
                SOLID[0],
                SOLID[1],
                0.62 + 0.19 * (cage.turned[from].z + cage.turned[to].z),
            ),
        );
        pixel::glint(surface, x, y, 3, SOLID_GLINT);
    }
}
