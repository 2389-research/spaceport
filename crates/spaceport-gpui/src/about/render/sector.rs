//! Bad Sector: a mint block skull between two mirrored check banks, read by a
//! travelling scan — and the falling glyph columns the Pixel treatment sets it
//! among.
//!
//! Vector is field.c's `badsector` and its `traces`, drawn in the kit's order: a
//! side's 27 check columns, then the face, then the 25 fragments it lets drift
//! into the margin, all three for the left before the same three for the right;
//! then whatever residue a committed switch landed on the two banks, the scan line,
//! the two trace banks and the dot-plot name. Each side
//! mirrors the kit's 29 × 16 half-stencil about x = 400, a cell every 9.2 units
//! painted as an 8-unit block.
//!
//! [`cells`] is that stencil decoded once: a space keeps its column, so the face
//! is never compacted on import, and each occupied cell carries the kit's digit
//! as its weight together with the flags the two rasters read — the eye sockets,
//! the fill bar and the diagonal hatch. [`displacement`] is the scan's own reach:
//! it is one on the row the head is on and nothing three rows away, so
//! [`scan`]'s sweep pushes a band of rows out from the middle and leaves the
//! rest of the face where it is. The push is at most 14 units against a 9.2-unit
//! cell, which is why the face stays readable through the whole cycle.
//!
//! Pixel is disk.c's `badsector`: 60 columns of 32 falling glyph entries whose
//! noise bits change four times a second, the two bit meters that frame the
//! scene, and three impressions of the same mirrored stencil at x = 66, 240 and
//! 414 in cell sizes 4, 7 and 4. [`entry_row`] wraps a column's entries at 360
//! even though the surface is 270 rows high, on a signed row, so an entry in the
//! band between the two is clipped off the top of the picture rather than folded
//! onto it.

use super::glyphs::{self, Lettering};
use super::palette::{Ink, rgb};
use super::vector::Pos;
use super::{Rgba, Surface, blend, mask, math, phase, pixel, residue, score, vector};
use crate::about::model::Receipts;
use std::sync::OnceLock;

/// The renderer id the kit draws Bad Sector at: `field.c`'s `case 2`, which is
/// also the family its inks come from and the row its Pixel plate is set at.
pub(in crate::about) const RENDERER: usize = 2;

/// The scene's tempo, which the eye sockets pulse on.
pub(in crate::about) const BPM: f32 = 158.;

/// The row the face's crown is drawn on, and how far apart its cells are.
pub(in crate::about) const CROWN: f32 = 39.;
pub(in crate::about) const CELL: f32 = 9.2;

/// How many rows and columns the kit's half-stencil has.
pub(in crate::about) const ROWS: usize = 29;
const COLUMNS: usize = 16;

/// The kit's half-stencil, mirrored about the face's middle: a digit for every
/// occupied cell, and a space wherever the face is open. The digits are the
/// weights the cells are inked at, and they also name the marks a cell carries —
/// two and four hatched, four slashed, eight filled.
pub(in crate::about) const BONES: [&str; ROWS] = [
    "88888866642     ",
    "6666666888842   ",
    "88888884466882  ",
    "888888888446682 ",
    "888888888864468 ",
    "6888888888864462",
    "4688888888864462",
    "6488888888864462",
    "8446888888664462",
    "864466666446664 ",
    "886422222222262 ",
    "6822        242 ",
    " 8    88     42 ",
    " 62   88     46 ",
    "  62        264 ",
    "  8642222246682 ",
    "   68866668864  ",
    "   2868844442   ",
    "2  26486   2    ",
    "866684642  4    ",
    "446644642  4    ",
    "8 86 86  26     ",
    "8 86 84  64     ",
    "2 22 22  84     ",
    "4 46 46  84     ",
    "88888666862     ",
    "6666666884      ",
    "888888864       ",
    "6444442         ",
];

/// The columns of the half the eye sockets sit in, and the two rows of them.
const EYE_COLUMNS: core::ops::Range<usize> = 6..10;
const EYE_ROWS: [usize; 2] = [12, 13];

