// ABOUTME: Gridline's art (PRD §37): the 367 × 92 racing plate, its slanted number panel, livery, stripe and open grid.
// ABOUTME: Data and plain geometry: the shear, the panel, the livery, the bars, the racing stripe, the ticks and the folded grid.

//! Treatment 12, Gridline (PRD §37): a 367 × 92 px plate with square corners
//! and the upper-left corner cut 7% of the width along its leading edge (Atlas
//! `.t11:not(.mini) { width: 367px; height: 92px; border-radius: 0; clip-path:
//! polygon(7% 0, 100% 0, 100% 100%, 0% 100%) }`), the project and host column
//! starting 35% in from the plate's leading edge with a 7 px line gap (Atlas
//! `.t11:not(.mini) .main { left: 35%; gap: 7px; top: 45% }`), and the racing
//! number panel, livery and stripe drawn in the sheet's 380 × 108 canvas
//! stretched over the plate (Atlas `device()`: `k === 11`).
//!
//! The sheet's construction: a slanted number panel cut into the leading edge,
//! `path([[25,0],[106,0],[77,108],[0,108]])` in the dark ink `mix(dye, black,
//! .68)`; livery strokes for every bit of `[1,5,7,15,21]` indexed by `F` that
//! is set, `path([[112+j*7,0],[117+j*7,0],[89+j*7,108],[84+j*7,108]])`, the
//! second stroke (`j === 1`) in the hot second ink and the rest in the dye;
//! the two-digit ordinal `String(num).padStart(2, '0')` at `(55, 72)` in
//! `700 67px` sheared by `-0.23` (`transform(1,0,-.23,1,10,0)`) in the lit ink
//! `mix(dye, white, .77)`; the `[1,3,2,5,4]` vertical bars `F` chooses,
//! `rect(22+j*12, 80, 8, 15)`, sheared by the same `-0.23`; the racing stripe
//! along the lower edge, `1 + C` tracks `rect(104, 98 + q*10/(C+1), 276,
//! 10/(C+1) - 1.3)` in the dye; and five ticks `rect(310+j*9, 98, 5, 10)` with
//! the `F`-th in white and the other four in the dark ink. The 1.3-unit gap
//! under the last track shows the stock, so each tick's bottom 1.3 units stand
//! on the stock as the stripe's own gap does.
//!
//! `F` chooses the bars `[1,3,2,5,4]`, the livery bits `[1,5,7,15,21]` and the
//! lit tick; `C` splits the racing stripe into `1 + C` tracks (PRD §37). `D` is
//! not read: the sheet draws this treatment from `F` and `C` alone.
//!
//! The plate is always pale. The Atlas `newInk` sets `dark = [7,8,9,13]
//! .includes(k) || theme === 1 && ![6,11,14].includes(k)`, which is false for
//! `k = 11` in both themes, so the stock is `#f6f6ef` with 16% of the session's
//! dye mixed in on a light or a dark theme in Full colour, and the mapped dye
//! mixed 86% to white in Mono and Tinted. The dark ink is `mix(dye, black,
//! .68)` and the lit ink `mix(dye, white, .77)`, derived from the reading's
//! contrasted dye so every ink clears AX-02's floor over the stock; the livery's
//! second stroke takes the reading's second ink and the racing stripe and the
//! other livery strokes the reading's dye. The `F`-th tick takes the Atlas's
//! white over the racing stripe; the other four take the dark ink and are
//! decoration, as Departures' unlit lamps are.
//!
//! The folded tab uses a `-0.19` shear (`transform(1,0,-.19,1,4,0)`) and
//! reproduces the bars × tracks as an open grid in the racing panel: `rect(1,
//! 0, 21, 25)` in the dark ink with `[1,3,2,5,4][F]` columns and `1 + C` rows
//! of `rect(2 + j*v, 2 + q*22/(C+1), v*.6, 22/(C+1) - (C === 1 ? 3.5 : 1.8))`
//! in the lit ink, `v = 20 / bars` (Atlas mini `device()` block). The visible
//! number is printed separately in the tab's label, as PRD §37 asks; the tab's
//! canvas draws no numeral.
//!
//! The livery is fixed: nothing here reads a clock, and neither a working nor a
//! paused agent moves the panel, the livery, the stripe or the bars, so a
//! reduced-motion frame is the same frame (PRD §37: "Keep the livery fixed
//! while activity changes"). Only the copy and the numeral change when the
//! pane is renamed, reordered or renumbered.
//!
//! GPUI 0.3 has no affine skew for shaped text, so the `-0.23` shear is carried
//! by the number panel, the bars, the livery and the ordinal's baseline anchor:
//! the numeral's upright line box is measured with the window's own shaping and
//! scaled to the widest upright box the sheared panel holds ([`numeral_fit`]),
//! so a wide glyph or a long tab number shrinks instead of crossing the panel's
//! leading or trailing edge (AX-02). The configured project face stands in for
//! the Atlas's `Ticket` face and `skew(-13deg)`, and the configured case for its
//! `text-transform: uppercase`, as Waybill and Ex Libris do.
//!
//! Nothing here reads a clock, a title or a palette to decide a form: every
//! constant is PRD §37's or the Atlas's, and the pure functions that read them
//! are pinned by `tests/gridline.rs` without a window. The painter is
//! `gridline/paint.rs`.

