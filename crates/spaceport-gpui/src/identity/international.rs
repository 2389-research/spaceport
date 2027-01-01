// ABOUTME: International's art (PRD §42): the 336 × 96 Swiss plate, its 90 px dye block, rules matrix, bar and knockout.
// ABOUTME: Data and plain geometry: constants, matrix cells, block inks and the folded 28 px tab matrix.

//! Treatment 17, International (PRD §42): a 336 × 96 px plate with square
//! corners (Atlas `.folio.t16 { border-radius: 0 }`) drawn in the Atlas
//! `volumeArt()` 336 × 96 canvas (`volume[1]`, `k = 16`, `ix = 1`), the host
//! oversized at the left, the project beneath it, a full-height 90 px dye
//! block on the right carrying the reversed ordinal and the rules matrix, and
//! a short registration bar below the host with a narrow knockout passing
//! through it.
//!
//! The Atlas draws the twenty graphic-design treatments through
//! `volumeInk(k)` (`k >= 15`), not `newInk`. For International (`k = 16`) the
//! design tokens are `#faf9f1 #111111 #e83621 #0d42bf #f5c528` with paper
//! `#faf9f1`, and `volumeInk` sets `dark = lum(paper) < .32`; the paper's
//! luminance is 0.95, so `dark` is false and the plate is **forced pale** in
//! both themes, never theme-following or forced deep. `volumeInk` still nudges
//! the paper 6.2% toward black when `theme` is 1 (dark) for `k` in
//! `[15,16,20,24,30]` (`paper = mix(paper, dark ? white : black, .062)`), and
//! [`stock`] applies that nudge. The `newInk` rule
//! `dark = [7,8,9,13].includes(k) || theme === 1 && ![6,11,14].includes(k)` is
//! never consulted for `k = 16`.
//!
//! In Full colour `volumeInk` computes `paper = mix(#faf9f1, dye, .18)`,
//! `ink = mix(#111111, dye, .11)` and `a = mix(dye, #e83621, .14)`; `b` and
//! `y` exist in the palette but `volumeArt`'s International branch draws
//! neither. Mono and Tinted re-derive those stops through the shared VS-06
//! tonal model, and [`stock`] maps the dye 86% to white as Gridline's and
//! Cassette's pale stocks do.
//!
//! The sheet's construction (`volumeArt`, `ix === 1`):
//! `bar = lum(A) > .25 ? mix(A, D, .58) : A`; the host at `(11, 53)` in
//! 57 px display type with a 224 px maximum width; the project at `(15, 85)`
//! in 15 px mono; the full-height dye block `box(246, 0, 90, H, bar)`; the
//! two-digit ordinal centred at `(290, 81)` in 53 px type with a 74 px maximum
//! width in `safe(bar)`; the rules matrix `ruleSet(255, 9, 55, 18, safe(bar))`;
//! the registration bar `box(202, 72, 34, 13, F)`; and the knockout
//! `box(204 + (t * 12 % 28), 72, 3, 13, P)`. `safe = v => lum(v) > .32 ?
//! '#121317' : '#ffffff'` is the reversed ink on the block.
//!
//! `ruleSet(x, y, w, h, ink)` takes `n = [1, 2, 4, 3, 5][F]` vertical rules,
//! splits each into `1 + C` rows, makes each row `(h + 2) / (1 + C)` apart
//! with a 2-unit horizontal gap, and sets each rule to 66% of its cell width
//! (PRD §42: "F selects [1,2,4,3,5] vertical rules. Split each into C+1
//! horizontal rows. Set rule width to 66% of its cell. Place the matrix inside
//! the top 55 × 18 area of the block"). The folded tab draws the same rules on
//! 25 × 22 with the same 2-unit gaps in solid ink, without a gradient
//! (`ruleSet(2, 3, 25, 22, F)` on the 28 × 28 mini canvas).
//!
//! The plate is forced pale. The Atlas `volumeInk` `fg` for `k = 16` is
//! `mix(#111111, dye, .11)`; the app's words take the theme's own text inks
//! held to AX-02 (`reading.text`/`reading.muted`) as every treatment's do
//! (the registration bar paints `reading.text` too), and that ink derivation
//! is kept for the block darkening and the folded tab's rules ([`ink`]). The reversed ordinal and the matrix take `safe(bar)`
//! after the block is held to AX-02: the Atlas darkens the block 58% when
//! `lum(a) > .25` and picks `safe(bar)`; [`block`] then darkens the block
//! toward black, only as far as the floors need, until the block stands off
//! the stock at 3:1 and the reversed type reaches 4.5:1 ("Darken the block
//! before setting its reversed type", PRD §42; AX-02 adjusts the backing
//! first). Fixture 01's block is one the Atlas's own `.25` branch leaves
//! undarkened; the AX-02 pass darkens it to hold the white reversed type.
//!
//! The Atlas writes the host origin at x = 11 and the project origin at x = 15
//! (the 57 px face's bearing lets the ink sit flush at about 15). PRD §42
//! aligns the oversized host flush left with the project below, so the app
//! gives both one leading inset, the project's 15 px ([`TEXT_LEAD`]), and
//! keeps the host's right edge at 235 with the Atlas's 11 px clear of the block
//! at 246 ([`TEXT_TRAIL`] = 90 + 11 = 101). The app prints the model's
//! ordinal (`#1`, `Display`'s `Role::Ordinal`) where the Atlas prints `num2`
//! (`01`), so the painted badge and its accessible wording agree; the ordinal
//! is fitted to the Atlas's 74 px maximum width with the window's shaping.
//!
//! The folded tab uses the volume mini canvas's 28 × 28 units at one unit per
//! logical pixel in a 28 px art box, as the other treatments use their 26-unit
//! mini canvases at 26 px, so the PRD's 25 × 22 matrix and its 2 px row gaps
//! are exact; the Atlas displays that canvas at 22 px CSS (`.folio.mini canvas
//! { width: 22px; height: 22px }`).
//!
//! The knockout passes through the registration bar at 12 px a second over a
//! 28 px span (period 28/12 s), and every identification rule stays static
//! (PRD §42). A plate that may not animate draws the knockout at its rest
//! offset 0. `expanded_height` starts growing the plate once the text body
//! passes 13.33 px (96 px at the default 12), so a plate grown for larger text
//! carries the full-height block, keeps the matrix in its top 55 × 18 area and
//! the bar 24 px above the foot, and keeps its words inside (AX-02).
//!
//! Nothing here reads a clock, a title or a palette to decide a form: every
//! constant is PRD §42's, the Atlas's, or an app convention shared with the
//! sibling plates (12 px vertical pad, 8 px gaps, the tab metrics), and the
//! pure functions that read them are pinned by `tests/international.rs` without
//! a window. The painter is `international/paint.rs`.

