// ABOUTME: Punchcard's art (PRD §32): the 380 × 104 warm-stock card, its ruled title area, host code and 45 × 3 hole matrix.
// ABOUTME: Data and plain geometry: the punch table, the D fill, the read head and the painted body, without a window decision.

//! Treatment 07, Punchcard (PRD §32): a 380 × 104 px warm-stock card whose
//! upper-left corner is clipped 12 px (the Atlas `.t6` clip-path), a ruled
//! title area (a 1-unit rule at sheet y 71 and a seam at x 259), the host's
//! three-letter code in the dye at the right of that area, and a 45 × 3 matrix
//! of 4 × 6 holes on an 8 × 9 pitch below, with ticks every fifth column.
//!
//! The session hash picks the word and the rest of the card: `E` indexes the
//! punch table on PRD page 13, a 12-bit word read row-major with its most
//! significant bit at the upper left, whose set bits punch the first four
//! columns; the remaining 41 columns take 123 samples from `D` in column-major
//! order (the Atlas's Park-Miller generator, `n = n × 16807 mod 2^31 − 1`) and
//! punch when a sample exceeds 0.72. `F` and `C` only choose `E = F + 5C`.
//!
//! The folded tab keeps just those first four columns and three rows and draws
//! the same word as 4 × 6 holes on a 6 × 8 pitch in its 26 px art box.
//!
//! The read head is a 6 × 32 translucent dye bar that sweeps the matrix in 44
//! steps over five seconds (`floor(44 · (t/5 mod 1))`, the Atlas `device()`
//! block); a plate that may not animate stands at phase zero over the first
//! column. The word is immutable: the head is an overlay and never flips a
//! hole, and it is narrower than the column pitch.
//!
//! The plate is always warm stock in Full: `#f3e9cc` with 16% of the session's
//! dye mixed in (the Atlas `newInk`), and in Mono and Tinted the shared model's
//! mapped dye mixed 86% to white, so Mono stays neutral and Tinted stays one
//! ramp. [`paint::wash`](super::paint::wash) takes that stock before AX-02's
//! contrast pass, and the plate stands on
//! [`Field::Pale`](super::palette::Field::Pale) in both themes, as the Atlas
//! keeps this treatment light in dark mode. The holes, rules and ticks take
//! the dark ink `mix(dye, black, .84)`, the Atlas's `fg`; the reader, host code
//! and mark take the session dye.
//!
//! Nothing here reads a clock, a title or a palette to decide a form: every
//! constant is PRD §32's or the Atlas's, and the pure functions that read them
//! are pinned by `tests/punchcard.rs` without a window.

use std::sync::OnceLock;
use std::time::Instant;

use gpui::{
    AnyElement, Bounds, FontWeight, PathBuilder, Pixels, Window, canvas, div, fill, point,
    prelude::*, px, rgb, rgba, size,
};
use spaceport_settings::ColorMode;
use spaceport_widgets::fonts::StyledFont;

use super::display::{Density, Display, Metrics, Style};
use super::measure::{Placement, Rect};
use super::paint::Ink;
use super::palette::{self, Reading, Wash};

/// The treatment ID Punchcard draws (PRD §32).
pub(crate) const TREATMENT: u8 = 7;

/// The size the project line is shaped at, against the body's `text_size`:
/// 7.6% of the 380 px card (28.88 px) against its 14 px host, 2.0629 times the
/// body (Atlas `.t6 .project` and `.t6 .host`).
pub(crate) const PROJECT_SCALE: f32 = 2.0629;

/// The size the host code is drawn at, against the body's `text_size`: the
/// Atlas draws `700 30px Ticket` against a 14 px host, 2.1429 times the body.
pub(crate) const HOST_CODE_SCALE: f32 = 2.1429;

/// Where the text column starts from the card's leading edge: 5% of the
/// 380 px card, the Atlas `.more:not(.mini) .main { left: 5% }` rule.
pub(crate) const TEXT_LEAD: f32 = 19.;

/// The room the title area keeps clear of the host code at its trailing edge:
/// the 121 sheet units right of the seam at x 259 (PRD §32: "a ruled title
/// area, host code").
pub(crate) const TEXT_TRAIL: f32 = CANVAS_WIDTH - RULE_X;

/// The padding the expanded plate keeps above and below its two lines: the
/// card's inset is its text lead, so its vertical padding is the anchor's own
/// 12 px and a plate grows before its text reaches its edge (AX-02).
pub(crate) const V_PAD: f32 = 12.;

/// The plate's 1 px edge, which the card's own outline is stroked at.
pub(crate) const BORDER: f32 = 1.;

