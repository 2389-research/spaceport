// ABOUTME: Sprite's art (PRD §29): the stepped chassis, the creature table and project lettering.
// ABOUTME: Data and plain geometry: the masks, the cell tables and the painted body.

//! Treatment 04, Sprite (PRD §29): a 368 × 103 px stepped dark chassis — a
//! 10 px cut at each corner with a 5 px step — carrying a mirrored 21-cell
//! creature on the physical left and bitmap project lettering over a monospaced
//! host line. The creature comes from the §29 tables: `F` selects one of five
//! nine-row half-heads, `C` one of four ten-row suits (standard, broad,
//! split-leg, tapered), and every cell is mirrored about the centre column.
//!
//! A cell is one of three inks: the body (`reading.edge`, the pale dye ink on
//! the deep field), the dye itself on the lower rows (`reading.mark`), or the
//! brow and eye highlight (`mix(edge, white, .68)`, as the Atlas draws `p.fg`).
//! The chassis always stands on [`Field::Deep`](super::palette::Field::Deep):
//! this treatment's material is dark in both themes, and Mono and Tinted
//! re-derive the whole plate from the reading as VS-06 asks.
//!
//! The project line uses the Atlas's 5 × 7 bitmap glyph table when every
//! character is in it; a run with any other character keeps native shaping as a
//! whole, as §29 states ("Use native shaping for a whole unsupported run").
//! The folded tab keeps the entire silhouette at one logical pixel per cell,
//! without decorative sparks, and stays still with eyes open.
//!
//! Motion is the Atlas's own: the creature bobs by one cell (`.76 · sin 3t`,
//! rounded) and blinks for 180 ms every 3.8 s; reduced motion or an inactive or
//! non-working agent freezes it at rest. Nothing here chooses a colour, a size
//! or a form; every constant is the §29 sheet's or the Atlas's own.

use std::sync::OnceLock;
use std::time::Instant;

use gpui::{
    AnyElement, Bounds, FontWeight, Path, PathBuilder, canvas, div, fill, point, prelude::*, px,
    rgb, size,
};
use spaceport_widgets::fonts::StyledFont;

use super::display::{Density, Metrics, Style};
use super::measure::{Placement, Rect};
use super::paint::Ink as PlateInk;
use super::palette::Reading;

/// The treatment ID Sprite draws (PRD §29).
pub(crate) const TREATMENT: u8 = 4;

/// The size the project line is shaped at, against the body's `text_size`:
/// the Atlas's 24 px type against its 16 px host (PRD §29).
pub(crate) const PROJECT_SCALE: f32 = 1.5;

/// The plate's leading art zone: the Atlas keeps 100 px of the 368 px chassis
/// for the creature (PRD §29).
pub(crate) const TEXT_LEAD: f32 = 100.;

/// The room the expanded plate keeps clear of the text at its trailing edge.
pub(crate) const TEXT_TRAIL: f32 = 12.;

/// The padding the expanded plate keeps above and below its two lines.
pub(crate) const V_PAD: f32 = 12.;

/// The creature's grid: the Atlas mirrors a 21-cell half about column 10.
pub(crate) const GRID: u8 = 21;

/// One creature cell in logical pixels on the expanded plate: the Atlas draws
/// 21 cells at 4× into its 84 px canvas (PRD §29).
pub(crate) const CELL: f32 = 4.;

/// The creature's side on the expanded plate, `21` cells of `4` px.
pub(crate) const ART: f32 = GRID as f32 * CELL;

/// The creature's box inside the expanded plate, from its upper-left corner.
pub(crate) const ART_LEFT: f32 = 12.;
pub(crate) const ART_TOP: f32 = 10.;

/// Sprite's expanded plate: 368 × 103, the stepped chassis's corner cuts already
/// drawn by its own body (its corners are 0), a 7 px gap and no mark beside the
/// text because the art zone is its lead (PRD §29).
pub(crate) const EXPANDED: Metrics = Metrics {
    corners_bottom_right: 0.,
    corners_left: 0.,
    corners_right: 0.,
    gap: 8.,
    height: 103.,
    inset: TEXT_LEAD,
    mark: 0.,
    mark_gap: 0.,
    narrowest: 368.,
    width: 368.,
    widest: 368.,
};