/// How far the scan's sweep runs, how fast and where it starts: `33 fract(.18t)
/// − 2`, which walks the face's own rows and carries on past both ends.
const SCAN_RATE: f32 = 0.18;
const SCAN_SPAN: f32 = 33.;
const SCAN_ORIGIN: f32 = -2.;
/// How far a row falls away from the sweep a row at a time, and the furthest the
/// row the head is on is pushed out from the middle.
const SCAN_FALL: f32 = 0.32;
const SCAN_REACH: f32 = 14.;

/// The check banks: 27 sparse columns a side, their blocks' own reach and the
/// diamond on every sixth one.
pub(in crate::about) const BANKS: usize = 27;
pub(in crate::about) const BANK_BLOCKS: core::ops::RangeInclusive<i32> = -16..=16;
/// The fragments each side lets drift into the margin.
const FRAGMENTS: usize = 25;
/// The stepped traces of a side, and the loose columns drawn past them.
const TRACES: usize = 7;
const TRACE_COLUMNS: usize = 26;

/// Where and how the scene sets its name: 1.98 units a step of the nine-line
/// lattice, under the face, in the bar style the kit gives this scene and no
/// other.
pub(in crate::about) const NAME: Lettering = Lettering {
    face: glyphs::Face::Disc,
    hidden: false,
    origin: Pos { x: 400., y: 354. },
    scale: 1.98,
    style: glyphs::Style::Bars,
};

/// The Pixel sky, from the top down.
const SKY: [Rgba; 2] = [rgb(0x010e0f), rgb(0x000805)];

/// The falling glyph columns: how many, how many entries each, how far apart the
/// entries are, how wide a column is and how many noise bits one entry carries.
const RAIN_COLUMNS: usize = 60;
const RAIN_ENTRIES: usize = 32;
const RAIN_STEP: i32 = 9;
const RAIN_WIDTH: i32 = 8;
const RAIN_BITS: u32 = 30;
/// The band the columns wrap in, which is taller than the surface: an entry
/// that wraps into it is off the picture rather than at its top.
pub(in crate::about) const RAIN_WRAP: i32 = 360;
/// A column's cold end, its lit end, and the bright head entry's own colour.
const RAIN_COLD: Rgba = rgb(0x021510);
const RAIN_LIT: Rgba = rgb(0x1ac76a);
const RAIN_HEAD: Rgba = rgb(0xaaffb2);

/// The two bit meters: what one holds, how far apart the entries are, and the
/// columns they are drawn at.
const METERS: usize = 36;
const METER_X: [i32; 2] = [11, 458];
const METER: Rgba = rgb(0x55c466);
const METER_HOT: Rgba = rgb(0xe3ff77);
/// The ink the Pixel check banks' residue is drawn in before the palette
/// recolours the picture: the skull's own lit mint, which is what a drawn cell
/// reads as among the falling glyphs.
const DITHERED: Rgba = rgb(0xd8ffd9);

/// One of the three impressions of the stencil: where its middle is, how big its
/// cells are, and whether it is one of the two echoes laid in the shade.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Impression {
    cell: i32,
    dimmed: bool,
    mid: i32,
}

/// The three impressions: the bright centre one between its two echoes.
const IMPRESSIONS: [Impression; 3] = [
    Impression {
        cell: 4,
        dimmed: true,
        mid: 66,
    },
    Impression {
        cell: 7,
        dimmed: false,
        mid: 240,
    },
    Impression {
        cell: 4,
        dimmed: true,
        mid: 414,
    },
];

/// The stencil's own inks, the shade the two side impressions are laid in, the
/// two ends of the eye sockets, and the dot its hatched cells carry.
const SKULL: Rgba = rgb(0x01281c);
const SKULL_LIT: Rgba = rgb(0xbcff76);
const SHADE: Rgba = rgb(0x001407);
const EYE: Rgba = rgb(0xfe3478);
const EYE_LIT: Rgba = rgb(0xffefcf);
const HATCH: Rgba = rgb(0x05190b);