/// Punchcard's expanded card: 380 × 104, square corners with a 12 px cut at
/// the upper-left corner (drawn from [`plate_outline`]), a 5 px line gap and no
/// mark beside the text, because the card is the plate's own canvas (PRD §32).
/// The width is fixed, so the narrowest and widest plates are one.
pub(crate) const EXPANDED: Metrics = Metrics {
    corners_bottom_right: 0.,
    corners_left: 0.,
    corners_right: 0.,
    gap: 5.,
    height: 104.,
    inset: TEXT_LEAD,
    mark: 0.,
    mark_gap: 0.,
    narrowest: 380.,
    width: 380.,
    widest: 380.,
};

/// Punchcard's folded tab: 32 px tall, the app's 6 px control radius, with the
/// 26 px hole patch leading the initials, host, ordinal and code (PRD §32: the
/// first four columns and three rows).
pub(crate) const TAB: Metrics = Metrics {
    corners_bottom_right: 6.,
    corners_left: 6.,
    corners_right: 6.,
    gap: 4.,
    height: 32.,
    inset: 8.,
    mark: 26.,
    mark_gap: 8.,
    narrowest: 112.,
    width: 148.,
    widest: 240.,
};

/// The sheet's canvas size, which `device()` draws in for every treatment
/// (PRD §32): 380 × 108, stretched over the 380 × 104 card.
pub(crate) const CANVAS_WIDTH: f32 = 380.;
pub(crate) const CANVAS_HEIGHT: f32 = 108.;

/// The card the sheet canvas lands on: 380 × 104 (PRD §32).
pub(crate) const PLATE_WIDTH: f32 = 380.;
pub(crate) const PLATE_HEIGHT: f32 = 104.;

/// The cut corner at the card's physical upper left, in card pixels: the Atlas
/// `.t6` `clip-path` from `(0, 12)` to `(12, 0)`.
pub(crate) const CORNER_CUT: f32 = 12.;

/// The horizontal rule under the title area and the vertical seam before the
/// host code, in sheet units (PRD §32; the Atlas `device()` block).
pub(crate) const RULE_Y: f32 = 71.;
pub(crate) const RULE_X: f32 = 259.;

/// The host code's centre across the sheet: 309, between the seam and the
/// toggle's 22 px lane at the card's right edge (Atlas `type(..., 309, 48)`).
pub(crate) const CODE_CENTER_X: f32 = 309.;

/// The matrix: 45 columns of three rows (PRD §32).
pub(crate) const COLUMNS: usize = 45;
pub(crate) const ROWS: usize = 3;

/// The first four columns carry the 12-bit word (PRD §32).
pub(crate) const WORD_COLUMNS: usize = 4;
/// How many bits one punch word carries.
pub(crate) const WORD_BITS: usize = 12;

/// One hole in sheet units: 4 × 6 on an 8 × 9 pitch, starting at (10, 77).
pub(crate) const HOLE_X: f32 = 10.;
pub(crate) const HOLE_Y: f32 = 77.;
pub(crate) const HOLE_PITCH_X: f32 = 8.;
pub(crate) const HOLE_PITCH_Y: f32 = 9.;
pub(crate) const HOLE_WIDTH: f32 = 4.;
pub(crate) const HOLE_HEIGHT: f32 = 6.;

/// The ticks above the rule: a 1 × 4 mark every fifth column at y 67, aligned
/// with the column's hole (PRD §32; Atlas `device()` block).
pub(crate) const TICK_Y: f32 = 67.;
pub(crate) const TICK_WIDTH: f32 = 1.;
pub(crate) const TICK_HEIGHT: f32 = 4.;
pub(crate) const TICK_EVERY: usize = 5;

/// The read head: 6 × 32 at y 74, starting at x 9 and stepping 8 across the
/// matrix in 44 positions over [`SWEEP_SECONDS`] (Atlas `device()` block).
pub(crate) const READER_LEFT: f32 = 9.;
pub(crate) const READER_Y: f32 = 74.;
pub(crate) const READER_WIDTH: f32 = 6.;
pub(crate) const READER_HEIGHT: f32 = 32.;
pub(crate) const HEAD_STEPS: usize = 44;
pub(crate) const SWEEP_SECONDS: f64 = 5.;

/// The folded tab's hole patch: 4 × 6 holes on a 6 × 8 pitch starting at
/// (1, 1) inside the sheet's 26 × 26 mini canvas (PRD §32; Atlas mini block).
pub(crate) const FOLDED_BOX: f32 = 26.;
pub(crate) const FOLDED_X: f32 = 1.;
pub(crate) const FOLDED_Y: f32 = 1.;
pub(crate) const FOLDED_PITCH_X: f32 = 6.;
pub(crate) const FOLDED_PITCH_Y: f32 = 8.;
pub(crate) const FOLDED_HOLE_WIDTH: f32 = 4.;
pub(crate) const FOLDED_HOLE_HEIGHT: f32 = 6.;