/// Sprite's folded tab: the App's tab rung, square (the Atlas's `.mini.t3` has
/// no corner radius), with the 22 px creature in front of the initials and the
/// 7 px gap the Atlas's mini badge keeps.
pub(crate) const TAB: Metrics = Metrics {
    corners_bottom_right: 0.,
    corners_left: 0.,
    corners_right: 0.,
    gap: 7.,
    height: 32.,
    inset: 8.,
    mark: 22.,
    mark_gap: 7.,
    narrowest: 112.,
    width: 148.,
    widest: 240.,
};

/// The stepped chassis's corner cuts in its own pixels: a 10 px cut with a 5 px
/// step (Atlas `.t3` clip-path).
pub(crate) const STEP_OUTER: f32 = 10.;
pub(crate) const STEP_INNER: f32 = 5.;

/// How many rows the head table has and how many its suit table has (PRD §29).
pub(crate) const HEAD_ROWS: usize = 9;
pub(crate) const SUIT_ROWS: usize = 10;

/// The five nine-row half-heads, rows top to bottom. Each row is 10 cells: the
/// left half from column 0 to the shared centre column 9, mirrored to `20 - x`.
/// `#` is body, `+` is the brow highlight, `.` and space draw nothing.
pub(crate) const HEADS: [[&str; HEAD_ROWS]; 5] = [
    [
        "   +      ",
        "    +     ",
        "     #    ",
        "      ### ",
        "   #####++",
        "  ######++",
        " ##++#####",
        " ##+######",
        "#####....+",
    ],
    [
        "  ##      ",
        "  ###     ",
        "  ####    ",
        "  #####   ",
        "  ######++",
        " ##++#####",
        " ##+######",
        " ##+######",
        "  ###....+",
    ],
    [
        "       +  ",
        "     + #  ",
        "    ## # #",
        "   #######",
        "  ####++##",
        " ####+++##",
        "  ##+#####",
        "   #######",
        "  ###....+",
    ],
    [
        "   +   +  ",
        "  ##   #  ",
        "  ##  ### ",
        "  ########",
        "  ++######",
        "  #++#####",
        "  ##+#####",
        "   #######",
        "  ###....+",
    ],
    [
        "          ",
        "          ",
        "    +++++ ",
        "  +#####++",
        " +#++#####",
        " ##+######",
        "##########",
        "##########",
        "+####....+",
    ],
];

/// The standard ten-row suit (`C = 0`), rows below the head's nine.
const STANDARD: [&str; SUIT_ROWS] = [
    "  ##......",
    "  ##......",
    "  ##......",
    " #########",
    "##########",
    "++# ### ++",
    "    ###  +",
    "  ########",
    "  +###    ",
    "    ##    ",
];

/// The broad ten-row suit (`C = 1`).
const BROAD: [&str; SUIT_ROWS] = [
    "  ##......",
    "  ##......",
    "  ##......",
    "   #######",
    "   ++  +++",
    "   ##  ###",
    "  ##   ###",
    " ##     ##",
    "         +",
    "          ",
];

/// The split-leg ten-row suit (`C = 2`).
const SPLIT: [&str; SUIT_ROWS] = [
    "  ##......",
    "  ##......",
    "  ##......",
    "##########",
    " ++++++++#",
    "   #######",
    "    ######",
    "     ####+",
    "      ### ",
    "       #  ",
];

/// The tapered ten-row suit (`C = 3`).
const TAPERED: [&str; SUIT_ROWS] = [
    "  ##......",
    "  ##......",
    "  ##......",
    "   #######",
    "  +######+",
    "  ##+####+",
    "   #+####+",
    "    ######",
    "    ##    ",
    "   +##    ",
];

/// The four suits `C` selects, in the sheet's order: standard, broad,
/// split-leg, tapered (PRD §29).
pub(crate) const SUITS: [[&str; SUIT_ROWS]; 4] = [STANDARD, BROAD, SPLIT, TAPERED];

/// The body's last row before the dye takes over on the lower rows: the Atlas
/// dyes every row past 14 (`y > 14 ? p.a : p.b`).
const DYE_FROM_ROW: usize = 15;