use std::sync::OnceLock;
use std::time::Instant;

use spaceport_settings::contrast::luminance;
use spaceport_settings::{ColorMode, Tint};

use super::display::Metrics;
use super::measure::Rect;
use super::palette::{self, Reading, Wash};

mod paint;

pub(crate) use paint::body;

/// The treatment ID International draws (PRD §42).
pub(crate) const TREATMENT: u8 = 17;

/// The size the project line is shaped at, against the body's `text_size`: the
/// Atlas draws the small project line `mono(name, 15, 85, 15)` at the same
/// 15 px baseline as the body, so the project is `1.0 × text_size`.
pub(crate) const PROJECT_SCALE: f32 = 1.0;

/// The size the oversized host is shaped at, against the body's `text_size`:
/// the Atlas draws it `57 px` against its 15 px baseline, `57 / 15` = 3.8.
pub(crate) const HOST_SCALE: f32 = 57. / 15.;

/// The size the ordinal on the dye block is shaped at, against the body's
/// `text_size`: the Atlas draws it `53 px` against its 15 px baseline,
/// `53 / 15`.
pub(crate) const ORDINAL_SCALE: f32 = 53. / 15.;

/// The room the text column takes from the plate's leading edge: the project's
/// 15 px origin in the Atlas canvas, which PRD §42's flush-left host shares.
pub(crate) const TEXT_LEAD: f32 = 15.;

/// The room the expanded plate keeps clear at its trailing edge: the 90 px
/// block plus the Atlas's 11 px gap between the host's 224 px maximum (x = 11
/// to 235) and the block at x = 246 (PRD §42: "Put the ordinal on a
/// full-height 90 px dye block").
pub(crate) const TEXT_TRAIL: f32 = 101.;