/// The 20 words of the punch table on PRD page 13 (row `E`, hexadecimal, most
/// significant bit at the upper left).
pub(crate) const PUNCHES: [u16; 20] = [
    0xEEE, 0x299, 0x842, 0x6F6, 0xC63, 0x888, 0x3C3, 0x99F, 0x666, 0xAB5, 0x4E4, 0xFF0, 0x939,
    0x50A, 0x7E1, 0x0FF, 0xF0F, 0xA69, 0x15F, 0xD27,
];

/// A `D` sample above this share punches the hole (PRD §32).
pub(crate) const PUNCH_THRESHOLD: f64 = 0.72;

/// The Park-Miller generator's multiplier and modulus, the H-01 constants the
/// Atlas `seed()` uses for the remaining columns (PRD §32).
const GENERATOR_MULTIPLIER: u64 = 16_807;
const GENERATOR_MODULUS: u64 = 2_147_483_647;
const GENERATOR_SPAN: f64 = 2_147_483_646.;

/// The warm stock mixed 16% with the dye in Full colour (Atlas `newInk`: base
/// `#f3e9cc` for this treatment).
pub(crate) const WARM_STOCK: u32 = 0xF3E9CC;
/// The dye's share into the warm stock in Full colour.
pub(crate) const STOCK_SHARE: f32 = 0.16;
/// How much white the mapped dye mixes toward in Mono and Tinted.
pub(crate) const MODE_STOCK_SHARE: f32 = 0.86;
/// How far the dark ink mixes the dye toward black: the Atlas `fg`.
pub(crate) const DEEP_SHARE: f32 = 0.84;

/// Alpha bytes of the card's inks, out of 255 (Atlas `device()` block): the
/// horizontal rule `fg+'99'`, the vertical seam `fg+'55'`, an unpunched hole in
/// the matrix `fg+'24'`, an unpunched hole in the tab `fg+'20'`, and the read
/// head `a+'9f'`.
pub(crate) const HORIZONTAL_ALPHA: u32 = 0x99;
pub(crate) const VERTICAL_ALPHA: u32 = 0x55;
pub(crate) const GHOST_ALPHA: u32 = 0x24;
pub(crate) const FOLDED_GHOST_ALPHA: u32 = 0x20;
pub(crate) const HEAD_ALPHA: u32 = 0x9F;

/// One card's 45 × 3 holes, indexed by column then row.
pub(crate) type Cells = [[bool; ROWS]; COLUMNS];

/// The punch table index past the last row reads the first, as the other
/// treatments' tables do.
pub(crate) fn clamped_index(index: u8) -> u8 {
    if usize::from(index) < PUNCHES.len() {
        index
    } else {
        0
    }
}

/// The 12-bit word the punch table holds at `index` (PRD page 13).
pub(crate) fn punched_word(index: u8) -> u16 {
    PUNCHES[usize::from(clamped_index(index))]
}

/// Whether the bit at column `x`, row `y` of `word` is set: row-major, most
/// significant bit at the upper left (PRD §32).
pub(crate) fn punched(word: u16, x: usize, y: usize) -> bool {
    if x >= WORD_COLUMNS || y >= ROWS {
        return false;
    }
    let bit = WORD_BITS - 1 - (y * WORD_COLUMNS + x);
    (word >> bit) & 1 == 1
}

/// One Park-Miller sample from the running state, as the Atlas `seed()` draws
/// it: `n = n × 16807 mod 2^31 − 1`, `(n − 1) / (2^31 − 2)`.
fn sample(state: &mut u64) -> f64 {
    *state = (*state * GENERATOR_MULTIPLIER) % GENERATOR_MODULUS;
    (*state as f64 - 1.) / GENERATOR_SPAN
}

/// The full card's holes for `index` and `detail`: the first four columns from
/// the punch table, the remaining 41 from `D` in column-major order, punching
/// when a sample exceeds [`PUNCH_THRESHOLD`] (PRD §32).
pub(crate) fn matrix(index: u8, detail: u32) -> Cells {
    let word = punched_word(index);
    let mut state = u64::from(detail);
    let mut cells = [[false; ROWS]; COLUMNS];
    for (column, rows) in cells.iter_mut().enumerate() {
        for (row, cell) in rows.iter_mut().enumerate() {
            *cell = if column < WORD_COLUMNS {
                punched(word, column, row)
            } else {
                sample(&mut state) > PUNCH_THRESHOLD
            };
        }
    }
    cells
}

