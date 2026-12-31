// ABOUTME: Departures' art (PRD §34): the 379 × 92 split-flap board, its arrow housing and six lamps.
// ABOUTME: Data and plain geometry: the flap cells, the arrow table, the housings, the lamps and the painted body.

//! Treatment 09, Departures (PRD §34): a 379 × 92 px plate with 8 px corners
//! (Atlas `.t8`), the project set in fixed uppercase split-flap cells and the
//! host on the lower rail, with the sheet's departure-board device at the
//! right: the arrow at (265, 78) in a 17-unit housing and six 8 × 4 lamps from
//! x 284 on a 12-unit pitch, drawn in the sheet's 380 × 108 canvas stretched
//! over the plate.
//!
//! The session hash picks the device: `F` chooses the arrow's direction —
//! north, southeast, northwest, east or south (Atlas
//! `['↑','↘','↖','→','↓'][F]`) — and `C` its housing: bare flap, round, square
//! or the top and bottom rails. Over a filled housing the arrow reverses to the
//! plate's own ground; over the bare flap and between the rails it takes the
//! dye's soft ink. `D` is not read: the sheet's device draws from `F`, `C` and
//! the clock alone.
//!
//! The six lamps advance two steps a second (`floor(2t) mod 6`, the Atlas
//! `device()` block), the lit one in the soft ink and the other five at 34%
//! alpha; the direction never animates and the arrow is decoration with no
//! action of its own. A plate that may not animate (ID-05, MT-02) stands with
//! the first lamp lit. The folded tab keeps the arrow centred in a 26 px box
//! with the same housing and a single 1-unit split line across it, and draws no
//! motion.
//!
//! An unlit lamp is decoration at the Atlas's 34% alpha and sits below AX-02's
//! graphic floor, as Punchcard's ghost holes do; the lit lamp, the housing and
//! the arrow reversed into it all clear the floor, and `tests/departures_colours.rs`
//! measures those pairs.
//!
//! The plate is always dark: its material is derived on
//! [`Field::Deep`](super::palette::Field::Deep) whichever theme the window is
//! in, as Orrery, Sprite and Relief do. The metal — the housing, the arrow and
//! the lamps — takes the dye's soft ink while the words keep the shared text
//! inks, as PRD §34 asks ("tint the metal and lamps separately from text"); the
//! flap lightens its ground 13% toward white, so the project's glyphs take the
//! reading's text measured against the flap bands they sit on.
//!
//! Nothing here reads a clock, a title or a palette to decide a form: every
//! constant is PRD §34's or the Atlas's, and the pure functions that read them
//! are pinned by `tests/departures.rs` without a window. The painter is
//! `departures/paint.rs`.

use std::sync::OnceLock;
use std::time::Instant;

use spaceport_settings::contrast::ink_on_chrome;

use super::display::Metrics;
use super::measure::Rect;
use super::palette::{self, Reading};

/// The painted board — the flaps, the housing, the arrow and the lamps — lives
/// beside this file in `paint.rs`, so the model here holds no GPUI type.
mod paint;

pub(crate) use paint::body;

/// The treatment ID Departures draws (PRD §34).
pub(crate) const TREATMENT: u8 = 9;

/// The size the project line is shaped at, against the body's `text_size`: the
/// Atlas draws the flap text `700 8.8cqw` on the 379 px plate (33.352 px)
/// against a 15 px host, 2.2235 times the body.
pub(crate) const PROJECT_SCALE: f32 = 2.2235;

/// The room the text column takes from the plate's leading edge: the Atlas
/// `.t8 .main { left: 4% }` rule on the 379 px plate.
const LEAD_SHARE: f32 = 0.04;
pub(crate) const TEXT_LEAD: f32 = PLATE_WIDTH * LEAD_SHARE;

/// The room the expanded plate keeps clear at its trailing edge: the sheet's
/// 248th unit — the left edge of the widest housing — to the canvas's right
/// edge, at the plate's own vertical-and-horizontal scale (PRD §34: "reserve
/// space for the arrow and six small indicator lamps beyond the label").
pub(crate) const TEXT_TRAIL: f32 = (CANVAS_WIDTH - ART_LEFT) * PLATE_WIDTH / CANVAS_WIDTH;