/// One occupied cell of the kit's half-stencil.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::about) struct Cell {
    /// The column of the half the cell sits in. A space keeps its column, so a
    /// cell's place is its place on the kit's own grid.
    pub column: u8,
    /// Whether the cell is one of the two eye sockets.
    pub eye: bool,
    /// Whether the digit fills the cell's middle band.
    pub fill: bool,
    /// Whether the digit is dithered, which is the Pixel treatment's hatch.
    pub hatch: bool,
    /// The row down the face the cell sits on.
    pub row: u8,
    /// Whether the digit is crossed by the Vector treatment's diagonal.
    pub slash: bool,
    /// The kit's digit: the weight the cell is inked at, `.116` a step.
    pub weight: u8,
}

/// The stencil's occupied cells, in the kit's own row-major order, decoded once.
pub(in crate::about) fn cells() -> &'static [Cell] {
    static CELLS: OnceLock<Vec<Cell>> = OnceLock::new();
    CELLS.get_or_init(decode)
}

/// `BONES` as cells: the spaces are dropped from the list rather than from the
/// grid, so every cell keeps the column it was written in.
fn decode() -> Vec<Cell> {
    let mut cells = Vec::new();
    for (row, glyphs) in BONES.iter().enumerate() {
        for (column, digit) in glyphs.chars().enumerate() {
            let Some(weight) = digit.to_digit(10) else {
                continue;
            };
            cells.push(Cell {
                column: column as u8,
                eye: EYE_ROWS.contains(&row) && EYE_COLUMNS.contains(&column),
                fill: weight == 8,
                hatch: matches!(weight, 2 | 4),
                row: row as u8,
                slash: weight == 4,
                weight: weight as u8,
            });
        }
    }
    cells
}

/// The row the read head is on at `t`: a sweep down the face's own rows and back
/// out through the banks.
pub(in crate::about) fn scan(t: f32) -> f32 {
    math::phase(t * SCAN_RATE) * SCAN_SPAN + SCAN_ORIGIN
}

/// How far the row `row` of the face is pushed out from the middle while the
/// head is on `sweep`: one on the head's own row, nothing where the head is more
/// than three rows away, and `.32` of a row of fall between them.
pub(in crate::about) fn displacement(row: i32, sweep: f32) -> f32 {
    math::clamp(1. - (row as f32 - sweep).abs() * SCAN_FALL)
}

/// A block of a check bank is this wide and this tall, in scene units, and its
/// blocks step this far down the column.
const BLOCK: (f32, f32) = (3., 2.6);
pub(in crate::about) const BLOCK_STEP: f32 = 6.;

/// The column the `index`th column of `side`'s check bank stands at.
pub(in crate::about) fn column_x(side: f32, index: usize) -> f32 {
    400. + side * (160. + index as f32 * 7.8)
}

/// The row the top of the `column`th check column sways to at `t`.
fn column_top(column: usize, t: f32) -> f32 {
    160. + 23. * phase::sn(column as f32 * 0.32 + t * 0.65)
}

/// Where the `column`th block of `side`'s check bank stands, `step` blocks out
/// from the column's top, at `t`: the top of the column sways on the scene's own
/// clock and the blocks step down it [`BLOCK_STEP`] at a time, so a column is a
/// vertical run of blocks that shifts as a whole.
pub(in crate::about) fn bank(side: f32, column: usize, step: i32, t: f32) -> Pos {
    Pos {
        x: column_x(side, column),
        y: column_top(column, t) + BLOCK_STEP * step as f32,
    }
}

/// Whether the `column`th column of a check bank draws its `step`th block: the
/// kit's own scatter leaves about a third of them out, at every instant.
pub(in crate::about) fn banked(column: usize, step: i32) -> bool {
    math::sample((column as i32 * 31 + step + 91) as u32) >= 0.32
}