/// The folded tab's 4 × 3 holes: the full card's leading columns, which are
/// the punches of `index`'s word (PRD §32).
pub(crate) fn folded(index: u8) -> [[bool; ROWS]; WORD_COLUMNS] {
    let word = punched_word(index);
    let mut cells = [[false; ROWS]; WORD_COLUMNS];
    for (column, rows) in cells.iter_mut().enumerate() {
        for (row, cell) in rows.iter_mut().enumerate() {
            *cell = punched(word, column, row);
        }
    }
    cells
}

/// The fold's word reconstructed from a 4 × 3 patch, most significant bit at
/// the upper left: what the folded tab must agree with the full card's leading
/// holes on.
#[cfg(test)]
pub(crate) fn word_of(cells: &[[bool; ROWS]; WORD_COLUMNS]) -> u16 {
    let mut word = 0_u16;
    for (column, rows) in cells.iter().enumerate() {
        for (row, &set) in rows.iter().enumerate() {
            if set {
                let bit = WORD_BITS - 1 - (row * WORD_COLUMNS + column);
                word |= 1 << bit;
            }
        }
    }
    word
}

/// How many columns the read head has crossed at `phase`, 0 through 43.
pub(crate) fn head_step(phase: f32) -> usize {
    let turn = f64::from(phase.rem_euclid(1.));
    ((turn * HEAD_STEPS as f64).floor() as usize).min(HEAD_STEPS - 1)
}

/// The read head's left edge in sheet units at `phase` (Atlas `device()`).
pub(crate) fn head_x(phase: f32) -> f32 {
    READER_LEFT + head_step(phase) as f32 * HOLE_PITCH_X
}

/// The read head's phase `elapsed` seconds after the plate was first drawn:
/// one sweep every [`SWEEP_SECONDS`], reduced to [0, 1) in `f64` before the
/// cast so a window open for weeks never loses the head's place (PRD §32).
pub(crate) fn phase_at(elapsed: f64) -> f32 {
    (elapsed / SWEEP_SECONDS).rem_euclid(1.) as f32
}

/// When this process first drew a Punchcard plate: one clock across every
/// window and every repaint.
fn epoch() -> Instant {
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    *EPOCH.get_or_init(crate::motion::now)
}

/// The read head's phase now: frozen at zero where the plate may not animate
/// (ID-05, MT-02), advancing one sweep every five seconds otherwise.
pub(crate) fn phase(animates: bool) -> f32 {
    if !animates {
        return 0.;
    }
    let elapsed = crate::motion::now()
        .saturating_duration_since(epoch())
        .as_secs_f64();
    phase_at(elapsed)
}

/// One sheet unit down a `width`-wide card: the 380 × 108 canvas stretches to
/// the 380 × 104 card, so `uy` is 104/108 at the sheet's own width.
pub(crate) fn unit_y(width: f32) -> f32 {
    (width / PLATE_WIDTH) * PLATE_HEIGHT / CANVAS_HEIGHT
}

/// The height of the matrix band below the rule on a `width`-wide card: the
/// 37 sheet units from the rule to the canvas bottom at the card's vertical
/// scale.
pub(crate) fn matrix_height(width: f32) -> f32 {
    (CANVAS_HEIGHT - RULE_Y) * unit_y(width)
}

/// The height the ruled title area keeps on a `width` × `height` card: the
/// card less the 37 sheet units below the rule at the sheet's own vertical
/// scale. A card grown for larger text grows the title area and keeps the
/// matrix at its own scale along the bottom.
pub(crate) fn title_height(width: f32, height: f32) -> f32 {
    height - matrix_height(width)
}

/// The rule's y in the window's pixels for `area`: the card's top plus
/// [`title_height`].
pub(crate) fn rule_y(area: Rect) -> f32 {
    area.top + title_height(area.width(), area.height())
}

/// The card's outline in its own pixels: the rectangle `width` × `height` with
/// the physical upper-left corner cut from `(0, 12)` to `(12, 0)` (Atlas `.t6`
/// clip-path).
pub(crate) fn plate_outline(width: f32, height: f32) -> Vec<(f32, f32)> {
    vec![
        (0., CORNER_CUT),
        (CORNER_CUT, 0.),
        (width, 0.),
        (width, height),
        (0., height),
    ]
}