use spaceport_settings::ColorMode;

use super::display::Metrics;
use super::measure::Rect;
use super::palette::{self, Field, Reading, Wash};

/// The painted plate — the plate's own outline, the number panel, the livery,
/// the bars, the numeral, the racing stripe, the ticks and the folded grid —
/// lives beside this file in `paint.rs`, so the model here holds no GPUI type.
mod paint;

pub(crate) use paint::body;

/// The treatment ID Gridline draws (PRD §37).
pub(crate) const TREATMENT: u8 = 12;

/// The size the project line is shaped at, against the body's `text_size`: the
/// Atlas draws it `10.65cqw` on the 367 px plate (39.0855 px) against the
/// sheet's `4.65cqw` host (17.0655 px), 2.2903 times the body (Atlas `.t11
/// .project` and `.t11 .host`).
pub(crate) const PROJECT_SCALE: f32 = 2.2903;

/// The room the text column takes from the plate's leading edge: the Atlas
/// `.t11:not(.mini) .main { left: 35% }` rule on the 367 px plate.
const LEAD_SHARE: f32 = 0.35;
pub(crate) const TEXT_LEAD: f32 = PLATE_WIDTH * LEAD_SHARE;

/// The room the expanded plate keeps clear at its trailing edge: the anchor's
/// own 12 px, because the racing stripe's ticks stand on the lower stripe and
/// the flat panel runs to the plate's trailing edge.
pub(crate) const TEXT_TRAIL: f32 = 12.;

/// The padding the expanded plate keeps above and below its words when it
/// grows, so a plate grown for larger text never clips them (AX-02).
pub(crate) const V_PAD: f32 = 12.;

/// The plate's 1 px outline, in logical pixels.
pub(crate) const BORDER: f32 = 1.;

/// Gridline's expanded plate: 367 × 92, square corners cut 7% on the leading
/// edge (drawn from [`plate_outline`]), a 7 px line gap and no mark beside the
/// text, because the number panel, livery and stripe are the plate's own
/// canvas (PRD §37). The width is fixed, so the narrowest and widest plates
/// are one.
pub(crate) const EXPANDED: Metrics = Metrics {
    corners_bottom_right: 0.,
    corners_left: 0.,
    corners_right: 0.,
    gap: 7.,
    height: PLATE_HEIGHT,
    inset: TEXT_LEAD,
    mark: 0.,
    mark_gap: 0.,
    narrowest: PLATE_WIDTH,
    width: PLATE_WIDTH,
    widest: PLATE_WIDTH,
};

/// Gridline's folded tab: 32 px tall, the app's 6 px control radius, with the
/// sheet's 26 px grid box leading the initials, host, ordinal and code (PRD
/// §37).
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
/// §37): 380 × 108, stretched over the 367 × 92 plate.
pub(crate) const CANVAS_WIDTH: f32 = 380.;
pub(crate) const CANVAS_HEIGHT: f32 = 108.;
/// The plate the sheet canvas lands on (PRD §37).
pub(crate) const PLATE_WIDTH: f32 = 367.;
pub(crate) const PLATE_HEIGHT: f32 = 92.;