/// The creature's two eye columns, each two cells wide, and the three rows they
/// cover when open; a blink keeps the middle row alone (Atlas `sprite`).
pub(crate) const EYE_COLUMNS: [u8; 2] = [7, 12];
pub(crate) const EYE_FROM_ROW: u8 = 9;
pub(crate) const EYE_ROWS: u8 = 3;

/// The three decorative sparks (column, row) the Atlas puts beside the
/// creature, and the period of their twinkle.
pub(crate) const SPARKS: [(u8, u8); 3] = [(1, 6), (17, 1), (18, 15)];

/// How far the creature bobs, in cells, and the rate of that bob in radians a
/// second (PRD §29: "Bob by one cell").
pub(crate) const BOB: f32 = 0.76;
pub(crate) const BOB_RATE: f32 = 3.;

/// The blink's period and how long it stays closed at the end of it (PRD §29:
/// "blink for 180 ms every 3.8 s").
pub(crate) const BLINK_PERIOD: f32 = 3.8;
pub(crate) const BLINK_OPEN_UNTIL: f32 = 3.62;

/// The bitmap project font's shape: five columns, seven rows, one blank column
/// between letters (Atlas `pixelName`).
pub(crate) const GLYPH_COLS: usize = 5;
pub(crate) const GLYPH_ROWS: usize = 7;
pub(crate) const GLYPH_STRIDE: usize = 6;

/// The Atlas's 5 × 7 glyph table: each row is one byte, its bit `0x10 >> x` the
/// cell at column `x`.
pub(crate) const GLYPHS: [(char, [u8; GLYPH_ROWS]); 15] = [
    ('A', [0x0e, 0x11, 0x11, 0x1f, 0x11, 0x11, 0x11]),
    ('G', [0x0f, 0x10, 0x10, 0x17, 0x11, 0x11, 0x0f]),
    ('E', [0x1f, 0x10, 0x10, 0x1e, 0x10, 0x10, 0x1f]),
    ('N', [0x11, 0x19, 0x19, 0x15, 0x13, 0x13, 0x11]),
    ('T', [0x1f, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04]),
    ('-', [0x00, 0x00, 0x00, 0x0e, 0x00, 0x00, 0x00]),
    ('U', [0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0e]),
    ('B', [0x1e, 0x11, 0x11, 0x1e, 0x11, 0x11, 0x1e]),
    ('S', [0x0f, 0x10, 0x10, 0x0e, 0x01, 0x01, 0x1e]),
    ('P', [0x1e, 0x11, 0x11, 0x1e, 0x10, 0x10, 0x10]),
    ('C', [0x0f, 0x10, 0x10, 0x10, 0x10, 0x10, 0x0f]),
    ('O', [0x0e, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0e]),
    ('R', [0x1e, 0x11, 0x11, 0x1e, 0x14, 0x12, 0x11]),
    ('I', [0x0e, 0x04, 0x04, 0x04, 0x04, 0x04, 0x0e]),
    ('F', [0x1f, 0x10, 0x10, 0x1e, 0x10, 0x10, 0x10]),
];

/// White, which the brow and eye highlight mix into the soft ink (Atlas
/// `mix(b, white, .68)` for treatment 04's dark field).
const WHITE: u32 = 0xffffff;
const SOFT_SHARE: f32 = 0.52;
const HIGHLIGHT_SHARE: f32 = 0.68;

/// One cell of the creature: where it stands on the 21 × 21 grid and which ink
/// it takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Cell {
    /// The cell's column, left to right.
    pub(crate) x: u8,
    /// The cell's row, top to bottom.
    pub(crate) y: u8,
    /// Which ink the cell carries.
    pub(crate) ink: CellInk,
}

/// The three inks one creature cell can carry (PRD §29: "Dye the body,
/// highlight the brow and use deep shadow inside the eyes").
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum CellInk {
    /// The pale body ink (`reading.edge` on the deep field).
    Body,
    /// The session's dye on the lower rows (`reading.mark`).
    Dye,
    /// The brow and eye highlight, `mix(edge, white, .68)`.
    Highlight,
}