/// Where one card's sheet stands, in the card's own pixels: the sheet origin
/// and one sheet unit across and down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Frame {
    /// The sheet origin across the card.
    pub(crate) x: f32,
    /// The sheet origin down the card.
    pub(crate) y: f32,
    /// One sheet unit across, in logical pixels.
    pub(crate) ux: f32,
    /// One sheet unit down, in logical pixels.
    pub(crate) uy: f32,
}

impl Frame {
    /// The expanded card's frame: the sheet's 380 × 108 canvas stretched over
    /// the 380 × 104 card, so across is the card's width and down is the 104 /
    /// 108 scale of the sheet (PRD §32).
    pub(crate) fn expanded(area: Rect) -> Self {
        let ux = area.width() / CANVAS_WIDTH;
        Self {
            x: area.left,
            y: area.top,
            ux,
            uy: ux * PLATE_HEIGHT / CANVAS_HEIGHT,
        }
    }

    /// The folded tab's frame: the sheet's 26 × 26 mini canvas in the tab's
    /// 26 px art box (PRD §32).
    pub(crate) fn tab(metrics: Metrics) -> Self {
        let unit = metrics.mark / FOLDED_BOX;
        Self {
            x: 0.,
            y: 0.,
            ux: unit,
            uy: unit,
        }
    }

    /// This frame as the canvas at `(ox, oy)` draws it: the card's pixels
    /// shifted into the window's own coordinates.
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

    /// A point of the sheet below the rule in the window's pixels: the rule
    /// sits at [`rule_y`] and the matrix keeps its own vertical scale beneath
    /// it, so a card grown for larger text moves the rule down rather than
    /// stretching the holes (PRD §32).
    pub(crate) fn below(&self, area: Rect, x: f32, y: f32) -> (f32, f32) {
        (self.x + x * self.ux, rule_y(area) + (y - RULE_Y) * self.uy)
    }
}

/// The card's art box in the expanded card: the whole card, which this
/// treatment draws itself with its cut corner (the badge's own border is not
/// drawn for it).
pub(crate) fn card_box(rect: Rect) -> Rect {
    rect
}

/// The art box in the folded tab: the sheet's 26 px box at the tab's leading
/// inset, on the physical left in every locale (PRD §32).
pub(crate) fn tab_box(rect: Rect, metrics: Metrics) -> Rect {
    Rect::new(
        rect.left + metrics.inset,
        rect.top + (rect.height() - metrics.mark) / 2.,
        metrics.mark,
        metrics.mark,
    )
}

/// The warm stock for a session's wash, before AX-02's contrast pass: in Full
/// colour the Atlas's `#f3e9cc` with 16% of the dye mixed in, and in Mono and
/// Tinted the shared model's mapped dye mixed 86% to white so Mono stays
/// neutral and Tinted stays on one ramp.
pub(crate) fn stock(wash: Wash, mode: ColorMode) -> Wash {
    let ground = match mode {
        ColorMode::Full => palette::blend(WARM_STOCK, wash.mark, STOCK_SHARE),
        ColorMode::Monochrome | ColorMode::Tinted => {
            palette::blend(wash.mark, 0xffffff, MODE_STOCK_SHARE)
        }
    };
    Wash {
        ground,
        stock: palette::blend(ground, 0xffffff, 0.5),
        ..wash
    }
}

/// The dark ink of the holes, rules and ticks: the dye mixed 84% toward black,
/// the Atlas's `fg`.
pub(crate) fn deep(reading: Reading) -> u32 {
    palette::blend(reading.mark, 0x000000, DEEP_SHARE)
}

/// `colour` as the `rrggbbaa` value [`rgba`] paints at `alpha` out of 255.
pub(crate) fn with_alpha(colour: u32, alpha: u32) -> u32 {
    (colour << 8) | (alpha & 0xff)
}

/// The host code the card prints at its right: the host's first three
/// characters, uppercased (Atlas `host.slice(0, 3).toUpperCase()`).
pub(crate) fn host_code(host: &str) -> String {
    host.chars().take(3).flat_map(char::to_uppercase).collect()
}

/// Everything one card's canvas paints of the session's art: the hole matrix
/// and the read head's sheet position. Absent where the workspace holds every
/// slot (H-06).
#[derive(Clone, Debug)]
struct Sketch {
    /// The card's holes; only the first four columns are read in the tab.
    cells: Cells,
    /// The read head's left edge in sheet units.
    head: f32,
}

