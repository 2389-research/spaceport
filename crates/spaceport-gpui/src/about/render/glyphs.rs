//! field.c's letterforms: nine polylines on a 20 × 24 lattice, and the two
//! passes that draw them — a soft ground-coloured knockout along the strokes,
//! then the face on top, so the counters stay open and the drawing shows
//! through.
//!
//! A contour is a string of letter pairs. Each pair is one point: two uppercase
//! letters, `A` counting from zero, giving `x` and `y` on the lattice; `!`
//! lifts the pen, and a space is dropped. The lattice is advanced 26 units per
//! contour and centred on zero, so the nine lines stack into one word.
//!
//! A style shapes the contour before the scene draws it, and a face decides
//! what is stamped along it. Two styles bring their own face: the bar style
//! draws thin stems in the primary ink, and the block style draws the stacked
//! half-split figure. The rest read the scene's face, which is why Relay, Burn
//! and Bounce look different from every other scene without their own
//! drawing code.
//!
//! The kit's `kick` equation is not here: it is [`super::score::kick`], which
//! both rasters read.

use super::palette::Ink;
use super::vector::{self, Pos};
use super::{Surface, phase};
use std::sync::OnceLock;

/// The nine contours, exactly as the kit carries them: a pair of uppercase
/// letters per point, `!` lifting the pen and a space dropped.
const GLYPH: [&str; 9] = [
    "TDBDAGALDOQOTRSVQWAW",
    "AWADQDTGTLQOAO",
    "AWAIEDPDTITW!AOTO",
    "TGQDEDAHASEWQWTT",
    "TDADAWTW!ALPL",
    "AWADQDTGTLQOAO",
    "EDPD THTSQWEWASAHED",
    "AWADQDTGTLQOAO!LOTW",
    "ADTD!KDKW",
];

/// How far a contour is advanced past the one above it, in lattice units.
const ADVANCE: f32 = 26.;

/// One point of a contour on the 20 × 24 lattice, before the style and the
/// scene's transform reach it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::about) struct Lattice {
    pub x: f32,
    pub y: f32,
}

/// One of the nine contours: its place in the stack, and the runs of points
/// the pen draws without lifting.
#[derive(Debug)]
pub(in crate::about) struct Contour {
    pub line: usize,
    pub runs: Vec<Vec<Lattice>>,
}

/// The nine contours, decoded once.
pub(in crate::about) fn contours() -> &'static [Contour] {
    static CONTOURS: OnceLock<Vec<Contour>> = OnceLock::new();
    CONTOURS.get_or_init(decode)
}

fn decode() -> Vec<Contour> {
    GLYPH
        .iter()
        .enumerate()
        .map(|(line, glyph)| Contour {
            line,
            runs: runs(line, glyph),
        })
        .collect()
}

/// The runs of `glyph`'s pen on `line`: a `!` starts a new one.
fn runs(line: usize, glyph: &str) -> Vec<Vec<Lattice>> {
    let mut runs = Vec::new();
    let mut run = Vec::new();
    let mut letters = glyph.chars();
    while let Some(first) = letters.next() {
        match first {
            '!' => {
                if !run.is_empty() {
                    runs.push(core::mem::take(&mut run));
                }
                continue;
            }
            ' ' => continue,
            _ => {}
        }
        // A contour is whole pairs: a stray last letter carries no point.
        let Some(second) = letters.next() else { break };
        run.push(lattice(line, first, second));
    }
    if !run.is_empty() {
        runs.push(run);
    }
    runs
}

/// The point `first` and `second` name on `line`: the two letters offset from
/// `A`, the line advanced and the whole figure centred on the origin.
fn lattice(line: usize, first: char, second: char) -> Lattice {
    let offset = |letter: char| letter as u32 as f32 - 65.;
    Lattice {
        x: offset(first) - 9.5 + ADVANCE * (line as f32 - 4.),
        y: offset(second) - 12.5,
    }
}

/// How a contour is shaped before it is drawn: the kit's style, named for what
/// it does to the letters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::about) enum Style {
    /// Thin stems in the primary ink, spaced wider than a dot face.
    Bars,
    /// Blocks with a lug off the top and bottom of the stack.
    Blocks,
    /// As it is drawn on the lattice.
    Plain,
    /// Narrowed to .94 across and its height compressed the further right it
    /// sits (field.c: `v*=1-.00165f*u; u*=.94f`).
    Perspective,
    /// Turned a quarter-ish radian off the vertical.
    Rotate,
    /// Leaning further over the taller it gets.
    Slant,
    /// Riding a slow wave, which is the one style that reads the instant.
    Wave,
}

/// What is stamped along the contour: the kit switches this on the scene's own
/// name for three of the ten, so those scenes draw their lettering without a
/// line of their own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::about) enum Face {
    /// A box on every sample except across the figure's middle, so the stem
    /// reads as a stencil.
    Burn,
    /// A box on every sample.
    Bounce,
    /// A disc whose size follows the contour's style.
    Disc,
    /// A disc with a hot counter-dot below it.
    Relay,
}