/// The folded tab's 26 × 26 art box: the sheet's mini `device()` canvas drawn
/// at one unit per logical pixel (the Atlas `.more.mini .device` CSS box is
/// 23 × 22), matching Departures', Waterfall's and Ex Libris's boxes.
pub(crate) const TAB_BOX: f32 = 26.;

/// The cut in the plate's leading edge: 7% of its width, the Atlas clip-path
/// `polygon(7% 0, 100% 0, 100% 100%, 0% 100%)`.
pub(crate) const LEADING_CUT: f32 = 0.07;

/// The number panel's right edge in the sheet's canvas (Atlas
/// `path([[25,0],[106,0],[77,108],[0,108]])`), and its left edge at the top;
/// the panel's left edge runs to the plate's bottom-left corner and its right
/// edge from `106` to `77` over the canvas's `108` units.
pub(crate) const PANEL_LEFT_TOP: f32 = 25.;
pub(crate) const PANEL_RIGHT_TOP: f32 = 106.;
pub(crate) const PANEL_RIGHT_BOTTOM: f32 = 77.;
pub(crate) const PANEL_EDGE: f32 = 108.;

/// `F`'s five vertical-bar counts, in the sheet's order (PRD §37: "F chooses
/// [1,3,2,5,4] vertical bars").
pub(crate) const BARS: [usize; 5] = [1, 3, 2, 5, 4];

/// `F`'s five livery bit masks, in the sheet's order (PRD §37: "bits in
/// [1,5,7,15,21] indexed by F").
pub(crate) const LIVERY_BITS: [u8; 5] = [1, 5, 7, 15, 21];

/// The slanted livery strokes: five at x 112 on a 7-unit pitch, 5 units wide,
/// each stroke's bottom 28 units left of its top (Atlas `path([[112+j*7,0],
/// [117+j*7,0],[89+j*7,108],[84+j*7,108]])`).
pub(crate) const LIVERY_STROKES: usize = 5;
pub(crate) const LIVERY_X: f32 = 112.;
pub(crate) const LIVERY_PITCH: f32 = 7.;
pub(crate) const LIVERY_WIDTH: f32 = 5.;
pub(crate) const LIVERY_SLANT: f32 = 28.;
/// The livery stroke the second ink lights (Atlas `j === 1 ? hot : a`).
pub(crate) const LIVERY_HOT: usize = 1;

/// The racing stripe along the plate's lower edge: from x 104 to the canvas's
/// right edge, in a 10-unit band from y 98 to the canvas bottom, one track per
/// `q` in `0..=C`, tracks separated by a 1.3-unit gap (Atlas `rect(104,
/// 98 + q*10/(C+1), 276, 10/(C+1) - 1.3)`).
pub(crate) const STRIPE_X: f32 = 104.;
pub(crate) const STRIPE_WIDTH: f32 = 276.;
pub(crate) const STRIPE_TOP: f32 = 98.;
pub(crate) const STRIPE_BAND: f32 = CANVAS_HEIGHT - STRIPE_TOP;
pub(crate) const STRIPE_GAP: f32 = 1.3;

/// The five position ticks on the racing stripe: 5 × 10 at y 98 from x 310 on
/// a 9-unit pitch, the `F`-th in white and the other four in the dark ink
/// (Atlas `rect(310+j*9, 98, 5, 10, j === F ? white : deep)`).
pub(crate) const TICKS: usize = 5;
pub(crate) const TICK_X: f32 = 310.;
pub(crate) const TICK_PITCH: f32 = 9.;
pub(crate) const TICK_WIDTH: f32 = 5.;
pub(crate) const TICK_HEIGHT: f32 = 10.;
/// The literal white the `F`-th tick takes (Atlas `white`).
pub(crate) const TICK_WHITE: u32 = 0xffffff;