/// The scene one card draws from `ink`, or `None` where the workspace holds
/// every slot (H-06).
fn sketch(display: &Display, ink: &Ink<'_>) -> Option<Sketch> {
    let inputs = display.commit.art.inputs?;
    match display.density {
        Density::Expanded => Some(Sketch {
            cells: matrix(inputs.index, inputs.detail),
            head: head_x(phase(ink.animates)),
        }),
        Density::Tab => {
            let folded = folded(inputs.index);
            let mut cells = [[false; ROWS]; COLUMNS];
            for (column, rows) in folded.into_iter().enumerate() {
                cells[column] = rows;
            }
            Some(Sketch {
                cells,
                head: READER_LEFT,
            })
        }
    }
}

/// The Punchcard body inside `paint::badge`'s plate: the card's own outline,
/// rules and ticks (or the tab's 26 px hole patch), the hole matrix, the read
/// head and the host code, with the words in the title area the lead leaves.
pub(crate) fn body(
    placement: &Placement,
    metrics: Metrics,
    reading: Reading,
    ink: &Ink<'_>,
    plate: Rect,
) -> AnyElement {
    let display = &placement.display;
    let scene = sketch(display, ink);
    let art = match display.density {
        Density::Expanded => expanded_art(placement, scene.as_ref(), reading, ink, plate),
        Density::Tab => tab_art(placement, metrics, scene.as_ref(), reading, plate),
    };
    div()
        .child(art)
        .child(words(placement, metrics, reading, ink, plate))
        .into_any_element()
}

/// The expanded card's layers: the card's own outline, rules and ticks, the
/// holes, the read head and the host code.
fn expanded_art(
    placement: &Placement,
    scene: Option<&Sketch>,
    reading: Reading,
    ink: &Ink<'_>,
    plate: Rect,
) -> AnyElement {
    let rect = placement.rect;
    let left = rect.left - plate.left;
    let top = rect.top - plate.top;
    let (width, height) = (rect.width(), rect.height());
    let mut layers: Vec<AnyElement> = Vec::with_capacity(4);
    layers.push(card_layer(left, top, width, height, reading));
    if let Some(scene) = scene {
        layers.push(holes_layer(left, top, width, height, scene, reading));
        layers.push(reader(placement, scene, reading, plate));
    }
    layers.push(code_element(placement, ink, reading, plate));
    div().children(layers).into_any_element()
}

/// The card itself: its cut-corner outline filled with the warm stock and
/// stroked once in its edge, the horizontal rule, the vertical seam and the
/// ticks every fifth column (PRD §32).
fn card_layer(left: f32, top: f32, width: f32, height: f32, reading: Reading) -> AnyElement {
    div()
        .debug_selector(|| "identity-punchcard-card".into())
        .absolute()
        .left(px(left))
        .top(px(top))
        .w(px(width))
        .h(px(height))
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| paint_card(bounds, window, reading),
            )
            .absolute()
            .size_full(),
        )
        .into_any_element()
}

/// The expanded matrix's holes, inside the card's bounds (PRD §32).
fn holes_layer(
    left: f32,
    top: f32,
    width: f32,
    height: f32,
    scene: &Sketch,
    reading: Reading,
) -> AnyElement {
    let cells = scene.cells;
    div()
        .debug_selector(|| "identity-punchcard".into())
        .absolute()
        .left(px(left))
        .top(px(top))
        .w(px(width))
        .h(px(height))
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| paint_holes(bounds, window, &cells, reading),
            )
            .absolute()
            .size_full(),
        )
        .into_any_element()
}

/// The folded tab's 26 px hole patch at the tab's leading inset: the first
/// four columns and three rows of the card (PRD §32).
fn tab_art(
    placement: &Placement,
    metrics: Metrics,
    scene: Option<&Sketch>,
    reading: Reading,
    plate: Rect,
) -> AnyElement {
    // The mask is the art box in the window's coordinates; the badge's 1 px
    // border shifts every child inward by that pixel, so the element subtracts
    // it to sit exactly on the box the measure step returned.
    let mask = Rect::new(
        placement.mask.left - plate.left - BORDER,
        placement.mask.top - plate.top - BORDER,
        placement.mask.width(),
        placement.mask.height(),
    );
    let box_ = div()
        .debug_selector(|| "identity-mark".into())
        .absolute()
        .left(px(mask.left))
        .top(px(mask.top))
        .w(px(mask.width()))
        .h(px(mask.height()))
        .overflow_hidden();
    let box_ = match scene {
        Some(scene) => {
            let cells = scene.cells;
            box_.child(
                div()
                    .debug_selector(|| "identity-punchcard".into())
                    .absolute()
                    .size_full()
                    .child(
                        canvas(
                            |_, _, _| (),
                            move |bounds, _, window, _| {
                                paint_folded(bounds, window, &cells, reading, metrics)
                            },
                        )
                        .absolute()
                        .size_full(),
                    ),
            )
        }
        None => box_,
    };
    box_.into_any_element()
}