/// The padding the expanded plate keeps above and below its two lines: the
/// anchor's own 12 px, so a plate grown for larger text never clips its words
/// (AX-02).
pub(crate) const V_PAD: f32 = 12.;

/// The plate's 1 px border, which insets the art canvas.
pub(crate) const BORDER: f32 = 1.;

/// Departures' expanded plate: 379 × 92, 8 px corners, an 8 px line gap and no
/// mark beside the text, because the board is the plate's own canvas (PRD
/// §34). The width is fixed, so the narrowest and widest plates are one.
pub(crate) const EXPANDED: Metrics = Metrics {
    corners_bottom_right: 8.,
    corners_left: 8.,
    corners_right: 8.,
    gap: 8.,
    height: 92.,
    inset: TEXT_LEAD,
    mark: 0.,
    mark_gap: 0.,
    narrowest: 379.,
    width: 379.,
    widest: 379.,
};

/// Departures' folded tab: 32 px tall, the app's 6 px control radius, with the
/// sheet's 26 px departure box — the arrow in its housing and the split line —
/// leading the initials, host, ordinal and code (PRD §34).
pub(crate) const TAB: Metrics = Metrics {
    corners_bottom_right: 6.,
    corners_left: 6.,
    corners_right: 6.,
    gap: 7.,
    height: 32.,
    inset: 8.,
    mark: 26.,
    mark_gap: 7.,
    narrowest: 112.,
    width: 148.,
    widest: 240.,
};

/// The sheet's canvas, which `device()` draws in for every treatment (PRD
/// §34): 380 × 108, stretched over the 379 × 92 plate.
pub(crate) const CANVAS_WIDTH: f32 = 380.;
pub(crate) const CANVAS_HEIGHT: f32 = 108.;
/// The plate the sheet canvas lands on (PRD §34).
pub(crate) const PLATE_WIDTH: f32 = 379.;
pub(crate) const PLATE_HEIGHT: f32 = 92.;

/// The arrow's housing in the sheet's canvas: radius 17 about (265, 78) in the
/// expanded plate (Atlas `device()` block).
pub(crate) const HOUSING_CENTRE: (f32, f32) = (265., 78.);
pub(crate) const HOUSING_RADIUS: f32 = 17.;
/// Where the widest housing starts across the sheet, which the text column
/// stops before: 265 − 17.
pub(crate) const ART_LEFT: f32 = HOUSING_CENTRE.0 - HOUSING_RADIUS;

/// The arrow's box: 9 units either side of the housing's centre in the sheet
/// and 8 in the tab's 26 px box, so the glyph sits centred in its housing (PRD
/// §34).
pub(crate) const ARROW_REACH: f32 = 9.;
pub(crate) const TAB_ARROW_REACH: f32 = 8.;
/// The stroke weight of the arrow: 26 px type's own weight in the sheet and
/// 2.2 units in the tab (Atlas `700 26px` and `700 24px` UI).
pub(crate) const ARROW_STROKE: f32 = 2.6;
pub(crate) const TAB_ARROW_STROKE: f32 = 2.2;
/// The rail thickness of the two-rail housing, in both boxes (Atlas
/// `rect(..., 2r, 3)`).
pub(crate) const RAIL_THICKNESS: f32 = 3.;

/// The folded tab's 26 px departure box, the 12-unit housing about its centre
/// (Atlas mini block: `x = 13, y = 13, r = 12`).
pub(crate) const TAB_BOX: f32 = 26.;
pub(crate) const TAB_CENTRE: (f32, f32) = (13., 13.);
pub(crate) const TAB_RADIUS: f32 = 12.;

/// The bare flap's tile in the folded tab: 24 × 24 at (1, 1) in white at 19%
/// alpha (Atlas `rect(1, 1, 24, 24, '#ffffff30')`).
pub(crate) const TAB_FLAP: (f32, f32, f32, f32) = (1., 1., 24., 24.);
pub(crate) const TAB_FLAP_ALPHA: u32 = 0x30;

/// The folded tab's single split line: the 1-unit band the Atlas draws across
/// the whole box at y 12 in the plate's ground (Atlas `rect(0, 12, 26, 1, bg)`).
pub(crate) const TAB_SPLIT: (f32, f32) = (12., 13.);