/// The ordinal's shear and the group's translation: the Atlas
/// `g.transform(1,0,-.23,1,10,0)`, so `x' = x - 0.23·y + 10` (PRD §37: "Shear
/// the ordinal by −0.23").
pub(crate) const ORDINAL_SHEAR: f32 = -0.23;
pub(crate) const ORDINAL_SHIFT: f32 = 10.;
/// The ordinal's centre and baseline before the shear: the Atlas
/// `type(num, 55, 72, '700 67px Ticket', light)`.
pub(crate) const ORDINAL_AT: (f32, f32) = (55., 72.);
/// The ordinal's font size in the sheet's canvas: the Atlas `700 67px`.
pub(crate) const ORDINAL_SHEET_SIZE: f32 = 67.;
/// The lit ink: the Atlas `mix(a, white, .77)` the numeral and the bars take.
pub(crate) const LIGHT_SHARE: f32 = 0.77;
/// The dark ink: the Atlas `mix(a, black, .68)` the number panel, the folded
/// panel and the inactive ticks take.
pub(crate) const DEEP_SHARE: f32 = 0.68;
/// The smallest the numeral is drawn at, in logical pixels: a longer tab
/// number whose fitted numeral would go under it is left to the label's
/// ordinal rather than clipped (AX-02).
pub(crate) const MIN_NUMERAL_SIZE: f32 = 8.;

/// The vertical bars on the number panel: 8 × 15 at y 80 from x 22 on a
/// 12-unit pitch, sheared with the ordinal (Atlas `rect(22+j*12, 80, 8, 15)`).
pub(crate) const BAR_X: f32 = 22.;
pub(crate) const BAR_PITCH: f32 = 12.;
pub(crate) const BAR_WIDTH: f32 = 8.;
pub(crate) const BAR_TOP: f32 = 80.;
pub(crate) const BAR_HEIGHT: f32 = 15.;

/// The folded tab's shear and translation: the Atlas mini
/// `g.transform(1,0,-.19,1,4,0)`, so `x' = x - 0.19·y + 4` (PRD §37: "Use a
/// −0.19 shear").
pub(crate) const TAB_SHEAR: f32 = -0.19;
pub(crate) const TAB_SHIFT: f32 = 4.;
/// The folded tab's racing panel: `rect(1, 0, 21, 25)` in the 26-unit mini
/// canvas.
pub(crate) const TAB_PANEL: (f32, f32, f32, f32) = (1., 0., 21., 25.);
/// The folded tab's open grid: `bars` columns on a `20 / bars` pitch with 60%
/// of the cell lit, `1 + C` rows in a 22-unit band 2 units down, with a
/// 1.8-unit gap (3.5 at `C = 1`) (Atlas mini `rect(2 + j*v, 2 + q*22/(C+1),
/// v*.6, 22/(C+1) - (C===1 ? 3.5 : 1.8))`).
pub(crate) const TAB_GRID_X: f32 = 2.;
pub(crate) const TAB_GRID_PITCH: f32 = 20.;
pub(crate) const TAB_GRID_SHARE: f32 = 0.6;
pub(crate) const TAB_GRID_TOP: f32 = 2.;
pub(crate) const TAB_GRID_SPAN: f32 = 22.;
pub(crate) const TAB_GRID_GAP: f32 = 1.8;
pub(crate) const TAB_GRID_GAP_TWO: f32 = 3.5;

/// The off-white stock the plate stands on in Full colour: the Atlas
/// `newInk` stock for `k = 11` (`#f6f6ef`).
pub(crate) const STOCK: u32 = 0xF6F6EF;
/// The dye's share into the stock in Full colour (Atlas `mix(stock, a, .16)`).
pub(crate) const STOCK_SHARE: f32 = 0.16;
/// How much white the mapped dye mixes toward on the pale plate in Mono and
/// Tinted (Atlas `newInk` `mix(a, white, .86)`).
pub(crate) const MODE_STOCK_SHARE: f32 = 0.86;

/// The drawing operations one expanded plate paints, at most: its own fill and
/// outline (2), the number panel, the livery strokes, the vertical bars, the
/// numeral's shaped line, the racing stripe's tracks and the five ticks. An
/// explicit bounded proxy, not a frame time: glyph rasterisation is the text
/// system's cache and the native frame and GPU cost stays owed on #1384.
#[cfg(test)]
pub(crate) const MAX_PRIMITIVES: usize = 2 + 1 + 4 + 5 + 1 + 4 + TICKS;