/// The read head: a 6 × 32 translucent dye bar at the sheet's head position,
/// pinned to the card's own geometry (PRD §32).
fn reader(placement: &Placement, scene: &Sketch, reading: Reading, plate: Rect) -> AnyElement {
    let rect = placement.rect;
    let ux = rect.width() / CANVAS_WIDTH;
    let uy = unit_y(rect.width());
    let left = (rect.left - plate.left) + scene.head * ux;
    let top = (rect.top - plate.top)
        + title_height(rect.width(), rect.height())
        + (READER_Y - RULE_Y) * uy;
    div()
        .debug_selector(|| "identity-reader".into())
        .absolute()
        .left(px(left))
        .top(px(top))
        .w(px(READER_WIDTH * ux))
        .h(px(READER_HEIGHT * uy))
        .bg(rgba(with_alpha(reading.mark, HEAD_ALPHA)))
        .into_any_element()
}

/// The host code's font size at `text_size` on a `width`-wide card: the Atlas
/// 2.1429× body, capped so the app mono face's three-letter code stays inside
/// its fixed 100-unit cell when the text doubles (AX-02; the widest mono
/// advance is two-thirds of the size, so three letters take twice the size).
pub(crate) fn host_code_size(text_size: f32, width: f32) -> f32 {
    let cell = 2. * (CODE_CENTER_X - RULE_X) * (width / CANVAS_WIDTH);
    (text_size * HOST_CODE_SCALE).min(cell / 2.)
}

/// The host code at the right of the title area, centred at x 309 in the dye
/// (PRD §32: "Apply the dye to the reader and code").
fn code_element(placement: &Placement, ink: &Ink<'_>, reading: Reading, plate: Rect) -> AnyElement {
    let rect = placement.rect;
    let ux = rect.width() / CANVAS_WIDTH;
    let left = (rect.left - plate.left) + RULE_X * ux;
    let width = 2. * (CODE_CENTER_X - RULE_X) * ux;
    let code = host_code(&placement.display.commit.label.host);
    div()
        .debug_selector(|| "identity-host-code".into())
        .absolute()
        .left(px(left))
        .top(px(rect.top - plate.top))
        .w(px(width))
        .h(px(title_height(rect.width(), rect.height())))
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(host_code_size(ink.text_size, rect.width())))
        .text_font(ink.mono)
        .font_weight(FontWeight::BOLD)
        .text_color(rgb(reading.mark))
        .whitespace_nowrap()
        .child(crate::sidebar::label_text(&code))
        .into_any_element()
}

/// The expanded title area's words or the folded tab's line, in the column
/// the lead leaves.
fn words(
    placement: &Placement,
    metrics: Metrics,
    reading: Reading,
    ink: &Ink<'_>,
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
    let height = match display.density {
        Density::Expanded => title_height(rect.width(), rect.height()),
        Density::Tab => rect.height(),
    };
    div()
        .absolute()
        .left(px(rect.left - plate.left))
        .top(px(rect.top - plate.top))
        .w(px(rect.width()))
        .h(px(height))
        .flex()
        .items_center()
        .pl(px(lead))
        .pr(px(trail))
        .child(column)
        .into_any_element()
}

/// The expanded card's project line: the configured project face at
/// [`PROJECT_SCALE`] the body size, at the semibold weight the measure step
/// shapes it in, so the fitted room and the painted words agree (PRD §32).
fn project_line(project: &str, reading: Reading, ink: &Ink<'_>) -> AnyElement {
    div()
        .debug_selector(|| "identity-project".into())
        .flex_none()
        .text_size(px(Style::Punchcard.project_size(ink.text_size)))
        .text_font(ink.project)
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(reading.text))
        .whitespace_nowrap()
        .child(crate::sidebar::label_text(project))
        .into_any_element()
}

/// Fills `points` — already in the window's pixels — with `colour`.
fn fill_path(window: &mut Window, points: &[(f32, f32)], colour: u32) {
    if points.len() < 3 {
        return;
    }
    let mut builder = PathBuilder::fill();
    for (index, &(x, y)) in points.iter().enumerate() {
        let to = point(px(x), px(y));
        if index == 0 {
            builder.move_to(to);
        } else {
            builder.line_to(to);
        }
    }
    builder.close();
    if let Ok(path) = builder.build() {
        window.paint_path(path, rgb(colour));
    }
}