/// The six lamps: 8 × 4 at y 79 from x 284 on a 12-unit pitch, advancing at two
/// steps a second (Atlas `device()` block; PRD §34: "six small indicator
/// lamps", "advance the six lamps at two steps per second").
pub(crate) const LAMPS: usize = 6;
pub(crate) const LAMP_START: f32 = 284.;
pub(crate) const LAMP_PITCH: f32 = 12.;
pub(crate) const LAMP_Y: f32 = 79.;
pub(crate) const LAMP_WIDTH: f32 = 8.;
pub(crate) const LAMP_HEIGHT: f32 = 4.;
pub(crate) const LAMP_STEPS_PER_SECOND: f64 = 2.;
/// The alpha byte of an unlit lamp, out of 255: the Atlas `b + '55'`.
pub(crate) const LAMP_ALPHA: u32 = 0x55;
/// The alpha byte of the lit lamp.
pub(crate) const LIT_ALPHA: u32 = 0xff;

/// The flap cells: 7.5% of the 379 px plate wide — 28.425 px — on a 2 px pitch
/// with 3 px corners and the Atlas `8.8cqw/1.12` line with 2 px above and below
/// (Atlas `.flap` rules).
const CELL_SHARE: f32 = 0.075;
pub(crate) const CELL_WIDTH: f32 = PLATE_WIDTH * CELL_SHARE;
pub(crate) const CELL_GAP: f32 = 2.;
pub(crate) const CELL_RADIUS: f32 = 3.;
pub(crate) const CELL_LINE: f32 = 1.12;
pub(crate) const CELL_PAD: f32 = 2.;

/// The widest advance a cell holds, as a share of the glyph's size: a capital
/// as wide as 80% of its size fills the cell at [`CELL_TEXT_MAX`], so a grown
/// project never crosses into the next flap (AX-02).
const CELL_GLYPH_SHARE: f32 = 0.8;
/// The largest size a flap's glyph is drawn at: [`CELL_WIDTH`] over
/// [`CELL_GLYPH_SHARE`], 35.53 px, which is where 200% text stops growing the
/// cells (AX-02).
pub(crate) const CELL_TEXT_MAX: f32 = CELL_WIDTH / CELL_GLYPH_SHARE;

/// The flap's three inks over the plate's ground: the upper half lightened 13%
/// toward white, the band between the halves darkened 60% toward black, and the
/// lower half lightened 7% (Atlas `.flap span` gradient).
pub(crate) const CELL_TOP_ALPHA: u32 = 0x21;
pub(crate) const CELL_SPLIT_ALPHA: u32 = 0x99;
pub(crate) const CELL_BOTTOM_ALPHA: u32 = 0x12;
/// Where the two halves meet across a cell: the gradient's 48% and 52% stops.
pub(crate) const CELL_SPLIT_TOP: f32 = 0.48;
pub(crate) const CELL_SPLIT_BOTTOM: f32 = 0.52;

/// How far the soft ink mixes the dye toward white: the Atlas `p.b`, which the
/// metal and the lamps take (PRD §34).
pub(crate) const SOFT_SHARE: f32 = 0.52;

/// `F`'s five directions, in the sheet's order (Atlas `['↑','↘','↖','→','↓']`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Direction {
    /// `F` = 0: the arrow up the board.
    North,
    /// `F` = 1: the arrow down and to the right.
    SouthEast,
    /// `F` = 2: the arrow up and to the left.
    NorthWest,
    /// `F` = 3: the arrow to the right.
    East,
    /// `F` = 4: the arrow down the board.
    South,
}

/// The form index `F` draws: zero outside the sheet's five directions.
pub(crate) fn clamped_form(form: u8) -> u8 {
    if form < 5 { form } else { 0 }
}

/// The cut index `C` draws: zero outside the sheet's four housings.
pub(crate) fn clamped_cut(cut: u8) -> u8 {
    if cut < 4 { cut } else { 0 }
}

/// The direction `F` draws (PRD §34: "F chooses north, southeast, northwest,
/// east or south").
pub(crate) fn direction(form: u8) -> Direction {
    match clamped_form(form) {
        1 => Direction::SouthEast,
        2 => Direction::NorthWest,
        3 => Direction::East,
        4 => Direction::South,
        _ => Direction::North,
    }
}