/// Where the middle of the block [`bank`] places stands: the point a residue mark
/// takes as the block it lands on.
pub(in crate::about) fn block_centre(at: Pos) -> Pos {
    Pos {
        x: at.x + BLOCK.0 / 2.,
        y: at.y + BLOCK.1 / 2.,
    }
}

/// The Vector treatment at `t`, drawn in `inks`, with whatever residue a committed
/// switch carried onto the two check banks.
pub(in crate::about) fn draw_vector(
    surface: &mut Surface,
    inks: &Ink,
    t: f32,
    lettering: bool,
    receipts: &Receipts,
) {
    let sweep = scan(t);
    let kick = score::kick(score::beat(t, BPM));
    for side in [-1., 1.] {
        banks(surface, inks, side, t);
        face(surface, inks, side, sweep, kick);
        fragments(surface, inks, side, t);
    }
    // The check banks the residue lands on are drawn first, so the marks go over
    // them here — ahead of the scan line, the traces and the name, which are the
    // scene's foreground.
    residue::points(surface, receipts.iter(), inks.hot, inks.third);
    let row = CROWN + CELL * sweep;
    vector::ln(surface, 44., row, 756., row, inks.hot, 0.62);
    traces(surface, inks, t);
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

/// The Pixel treatment at `t`: the sky, the falling columns, the two bit meters
/// and the three impressions — then the plate wordmark and the palette's
/// recolour of the finished picture.
pub(in crate::about) fn draw_pixel(
    surface: &mut Surface,
    inks: &Ink,
    t: f32,
    lettering: bool,
    plate: &mut mask::Cache,
    receipts: &Receipts,
) {
    pixel::sky(surface, SKY[0], SKY[1], pixel::HEIGHT as f32);
    rain(surface, t);
    meters(surface, t);
    impressions(surface, t);
    // The falling glyphs the marks stand among are the scene's own field, so the
    // residue is laid down over it and under the plate wordmark.
    residue::cells(surface, receipts, DITHERED);
    if lettering {
        mask::draw(surface, plate, &mask::ARTWORK, RENDERER, t);
    }
    for drawn in surface.pixels_mut() {
        *drawn = inks.recolour(*drawn);
    }
}

/// One side's check bank: 27 sparse columns whose blocks reach out and settle on
/// the scene's clock, and a diamond on the top of every sixth column.
fn banks(surface: &mut Surface, inks: &Ink, side: f32, t: f32) {
    for index in 0..BANKS {
        let column = index as f32;
        let sway = phase::sn(t * 0.58 + column * 0.1);
        let reach = (1. - column / 27.) * (42. + 64. * sway * sway);
        for step in BANK_BLOCKS {
            let at = bank(side, index, step, t);
            if at.y < 41. || !banked(index, step) {
                continue;
            }
            vector::rect(
                surface,
                at.x,
                at.y,
                BLOCK.0,
                BLOCK.1,
                inks.primary,
                if ((step * 6).abs() as f32) < reach {
                    0.55
                } else {
                    0.14
                },
            );
        }
        if index % 6 == 0 {
            let top = bank(side, index, 0, t);
            vector::diamond(
                surface,
                Pos {
                    x: top.x,
                    y: top.y - reach,
                },
                3.,
                inks.hot,
                0.94,
            );
        }
    }
}

/// One side of the face: every cell of the half-stencil and its mirror, pushed
/// out from the middle by as much as the scan reaches it, with the eye sockets
/// lit in the hot ink at the beat.
fn face(surface: &mut Surface, inks: &Ink, side: f32, sweep: f32, kick: f32) {
    for cell in cells() {
        let row = i32::from(cell.row);
        let push = displacement(row, sweep);
        let y = CROWN + CELL * cell.row as f32;
        let x = 400.
            + side
                * (4.6
                    + cell.column as f32 * CELL
                    + push * push * (SCAN_REACH * math::sample(cell.row as u32 + 123)));
        let ink = if cell.eye {
            inks.hot
        } else {
            blend(inks.primary, inks.third, push)
        };
        let alpha = if cell.eye {
            0.68 + 0.32 * kick
        } else {
            f32::from(cell.weight) * 0.116
        };
        vector::rect(surface, x - 4., y - 4., 8., 8., ink, alpha * 0.53);
        vector::rect(surface, x - 4., y - 4., 8., 1.1, ink, alpha);
        if cell.fill {
            vector::rect(surface, x - 4., y, 8., 0.62, ink, 0.86);
        }
        if cell.slash {
            vector::ln(surface, x - 4., y + 4., x + 4., y - 4., ink, 0.92);
        }
        if cell.eye {
            vector::rect(surface, x - 4., y - 3., 8., 6., inks.hot, alpha);
        }
    }
}

/// The 25 fragments a side lets drift into the margin, each fading as it goes.
fn fragments(surface: &mut Surface, inks: &Ink, side: f32, t: f32) {
    for index in 0..FRAGMENTS {
        let at = index as u32;
        let march = math::phase(math::sample(at) + t * (0.03 + 0.1 * math::sample(at + 151)));
        let x = 400. + side * (145. + 206. * march);
        let y = 42. + 244. * math::sample(at + 11) + phase::sn(t + index as f32 * 5.) * 10.;
        let alpha = 1. - march;
        if index % 4 != 0 {
            vector::rect(surface, x, y, 3.5, 4., inks.third, alpha);
        } else {
            vector::cross(surface, Pos { x, y }, 4., inks.hot, alpha);
        }
    }
}

/// The two trace banks: seven stepped traces a side, each tying an eye to its own
/// mirrored check bank with a tip riding along it, and the loose columns drawn
/// past them.
fn traces(surface: &mut Surface, inks: &Ink, t: f32) {
    for side in [-1., 1.] {
        for index in 0..TRACES {
            trace(surface, inks, side, index, t);
        }
        for index in 0..TRACE_COLUMNS {
            let x = 400. + side * (184. + 6.8 * index as f32);
            let y = 46. + 9. * phase::sn(index as f32 * 0.21 + t * 0.34);
            vector::rect(
                surface,
                x,
                y,
                3.,
                if index % 4 != 0 { 4. } else { 11. },
                inks.primary,
                if index % 5 != 0 { 0.56 } else { 0.95 },
            );
        }
    }
}

/// One of the seven traces: the run out of the bank, the two steps down into the
/// margin, the node where it starts, the lit box it ends at, and the reading tip
/// that walks the run at its own rate.
#[allow(
    clippy::approx_constant,
    reason = "2026-12-19: field.c's own half turn under the tip's alpha, kept verbatim"
)]
fn trace(surface: &mut Surface, inks: &Ink, side: f32, index: usize, t: f32) {
    let place = index as f32;
    let x = 400. + side * 334.;
    let y = 291. + place * 9.;
    let end_x = x - side * (76. + 6. * place);
    let end_y = y - 26.;
    let colour = if index.is_multiple_of(3) {
        inks.hot
    } else {
        inks.third
    };
    vector::ln(surface, x, y, end_x, y, colour, 0.57);
    vector::ln(surface, end_x, y, end_x - side * 26., end_y, colour, 0.84);
    vector::ln(
        surface,
        end_x - side * 26.,
        end_y,
        end_x - side * 59.,
        end_y,
        colour,
        0.65,
    );
    vector::node(surface, Pos { x, y }, 2.9, colour, 0.92);
    vector::rect(
        surface,
        end_x - side * 59. - 2.,
        end_y - 2.,
        4.,
        4.,
        colour,
        0.91,
    );
    let march = math::phase(t * 0.29 + place * 0.118);
    vector::dot(
        surface,
        math::lerp(x, end_x, march),
        y,
        1.76,
        inks.front,
        math::clamp(phase::sn(3.14159 * march)),
    );
}

