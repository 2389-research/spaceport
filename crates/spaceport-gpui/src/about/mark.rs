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
use std::ops::Range;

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
/// darker than the stage rather than darker than the letters.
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
    /// The shade is that field dropped toward black rather than the palette's
    /// own dim slot, because the contrast rule lifts a dim blue onto the field
    /// itself on the default theme, which would leave the bevel flat.
    pub(super) fn of(theme: &Theme) -> Self {
        let body = theme.ink(theme.palette[12]);
        Self {
            body,
            hi: theme.ink(theme.palette[14]),
            shade: ramp::mix(body, 0x000000, 0.45),
            shadow: ramp::mix(theme.background, 0x000000, 0.55),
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