/// The form index `F` draws: zero outside the sheet's five forms.
pub(crate) fn clamped_form(form: u8) -> u8 {
    if form < 5 { form } else { 0 }
}

/// The cut index `C` draws: zero outside the sheet's four cuts.
pub(crate) fn clamped_cut(cut: u8) -> u8 {
    if cut < 4 { cut } else { 0 }
}

/// The vertical bars `F` chooses (PRD §37: "F chooses [1,3,2,5,4] vertical
/// bars").
pub(crate) fn bars(form: u8) -> usize {
    BARS[usize::from(clamped_form(form))]
}

/// The livery bits `F` chooses (PRD §37: "[1,5,7,15,21] indexed by F").
pub(crate) fn livery_bits(form: u8) -> u8 {
    LIVERY_BITS[usize::from(clamped_form(form))]
}

/// The slanted livery strokes `F` sets, in the sheet's order: the indices `j`
/// whose bit in [`livery_bits`] is set.
pub(crate) fn livery(form: u8) -> Vec<usize> {
    let bits = livery_bits(form);
    (0..LIVERY_STROKES)
        .filter(|&j| bits >> j & 1 == 1)
        .collect()
}

/// One livery stroke's four corners in the sheet's canvas: `index`'s top edge
/// at `112 + 7·index` 5 units wide, its bottom edge 28 units left, as the
/// Atlas's `path([[112+j*7,0],[117+j*7,0],[89+j*7,108],[84+j*7,108]])` draws
/// it.
pub(crate) fn livery_stroke(index: usize) -> [(f32, f32); 4] {
    let top = LIVERY_X + index as f32 * LIVERY_PITCH;
    let bottom = top - LIVERY_SLANT;
    [
        (top, 0.),
        (top + LIVERY_WIDTH, 0.),
        (bottom + LIVERY_WIDTH, CANVAS_HEIGHT),
        (bottom, CANVAS_HEIGHT),
    ]
}

/// The ink of livery stroke `index` over `reading`: the second stroke takes the
/// reading's second ink (`j === 1 ? hot : a`) and the rest the reading's dye.
pub(crate) fn livery_ink(index: usize, reading: Reading) -> u32 {
    if index == LIVERY_HOT {
        reading.contour
    } else {
        reading.mark
    }
}

/// A point in the sheet's canvas sheared about its top edge: the Atlas
/// `transform(1, 0, shear, 1, shift, 0)`, so `x' = x + shear·y + shift` and
/// `y' = y`.
pub(crate) fn shear_point(x: f32, y: f32, shear: f32, shift: f32) -> (f32, f32) {
    (x + shear * y + shift, y)
}

/// The ordinal's anchor in the sheet's canvas: its baseline centre after the
/// `-0.23` shear and the `+10` translation, `(55 − 0.23·72 + 10, 72)` =
/// `(48.44, 72)`.
pub(crate) fn ordinal_anchor() -> (f32, f32) {
    shear_point(ORDINAL_AT.0, ORDINAL_AT.1, ORDINAL_SHEAR, ORDINAL_SHIFT)
}

/// The numeral the number panel prints: the tab's number padded to two digits,
/// as the Atlas `String(num).padStart(2, '0')`.
pub(crate) fn numeral(tab: usize) -> String {
    format!("{tab:02}")
}

/// The left edge of the number panel at sheet height `y`: `25` at the top to
/// `0` at the bottom (Atlas `path([[25,0],...,[0,108]])`).
pub(crate) fn panel_left(y: f32) -> f32 {
    let y = y.clamp(0., PANEL_EDGE);
    PANEL_LEFT_TOP * (1. - y / PANEL_EDGE)
}

/// The right edge of the number panel at sheet height `y`: `106` at the top to
/// `77` at the bottom (Atlas `path([...,[106,0],[77,108],...])`).
pub(crate) fn panel_right(y: f32) -> f32 {
    let y = y.clamp(0., PANEL_EDGE);
    PANEL_RIGHT_TOP - (PANEL_RIGHT_TOP - PANEL_RIGHT_BOTTOM) * (y / PANEL_EDGE)
}