/// The row the head of `column`'s falling entries is on at `t`: the kit's own
/// scatter places it, and it falls at that column's rate.
pub(in crate::about) fn head(column: usize, t: f32) -> i32 {
    let rate = 0.08 + math::sample(column as u32) * 0.22;
    (math::phase(math::sample(column as u32 + 100) + t * rate) * RAIN_WRAP as f32) as i32
}

/// The row of `entry` in a column whose head is on `head`, wrapped at 360 on a
/// signed row: the band between the surface's 270 rows and the wrap is off the
/// picture.
pub(in crate::about) fn entry_row(head: i32, entry: usize) -> i32 {
    (head - entry as i32 * RAIN_STEP + RAIN_WRAP) % RAIN_WRAP
}

/// The noise `column`'s `entry` shows at `t`: thirty bits, changed four times a
/// second, so the glyphs flicker in place rather than scroll.
pub(in crate::about) fn bits(column: usize, entry: usize, t: f32) -> u32 {
    math::hash(column as u32 * 33 + entry as u32 + (t * 4.) as u32)
}

/// The falling columns: each one's head and the 31 dying entries behind it, laid
/// out as five bits a row.
fn rain(surface: &mut Surface, t: f32) {
    for column in 0..RAIN_COLUMNS {
        let crown = head(column, t);
        for entry in 0..RAIN_ENTRIES {
            let row = entry_row(crown, entry);
            if row >= pixel::HEIGHT as i32 {
                continue;
            }
            let colour = if entry == 0 {
                RAIN_HEAD
            } else {
                blend(
                    RAIN_COLD,
                    RAIN_LIT,
                    (1. - entry as f32 / RAIN_ENTRIES as f32)
                        * (0.21 + 0.57 * math::sample(column as u32 * 19)),
                )
            };
            let pattern = bits(column, entry, t);
            for bit in 0..RAIN_BITS {
                if (pattern >> bit) & 1 == 0 {
                    continue;
                }
                pixel::dot(
                    surface,
                    column as i32 * RAIN_WIDTH + (bit % 5) as i32,
                    row + (bit / 5) as i32,
                    colour,
                );
            }
        }
    }
}