/// The padding the expanded plate keeps above and below its two lines when it
/// grows, so a plate grown for larger text never clips them (AX-02).
pub(crate) const V_PAD: f32 = 12.;

/// The plate's 1 px edge, drawn inside the plate by the painter.
pub(crate) const BORDER: f32 = 1.;

/// International's expanded plate: 336 × 96 with square corners, an 8 px line
/// gap between the oversized host and the lower project row, and no mark
/// beside the text because the block and matrix are the plate's own canvas
/// (PRD §42). The width is fixed, so the narrowest and widest plates are one.
pub(crate) const EXPANDED: Metrics = Metrics {
    corners_bottom_right: 0.,
    corners_left: 0.,
    corners_right: 0.,
    gap: 8.,
    height: PLATE_HEIGHT,
    inset: TEXT_LEAD,
    mark: 0.,
    mark_gap: 0.,
    narrowest: PLATE_WIDTH,
    width: PLATE_WIDTH,
    widest: PLATE_WIDTH,
};

/// International's folded tab: 32 px tall, the app's 6 px control radius, with
/// the sheet's 28 px matrix box leading the initials, host, ordinal and code
/// (PRD §42).
pub(crate) const TAB: Metrics = Metrics {
    corners_bottom_right: 6.,
    corners_left: 6.,
    corners_right: 6.,
    gap: 7.,
    height: 32.,
    inset: 8.,
    mark: 28.,
    mark_gap: 7.,
    narrowest: 112.,
    width: 148.,
    widest: 240.,
};

/// The sheet's canvas, which `volumeArt()` draws International in (PRD §42):
/// 336 × 96, one unit per logical pixel (Atlas `volume[1]`'s width and height;
/// `ctx()` doubles only the backing store).
pub(crate) const CANVAS_WIDTH: f32 = 336.;
pub(crate) const CANVAS_HEIGHT: f32 = 96.;
/// The plate the sheet canvas lands on (PRD §42).
pub(crate) const PLATE_WIDTH: f32 = CANVAS_WIDTH;
pub(crate) const PLATE_HEIGHT: f32 = CANVAS_HEIGHT;

/// The folded tab's 28 × 28 art box: the volume mini canvas's own 28 units
/// (`W = mini ? 28 : info[4]`) at one unit per logical pixel (the Atlas CSS box
/// is 22 × 22).
pub(crate) const TAB_BOX: f32 = 28.;

/// The full-height dye block at the plate's trailing edge: `box(246, 0, 90, H,
/// bar)` (PRD §42: "a full-height 90 px dye block").
pub(crate) const BLOCK_X: f32 = 246.;
pub(crate) const BLOCK_WIDTH: f32 = 90.;

/// The rules matrix's box in the top of the block: `ruleSet(255, 9, 55, 18,
/// safe(bar))` (PRD §42: "the top 55 × 18 area of the block").
pub(crate) const MATRIX_X: f32 = 255.;
pub(crate) const MATRIX_Y: f32 = 9.;
pub(crate) const MATRIX_WIDTH: f32 = 55.;
pub(crate) const MATRIX_HEIGHT: f32 = 18.;
/// `F`'s five vertical-rule counts (PRD §42: "[1,2,4,3,5] vertical rules").
pub(crate) const RULES: [usize; 5] = [1, 2, 4, 3, 5];
/// Each rule is 66% of its cell's width (PRD §42: "Set rule width to 66% of
/// its cell").
pub(crate) const RULE_SHARE: f32 = 0.66;
/// The horizontal gap between rows (PRD §42: "Maintain 2 px horizontal gaps
/// between rows").
pub(crate) const ROW_GAP: f32 = 2.;

/// The folded tab's matrix box: `ruleSet(2, 3, 25, 22, F)` on the 28-unit mini
/// canvas (PRD §42: "Draw the same rows and columns on 25 × 22").
pub(crate) const TAB_MATRIX_X: f32 = 2.;
pub(crate) const TAB_MATRIX_Y: f32 = 3.;
pub(crate) const TAB_MATRIX_WIDTH: f32 = 25.;
pub(crate) const TAB_MATRIX_HEIGHT: f32 = 22.;

