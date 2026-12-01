//! The About box's wordmark: SPACE over PORT, cut on a half-block lattice.
//!
//! Each cell holds the top and the bottom unit of a square lattice, so `▀`,
//! `▄` and `█` draw a letter seven units wide and nine units tall in one-unit
//! strokes, and the corner of a round letter is a half block rather than a cut.
//! [`MARK`] is the art itself, the way an `.ans` file carries it — glyphs
//! only, the drop shadow included — and [`MARK_SHADE`] is the attribute side of
//! the same file, a bevel class per cell.
//!
//! Nothing here is worked out per frame: the two tables are the picture, and
//! `tests/mark.rs` re-derives both from the letters' units, so an edit to the
//! art cannot leave the shadow or the bevel behind.

use super::effects::ramp;
use crate::config::Theme;
use crate::contrast::{luminance, ratio};
use std::ops::Range;

/// How far the shade face steps from the body toward black on a bright stage,
/// which has room below it.
const SHADE_DROP: f32 = 0.45;
/// How far the shadow steps from the stage's ground toward black on a bright
/// stage.
const SHADOW_DROP: f32 = 0.55;
/// How far the lit face takes an extra step toward white on a dark stage, where
/// the palette's bright slot sits too close to its own body to read as a face.
const HI_LIFT: f32 = 0.3;
/// How far the shade face steps from the body toward the stage's own ground on
/// a dark stage, which has no black left below it to step into.
const SHADE_TO_GROUND: f32 = 0.3;
/// How far the shadow steps off the stage's ground toward the theme's
/// foreground on a dark stage: a ground that cannot darken is cleared by a
/// lift, and the shadow's own dither halves what is left of it.
const SHADOW_LIFT: f32 = 0.2;

/// The wordmark, a row at a time: SPACE, the gap its shadow falls through, and
/// PORT, with the shadow's own row at the end. Every row is as wide as the
/// first: SPACE's five seven-unit letters, the four one-unit gaps between them,
/// and the column its shadow falls into.
pub(super) const MARK: [&str; 12] = [
    "█▀▀▀▀▀▀ █▀▀▀▀▀█  ▄▀▀▀▄   ▄▀▀▀▄  █▀▀▀▀▀▀ ",
    "█▒▒▒▒▒▒▒█     █▒▄▀   ▀▄ █ ▒▒▒▒█ █▒▒▒▒▒▒▒",
    "▀▀▀▀▀▀█ █▀▀▀▀▀▀▒█▀▀▀▀▀█▒█▒     ▒█▀▀▀▀▀▀ ",
    " ▒▒▒▒▒█▒█▒▒▒▒▒▒▒█▒▒▒▒▒█▒▀▄   ▄▀ █▒▒▒▒▒▒▒",
    "▀▀▀▀▀▀▀▒▀▒      ▀▒    ▀▒ ▒▀▀▀ ▒▒▀▀▀▀▀▀▀ ",
    " ▒▒▒▒▒▒▒ ▒       ▒     ▒   ▒▒▒   ▒▒▒▒▒▒▒",
    "█▀▀▀▀▀█  ▄▀▀▀▄   ▄▀▀▀▀▄ ▀▀▀█▀▀▀         ",
    "█     █▒█     █ █     █▒ ▒▒█▒▒▒▒        ",
    "█▀▀▀▀▀▀▒█     █▒█▀▀█▀▀ ▒   █▒           ",
    "█▒▒▒▒▒▒▒▀▄   ▄▀▒█▒▒▒▀▄▒    █▒           ",
    "▀▒       ▒▀▀▀ ▒▒▀▒   ▀▒    ▀▒           ",
    " ▒         ▒▒▒   ▒    ▒     ▒           ",
];

/// The bevel each cell of [`MARK`] is painted with, the same rows again: `^`
/// a face turned to the light, `_` a face turned away from it, `:` a face
/// between the two, `.` a cell of the shadow, and a space where the letters
/// leave the stage showing.
pub(super) const MARK_SHADE: [&str; 12] = [
    "^^^^^^^ ^^^^^^^  ^^^^^   ^^^^^  ^^^^^^^ ",
    ":.......:     :.^_   _^ ^ ....^ :.......",
    "_^^^^^^ :^^^^^_.:^^^^^:.:.     .:^^^^^^ ",
    " .....:.:.......:.....:._^   ^^ :.......",
    "^^^^^^_._.      _.    _. .^^^ .._^^^^^^ ",
    " ....... .       .     .   ...   .......",
    "^^^^^^^  ^^^^^   ^^^^^^ ^^^^^^^         ",
    ":     :.^     ^ ^     :. ..:....        ",
    ":^^^^^_.:     :.:^^^^^ .   :.           ",
    ":......._^   ^_.:...^^.    :.           ",
    "_.       .^^^ .._.   _.    _.           ",
    " .         ...   .    .     .           ",
];

