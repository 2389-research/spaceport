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
use crate::contrast::ink;
use std::ops::Range;

/// How far a face stands off the stage behind it: the composite the demo paints
/// under it, not the ground under that, since the wordmark is drawn over the
/// scene. The scene's tests bar a face at 1.5 and a bevel step at 1.4; these
/// keep a little clear of both.
const STAGE: f32 = 1.55;
/// How far the bevel's faces stand off each other.
const FACE: f32 = 1.45;
/// How far the body stands past the lit face on a dark stage, where a theme's
/// bright slot carries too little light of its own to separate them — and on a
/// bright one, where a stage presses dark hues onto the same gamut edge. The
/// whole bevel has to fit between the stage's brightest colour and white, which
/// is three times that colour on the darkest themes.
const HI_STEP: f32 = 1.2;
/// How far the shade's own hue steps from the body toward black on a bright
/// stage: the hue its face is drawn in, which the stage then places.
const SHADE_DROP: f32 = 0.45;
/// How far the shadow's own hue steps from the ground toward black on a bright
/// stage.
const SHADOW_DROP: f32 = 0.55;
/// How far the shade's hue steps from the body toward the ground on a dark
/// stage, which has no black below it to step into.
const SHADE_TO_GROUND: f32 = 0.3;
/// How far the shadow's hue steps off the ground toward the theme's foreground
/// on a dark stage: a shadow that cannot darken is read by being the one thing
/// on the stage that is lighter than it.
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

/// The four colours the wordmark is painted in: the theme's own field, inked so
/// the letters read over the stage span the credits are measured against, and a
/// shadow that stands off the stage rather than off the letters.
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
    /// The colours `theme` paints the wordmark in, standing off `stage`: the
    /// darkest and the lightest colour the credits are measured against.
    ///
    /// The faces are measured against that composite rather than against the
    /// theme's ground, because the ground is only ever one of the colours the
    /// stage shows: a face clear of the chrome lands inside a half-veiled
    /// layer's range and the letters go with it. So every face keeps [`STAGE`]
    /// off the end of the stage it stands nearest, and the bevel's own steps
    /// are kept as ratios on top of that.
    ///
    /// Which end that is, is the ground's question, and a dark stage answers it
    /// the other way. A bright stage has room below it, so the body darkens
    /// under the stage's darkest colour and the foot a step below the body.
    /// A dark stage has none — black is very nearly what its own blue already
    /// is — so the faces climb off the stage's brightest colour instead, the
    /// foot and the neutral shadow beside each other and the body a step above
    /// them. A shadow that cannot darken is read by being the one thing on the
    /// stage that stands off it in the other direction.
    ///
    /// The shade is the body's own hue stepped toward the ground rather than
    /// the palette's dim slot, because the contrast rule lifts a dim blue onto
    /// the field itself on the default theme, which would leave the bevel flat.
    pub(super) fn of(theme: &Theme, stage: &[u32; 2]) -> Self {
        let ground = theme.background;
        let body = theme.ink(theme.palette[12]);
        // The face turned to the light. Where it sits is the stage's question
        // and is placed below like the rest, so it keeps the bright slot's own
        // hue rather than the body's: a theme whose slot is no lighter than its
        // body would otherwise paint the same colour twice.
        let lit = theme.ink(theme.palette[14]);
        // The stage's end the faces clear, and the pole they move away from.
        // That pole is named as a second background so the move has a direction
        // the ink cannot get wrong: a half-veiled stage sits near neither black
        // nor white, so on its own it gives the ink no reason to prefer one.
        if ramp::darkens(ground) {
            let (end, away) = (stage[0], 0xffffff);
            let placed = |colour: u32, ratio: f32| ink(colour, &[end, away], ratio);
            return Self {
                body: placed(body, STAGE * HI_STEP),
                hi: placed(lit, STAGE),
                shade: placed(
                    ramp::mix(body, 0x000000, SHADE_DROP),
                    STAGE * HI_STEP * FACE,
                ),
                shadow: placed(ramp::mix(ground, 0x000000, SHADOW_DROP), STAGE),
            };
        }
        let (end, away) = (stage[1], 0x000000);
        let placed = |colour: u32, ratio: f32| ink(colour, &[end, away], ratio);
        Self {
            body: placed(body, STAGE * FACE),
            hi: placed(lit, STAGE * FACE * HI_STEP),
            shade: placed(ramp::mix(body, ground, SHADE_TO_GROUND), STAGE),
            shadow: placed(ramp::mix(ground, theme.foreground, SHADOW_LIFT), STAGE),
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