/// The numeral's natural size in plate pixels at the canvas vertical scale
/// `uy`: the Atlas `700 67px` scaled with the canvas (57.074 px on the 92 px
/// plate).
pub(crate) fn numeral_size(uy: f32) -> f32 {
    ORDINAL_SHEET_SIZE * uy
}

/// The largest scale in `0..=1` at which an upright numeral with shaped width
/// `width`, ascent `ascent` and descent `descent` at [`numeral_size`] fits the
/// sheared number panel when centred on [`ordinal_anchor`] with its baseline at
/// the anchor's baseline.
///
/// The upright box spans `anchor_x ± width/2` in pixels and `baseline - ascent`
/// to `baseline + descent`; the panel's edges move left as `y` grows, so the
/// box's left edge must clear the panel's left edge at the box's top and its
/// right edge the panel's right edge at the box's bottom, both linear in the
/// scale, which solves in closed form.
pub(crate) fn numeral_fit(width: f32, ascent: f32, descent: f32, ux: f32, uy: f32) -> f32 {
    if width <= 0. || ux <= 0. || uy <= 0. {
        return 0.;
    }
    let (anchor_x, baseline) = ordinal_anchor();
    let half = width / (2. * ux);
    let left_allow = anchor_x - panel_left(baseline);
    let right_allow = panel_right(baseline) - anchor_x;
    let left_slope = (panel_left(0.) - panel_left(PANEL_EDGE)) / PANEL_EDGE;
    let right_slope = (panel_right(0.) - panel_right(PANEL_EDGE)) / PANEL_EDGE;
    let left = left_allow / (half + left_slope * (ascent / uy));
    let right = right_allow / (half + right_slope * (descent / uy));
    left.min(right).clamp(0., 1.)
}

/// The upright numeral's box in the sheet's canvas at `scale`: centred on
/// [`ordinal_anchor`], its top `ascent` above the baseline and its bottom
/// `descent` below it.
#[cfg(test)]
pub(crate) fn numeral_box(
    width: f32,
    ascent: f32,
    descent: f32,
    scale: f32,
    ux: f32,
    uy: f32,
) -> [(f32, f32); 4] {
    let (centre, baseline) = ordinal_anchor();
    let half = width * scale / (2. * ux);
    let up = ascent * scale / uy;
    let down = descent * scale / uy;
    [
        (centre - half, baseline - up),
        (centre + half, baseline - up),
        (centre + half, baseline + down),
        (centre - half, baseline + down),
    ]
}

/// The vertical bars `F` sets on the number panel, each as four corners in the
/// sheet's canvas sheared by [`ORDINAL_SHEAR`]: `rect(22+j*12, 80, 8, 15)` for
/// `j` in `0..bars`.
pub(crate) fn bar_rects(form: u8) -> Vec<[(f32, f32); 4]> {
    (0..bars(form))
        .map(|j| {
            let x = BAR_X + j as f32 * BAR_PITCH;
            let corners = [
                (x, BAR_TOP),
                (x + BAR_WIDTH, BAR_TOP),
                (x + BAR_WIDTH, BAR_TOP + BAR_HEIGHT),
                (x, BAR_TOP + BAR_HEIGHT),
            ];
            corners.map(|(px, py)| shear_point(px, py, ORDINAL_SHEAR, ORDINAL_SHIFT))
        })
        .collect()
}

/// The racing stripe's `1 + C` tracks in the sheet's canvas: `rect(104,
/// 98 + q*10/(C+1), 276, 10/(C+1) - 1.3)` for `q` in `0..=C`.
pub(crate) fn stripe_tracks(cut: u8) -> Vec<[(f32, f32); 4]> {
    let tracks = usize::from(clamped_cut(cut)) + 1;
    let height = STRIPE_BAND / tracks as f32;
    (0..tracks)
        .map(|q| {
            let top = STRIPE_TOP + q as f32 * height;
            let bottom = top + height - STRIPE_GAP;
            [
                (STRIPE_X, top),
                (STRIPE_X + STRIPE_WIDTH, top),
                (STRIPE_X + STRIPE_WIDTH, bottom),
                (STRIPE_X, bottom),
            ]
        })
        .collect()
}