/// The two bit meters that frame the scene: 36 entries a side, two pixels tall
/// and every fifth of them lit.
fn meters(surface: &mut Surface, t: f32) {
    for x in METER_X {
        for entry in 0..METERS {
            let length = (2. + 7. * math::sample(entry as u32 + (t * 3.) as u32)) as i32;
            pixel::rect(
                surface,
                x,
                8 + entry as i32 * 7,
                length,
                2,
                if entry % 5 != 0 { METER } else { METER_HOT },
            );
        }
    }
}

/// The three impressions of the stencil: the centre one at its own cell size and
/// the two beside it smaller and laid in the shade, both mirrored about their
/// own middle. A row slips four pixels sideways now and then, and the hatched
/// cells are dithered down.
fn impressions(surface: &mut Surface, t: f32) {
    let pulse = score::kick(score::beat(t, BPM));
    let crown = (29. + 6. * phase::s(t * 2.)) as i32;
    for Impression { cell, dimmed, mid } in IMPRESSIONS {
        let middle = crown + (7 - cell) * 14;
        for glyph in cells() {
            let row = i32::from(glyph.row);
            let y = middle + row * cell;
            let slip = if math::phase(t * 1.2 + row as f32 * 0.05) < 0.04 {
                4
            } else {
                0
            };
            let mut ink = blend(
                SKULL,
                SKULL_LIT,
                f32::from(glyph.weight) * 0.12 + 0.1 * phase::s(t * 3. + row as f32 * 0.4),
            );
            if dimmed {
                ink = blend(SHADE, ink, 0.62);
            }
            if glyph.eye {
                ink = blend(EYE, EYE_LIT, pulse);
            }
            for side in [-1, 1] {
                let column = i32::from(glyph.column);
                let across = mid + if side < 0 { -column - 1 } else { column } * cell + slip;
                pixel::rect(surface, across, y, cell, cell - 1, ink);
                if glyph.hatch {
                    for along in (0..cell).step_by(2) {
                        pixel::dot(surface, across + along, y + along / 2, HATCH);
                    }
                }
            }
        }
    }
}