/// The five heads' half rows `form` excludes; `form` 0 through 4 choose one and
/// anything else reads the first, as the sheet's table is finite.
pub(crate) fn head(form: u8) -> &'static [&'static str; HEAD_ROWS] {
    HEADS.get(usize::from(form)).unwrap_or(&HEADS[0])
}

/// The four suits `cut` selects; anything outside reads the standard suit.
pub(crate) fn suit(cut: u8) -> &'static [&'static str; SUIT_ROWS] {
    SUITS.get(usize::from(cut)).unwrap_or(&SUITS[0])
}

/// The stepped chassis's outline in its own pixels, clockwise from the upper
/// left cut: a 10 px cut with a 5 px step at each corner (Atlas `.t3`).
pub(crate) fn chassis_points(width: f32, height: f32) -> Vec<(f32, f32)> {
    vec![
        (0., STEP_OUTER),
        (STEP_INNER, STEP_OUTER),
        (STEP_INNER, STEP_INNER),
        (STEP_OUTER, STEP_INNER),
        (STEP_OUTER, 0.),
        (width, 0.),
        (width, height - STEP_OUTER),
        (width - STEP_INNER, height - STEP_OUTER),
        (width - STEP_INNER, height - STEP_INNER),
        (width - STEP_OUTER, height - STEP_INNER),
        (width - STEP_OUTER, height),
        (0., height),
    ]
}

/// The creature's box in the expanded plate: 84 × 84 at 12 px from the left and
/// 10 px from the top (Atlas `pixel` box in its 4× grid).
pub(crate) fn art_box(rect: Rect) -> Rect {
    Rect::new(rect.left + ART_LEFT, rect.top + ART_TOP, ART, ART)
}

/// The creature's box in the folded tab: the 22 px leading box the tab rung
/// leaves at its leading inset, on the physical left in every locale.
pub(crate) fn tab_art_box(rect: Rect, metrics: Metrics) -> Rect {
    Rect::new(
        rect.left + metrics.inset,
        rect.top + (rect.height() - metrics.mark) / 2.,
        metrics.mark,
        metrics.mark,
    )
}

/// One project-font cell in `font_height`: whole logical pixels so the bitmap
/// stays crisp; seven rows tall.
pub(crate) fn bitmap_unit(font_height: f32) -> f32 {
    (font_height / GLYPH_ROWS as f32).round().max(1.)
}

/// The bitmap project line's height at `font_height`: seven whole cells.
pub(crate) fn bitmap_height(font_height: f32) -> f32 {
    bitmap_unit(font_height) * GLYPH_ROWS as f32
}

/// The glyph `character` draws, upper-cased, or `None` when the bitmap font
/// does not carry it.
pub(crate) fn glyph(character: char) -> Option<&'static [u8; GLYPH_ROWS]> {
    let upper = character.to_ascii_uppercase();
    GLYPHS
        .iter()
        .find(|(glyph, _)| *glyph == upper)
        .map(|(_, rows)| rows)
}

/// Whether every character of `text` is in the bitmap font; an empty run is not
/// a run to shape as pixels.
pub(crate) fn bitmap_supports(text: &str) -> bool {
    !text.is_empty() && text.chars().all(|character| glyph(character).is_some())
}

/// The bitmap project line's width at `font_height`, or `None` when `text` has
/// a character the bitmap does not carry and must keep native shaping.
pub(crate) fn bitmap_width(text: &str, font_height: f32) -> Option<f32> {
    if !bitmap_supports(text) {
        return None;
    }
    let count = text.chars().count();
    let cells = count * GLYPH_STRIDE - 1;
    Some(cells as f32 * bitmap_unit(font_height))
}

/// `base` mixed `share` of the way to white, channel by channel and rounding
/// half up, as the Atlas's `mix(colour, white, share)` does.
fn mix_white(base: u32, share: f32) -> u32 {
    let share = share.clamp(0., 1.);
    let channel = |shift: u32| {
        let low = ((base >> shift) & 255) as f32;
        let high = ((WHITE >> shift) & 255) as f32;
        (low + (high - low) * share).round() as u32
    };
    (channel(16) << 16) | (channel(8) << 8) | channel(0)
}