/// The `index`-th tick's rectangle in the sheet's canvas: `x`, `y`, `width`
/// and `height`.
pub(crate) fn tick_rect(index: usize) -> (f32, f32, f32, f32) {
    (
        TICK_X + index as f32 * TICK_PITCH,
        STRIPE_TOP,
        TICK_WIDTH,
        TICK_HEIGHT,
    )
}

/// The ink tick `index` takes over `reading`: the Atlas's literal white for
/// the `F`-th tick, the dark ink for the other four (Atlas `j === F ? white :
/// deep`).
pub(crate) fn tick(index: usize, form: u8, reading: Reading) -> u32 {
    if index == usize::from(clamped_form(form)) {
        TICK_WHITE
    } else {
        deep(reading)
    }
}

/// The dark ink the number panel, the folded panel and the inactive ticks
/// take: the reading's dye mixed 68% toward black, the Atlas `deep`.
pub(crate) fn deep(reading: Reading) -> u32 {
    palette::blend(reading.mark, 0x000000, DEEP_SHARE)
}

/// The lit ink the numeral and the bars take on the dark panel: the reading's
/// dye mixed 77% toward white, the Atlas `light`.
pub(crate) fn light(reading: Reading) -> u32 {
    palette::blend(reading.mark, 0xffffff, LIGHT_SHARE)
}

/// The folded tab's racing panel corners in its 26-unit mini canvas, sheared
/// by [`TAB_SHEAR`]: `rect(1, 0, 21, 25)`.
pub(crate) fn tab_panel() -> [(f32, f32); 4] {
    let (x, y, width, height) = TAB_PANEL;
    [
        (x, y),
        (x + width, y),
        (x + width, y + height),
        (x, y + height),
    ]
    .map(|(px, py)| shear_point(px, py, TAB_SHEAR, TAB_SHIFT))
}

/// The folded tab's open grid for `form` and `cut`: `[1,3,2,5,4][F]` columns on
/// a `20 / bars` pitch with 60% of the cell lit, and `1 + C` rows in the
/// 22-unit band 2 units down, each cell's corners sheared by [`TAB_SHEAR`].
pub(crate) fn tab_grid(form: u8, cut: u8) -> Vec<[(f32, f32); 4]> {
    let bars = bars(form);
    let pitch = TAB_GRID_PITCH / bars as f32;
    let tracks = usize::from(clamped_cut(cut)) + 1;
    let row = TAB_GRID_SPAN / tracks as f32;
    let gap = if tracks == 2 {
        TAB_GRID_GAP_TWO
    } else {
        TAB_GRID_GAP
    };
    let mut cells = Vec::with_capacity(bars * tracks);
    for j in 0..bars {
        let x = TAB_GRID_X + j as f32 * pitch;
        let width = pitch * TAB_GRID_SHARE;
        for q in 0..tracks {
            let y = TAB_GRID_TOP + q as f32 * row;
            let corners = [
                (x, y),
                (x + width, y),
                (x + width, y + row - gap),
                (x, y + row - gap),
            ];
            cells.push(corners.map(|(px, py)| shear_point(px, py, TAB_SHEAR, TAB_SHIFT)));
        }
    }
    cells
}

/// The plate's own outline in its pixels: the rectangle `width` × `height`
/// with the physical upper-left corner cut from `(7% of the width, 0)` to
/// `(0, height)` (Atlas `.t11` clip-path).
pub(crate) fn plate_outline(width: f32, height: f32) -> Vec<(f32, f32)> {
    vec![
        (width * LEADING_CUT, 0.),
        (width, 0.),
        (width, height),
        (0., height),
    ]
}