/// One arrow's strokes in the unit box [-1, 1]² with y down: the shaft first,
/// then the two arrowhead strokes. North and south carry chevron heads, east a
/// chevron and the diagonal arrows a square corner at the tip, as the sheet's
/// `↑ ↘ ↖ → ↓` set draws them (PRD §34).
pub(crate) fn strokes(direction: Direction) -> [[(f32, f32); 2]; 3] {
    const CHEVRON: f32 = 0.4;
    const HEAD: f32 = 0.55;
    const CORNER: f32 = 0.35;
    match direction {
        Direction::North => [
            [(0., 1.), (0., -1.)],
            [(-HEAD, -CHEVRON), (0., -1.)],
            [(HEAD, -CHEVRON), (0., -1.)],
        ],
        Direction::South => [
            [(0., -1.), (0., 1.)],
            [(-HEAD, CHEVRON), (0., 1.)],
            [(HEAD, CHEVRON), (0., 1.)],
        ],
        Direction::East => [
            [(-1., 0.), (1., 0.)],
            [(CORNER, -HEAD), (1., 0.)],
            [(CORNER, HEAD), (1., 0.)],
        ],
        Direction::SouthEast => [
            [(-1., -1.), (1., 1.)],
            [(1., CORNER), (1., 1.)],
            [(CORNER, 1.), (1., 1.)],
        ],
        Direction::NorthWest => [
            [(1., 1.), (-1., -1.)],
            [(-1., -CORNER), (-1., -1.)],
            [(-CORNER, -1.), (-1., -1.)],
        ],
    }
}

/// The arrow's strokes in the box's own units: [`strokes`] scaled by `reach`
/// about `centre`, y down.
pub(crate) fn placed_strokes(
    direction: Direction,
    centre: (f32, f32),
    reach: f32,
) -> [[(f32, f32); 2]; 3] {
    let mut out = strokes(direction);
    for stroke in &mut out {
        for point in stroke.iter_mut() {
            *point = (centre.0 + point.0 * reach, centre.1 + point.1 * reach);
        }
    }
    out
}

/// How much of `stroke` — in the box's own units — lies outside the horizontal
/// band `band`, as a length in those units: the part above the band's top edge
/// plus the part below its bottom edge. A folded tab's arrowhead strokes must
/// each keep a clear length so the split never hides the head, which is the
/// check PRD §34 asks of the east arrow above all; `tests/departures.rs` makes
/// it.
#[cfg(test)]
pub(crate) fn outside_band(stroke: [(f32, f32); 2], band: (f32, f32)) -> f32 {
    let (ax, ay) = stroke[0];
    let (bx, by) = stroke[1];
    let length = ((bx - ax).powi(2) + (by - ay).powi(2)).sqrt();
    if length <= 0. {
        return 0.;
    }
    let rise = by - ay;
    if rise.abs() <= f32::EPSILON {
        // A level stroke lies wholly in the band or wholly out of it.
        return if (band.0..=band.1).contains(&ay) {
            0.
        } else {
            length
        };
    }
    let enter = ((band.0 - ay) / rise).clamp(0., 1.);
    let leave = ((band.1 - ay) / rise).clamp(0., 1.);
    let (low, high) = if enter <= leave {
        (enter, leave)
    } else {
        (leave, enter)
    };
    length * (1. - (high - low))
}

/// One shape of the arrow's housing, in the box's own units (PRD §34).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Shape {
    /// A filled disc about `centre` with `radius`.
    Disc { centre: (f32, f32), radius: f32 },
    /// A filled rectangle from its upper-left corner: `x`, `y`, `width`,
    /// `height`.
    Rect {
        x: f32,
        y: f32,
        width: f32,
        height: f32,
    },
}