/// The short registration bar below the host: `box(202, 72, 34, 13, F)` at the
/// 96 px plate's foot, anchored [`BAR_FROM_BOTTOM`] = 24 px above the bottom
/// so a grown plate keeps it at the foot below the host (PRD §42: "the short
/// registration bar below the host").
pub(crate) const BAR_X: f32 = 202.;
pub(crate) const BAR_WIDTH: f32 = 34.;
pub(crate) const BAR_HEIGHT: f32 = 13.;
pub(crate) const BAR_FROM_BOTTOM: f32 = 24.;
/// The gap the lower project row keeps clear of the bar's leading edge, so the
/// project and code never cross the bar (AX-02).
pub(crate) const BAR_GAP: f32 = 8.;

/// The narrow knockout's left edge at rest, width and travel: `box(204 + (t *
/// 12 % 28), 72, 3, 13, P)` (PRD §42: "Pass a narrow knockout through the short
/// registration bar below the host").
pub(crate) const KNOCKOUT_X: f32 = 204.;
pub(crate) const KNOCKOUT_WIDTH: f32 = 3.;
pub(crate) const KNOCKOUT_SPAN: f32 = 28.;
/// The knockout's speed in pixels a second (Atlas `t * 12`).
pub(crate) const KNOCKOUT_RATE: f64 = 12.;

/// The ordinal's centre and baseline on the block: `center(num2, 290, 81, 53,
/// ...)` at the 96 px plate, its baseline kept at the same 81/96 of the grown
/// plate so it stays inside the block (PRD §42: "Put the ordinal on a
/// full-height 90 px dye block").
pub(crate) const ORDINAL_CENTER_X: f32 = 290.;
pub(crate) const ORDINAL_BASELINE: f32 = 81.;
/// The ordinal's 74 px maximum width (Atlas `center(..., 74)`).
pub(crate) const ORDINAL_MAX_WIDTH: f32 = 74.;

/// The off-white paper the pale plate stands on in Full colour: the Atlas
/// `volume[1]` paper `#faf9f1`.
pub(crate) const PAPER: u32 = 0xFAF9F1;
/// The dye's share into the paper in Full colour (Atlas `mix(paper, dye, .18)`).
pub(crate) const PAPER_SHARE: f32 = 0.18;
/// How much white the mapped dye mixes toward on the pale stock in Mono and
/// Tinted, as Gridline and Cassette map their pale stocks.
pub(crate) const MODE_STOCK_SHARE: f32 = 0.86;
/// How far `volumeInk` nudges the paper toward black on a dark theme for the
/// treatments it names (`[15,16,20,24,30]`): `mix(paper, black, .062)`.
pub(crate) const THEME_NUDGE: f32 = 0.062;

/// The Atlas `volume[1]` ink token `#111111` and the share of dye its `fg`
/// keeps (`mix(#111111, dye, .11)`).
pub(crate) const INK: u32 = 0x111111;
pub(crate) const INK_SHARE: f32 = 0.11;
/// The Atlas `volume[1]` red accent `#e83621`, which the block's dyed base
/// keeps 14% of (`a = mix(dye, #e83621, .14)`).
pub(crate) const ACCENT: u32 = 0xE83621;
pub(crate) const ACCENT_SHARE: f32 = 0.14;
/// How far the Atlas darkens the block when its base is light enough:
/// `bar = lum(A) > .25 ? mix(A, D, .58) : A`.
pub(crate) const BLOCK_DARKEN: f32 = 0.58;
pub(crate) const BLOCK_DARKEN_ABOVE: f32 = 0.25;
/// The luminance above which the Atlas's `safe(bar)` reverses to dark type,
/// and the dark ink it uses.
pub(crate) const SAFE_LIGHT_ABOVE: f32 = 0.32;
pub(crate) const DARK_INK: u32 = 0x121317;
pub(crate) const WHITE: u32 = 0xFFFFFF;
/// Black, which the AX-02 backing pass moves a too-light block toward.
pub(crate) const BLACK: u32 = 0x000000;