/// The number panel in the plate's own pixels: the sheet's
/// `[(25,0),(106,0),(77,108),(0,108)]` stretched over the plate, with its
/// leading edge on the plate's cut so the panel never paints outside the plate
/// (the Atlas clips the sheet's 25-unit edge to its 7% clip-path).
pub(crate) fn number_panel(width: f32, height: f32) -> [(f32, f32); 4] {
    let ux = width / CANVAS_WIDTH;
    [
        (width * LEADING_CUT, 0.),
        (ux * PANEL_RIGHT_TOP, 0.),
        (ux * PANEL_RIGHT_BOTTOM, height),
        (0., height),
    ]
}

/// The height the racing stripe's band keeps on a plate `height` tall: the 10
/// sheet units from [`STRIPE_TOP`] to the canvas bottom at the stretched
/// canvas's vertical scale.
pub(crate) fn stripe_height(height: f32) -> f32 {
    STRIPE_BAND * height / CANVAS_HEIGHT
}

/// The height the words keep above the racing stripe on a plate `height` tall:
/// the plate less the lower 10/108 the canvas's racing stripe takes (PRD §37:
/// "run a dyed racing stripe along the lower edge").
pub(crate) fn title_height(height: f32) -> f32 {
    height - stripe_height(height)
}

/// How many drawing operations one plate paints for `form` and `cut` at
/// `density`: a bounded proxy (at most [`MAX_PRIMITIVES`]), never a timing. The
/// expanded plate counts its own fill and outline, the number panel, each
/// livery stroke, each bar, the numeral's shaped line, each racing-stripe track
/// and each tick; the folded tab counts the racing panel and each grid cell.
#[cfg(test)]
pub(crate) fn primitive_count(form: u8, cut: u8, density: super::display::Density) -> usize {
    let f = usize::from(clamped_form(form));
    let tracks = usize::from(clamped_cut(cut)) + 1;
    let bars = BARS[f];
    match density {
        super::display::Density::Expanded => 2 + 1 + livery(form).len() + bars + 1 + tracks + TICKS,
        super::display::Density::Tab => 1 + bars * tracks,
    }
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
    /// the plate, as the Atlas canvas fills the badge (`width: 100%; height:
    /// 100%`). A plate grown for larger text stretches the canvas with it, so
    /// the number panel and livery keep running from the plate's top to the
    /// racing stripe's lower edge (AX-02).
    pub(crate) fn expanded(area: Rect) -> Self {
        Self {
            x: area.left,
            y: area.top,
            ux: area.width() / CANVAS_WIDTH,
            uy: area.height() / CANVAS_HEIGHT,
        }
    }

    /// The folded tab's frame: the sheet's 26 × 26 mini canvas in the tab's
    /// 26 px art box, one unit per logical pixel.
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

/// The art canvas in the expanded plate: the whole plate, which this treatment
/// draws itself with its cut leading edge (the badge's own border is not drawn
/// for it).
pub(crate) fn art_box(rect: Rect) -> Rect {
    rect
}

/// The art box in the folded tab: the 26 px grid box at the tab's leading
/// inset, on the physical left in every locale (PRD §37).
pub(crate) fn tab_box(rect: Rect, metrics: Metrics) -> Rect {
    Rect::new(
        rect.left + metrics.inset,
        rect.top + (rect.height() - metrics.mark) / 2.,
        metrics.mark,
        metrics.mark,
    )
}

/// The off-white stock for a session's wash, before AX-02's contrast pass: the
/// Atlas `newInk` stock `#f6f6ef` with 16% of the dye mixed in Full colour,
/// and the mapped dye mixed 86% to white in Mono and Tinted so Mono stays
/// neutral and Tinted stays one ramp. The stock field is the ground itself:
/// the grid box carries no separate stock over the plate.
pub(crate) fn stock(wash: Wash, mode: ColorMode, field: Field) -> Wash {
    let ground = match (field, mode) {
        (Field::Pale, ColorMode::Full) => palette::blend(STOCK, wash.mark, STOCK_SHARE),
        (Field::Pale, ColorMode::Monochrome | ColorMode::Tinted) => {
            palette::blend(wash.mark, 0xffffff, MODE_STOCK_SHARE)
        }
        (Field::Deep, _) => wash.ground,
    };
    Wash {
        ground,
        stock: ground,
        ..wash
    }
}