/// The creature's body ink: the session's dye mixed 52% of the way to white,
/// the Atlas's `p.b` (PRD §29). It comes from the contrast-adjusted dye, so the
/// body always clears the graphic floor over the dark chassis whichever theme
/// or colour mode the window draws.
pub(crate) fn soft(reading: Reading) -> u32 {
    mix_white(reading.mark, SOFT_SHARE)
}

/// The brow and eye highlight: the soft ink mixed 68% of the way to white, the
/// Atlas's `p.fg` for this treatment (PRD §29: "highlight the brow").
pub(crate) fn highlight(reading: Reading) -> u32 {
    mix_white(soft(reading), HIGHLIGHT_SHARE)
}

/// When this process first drew a Sprite plate: one clock across windows, as
/// the Atlas runs one `time` for every visible row.
fn epoch() -> Instant {
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    *EPOCH.get_or_init(crate::motion::now)
}

/// The creature's motion time: frozen at rest where reduced motion, an inactive
/// window or a non-working agent stops it, and elapsed seconds otherwise.
pub(crate) fn elapsed(animates: bool) -> f32 {
    if !animates {
        return 0.;
    }
    crate::motion::now()
        .saturating_duration_since(epoch())
        .as_secs_f32()
}

/// The creature's cells for `form` and `cut` at motion time `seconds`: the
/// head's nine rows over the suit's ten, mirrored about column 10, with the
/// eyes, the bob and (when `sparks` is set) the three decorative sparks the
/// Atlas draws. Frozen (`animates` false) it stands at rest with eyes open.
pub(crate) fn cells(form: u8, cut: u8, seconds: f32, animates: bool, sparks: bool) -> Vec<Cell> {
    let mut paint: [Option<CellInk>; GRID as usize * GRID as usize] = [None; 441];
    let mut put = |x: i32, y: i32, ink: CellInk| {
        if (0..i32::from(GRID)).contains(&x) && (0..i32::from(GRID)).contains(&y) {
            paint[(y as usize) * usize::from(GRID) + x as usize] = Some(ink);
        }
    };
    let bob = if animates {
        (BOB * (BOB_RATE * seconds).sin() + 0.5).floor() as i32
    } else {
        0
    };
    for (row, text) in head(form).iter().chain(suit(cut).iter()).enumerate() {
        let bytes = text.as_bytes();
        for column in 0..=10 {
            let byte = bytes[column.min(9)];
            if byte == b' ' || byte == b'.' {
                continue;
            }
            let ink = if byte == b'+' {
                CellInk::Highlight
            } else if row >= DYE_FROM_ROW {
                CellInk::Dye
            } else {
                CellInk::Body
            };
            put(column as i32, row as i32 + bob, ink);
            put(20 - column as i32, row as i32 + bob, ink);
        }
    }
    let blink = animates && (seconds % BLINK_PERIOD) > BLINK_OPEN_UNTIL;
    for column in EYE_COLUMNS {
        for offset in 0..2 {
            if blink {
                put(
                    i32::from(column) + offset,
                    i32::from(EYE_FROM_ROW) + 1 + bob,
                    CellInk::Highlight,
                );
            } else {
                for row in 0..EYE_ROWS {
                    put(
                        i32::from(column) + offset,
                        i32::from(EYE_FROM_ROW) + i32::from(row) + bob,
                        CellInk::Highlight,
                    );
                }
            }
        }
    }
    if sparks {
        for (index, (x, y)) in SPARKS.iter().enumerate() {
            let phase = BOB_RATE * seconds + index as f32 * 2.;
            put(i32::from(*x), i32::from(*y), CellInk::Body);
            if phase.sin() > 0.1 {
                for dx in -1..=1 {
                    put(i32::from(*x) + dx, i32::from(*y), CellInk::Body);
                }
                put(i32::from(*x), i32::from(*y) - 1, CellInk::Body);
                put(i32::from(*x), i32::from(*y) + 1, CellInk::Body);
            }
        }
    }
    let mut cells = Vec::new();
    for row in 0..GRID {
        for column in 0..GRID {
            if let Some(ink) = paint[usize::from(row) * usize::from(GRID) + usize::from(column)] {
                cells.push(Cell {
                    x: column,
                    y: row,
                    ink,
                });
            }
        }
    }
    cells
}