/// Where a scene sets its lettering, and how: the kit's `type` arguments.
#[derive(Clone, Copy, Debug)]
pub(in crate::about) struct Lettering {
    /// The scene's own face for the strokes. The bar and block styles carry
    /// their own and ignore it.
    pub face: Face,
    /// Whether the reader has hidden the lettering: both passes are skipped.
    pub hidden: bool,
    /// Where the figure's lattice origin sits in the scene's units.
    pub origin: Pos,
    /// How many scene units one lattice step spans.
    pub scale: f32,
    pub style: Style,
}

impl Lettering {
    /// How far apart the samples along a stroke sit, in lattice units.
    fn spacing(&self) -> f32 {
        if self.style == Style::Bars {
            self.scale * 1.61
        } else {
            0.9
        }
    }
}

/// Where the point on `line` lands in the scene's units, once the style has
/// shaped it.
pub(in crate::about) fn at(lettering: Lettering, line: usize, point: Lattice, t: f32) -> Pos {
    let (mut u, mut v) = (point.x, point.y);
    if lettering.style == Style::Blocks {
        // The stacked figure splits the nine lines into two halves and sets
        // them beside each other.
        u += if line < 5 { 52. } else { -65. };
        v += if line < 5 { -19. } else { 19. };
    }
    (u, v) = match lettering.style {
        Style::Slant => (u + 0.22 * (10. - v), v),
        Style::Perspective => (u * 0.94, v * (1. - 0.00165 * u)),
        Style::Rotate => (0.97 * u + 0.24 * v, 0.97 * v - 0.24 * u),
        Style::Wave => (u, v + 3. * phase::sn(u * 0.036 + t * 0.72)),
        Style::Bars | Style::Blocks | Style::Plain => (u, v),
    };
    Pos {
        x: lettering.origin.x + u * lettering.scale,
        y: lettering.origin.y + v * lettering.scale,
    }
}

/// Draw a scene's lettering in `inks`: the strokes knocked out in the ground
/// first, then the face over them.
pub(in crate::about) fn draw(surface: &mut Surface, lettering: Lettering, inks: &Ink, t: f32) {
    if lettering.hidden {
        return;
    }
    for knock in [true, false] {
        let pass = Pass {
            inks,
            knock,
            lettering,
            t,
        };
        for contour in contours() {
            for run in &contour.runs {
                for pair in run.windows(2) {
                    pass.stroke(surface, contour.line, pair[0], pair[1]);
                }
            }
        }
    }
}

/// One of the two passes over the contours, with what it draws in.
struct Pass<'a> {
    inks: &'a Ink,
    /// Whether this is the knockout pass rather than the face.
    knock: bool,
    lettering: Lettering,
    t: f32,
}

impl Pass<'_> {
    /// The samples along the stroke from `from` to `to` on `line`, spaced the
    /// style's distance apart.
    fn stroke(&self, surface: &mut Surface, line: usize, from: Lattice, to: Lattice) {
        let start = at(self.lettering, line, from, self.t);
        let finish = at(self.lettering, line, to, self.t);
        let dx = finish.x - start.x;
        let dy = finish.y - start.y;
        let len = (dx * dx + dy * dy).sqrt();
        let steps = (1. + len / self.lettering.spacing()) as i32;
        for step in 0..=steps {
            let part = step as f32 / steps as f32;
            self.sample(surface, start.x + dx * part, start.y + dy * part);
        }
    }

    /// One sample of a stroke, knocked out or faced.
    fn sample(&self, surface: &mut Surface, x: f32, y: f32) {
        if self.knock {
            vector::dot(
                surface,
                x,
                y,
                2.15 * self.lettering.scale,
                self.inks.ground,
                0.72,
            );
            return;
        }
        self.face(surface, x, y);
    }

    /// The face stamped at one sample. The two styles that bring their own
    /// decide it; every other style reads the scene's.
    fn face(&self, surface: &mut Surface, x: f32, y: f32) {
        let scale = self.lettering.scale;
        let ink = self.inks.front;
        match self.lettering.style {
            Style::Bars => vector::rect(
                surface,
                x - scale * 0.635,
                y - scale * 0.635,
                1.27 * scale,
                1.27 * scale,
                self.inks.primary,
                0.99,
            ),
            Style::Blocks => {
                vector::rect(surface, x - 3.4, y - 2.8, 6.8, 5.6, ink, 1.);
                // The lugs mark which half of the stack a line belongs to.
                if (y - self.lettering.origin.y).abs() > 57. {
                    vector::rect(surface, x - 2., y + 5., 4., 1., self.inks.hot, 0.48);
                }
            }
            _ => match self.lettering.face {
                Face::Burn => {
                    if (y - self.lettering.origin.y - 2.).abs() > 1.1 {
                        vector::rect(surface, x - 1.95, y - 1.45, 3.9, 2.9, ink, 1.);
                    }
                }
                Face::Bounce => vector::rect(surface, x - 2.8, y - 2.6, 5.6, 5.2, ink, 1.),
                Face::Relay => {
                    vector::dot(surface, x, y, scale * 0.66, ink, 1.);
                    vector::dot(surface, x, y + 3., scale * 0.34, self.inks.hot, 0.78);
                }
                Face::Disc => {
                    let radius = scale
                        * if self.lettering.style == Style::Rotate {
                            0.91
                        } else {
                            1.04
                        };
                    vector::dot(surface, x, y, radius, ink, 1.);
                }
            },
        }
    }
}