/// The housing `C` draws around the arrow: the bare flap draws none, the round
/// housing a disc, the square housing a square and the top and bottom rails two
/// 3-unit bars at the box's edges (Atlas `device()` block: disc, `rect(x-r,
/// y-r, 2r, 2r)`, `rect(x-r, y-r, 2r, 3)` and `rect(x-r, y+r-3, 2r, 3)`).
pub(crate) fn housing(cut: u8, centre: (f32, f32), radius: f32) -> Vec<Shape> {
    let (x, y) = centre;
    let side = 2. * radius;
    match clamped_cut(cut) {
        0 => Vec::new(),
        1 => vec![Shape::Disc { centre, radius }],
        2 => vec![Shape::Rect {
            x: x - radius,
            y: y - radius,
            width: side,
            height: side,
        }],
        _ => vec![
            Shape::Rect {
                x: x - radius,
                y: y - radius,
                width: side,
                height: RAIL_THICKNESS,
            },
            Shape::Rect {
                x: x - radius,
                y: y + radius - RAIL_THICKNESS,
                width: side,
                height: RAIL_THICKNESS,
            },
        ],
    }
}

/// Whether the arrow reverses to the plate's ground over `C`'s housing: a
/// filled round or square housing takes the ground ink, the bare flap and the
/// rails the soft ink (PRD §34: "reverse arrow ink over filled housings").
pub(crate) fn reversed(cut: u8) -> bool {
    matches!(clamped_cut(cut), 1 | 2)
}

/// The ink the housing, the arrow over a bare flap or the rails, and the lit
/// lamp take: the dye mixed 52% toward white, the Atlas `p.b` (PRD §34: "tint
/// the metal and lamps separately from text"). It is built from the reading's
/// contrasted dye, so the metal clears the graphic floor over the dark plate in
/// every theme and colour mode.
pub(crate) fn soft(reading: Reading) -> u32 {
    palette::blend(reading.mark, 0xffffff, SOFT_SHARE)
}

/// The flap's upper half over `ground`: the ground lightened 13% toward white
/// (Atlas `.flap span` gradient stop `#ffffff21`).
pub(crate) fn cell_top(ground: u32) -> u32 {
    palette::blend(ground, 0xffffff, CELL_TOP_ALPHA as f32 / 255.)
}

/// The flap's lower half over `ground` (Atlas stop `#ffffff12`).
pub(crate) fn cell_bottom(ground: u32) -> u32 {
    palette::blend(ground, 0xffffff, CELL_BOTTOM_ALPHA as f32 / 255.)
}

/// The split between the flap's halves over `ground`: the ground darkened 60%
/// toward black (Atlas stop `#0009`).
pub(crate) fn cell_split(ground: u32) -> u32 {
    palette::blend(ground, 0x000000, CELL_SPLIT_ALPHA as f32 / 255.)
}

/// The ink the flap glyphs take: the reading's text measured against the flap
/// bands it is drawn on, so the 13% lightening of a flap's upper half never
/// takes the project below AX-02's text floor — the glyphs are text, which
/// PRD §34 tints only the metal and the lamps apart from. A text that already
/// clears the bands comes back unchanged.
pub(crate) fn flap_ink(reading: Reading) -> u32 {
    ink_on_chrome(
        reading.text,
        [
            cell_top(reading.ground),
            cell_bottom(reading.ground),
            reading.ground,
        ],
        palette::TEXT_CONTRAST,
    )
}

/// The characters the project is set in: the fitted headline uppercased, one
/// character per fixed cell (Atlas `Array.from(name.toUpperCase(), ...)`; PRD
/// §34: "fixed uppercase cells").
pub(crate) fn cells(project: &str) -> Vec<char> {
    project.chars().flat_map(char::to_uppercase).collect()
}

/// The width `project` takes in its fixed cells, gaps included: what the
/// measure step fits the project line to (PRD §34).
pub(crate) fn project_width(project: &str) -> f32 {
    let count = cells(project).len();
    if count == 0 {
        return 0.;
    }
    count as f32 * CELL_WIDTH + (count - 1) as f32 * CELL_GAP
}

/// The size a flap's glyph is drawn at: [`PROJECT_SCALE`] the body, capped at
/// [`CELL_TEXT_MAX`] so the glyph stays inside its fixed cell when the body
/// doubles (AX-02).
pub(crate) fn cell_text_size(text_size: f32) -> f32 {
    (text_size * PROJECT_SCALE).min(CELL_TEXT_MAX)
}

/// A flap cell's height at `size`: the Atlas `8.8cqw/1.12` line with
/// [`CELL_PAD`] above and below.
pub(crate) fn cell_height(size: f32) -> f32 {
    size * CELL_LINE + 2. * CELL_PAD
}