/// The drawing operations one plate paints, at most: the plate's own fill and
/// edge (2), the block, the up-to-five-rule by four-row matrix (20), the
/// ordinal's shaped line, the registration bar and the knockout. An explicit
/// bounded proxy, not a frame time: glyph rasterisation is the text system's
/// cache and the native frame and GPU cost stays owed on #1384.
#[cfg(test)]
pub(crate) const MAX_PRIMITIVES: usize = 6 + 5 * 4;

/// The form index `F` draws: zero outside the sheet's five forms.
pub(crate) fn clamped_form(form: u8) -> u8 {
    if form < 5 { form } else { 0 }
}

/// The cut index `C` draws: zero outside the sheet's four cuts.
pub(crate) fn clamped_cut(cut: u8) -> u8 {
    if cut < 4 { cut } else { 0 }
}

/// The vertical-rule count `F` draws (PRD §42: "[1,2,4,3,5] vertical rules").
pub(crate) fn rules(form: u8) -> usize {
    RULES[usize::from(clamped_form(form))]
}

/// The host's shape size at `text_size` (PRD §42's oversized 57 px against the
/// 15 px body).
pub(crate) fn host_size(text_size: f32) -> f32 {
    text_size * HOST_SCALE
}

/// The ordinal's shape size at `text_size` (Atlas 53 px against the 15 px
/// body).
pub(crate) fn ordinal_size(text_size: f32) -> f32 {
    text_size * ORDINAL_SCALE
}

/// The ordinal's baseline on a plate `height` tall: 81 of the 96 px sheet,
/// scaled with the plate.
pub(crate) fn ordinal_baseline(height: f32) -> f32 {
    ORDINAL_BASELINE * height / PLATE_HEIGHT
}

/// The largest scale in `0..=1` at which an ordinal shaped `width` wide fits
/// the block's [`ORDINAL_MAX_WIDTH`] maximum, as the Atlas's `fillText` fits
/// the 74 px maximum width (AX-02: a wide glyph or long ordinal scales rather
/// than clipping).
pub(crate) fn ordinal_fit(width: f32) -> f32 {
    if width <= 0. || ORDINAL_MAX_WIDTH <= 0. {
        return 0.;
    }
    (ORDINAL_MAX_WIDTH / width).min(1.)
}

/// The room the lower project row has between the leading inset and the
/// registration bar's clear zone (`x = 202 - 8 = 194`): 179 px on the 336 px
/// plate.
pub(crate) fn lower_room() -> f32 {
    BAR_X - TEXT_LEAD - BAR_GAP
}

/// Four points clockwise from the upper left, for a rectangle in the plate's
/// pixels.
fn corners(x: f32, y: f32, width: f32, height: f32) -> [(f32, f32); 4] {
    [
        (x, y),
        (x + width, y),
        (x + width, y + height),
        (x, y + height),
    ]
}

/// The rules matrix inside `(x, y, width, height)`: `n = [1,2,4,3,5][F]`
/// vertical rules, `1 + C` rows each `(height + 2) / (1 + C)` apart with a 2 px
/// horizontal gap, and each rule 66% of its cell's width (Atlas `ruleSet(x, y,
/// w, h, ink)`; PRD §42).
pub(crate) fn matrix_cells(
    form: u8,
    cut: u8,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
) -> Vec<[(f32, f32); 4]> {
    let rules = rules(form);
    let rows = usize::from(clamped_cut(cut)) + 1;
    let cell_width = width / rules as f32;
    let pitch = (height + ROW_GAP) / rows as f32;
    let row_height = (pitch - ROW_GAP).max(0.);
    let rule_width = cell_width * RULE_SHARE;
    let mut cells = Vec::with_capacity(rules * rows);
    for column in 0..rules {
        let left = x + column as f32 * cell_width;
        for row in 0..rows {
            let top = y + row as f32 * pitch;
            cells.push(corners(left, top, rule_width, row_height));
        }
    }
    cells
}

/// The expanded plate's rules matrix: `ruleSet(255, 9, 55, 18, safe(bar))`.
pub(crate) fn expanded_matrix(form: u8, cut: u8) -> Vec<[(f32, f32); 4]> {
    matrix_cells(form, cut, MATRIX_X, MATRIX_Y, MATRIX_WIDTH, MATRIX_HEIGHT)
}