/// A cell's place on the bevel the wordmark is lit by. The light comes from
/// above: the top face of a stroke catches it, the foot of the stroke turns
/// away, and a side face between them holds the body colour. A cell holding
/// two units takes its top unit's place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Bevel {
    /// A side face, between a stroke's lit top and its foot.
    Body,
    /// A top face, turned to the light.
    Hi,
    /// A foot: the face that turns away from the light.
    Shade,
    /// A cell of the drop shadow behind the letters.
    Shadow,
}

impl Bevel {
    /// The place a cell of [`MARK_SHADE`] records, and `None` for a cell the
    /// letters leave empty.
    pub(super) fn of(cell: char) -> Option<Self> {
        match cell {
            ':' => Some(Self::Body),
            '^' => Some(Self::Hi),
            '_' => Some(Self::Shade),
            '.' => Some(Self::Shadow),
            _ => None,
        }
    }
}

/// The four colours the wordmark is painted in: the theme's own field, inked
/// so the letters read over whatever the demo paints behind them, and a shadow
/// that stands off the stage rather than off the letters.
#[derive(Clone, Copy, Debug)]
pub(super) struct Palette {
    /// The body face, [`Bevel::Body`].
    body: u32,
    /// The lit face, [`Bevel::Hi`].
    hi: u32,
    /// The face in shade, [`Bevel::Shade`].
    shade: u32,
    /// The drop shadow, [`Bevel::Shadow`].
    shadow: u32,
}

impl Palette {
    /// The colours `theme` paints the wordmark in: the field the stage behind
    /// it already paints with, inked to read over whatever the demo draws.
    ///
    /// The shade is that field stepped toward black rather than the palette's
    /// own dim slot, because the contrast rule lifts a dim blue onto the field
    /// itself on the default theme, which would leave the bevel flat.
    ///
    /// Which way a face steps is the stage's own question, and a dark stage
    /// answers it the other way. A bright ground has room below it, so each
    /// face darkens off the lit end and the shadow is that ground dropped
    /// toward black. A dark ground has none — black is very nearly what it
    /// already is — so a face mixed toward black lands on the letters' body or
    /// on the stage behind them and the bevel goes flat. There the faces step
    /// off the ground instead: the lit face takes a step toward white, the
    /// shade stops at the stage's own ground rather than going past it, and
    /// the shadow lifts toward the theme's foreground, since a shadow that
    /// cannot darken is read by being the one thing on the stage that is
    /// lighter than it.
    pub(super) fn of(theme: &Theme) -> Self {
        let body = theme.ink(theme.palette[12]);
        let hi = theme.ink(theme.palette[14]);
        let ground = theme.background;
        if darkens(ground) {
            return Self {
                body,
                hi,
                shade: ramp::mix(body, 0x000000, SHADE_DROP),
                shadow: ramp::mix(ground, 0x000000, SHADOW_DROP),
            };
        }
        // The face turned to the light: the palette's bright slot, or the body's
        // own hue where a theme draws that slot no lighter than its body, so the
        // lit face never sits below the face the light leaves between.
        let lit = if luminance(hi) >= luminance(body) {
            hi
        } else {
            body
        };
        Self {
            body,
            hi: ramp::mix(lit, 0xffffff, HI_LIFT),
            shade: ramp::mix(body, ground, SHADE_TO_GROUND),
            shadow: ramp::mix(ground, theme.foreground, SHADOW_LIFT),
        }
    }

    /// The colour of the cell `bevel` describes.
    pub(super) fn color(self, bevel: Bevel) -> u32 {
        match bevel {
            Bevel::Body => self.body,
            Bevel::Hi => self.hi,
            Bevel::Shade => self.shade,
            Bevel::Shadow => self.shadow,
        }
    }
}

/// Whether a face on `ground` separates from it by darkening: a ground nearer
/// white than black has room below it, and one nearer black has the room above
/// instead. Decided the way [`crate::contrast::ink`] decides which way to move
/// a colour off the chrome it is drawn on.
pub(super) fn darkens(ground: u32) -> bool {
    ratio(ground, 0x000000) >= ratio(ground, 0xffffff)
}

/// The runs of one row of the wordmark: the byte range of `row` one colour
/// covers, and the place `shade` names for it, in order and never overlapping,
/// so a row is one shaped line with a handful of highlights on it rather than a
/// box per cell. A cell the letters leave empty belongs to no run.
pub(super) fn runs(row: &str, shade: &str) -> Vec<(Range<usize>, Bevel)> {
    let mut runs: Vec<(Range<usize>, Bevel)> = Vec::new();
    let mut offset = 0;
    for (cell, place) in row.chars().zip(shade.chars()) {
        let end = offset + cell.len_utf8();
        if let Some(bevel) = Bevel::of(place) {
            match runs.last_mut() {
                Some((range, last)) if *last == bevel && range.end == offset => range.end = end,
                _ => runs.push((offset..end, bevel)),
            }
        }
        offset = end;
    }
    runs
}