/// The lamp `index` at `(x, y, width, height)` in the sheet's canvas.
pub(crate) fn lamp_rect(index: usize) -> (f32, f32, f32, f32) {
    (
        LAMP_START + index as f32 * LAMP_PITCH,
        LAMP_Y,
        LAMP_WIDTH,
        LAMP_HEIGHT,
    )
}

/// Which of the six lamps is lit `elapsed` seconds after the plate was first
/// drawn: the Atlas advances it two steps a second, `floor(2t) mod 6` (PRD
/// §34: "advance the six lamps at two steps per second"). The direction is not
/// a function of the clock.
pub(crate) fn lit_at(elapsed: f64) -> usize {
    (elapsed * LAMP_STEPS_PER_SECOND)
        .floor()
        .rem_euclid(LAMPS as f64) as usize
}

/// When this process first drew a Departures plate: one clock across every
/// window and every repaint.
fn epoch() -> Instant {
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    *EPOCH.get_or_init(crate::motion::now)
}

/// Which lamp is lit now: the first where the plate may not animate (ID-05,
/// MT-02), and the Atlas's two steps a second otherwise.
pub(crate) fn lit(animates: bool) -> usize {
    if !animates {
        return 0;
    }
    let elapsed = crate::motion::now()
        .saturating_duration_since(epoch())
        .as_secs_f64();
    lit_at(elapsed)
}

/// Where one plate's sheet stands, in the plate's own pixels: the sheet origin
/// and one sheet unit across and down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Frame {
    /// The sheet origin across the plate.
    pub(crate) x: f32,
    /// The sheet origin down the plate.
    pub(crate) y: f32,
    /// One sheet unit across, in logical pixels.
    pub(crate) ux: f32,
    /// One sheet unit down, in logical pixels.
    pub(crate) uy: f32,
}

impl Frame {
    /// The expanded plate's frame: the sheet's 380 × 108 canvas stretched over
    /// the 379 × 92 plate. A plate grown for larger text keeps the sheet's
    /// scale and anchors the art to its lower edge, where the arrow and its
    /// lamps sit in the sheet (PRD §34).
    pub(crate) fn expanded(area: Rect) -> Self {
        let ux = area.width() / CANVAS_WIDTH;
        let uy = (area.width() / PLATE_WIDTH) * PLATE_HEIGHT / CANVAS_HEIGHT;
        let height = (area.width() / PLATE_WIDTH) * PLATE_HEIGHT;
        Self {
            x: area.left,
            y: area.bottom - height,
            ux,
            uy,
        }
    }

    /// The folded tab's frame: the sheet's 26 × 26 mini canvas in the tab's
    /// 26 px box (PRD §34).
    pub(crate) fn tab(metrics: Metrics) -> Self {
        let unit = metrics.mark / TAB_BOX;
        Self {
            x: 0.,
            y: 0.,
            ux: unit,
            uy: unit,
        }
    }

    /// This frame as the canvas at `(ox, oy)` draws it.
    pub(crate) fn at(self, ox: f32, oy: f32) -> Self {
        Self {
            x: self.x + ox,
            y: self.y + oy,
            ..self
        }
    }

    /// A point of the sheet's canvas in the window's pixels.
    pub(crate) fn point(&self, x: f32, y: f32) -> (f32, f32) {
        (self.x + x * self.ux, self.y + y * self.uy)
    }
}

/// The art canvas in the expanded plate: the whole plate inside its 1 px border
/// (PRD §34).
pub(crate) fn art_box(rect: Rect) -> Rect {
    Rect::new(
        rect.left + BORDER,
        rect.top + BORDER,
        rect.width() - 2. * BORDER,
        rect.height() - 2. * BORDER,
    )
}

/// The art box in the folded tab: the sheet's 26 px departure box at the tab's
/// leading inset, on the physical left in every locale (PRD §34).
pub(crate) fn tab_box(rect: Rect, metrics: Metrics) -> Rect {
    Rect::new(
        rect.left + metrics.inset,
        rect.top + (rect.height() - metrics.mark) / 2.,
        metrics.mark,
        metrics.mark,
    )
}