/// The folded tab's rules matrix: `ruleSet(2, 3, 25, 22, F)` on the 28-unit
/// mini canvas.
pub(crate) fn tab_matrix(form: u8, cut: u8) -> Vec<[(f32, f32); 4]> {
    matrix_cells(
        form,
        cut,
        TAB_MATRIX_X,
        TAB_MATRIX_Y,
        TAB_MATRIX_WIDTH,
        TAB_MATRIX_HEIGHT,
    )
}

/// The registration bar's rectangle on a plate `height` tall: `box(202, 72,
/// 34, 13)` at 96 px, anchored [`BAR_FROM_BOTTOM`] above the foot.
pub(crate) fn registration_bar(height: f32) -> [(f32, f32); 4] {
    corners(BAR_X, height - BAR_FROM_BOTTOM, BAR_WIDTH, BAR_HEIGHT)
}

/// The narrow knockout's rectangle on a plate `height` tall at `offset` in
/// `0..28`: `box(204 + offset, 72, 3, 13)` at 96 px.
pub(crate) fn knockout(height: f32, offset: f32) -> [(f32, f32); 4] {
    corners(
        KNOCKOUT_X + offset,
        height - BAR_FROM_BOTTOM,
        KNOCKOUT_WIDTH,
        BAR_HEIGHT,
    )
}

/// The knockout's offset `elapsed` seconds after the plate was first drawn:
/// `(t * 12) % 28`, reduced in `f64` so a window open for weeks keeps its
/// place (PRD §42).
pub(crate) fn knockout_offset_at(elapsed: f64) -> f32 {
    ((elapsed * KNOCKOUT_RATE) % f64::from(KNOCKOUT_SPAN)) as f32
}

/// The process epoch every International plate's clock reads: one clock across
/// every window and every repaint, as Cassette's teeth share theirs.
fn epoch() -> Instant {
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    *EPOCH.get_or_init(crate::motion::now)
}

/// The knockout's offset now: frozen at zero, the rest frame, where the plate
/// may not animate (ID-05, MT-02), and advancing 12 px a second otherwise.
pub(crate) fn knockout_offset(animates: bool) -> f32 {
    if !animates {
        return 0.;
    }
    let elapsed = crate::motion::now()
        .saturating_duration_since(epoch())
        .as_secs_f64();
    knockout_offset_at(elapsed)
}

/// The tint hue a wash means: the custom colour, or the theme's accent for
/// [`Tint::Theme`], as the palette reads it.
pub(crate) fn hue(tint: Tint, accent: u32) -> u32 {
    match tint {
        Tint::Custom(colour) => colour,
        Tint::Theme => accent,
    }
}

/// The Atlas red accent `#e83621` in `mode`: raw in Full colour, a neutral
/// value in Mono, and on the tint ramp in Tinted, so mixing it with the mapped
/// dye keeps Mono neutral and Tinted one hue (VS-06).
fn accent(mode: ColorMode, hue: u32) -> u32 {
    match mode {
        ColorMode::Full => ACCENT,
        ColorMode::Monochrome => palette::neutral(ACCENT),
        ColorMode::Tinted => palette::tinted(ACCENT, hue),
    }
}

/// The Atlas `volumeInk` `fg` for International: `mix(#111111, dye, .11)` over
/// the contrasted dye. In Mono it is a neutral value and in Tinted it keeps
/// the dye's hue, because the dye is already mapped and the token is neutral.
pub(crate) fn ink(reading: Reading) -> u32 {
    palette::blend(INK, reading.mark, INK_SHARE)
}

/// The block's dyed base `a`: `mix(dye, #e83621, .14)` over the contrasted
/// dye, with the fixed accent mapped into the active colour mode so Mono stays
/// neutral and Tinted stays one hue.
pub(crate) fn block_base(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    palette::blend(reading.mark, accent(mode, hue), ACCENT_SHARE)
}

/// The Atlas `safe(backing)`: the reversed ink over the dye block, `#121317`
/// above 0.32 luminance and `#ffffff` at or below it (Atlas `safe`).
pub(crate) fn reversed_ink(backing: u32) -> u32 {
    if luminance(backing) > SAFE_LIGHT_ABOVE {
        DARK_INK
    } else {
        WHITE
    }
}