/// What one plate paints, as plain data: the cells and whether the frame clock
/// runs.
#[derive(Clone, Debug)]
struct Sketch {
    /// The creature's cells, already placed in the 21 × 21 grid.
    cells: Vec<Cell>,
    /// The plate's density: the tab rasterizes one logical pixel a cell.
    density: Density,
    /// Whether the plate requests the next frame.
    animates: bool,
}

/// The scene one plate draws from `ink`, or `None` where the workspace holds
/// every slot and no accepted slot can pick a creature.
fn sketch(placement: &Placement, ink: &PlateInk<'_>) -> Option<Sketch> {
    let inputs = placement.display.commit.art.inputs?;
    let density = placement.display.density;
    let animates = ink.animates && density == Density::Expanded;
    Some(Sketch {
        animates,
        cells: cells(
            inputs.form,
            inputs.cut,
            elapsed(animates),
            animates,
            density == Density::Expanded,
        ),
        density,
    })
}

/// The Sprite body inside `paint::badge`'s plate: the stepped chassis and
/// creature of the expanded plate, or the square tab's creature, and the words
/// in the column the art zone leaves.
pub(crate) fn body(
    placement: &Placement,
    metrics: Metrics,
    reading: Reading,
    ink: &PlateInk<'_>,
    plate: Rect,
) -> AnyElement {
    let display = &placement.display;
    let scene = sketch(placement, ink);
    let mask = Rect::new(
        placement.mask.left - plate.left,
        placement.mask.top - plate.top,
        placement.mask.width(),
        placement.mask.height(),
    );
    let mut layers: Vec<AnyElement> = Vec::with_capacity(2);
    if display.density == Density::Expanded {
        layers.push(chassis(plate, reading));
    }
    match scene {
        Some(scene) => layers.push(art(scene, mask, reading)),
        None => layers.push(empty_art_box(mask)),
    }
    div()
        .children(layers)
        .child(words(placement, metrics, reading, ink, plate))
        .into_any_element()
}

/// The expanded plate's stepped dark chassis, filled with the reading's ground
/// and stroked once in its edge: the Atlas clip-path as a path in the plate's
/// own coordinates.
fn chassis(plate: Rect, reading: Reading) -> AnyElement {
    let (width, height) = (plate.width(), plate.height());
    div()
        .debug_selector(|| "identity-sprite-chassis".into())
        .absolute()
        .size_full()
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| {
                    let (ox, oy) = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
                    let points = chassis_points(width, height);
                    if let Some(path) = polygon(&points, ox, oy, 0.) {
                        window.paint_path(path, rgb(reading.ground));
                    }
                    if let Some(path) = polygon(&points, ox, oy, 1.) {
                        window.paint_path(path, rgb(reading.edge));
                    }
                },
            )
            .absolute()
            .size_full(),
        )
        .into_any_element()
}

/// The stepped outline as a GPUI path, filled when `width` is 0 and stroked at
/// `width` otherwise, placed at `(ox, oy)` in the window's pixels.
fn polygon(points: &[(f32, f32)], ox: f32, oy: f32, width: f32) -> Option<Path> {
    let mut builder = if width > 0. {
        PathBuilder::stroke(px(width))
    } else {
        PathBuilder::fill()
    };
    let mut points = points.iter();
    let first = points.next()?;
    builder.move_to(point(px(ox + first.0), px(oy + first.1)));
    for (x, y) in points {
        builder.line_to(point(px(ox + x), px(oy + y)));
    }
    builder.close();
    builder.build().ok()
}

/// The creature's cells inside its art box: 4 px cells on the expanded plate,
/// and one logical pixel a cell with nearest placement on the folded tab.
fn art(scene: Sketch, mask: Rect, reading: Reading) -> AnyElement {
    let cell = match scene.density {
        Density::Expanded => CELL,
        Density::Tab => 1.,
    };
    let highlight = highlight(reading);
    let body = soft(reading);
    let dye = reading.mark;
    let box_ = art_box_element(mask);
    if scene.cells.is_empty() {
        return box_.into_any_element();
    }
    box_.child(
        div()
            .debug_selector(|| "identity-sprite".into())
            .absolute()
            .size_full()
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, _, window, _| {
                        if scene.animates {
                            window.request_animation_frame();
                        }
                        let (ox, oy) = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
                        for cell_ in &scene.cells {
                            let colour = match cell_.ink {
                                CellInk::Body => body,
                                CellInk::Dye => dye,
                                CellInk::Highlight => highlight,
                            };
                            let x = ox + f32::from(cell_.x) * cell;
                            let y = oy + f32::from(cell_.y) * cell;
                            window.paint_quad(fill(
                                Bounds::new(point(px(x), px(y)), size(px(cell), px(cell))),
                                rgb(colour),
                            ));
                        }
                    },
                )
                .absolute()
                .size_full(),
            ),
    )
    .into_any_element()
}