/// Strokes `points` — already in the window's pixels — in `colour`.
fn stroke_path(window: &mut Window, points: &[(f32, f32)], colour: u32, width: f32) {
    if points.len() < 2 {
        return;
    }
    let mut builder = PathBuilder::stroke(px(width));
    for (index, &(x, y)) in points.iter().enumerate() {
        let to = point(px(x), px(y));
        if index == 0 {
            builder.move_to(to);
        } else {
            builder.line_to(to);
        }
    }
    builder.close();
    if let Ok(path) = builder.build() {
        window.paint_path(path, rgb(colour));
    }
}

/// One solid rectangle at `(x, y)` in the window's pixels, `width` by `height`,
/// in `colour` (`rrggbbaa`).
fn quad(window: &mut Window, x: f32, y: f32, width: f32, height: f32, colour: u32) {
    if width <= 0. || height <= 0. {
        return;
    }
    window.paint_quad(fill(
        Bounds::new(point(px(x), px(y)), size(px(width), px(height))),
        rgba(colour),
    ));
}

/// Paints the expanded card: its cut-corner outline, the two rules and the
/// ticks every fifth column (PRD §32).
fn paint_card(bounds: Bounds<Pixels>, window: &mut Window, reading: Reading) {
    let (ox, oy) = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
    let (width, height) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
    let area = Rect::new(ox, oy, width, height);
    let frame = Frame::expanded(area);
    let outline: Vec<(f32, f32)> = plate_outline(width, height)
        .into_iter()
        .map(|(x, y)| (ox + x, oy + y))
        .collect();
    fill_path(window, &outline, reading.ground);
    stroke_path(window, &outline, reading.edge, BORDER);
    let deep = deep(reading);
    let rule = rule_y(area);
    quad(
        window,
        ox,
        rule,
        width,
        frame.uy,
        with_alpha(deep, HORIZONTAL_ALPHA),
    );
    let seam = ox + RULE_X * frame.ux;
    quad(
        window,
        seam,
        oy,
        frame.ux,
        title_height(width, height),
        with_alpha(deep, VERTICAL_ALPHA),
    );
    let tick_y = rule + (TICK_Y - RULE_Y) * frame.uy;
    for column in (0..COLUMNS).step_by(TICK_EVERY) {
        let x = ox + (HOLE_X + column as f32 * HOLE_PITCH_X) * frame.ux;
        quad(
            window,
            x,
            tick_y,
            TICK_WIDTH * frame.ux,
            TICK_HEIGHT * frame.uy,
            with_alpha(deep, 0xff),
        );
    }
}

/// Paints the expanded matrix's 45 × 3 holes: the punched holes in the dark
/// ink and the unpunched ones as the sheet's faint ghosts (PRD §32).
fn paint_holes(bounds: Bounds<Pixels>, window: &mut Window, cells: &Cells, reading: Reading) {
    let (ox, oy) = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
    let (width, height) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
    let area = Rect::new(ox, oy, width, height);
    let frame = Frame::expanded(area);
    let deep = deep(reading);
    for (column, rows) in cells.iter().enumerate() {
        for (row, &punched) in rows.iter().enumerate() {
            let (x, y) = frame.below(
                area,
                HOLE_X + column as f32 * HOLE_PITCH_X,
                HOLE_Y + row as f32 * HOLE_PITCH_Y,
            );
            let colour = if punched {
                with_alpha(deep, 0xff)
            } else {
                with_alpha(deep, GHOST_ALPHA)
            };
            quad(
                window,
                x,
                y,
                HOLE_WIDTH * frame.ux,
                HOLE_HEIGHT * frame.uy,
                colour,
            );
        }
    }
}

/// Paints the folded tab's first four columns and three rows as 4 × 6 holes
/// on a 6 × 8 pitch in its 26 px art box (PRD §32).
fn paint_folded(
    bounds: Bounds<Pixels>,
    window: &mut Window,
    cells: &Cells,
    reading: Reading,
    metrics: Metrics,
) {
    let (ox, oy) = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
    let frame = Frame::tab(metrics).at(ox, oy);
    let deep = deep(reading);
    for (column, rows) in cells.iter().enumerate().take(WORD_COLUMNS) {
        for (row, &punched) in rows.iter().enumerate() {
            let (x, y) = frame.point(
                FOLDED_X + column as f32 * FOLDED_PITCH_X,
                FOLDED_Y + row as f32 * FOLDED_PITCH_Y,
            );
            let colour = if punched {
                with_alpha(deep, 0xff)
            } else {
                with_alpha(deep, FOLDED_GHOST_ALPHA)
            };
            quad(
                window,
                x,
                y,
                FOLDED_HOLE_WIDTH * frame.ux,
                FOLDED_HOLE_HEIGHT * frame.uy,
                colour,
            );
        }
    }
}