/// The block before AX-02's backing pass: the Atlas's `bar = lum(A) > .25 ?
/// mix(A, D, .58) : A`, with `D` the Atlas `ink`.
pub(crate) fn atlas_block(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    let base = block_base(reading, mode, hue);
    let deep = ink(reading);
    if luminance(base) > BLOCK_DARKEN_ABOVE {
        palette::blend(base, deep, BLOCK_DARKEN)
    } else {
        base
    }
}

/// The dye block and the reversed ink on it (PRD §42: "Darken the block before
/// setting its reversed type").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Block {
    /// The block's face.
    pub(crate) face: u32,
    /// The reversed ordinal and rules matrix ink on the face.
    pub(crate) ink: u32,
}

/// The dye block's face and reversed ink: the Atlas darkening, then AX-02's
/// backing pass, moving the block away from the stock toward black only as far
/// as the graphic floor needs, then the reversed ink and the darkening back
/// toward the face's extreme until the reversed type reaches the text floor.
pub(crate) fn block(reading: Reading, mode: ColorMode, hue: u32) -> Block {
    let atlas = atlas_block(reading, mode, hue);
    let held = palette::nudge(reading.ground, atlas, BLACK, palette::GRAPHIC_CONTRAST);
    let ink = reversed_ink(held);
    let extreme = if ink == WHITE { BLACK } else { WHITE };
    let face = palette::nudge(ink, held, extreme, palette::TEXT_CONTRAST);
    Block { face, ink }
}

/// The block a workspace with no accepted dye keeps: the plate's own text ink
/// with the ordinal reversed in the plate's ground, so the ordinal still reads
/// at the text floor (H-06, AX-02).
pub(crate) fn fallback_block(reading: Reading) -> Block {
    Block {
        face: reading.text,
        ink: reading.ground,
    }
}

/// The off-white stock for a session's wash, before AX-02's contrast pass: the
/// Atlas `volumeInk` paper for `k = 16` — `#faf9f1` with 18% of the dye in
/// Full colour, the mapped dye mixed 86% to white in Mono and Tinted, and the
/// 6.2% dark-theme nudge for the palette's `[15,16,20,24,30]` treatments. The
/// stock field is the ground itself: the folded tab carries no separate stock.
pub(crate) fn stock(wash: Wash, mode: ColorMode, dark: bool) -> Wash {
    let paper = match mode {
        ColorMode::Full => palette::blend(PAPER, wash.mark, PAPER_SHARE),
        ColorMode::Monochrome | ColorMode::Tinted => {
            palette::blend(wash.mark, WHITE, MODE_STOCK_SHARE)
        }
    };
    let paper = if dark {
        palette::blend(paper, BLACK, THEME_NUDGE)
    } else {
        paper
    };
    Wash {
        ground: paper,
        stock: paper,
        ..wash
    }
}

/// How many drawing operations one plate paints for `form` and `cut` at
/// `density`: a bounded proxy (at most [`MAX_PRIMITIVES`]), never a timing. The
/// expanded plate counts its own fill and edge, the block, each matrix rule,
/// the ordinal's shaped line, the registration bar and the knockout; the
/// folded tab counts each matrix rule (the tab plate is the badge's own).
#[cfg(test)]
pub(crate) fn primitive_count(form: u8, cut: u8, density: super::display::Density) -> usize {
    let cells = rules(form) * (1 + usize::from(clamped_cut(cut)));
    match density {
        super::display::Density::Expanded => 2 + 1 + cells + 1 + 1 + 1,
        super::display::Density::Tab => cells,
    }
}

/// The art canvas in the expanded plate: the whole plate, which this treatment
/// draws itself with its square corners and full-height block.
pub(crate) fn art_box(rect: Rect) -> Rect {
    rect
}

/// The art box in the folded tab: the 28 px matrix box at the tab's leading
/// inset, on the physical left in every locale (PRD §42).
pub(crate) fn tab_box(rect: Rect, metrics: Metrics) -> Rect {
    Rect::new(
        rect.left + metrics.inset,
        rect.top + (rect.height() - metrics.mark) / 2.,
        metrics.mark,
        metrics.mark,
    )
}