/// The art box with no creature in it, for a workspace that holds every slot.
fn empty_art_box(mask: Rect) -> AnyElement {
    art_box_element(mask).into_any_element()
}

/// The div the creature canvas sits in: the box the measure step placed.
fn art_box_element(mask: Rect) -> gpui::Div {
    div()
        .debug_selector(|| "identity-mark".into())
        .absolute()
        .left(px(mask.left))
        .top(px(mask.top))
        .w(px(mask.width()))
        .h(px(mask.height()))
}

/// The expanded plate's project lettering, mono host line or the folded tab's
/// line, in the column the art zone leaves.
fn words(
    placement: &Placement,
    metrics: Metrics,
    reading: Reading,
    ink: &PlateInk<'_>,
    plate: Rect,
) -> AnyElement {
    let display = &placement.display;
    let rect = placement.rect;
    let line = div().flex().items_center().gap(px(metrics.gap)).children(
        display
            .line
            .iter()
            .map(|part| super::paint::part_of(part.role, &part.shaped(), reading, ink)),
    );
    let column = match &display.project {
        Some(project) => div()
            .flex()
            .flex_col()
            .gap(px(metrics.gap))
            .child(project_line(project, reading, ink))
            .child(line),
        None => div().flex().child(line),
    };
    let (lead, trail) = match display.density {
        Density::Expanded => (TEXT_LEAD, TEXT_TRAIL),
        Density::Tab => (
            metrics.inset + metrics.mark + metrics.mark_gap,
            metrics.inset,
        ),
    };
    div()
        .absolute()
        .left(px(rect.left - plate.left))
        .top(px(rect.top - plate.top))
        .w(px(rect.width()))
        .h(px(rect.height()))
        .flex()
        .items_center()
        .pl(px(lead))
        .pr(px(trail))
        .child(column)
        .into_any_element()
}

/// The project line: the bitmap font where every character is in its table,
/// and native shaping of the whole run otherwise (PRD §29).
fn project_line(project: &str, reading: Reading, ink: &PlateInk<'_>) -> AnyElement {
    let font_height = Style::Sprite.project_size(ink.text_size);
    if let Some(width) = bitmap_width(project, font_height) {
        let unit = bitmap_unit(font_height);
        let text = project.to_owned();
        let colour = reading.text;
        return div()
            .debug_selector(|| "identity-project".into())
            .flex_none()
            .w(px(width))
            .h(px(bitmap_height(font_height)))
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, _, window, _| {
                        let (ox, oy) = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
                        for (index, character) in text.chars().enumerate() {
                            let Some(rows) = glyph(character) else {
                                continue;
                            };
                            for (row, byte) in rows.iter().enumerate() {
                                for column in 0..GLYPH_COLS {
                                    if byte & (0x10 >> column) == 0 {
                                        continue;
                                    }
                                    let x = ox + (index * GLYPH_STRIDE + column) as f32 * unit;
                                    let y = oy + row as f32 * unit;
                                    window.paint_quad(fill(
                                        Bounds::new(point(px(x), px(y)), size(px(unit), px(unit))),
                                        rgb(colour),
                                    ));
                                }
                            }
                        }
                    },
                )
                .absolute()
                .size_full(),
            )
            .into_any_element();
    }
    div()
        .debug_selector(|| "identity-project".into())
        .flex_none()
        .text_size(px(font_height))
        .text_font(ink.project)
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(reading.text))
        .whitespace_nowrap()
        .child(crate::sidebar::label_text(project))
        .into_any_element()
}
