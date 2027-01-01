// ABOUTME: Palace's art (Atlas volumeArt ix = 17, treatment 33): the 390 × 117 stepped marquee plate, its frames, fan bars, chasing bulbs and folded fan.
// ABOUTME: Data and plain geometry: the Atlas volume study, the stepped outline, the marquee frames, the fans, the bulbs, the folded fan and the inks.

//! Treatment 33, Palace (D3.33, issue #1997): a 390 × 117 px plate following
//! the Atlas `volumeArt` prototype's `ix = 17` branch (`volume[17]`,
//! `k = 32`, CSS class `.folio.t32`, so the canvas is 390 × 117 at one unit per
//! logical pixel with no stretch) and its CSS clip-path: the stepped marquee
//! outline `polygon(0 16%, 13% 16%, 18% 0, 83% 0, 88% 16%, 100% 16%, 100% 84%,
//! 88% 84%, 83% 100%, 18% 100%, 13% 84%, 0 84%)`.
//!
//! The expanded plate follows that branch in the Atlas's painting order:
//!
//! - **Marquee frames**: `for n = 0..=C` — `1 + C` nested frames — each a
//!   closed stroked polygon of twelve corners with `x = 8 + 6n`,
//!   `y = 24 + 5n` and `top = 6 + 4n`: `(x, y)`, `(51 + 5n, y)`,
//!   `(74 + 5n, top)`, `(316 − 5n, top)`, `(339 − 5n, y)`, `(W − x, y)`,
//!   `(W − x, H − y)`, `(339 − 5n, H − y)`, `(316 − 5n, H − top)`,
//!   `(74 + 5n, H − top)`, `(51 + 5n, H − y)`, `(x, H − y)` and back to
//!   `(x, y)`. The outer frame (`n = 0`) is stroked 2 units wide and every
//!   inner frame 1 unit. Every frame lies inside the stepped clip-path, so the
//!   outline is drawn directly and no shape needs clipping.
//! - **Fan bars**: at `x = 46` and `x = 344`, `j = −2..=2`, a rectangle
//!   rotated about `(x, 58)` by `j · 0.07` radians (positive clockwise, y down):
//!   `box(−1 + 5j, −22 + |j + 2 − F| · 5, 3, 44 − 10 · |j + 2 − F|)`. The
//!   tallest bar is the one at `j = F − 2`.
//! - **Words**: the host line centred at x = 195 with baseline y = 64 at 47 px
//!   (maximum 254 px) above the project and ordinal line centred at x = 195
//!   with baseline y = 87 at 13 px (maximum 218 px). The host is drawn at
//!   [`HOST_SCALE`] (`47 / 13`) of the body, the lower line at
//!   [`PROJECT_SCALE`] (the body itself), `23` px of baseline span less the
//!   13 px line leaves the [`LINE_GAP`] of 10 px the shared model's column
//!   centres.
//! - **Bulbs**: 29 bulbs a row along `y = 16` and `y = H − 16 = 101`, centred at
//!   `(83 + 8j, y)`, radius `2.25` when `(floor(8t) + j + F) % 5 = 0` and `1.1`
//!   otherwise, drawn after the frames and the fans. Eight steps a second.
//!
//! `F` (`id`) sets the fan heights, the folded fan and the chase phase; `C`
//! (`cut`) sets the number of marquee frames and the folded tab's dark
//! crossbands. `D` is not read: the plate draws from `F`, `C` and the clock
//! alone.
//!
//! The marquee, the fan bars and the bulbs all take one colour, the Atlas
//! `col = lum(A) > .26 ? A : F`: the dyed accent `A` when its luminance clears
//! [`ACCENT_LUMINANCE_GATE`], else the ink `F`.
//!
//! Inks follow the Atlas `volumeInk` for `k = 32`: the row is `#211c27 #f8e6b7
//! #ebc06d #8de2cf #d29158` (paper, ink, a, b, y) with `dark = true` because
//! `luminance(#211c27) < .32`, so this is a dark study in both themes and
//! `light = ink` (`L = F`), `deep = paper` (`D = P`). In Full colour the paper
//! is `mix(#211c27, dye, .28)`, the ink `mix(#f8e6b7, dye, .11)`, the accent
//! `mix(soft, #ebc06d, .14)` and the companion `mix(dye, #8de2cf, .22)` with
//! `soft = mix(dye, white, .52)`; the row's `y` stop mixes the reading's second
//! ink 45% into `#d29158`. This branch paints neither `b` nor `y`: they live in
//! the volume model and the ink proof alone. `k = 32` is not in the Atlas
//! theme-nudge list `[15, 16, 20, 24, 30]`, so no nudge applies. Mono and
//! Tinted map each study stop through [`mode_stop`] before the blends and keep
//! the shared model's mapped deep ground for the stock, as Fair Isle and
//! Breakwater do. The study is dark, so [`Field::Deep`](palette::Field::Deep)
//! is its field.
//!
//! Motion: only the bulbs chase, at eight steps a second
//! (`floor(8t) mod 5` on each bulb's own phase). The frames, the fans and the
//! words stand still. A plate that may not animate (ID-05, MT-02) stands at
//! step zero, and the folded tab never reads a clock.
//!
//! The folded tab is the Atlas 28 × 28 mini canvas scaled into the 26 px art
//! box: for `i = 0..5` a bar `box(2 + 5i, 2 + |i − F| · 4, 3, 24 − |i − F| · 4)`
//! in the held accent `A`, then for `j = 0..C` a dark crossband
//! `box(0, 19 − 5j, 28, 3)` in the paper `P` (the reading's ground), and the
//! CSS `.folio.mini.t32` 1 px accent outline inset 3 units, drawn last over
//! the bars and bands as CSS outlines paint over their element.
//!
//! Deviations from the Atlas canvas, all recorded for review:
//!
//! - **AX-02 contrast floors.** The Atlas's `A` and `F` can fall below the
//!   shared 3:1 graphic floor over the dyed paper, so [`light_ink`] holds the
//!   painted ink `F`, [`marquee_ink`] holds the chosen `col`, and [`mini_ink`]
//!   holds the folded tab's accent to
//!   [`GRAPHIC_CONTRAST`](palette::GRAPHIC_CONTRAST) over the reading's ground
//!   before painting. Text, muted, edge and dye floors come from the shared
//!   [`Reading`].
//! - **Text path.** The Atlas sets the host in its `Bod` display face and the
//!   lower line in its `Data` face, uppercased, with the ordinal as `num2`.
//!   The app draws the model's own parts — the host line in the configured
//!   mono face at [`HOST_SCALE`], the fitted project in the configured project
//!   face at the body size and semibold weight, the `"   /   "` separator and
//!   the model's `#n` ordinal in the mono face — through the shared reading's
//!   text inks rather than the Atlas `F` ink, and prints no `Role::Code` on the
//!   expanded plate, as Afterimage does.
//! - **Text room.** The host is elided to the Atlas 254 px maximum width and
//!   the project to the 218 px lower line less the separator and the ordinal
//!   ([`TEXT_LEAD`] and [`TEXT_TRAIL`] are the 218 px column's 86 px margins),
//!   both centred on x = 195 by the shared measure step.
//! - **Vertical text.** The two lines are centred as a column with the 10 px
//!   line gap inside the plate's [`V_PAD`] margin, so a plate grown for larger
//!   text (AX-02) centres the column and every word stays inside.
//! - **Stacking.** The words are nodes above the canvas, so the bulbs, fans
//!   and frames never overprint the title or the host line.
//! - **Clip-path and corners.** The Atlas `.folio:not(.mini)` base 4 px
//!   border-radius is not applied, as Broadside does: the stepped clip-path
//!   polygon is the plate's one outline ([`plate_outline`]), so every unclipped
//!   corner is square.
//! - **Fold.** The folded tab keeps the shared 148 × 32 geometry and the base
//!   `.folio.mini` 5 px corners (`t32` is in neither the zero nor the pill
//!   group), scaling the 28-unit mini canvas into a 26 px art box.

use std::sync::OnceLock;
use std::time::Instant;

use spaceport_settings::contrast::{ink_on_chrome, luminance};
use spaceport_settings::{ColorMode, Theme, Tint};

use super::display::{Density, Metrics};
use super::measure::Rect;
use super::palette::{self, Field, Reading, Wash};

/// The painted plate — the stepped outline, the marquee frames, the two five-bar
/// fans, the chasing bulbs and the folded fan — lives beside this file in
/// `paint.rs`, so the model here holds no GPUI type.
mod paint;

pub(crate) use paint::body;

/// The treatment ID Palace draws (D3.33, issue #1997).
pub(crate) const TREATMENT: u8 = 33;

/// The size the lower project and ordinal line is shaped at, against the
/// body's `text_size`: the Atlas draws the lower line at 13 px, the body's own
/// baseline.
pub(crate) const PROJECT_SCALE: f32 = 1.;

/// The Atlas host's 47 px against its 13 px lower line, [`HOST_SCALE`] times
/// the body.
pub(crate) const HOST_SIZE: f32 = 47.;
pub(crate) const LINE_SIZE: f32 = 13.;
pub(crate) const HOST_SCALE: f32 = HOST_SIZE / LINE_SIZE;

/// The plate the sheet draws on (Atlas `volumeArt` canvas `volume[17]`).
pub(crate) const PLATE_WIDTH: f32 = 390.;
pub(crate) const PLATE_HEIGHT: f32 = 117.;

/// The sheet's canvas is the plate's own pixels: 390 × 117, one unit per
/// logical pixel.
pub(crate) const CANVAS_WIDTH: f32 = PLATE_WIDTH;
pub(crate) const CANVAS_HEIGHT: f32 = PLATE_HEIGHT;

/// Where the two centred lines stand on the sheet: both centred at x = 195,
/// the host baseline at y = 64 and the lower line's baseline at y = 87 (Atlas
/// `center(h, W/2, 64, 47, 'Bod', F, 254)` and
/// `center(cap + '   /   ' + num2, W/2, 87, 13, 'Data', F, 218)`).
pub(crate) const TEXT_CENTRE_X: f32 = 195.;
pub(crate) const HOST_BASELINE: f32 = 64.;
pub(crate) const LINE_BASELINE: f32 = 87.;

/// The Atlas maximum widths of the two lines: the host's own 254 px ceiling and
/// the lower line's 218 px column, the tighter of the two.
pub(crate) const HOST_MAX_WIDTH: f32 = 254.;
pub(crate) const LINE_MAX_WIDTH: f32 = 218.;

/// The separator between the project and the ordinal on the lower line
/// (`cap + '   /   ' + num2`).
pub(crate) const SEPARATOR: &str = "   /   ";

/// The room the lower line's 218 px maximum takes from the plate's edges: its
/// left at x = 195 − 109 = 86 and its right at x = 195 + 109 = 304, leaving
/// 86 px on the trailing edge.
pub(crate) const TEXT_LEAD: f32 = TEXT_CENTRE_X - LINE_MAX_WIDTH / 2.;
pub(crate) const TEXT_TRAIL: f32 = PLATE_WIDTH - TEXT_CENTRE_X - LINE_MAX_WIDTH / 2.;

/// The padding the expanded plate keeps above and below its two lines when it
/// grows, so a plate grown for larger text never clips them (AX-02).
pub(crate) const V_PAD: f32 = 12.;

/// The plate's 1 px outline, which the plate layer strokes instead of the
/// badge's own border: the clipped plate is the badge's shape.
pub(crate) const BORDER: f32 = 1.;

/// The gap between the host line and the lower line: the Atlas baselines are
/// 23 px apart (64 to 87) and the lower line box is [`LINE_SIZE`] tall at the
/// sheet's size, leaving 10 px between the two line boxes.
pub(crate) const BASELINE_SPAN: f32 = LINE_BASELINE - HOST_BASELINE;
pub(crate) const LINE_GAP: f32 = BASELINE_SPAN - LINE_SIZE;

/// The stepped `.folio.t32` clip-path's fractions:
/// `polygon(0 16%, 13% 16%, 18% 0, 83% 0, 88% 16%, 100% 16%, 100% 84%,
/// 88% 84%, 83% 100%, 18% 100%, 13% 84%, 0 84%)`.
pub(crate) const OUTLINE_STEP_X: f32 = 0.13;
pub(crate) const OUTLINE_NOTCH_X: f32 = 0.18;
pub(crate) const OUTLINE_TOP_TRAIL_X: f32 = 0.83;
pub(crate) const OUTLINE_STEP_TRAIL_X: f32 = 0.88;
pub(crate) const OUTLINE_STEP_Y: f32 = 0.16;
pub(crate) const OUTLINE_FOOT_Y: f32 = 0.84;

/// Palace's expanded plate: 390 × 117 with its own stepped clip-path, a 10 px
/// line gap and no mark beside the text, because the frames, fans and bulbs are
/// the plate's own canvas. The Atlas `.folio:not(.mini)` base 4 px
/// border-radius is not applied (the clip-path polygon is the plate's one
/// outline), so the unclipped corners are square. The width is fixed, so the
/// narrowest and widest plates are one.
pub(crate) const EXPANDED: Metrics = Metrics {
    corners_bottom_right: 0.,
    corners_left: 0.,
    corners_right: 0.,
    gap: LINE_GAP,
    height: PLATE_HEIGHT,
    inset: TEXT_LEAD,
    mark: 0.,
    mark_gap: 0.,
    narrowest: PLATE_WIDTH,
    width: PLATE_WIDTH,
    widest: PLATE_WIDTH,
};

/// Palace's folded tab: 32 px tall, the Atlas `.folio.mini` base 5 px corners
/// (`t32` is in neither the zero nor the pill group), with the sheet's 28 × 28
/// mini canvas drawn into the 26 px art box that leads the initials, host,
/// ordinal and code.
pub(crate) const TAB: Metrics = Metrics {
    corners_bottom_right: 5.,
    corners_left: 5.,
    corners_right: 5.,
    gap: 7.,
    height: 32.,
    inset: 8.,
    mark: 26.,
    mark_gap: 7.,
    narrowest: 112.,
    width: 148.,
    widest: 240.,
};

/// The Atlas's 28 × 28 mini canvas for the volume studies (`W = mini ? 28 : …`).
pub(crate) const MINI_BOX: f32 = 28.;

/// How many points a disc is sampled into.
pub(crate) const CIRCLE_SAMPLES: usize = 64;

/// The marquee frames: `for (n = 0; n <= cut; n++)` with `x = 8 + 6n`,
/// `y = 24 + 5n` and `top = 6 + 4n`; the frame's four inner corners sit at the
/// fixed x bases 51, 74, 316 and 339, nudged by 5n toward the middle. The outer
/// frame is stroked 2 units wide and every inner frame 1 unit.
pub(crate) const MARQUEE_X_BASE: f32 = 8.;
pub(crate) const MARQUEE_X_STEP: f32 = 6.;
pub(crate) const MARQUEE_Y_BASE: f32 = 24.;
pub(crate) const MARQUEE_Y_STEP: f32 = 5.;
pub(crate) const MARQUEE_TOP_BASE: f32 = 6.;
pub(crate) const MARQUEE_TOP_STEP: f32 = 4.;
pub(crate) const MARQUEE_SLOPE_STEP: f32 = 5.;
pub(crate) const MARQUEE_LEAD_X: f32 = 51.;
pub(crate) const MARQUEE_NOTCH_X: f32 = 74.;
pub(crate) const MARQUEE_TOP_TRAIL_X: f32 = 316.;
pub(crate) const MARQUEE_TRAIL_X: f32 = 339.;
pub(crate) const MARQUEE_OUTER_WIDTH: f32 = 2.;
pub(crate) const MARQUEE_INNER_WIDTH: f32 = 1.;
/// The innermost frame index: the four cuts draw frames `0..=C`, so an
/// arithmetic frame index clamps at three.
pub(crate) const MARQUEE_MAX_FRAME: u8 = 3;

/// The two five-bar fans: `x` in `{46, 344}`, `j = −2..=2`, rotated about
/// `(x, 58)` by `j · 0.07` radians, each bar `box(−1 + 5j, −22 + |j + 2 − F| · 5,
/// 3, 44 − 10 · |j + 2 − F|)`.
pub(crate) const FAN_XS: [f32; 2] = [46., 344.];
pub(crate) const FAN_Y: f32 = 58.;
pub(crate) const FAN_BARS: i32 = 5;
pub(crate) const FAN_BASE_X: f32 = -1.;
pub(crate) const FAN_STEP_X: f32 = 5.;
pub(crate) const FAN_BASE_Y: f32 = -22.;
pub(crate) const FAN_STEP_Y: f32 = 5.;
pub(crate) const FAN_BAR_WIDTH: f32 = 3.;
pub(crate) const FAN_BAR_HEIGHT: f32 = 44.;
pub(crate) const FAN_HEIGHT_STEP: f32 = 10.;
pub(crate) const FAN_ROTATION: f32 = 0.07;

/// The chase of bulbs: `j = 0..29` at `(83 + 8j, 16)` and `(83 + 8j, H − 16)`,
/// lit (`2.25`) when `(floor(8t) + j + F) % 5 = 0` and `1.1` otherwise.
pub(crate) const BULB_COUNT: usize = 29;
pub(crate) const BULB_X_BASE: f32 = 83.;
pub(crate) const BULB_PITCH: f32 = 8.;
pub(crate) const BULB_ROW_TOP: f32 = 16.;
pub(crate) const BULB_ROW_BOTTOM: f32 = PLATE_HEIGHT - 16.;
pub(crate) const BULB_ROWS: [f32; 2] = [BULB_ROW_TOP, BULB_ROW_BOTTOM];
pub(crate) const BULB_LIT_RADIUS: f32 = 2.25;
pub(crate) const BULB_DIM_RADIUS: f32 = 1.1;
pub(crate) const BULB_CYCLE: u32 = 5;
pub(crate) const BULB_RATE: f64 = 8.;

/// The folded tab's mini canvas: five bars `box(2 + 5i, 2 + |i − F| · 4, 3,
/// 24 − |i − F| · 4)` in the accent, then `C` dark crossbands
/// `box(0, 19 − 5j, 28, 3)` in the paper, and the 1 px accent outline inset
/// 3 units (Atlas `.folio.mini.t32`).
pub(crate) const MINI_BAR_COUNT: usize = 5;
pub(crate) const MINI_BAR_X: f32 = 2.;
pub(crate) const MINI_BAR_PITCH: f32 = 5.;
pub(crate) const MINI_BAR_Y: f32 = 2.;
pub(crate) const MINI_BAR_DROP: f32 = 4.;
pub(crate) const MINI_BAR_WIDTH: f32 = 3.;
pub(crate) const MINI_BAR_HEIGHT: f32 = 24.;
pub(crate) const MINI_BAND_Y: f32 = 19.;
pub(crate) const MINI_BAND_PITCH: f32 = 5.;
pub(crate) const MINI_BAND_WIDTH: f32 = 28.;
pub(crate) const MINI_BAND_HEIGHT: f32 = 3.;
pub(crate) const MINI_OUTLINE_INSET: f32 = 3.;
pub(crate) const MINI_OUTLINE_WIDTH: f32 = 1.;

/// The Atlas's volume study palette for `k = 32`, in the table's order: paper,
/// ink, a, b and y (`'211c27 f8e6b7 ebc06d 8de2cf d29158'`).
pub(crate) const STUDY_PAPER: u32 = 0x0021_1C27;
pub(crate) const STUDY_INK: u32 = 0x00F8_E6B7;
pub(crate) const STUDY_A: u32 = 0x00EB_C06D;
/// The companion `b` the Atlas volume model derives; this branch paints no `b`
/// stop, so only the model proof reads it.
#[cfg(test)]
pub(crate) const STUDY_B: u32 = 0x008D_E2CF;
/// The fifth stop the Atlas volume model derives; this branch paints no `y`
/// stop, so only the model proof reads it.
#[cfg(test)]
pub(crate) const STUDY_Y: u32 = 0x00D2_9158;

/// How far the session's dye mixes into the study's dark stock and ink (Atlas
/// `volumeInk` for `k = 32` on its dark stock: paper `mix(paper, dye, .28)`,
/// ink `mix(ink, dye, .11)`).
pub(crate) const PAPER_DYE_SHARE: f32 = 0.28;
pub(crate) const INK_DYE_SHARE: f32 = 0.11;
/// How far the soft ink mixes the dye toward white (Atlas `p.b`).
pub(crate) const SOFT_SHARE: f32 = 0.52;
/// How far the session's inks mix into the study's stops (Atlas `volumeInk` on
/// the dark stock: `a = mix(soft, a, .14)`, `b = mix(dye, b, .22)`,
/// `y = mix(other, y, .45)`).
pub(crate) const A_SHARE: f32 = 0.14;
#[cfg(test)]
pub(crate) const B_SHARE: f32 = 0.22;
#[cfg(test)]
pub(crate) const Y_SHARE: f32 = 0.45;

/// The Atlas `col = lum(A) > .26 ? A : F` gate: the marquee, fans and bulbs
/// take the dyed accent while its luminance is over this, and the ink otherwise.
pub(crate) const ACCENT_LUMINANCE_GATE: f32 = 0.26;

/// The Atlas theme-nudge list is `[15, 16, 20, 24, 30]`; `k = 32` is not in it,
/// so the stock stays the same in both interface themes.
#[cfg(test)]
pub(crate) const THEME_NUDGE_LIST: [u8; 5] = [15, 16, 20, 24, 30];

/// The drawing operations one expanded plate paints, at most: the plate's own
/// fill and edge, the `1 + C` marquee frames, the ten fan bars and the 58
/// bulbs. An explicit bounded proxy, not a frame time — the native frame and
/// GPU cost stays owed on #1384.
#[cfg(test)]
pub(crate) const MAX_PRIMITIVES: usize =
    2 + 1 + 3 + FAN_XS.len() * FAN_BARS as usize + BULB_COUNT * BULB_ROWS.len();

/// How many draw operations one plate paints for `density`: the expanded plate
/// paints its fill and edge, `1 + C` frames, ten fan bars and 58 bulbs; the
/// folded tab paints its five bars, `C` crossbands and the inset outline. A
/// bounded proxy, never a timing.
#[cfg(test)]
pub(crate) fn primitive_count(form: u8, cut: u8, density: Density) -> usize {
    let _ = clamped_form(form);
    let cut = usize::from(clamped_cut(cut));
    match density {
        Density::Expanded => {
            2 + 1 + cut + FAN_XS.len() * FAN_BARS as usize + BULB_COUNT * BULB_ROWS.len()
        }
        Density::Tab => MINI_BAR_COUNT + cut + 1,
    }
}

/// `F`'s clamped index: past the study's five forms the first is read.
pub(crate) fn clamped_form(form: u8) -> u8 {
    if form < 5 { form } else { 0 }
}

/// `C`'s clamped index: past the study's four cuts the first is read.
pub(crate) fn clamped_cut(cut: u8) -> u8 {
    if cut < 4 { cut } else { 0 }
}

/// The plate's clip-path outline in the plate's own pixels:
/// `polygon(0 16%, 13% 16%, 18% 0, 83% 0, 88% 16%, 100% 16%, 100% 84%,
/// 88% 84%, 83% 100%, 18% 100%, 13% 84%, 0 84%)`.
pub(crate) fn plate_outline(width: f32, height: f32) -> [(f32, f32); 12] {
    [
        (0., height * OUTLINE_STEP_Y),
        (width * OUTLINE_STEP_X, height * OUTLINE_STEP_Y),
        (width * OUTLINE_NOTCH_X, 0.),
        (width * OUTLINE_TOP_TRAIL_X, 0.),
        (width * OUTLINE_STEP_TRAIL_X, height * OUTLINE_STEP_Y),
        (width, height * OUTLINE_STEP_Y),
        (width, height * OUTLINE_FOOT_Y),
        (width * OUTLINE_STEP_TRAIL_X, height * OUTLINE_FOOT_Y),
        (width * OUTLINE_TOP_TRAIL_X, height),
        (width * OUTLINE_NOTCH_X, height),
        (width * OUTLINE_STEP_X, height * OUTLINE_FOOT_Y),
        (0., height * OUTLINE_FOOT_Y),
    ]
}

/// How many marquee frames `cut` draws: `1 + C`, clamped to the four cuts the
/// study carries.
pub(crate) fn marquee_frame_count(cut: u8) -> u8 {
    clamped_cut(cut) + 1
}

/// The stroke width of marquee frame `n`: `n ? 1 : 2`, so the outer frame is
/// two units wide and every inner frame one.
pub(crate) fn marquee_width(n: u8) -> f32 {
    if n == 0 {
        MARQUEE_OUTER_WIDTH
    } else {
        MARQUEE_INNER_WIDTH
    }
}

/// The `n`th marquee frame's closed polygon, its closing point repeating the
/// first: `x = 8 + 6n`, `y = 24 + 5n`, `top = 6 + 4n` on the 390 × 117 sheet.
/// Out-of-range frames clamp to the innermost, as out-of-range cuts clamp to
/// the first design.
pub(crate) fn marquee_frame(n: u8) -> [(f32, f32); 13] {
    let n = n.min(MARQUEE_MAX_FRAME);
    let shift = MARQUEE_SLOPE_STEP * f32::from(n);
    let x = MARQUEE_X_BASE + MARQUEE_X_STEP * f32::from(n);
    let y = MARQUEE_Y_BASE + MARQUEE_Y_STEP * f32::from(n);
    let top = MARQUEE_TOP_BASE + MARQUEE_TOP_STEP * f32::from(n);
    let lead = MARQUEE_LEAD_X + shift;
    let notch = MARQUEE_NOTCH_X + shift;
    let top_trail = MARQUEE_TOP_TRAIL_X - shift;
    let trail = MARQUEE_TRAIL_X - shift;
    let right = PLATE_WIDTH - x;
    let foot = PLATE_HEIGHT - y;
    let foot_top = PLATE_HEIGHT - top;
    [
        (x, y),
        (lead, y),
        (notch, top),
        (top_trail, top),
        (trail, y),
        (right, y),
        (right, foot),
        (trail, foot),
        (top_trail, foot_top),
        (notch, foot_top),
        (lead, foot),
        (x, foot),
        (x, y),
    ]
}

/// The height of the fan bar `j` for `form`: `44 − 10 · |j + 2 − F|`, so the
/// tallest bar stands at `j = F − 2`.
pub(crate) fn fan_height(form: u8, j: i32) -> f32 {
    let j = j.clamp(-2, 2);
    let drop = (j + 2 - i32::from(clamped_form(form))).abs();
    (FAN_BAR_HEIGHT - FAN_HEIGHT_STEP * drop as f32).max(0.)
}

/// One fan bar on the `x` side for `j`: the rectangle
/// `box(−1 + 5j, −22 + |j + 2 − F| · 5, 3, 44 − 10 · |j + 2 − F|)` rotated about
/// `(x, 58)` by `j · 0.07` radians (positive clockwise, y down), as its four
/// corners in the sheet's canvas.
pub(crate) fn fan_bar(form: u8, x: f32, j: i32) -> [(f32, f32); 4] {
    let j = j.clamp(-2, 2);
    let index = j + 2;
    let drop = (index - i32::from(clamped_form(form))).abs();
    let left = FAN_BASE_X + FAN_STEP_X * j as f32;
    let top = FAN_BASE_Y + FAN_STEP_Y * drop as f32;
    let height = fan_height(form, j);
    let angle = FAN_ROTATION * j as f32;
    let (sin, cos) = angle.sin_cos();
    let turn = |local_x: f32, local_y: f32| {
        (
            x + local_x * cos - local_y * sin,
            FAN_Y + local_x * sin + local_y * cos,
        )
    };
    [
        turn(left, top),
        turn(left + FAN_BAR_WIDTH, top),
        turn(left + FAN_BAR_WIDTH, top + height),
        turn(left, top + height),
    ]
}

/// Both fans' ten bars for `form`: at `x = 46` and `x = 344`, `j = −2..=2`.
pub(crate) fn fan_bars(form: u8) -> Vec<[(f32, f32); 4]> {
    let mut bars = Vec::with_capacity(FAN_XS.len() * FAN_BARS as usize);
    for x in FAN_XS {
        for j in -2..=2 {
            bars.push(fan_bar(form, x, j));
        }
    }
    bars
}

/// The `j`th bulb's centre on `row` (`0` for `y = 16`, `1` for `y = 101`):
/// `(83 + 8j, y)`; out-of-range indices clamp to the row's last bulb.
pub(crate) fn bulb_centre(j: usize, row: usize) -> (f32, f32) {
    let j = j.min(BULB_COUNT - 1);
    let row = row.min(BULB_ROWS.len() - 1);
    (BULB_X_BASE + BULB_PITCH * j as f32, BULB_ROWS[row])
}

/// Whether bulb `j` is lit at `step`: `(step + j + F) % 5 = 0`.
pub(crate) fn bulb_lit(step: u32, form: u8, j: usize) -> bool {
    let j = j.min(BULB_COUNT - 1) as u64;
    (u64::from(step) + j + u64::from(clamped_form(form))).is_multiple_of(u64::from(BULB_CYCLE))
}

/// A bulb's radius at `step`: `2.25` while lit, `1.1` otherwise.
pub(crate) fn bulb_radius(step: u32, form: u8, j: usize) -> f32 {
    if bulb_lit(step, form, j) {
        BULB_LIT_RADIUS
    } else {
        BULB_DIM_RADIUS
    }
}

/// When this process first drew a Palace plate: one clock across every window
/// and every repaint.
fn epoch() -> Instant {
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    *EPOCH.get_or_init(crate::motion::now)
}

/// The chase's step at `elapsed` seconds: `floor(8 · elapsed)`, so the chase
/// advances eight steps a second.
pub(crate) fn step_at(elapsed: f64) -> u32 {
    if !elapsed.is_finite() || elapsed <= 0. {
        return 0;
    }
    (elapsed * BULB_RATE).floor() as u32
}

/// The chase's step now: zero where the plate may not animate (ID-05, MT-02)
/// or on the folded tab, which never reads a clock, and `floor(8t)` otherwise.
pub(crate) fn step(animates: bool, density: Density) -> u32 {
    if !animates || density != Density::Expanded {
        return 0;
    }
    let elapsed = crate::motion::now()
        .saturating_duration_since(epoch())
        .as_secs_f64();
    step_at(elapsed)
}

/// The `i`th folded bar's rectangle on the 28-unit mini canvas:
/// `box(2 + 5i, 2 + |i − F| · 4, 3, 24 − |i − F| · 4)` as `(x, y, width,
/// height)`; out-of-range indices clamp to the last bar.
pub(crate) fn mini_bar(form: u8, i: usize) -> (f32, f32, f32, f32) {
    let i = i.min(MINI_BAR_COUNT - 1);
    let drop = (i as i32 - i32::from(clamped_form(form))).abs() as f32 * MINI_BAR_DROP;
    (
        MINI_BAR_X + MINI_BAR_PITCH * i as f32,
        MINI_BAR_Y + drop,
        MINI_BAR_WIDTH,
        MINI_BAR_HEIGHT - drop,
    )
}

/// The `j`th folded crossband's rectangle on the 28-unit mini canvas:
/// `box(0, 19 − 5j, 28, 3)` as `(x, y, width, height)`.
pub(crate) fn mini_band(j: usize) -> (f32, f32, f32, f32) {
    (
        0.,
        MINI_BAND_Y - MINI_BAND_PITCH * j as f32,
        MINI_BAND_WIDTH,
        MINI_BAND_HEIGHT,
    )
}

/// The `C` dark crossbands of the folded tab, `j = 0..C`, as `(x, y, width,
/// height)` rectangles on the mini canvas.
pub(crate) fn mini_bands(cut: u8) -> Vec<(f32, f32, f32, f32)> {
    (0..usize::from(clamped_cut(cut))).map(mini_band).collect()
}

/// The folded tab's inset accent outline: the 1 px rect inset 3 units from the
/// 28 × 28 canvas (Atlas `.folio.mini.t32 { outline: 1px solid var(--a);
/// outline-offset: -3px }`), as a closed polygon.
pub(crate) fn mini_outline() -> [(f32, f32); 5] {
    let lead = MINI_OUTLINE_INSET;
    let trail = MINI_BOX - MINI_OUTLINE_INSET;
    [
        (lead, lead),
        (trail, lead),
        (trail, trail),
        (lead, trail),
        (lead, lead),
    ]
}

/// A full circle of `radius` about `centre`, sampled [`CIRCLE_SAMPLES`] times
/// from angle zero, in the sheet's canvas.
pub(crate) fn circle_points(centre: (f32, f32), radius: f32) -> Vec<(f32, f32)> {
    (0..CIRCLE_SAMPLES)
        .map(|sample| {
            let turn = std::f32::consts::TAU * sample as f32 / CIRCLE_SAMPLES as f32;
            (
                centre.0 + radius * turn.cos(),
                centre.1 + radius * turn.sin(),
            )
        })
        .collect()
}

/// The tint hue a wash means: the custom colour, or the theme's accent for
/// [`Tint::Theme`], as the palette reads it.
pub(crate) fn hue(tint: Tint, theme: &Theme) -> u32 {
    match tint {
        Tint::Custom(colour) => colour,
        Tint::Theme => theme.primary(),
    }
}

/// The pigment `colour` mapped into `mode`'s ramp: unchanged in Full colour,
/// the neutral value in Monochrome and `hue`'s ramp in Tinted (VS-06), so the
/// Atlas ink stop leaves no hue in a monochrome plate.
pub(crate) fn mode_stop(colour: u32, mode: ColorMode, hue: u32) -> u32 {
    match mode {
        ColorMode::Full => colour,
        ColorMode::Monochrome => palette::neutral(colour),
        ColorMode::Tinted => palette::tinted(colour, hue),
    }
}

/// The soft ink: the dye mixed 52% toward white, the Atlas `p.b`.
pub(crate) fn soft(reading: Reading) -> u32 {
    palette::blend(reading.mark, 0xffffff, SOFT_SHARE)
}

/// The study's paper for `dye` in Full colour: `mix(#211c27, dye, .28)` (Atlas
/// `volumeInk` on the dark stock; `k = 32` is not in the Atlas theme-nudge
/// list, so no theme nudge applies).
pub(crate) fn paper(dye: u32) -> u32 {
    palette::blend(STUDY_PAPER, dye, PAPER_DYE_SHARE)
}

/// The plate's stock for a session's wash, before AX-02's contrast pass: the
/// Atlas `volumeInk` for `k = 32` stands on its own dark paper in Full colour
/// (`mix(#211c27, dye, .28)`) and keeps the shared model's mapped deep ground
/// in Mono and Tinted. The stock field is the plate itself: the field shows
/// the stock around its frames and fans.
pub(crate) fn stock(wash: Wash, mode: ColorMode, field: Field) -> Wash {
    let ground = match (field, mode) {
        (Field::Deep, ColorMode::Full) => paper(wash.mark),
        (Field::Deep, ColorMode::Monochrome | ColorMode::Tinted) => wash.ground,
        (Field::Pale, _) => wash.ground,
    };
    Wash {
        ground,
        stock: ground,
        ..wash
    }
}

/// The study's ink `F` for `reading` in `mode`: `mix(#f8e6b7, dye, .11)`, with
/// the study's ink stop mapped into the colour mode first.
pub(crate) fn ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    palette::blend(mode_stop(STUDY_INK, mode, hue), reading.mark, INK_DYE_SHARE)
}

/// The dyed accent `A` the marquee, the fans and the folded tab take:
/// `mix(soft, #ebc06d, .14)` on the dark stock, with the study's stop mapped
/// into the colour mode first.
pub(crate) fn accent_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    palette::blend(soft(reading), mode_stop(STUDY_A, mode, hue), A_SHARE)
}

/// The companion `B` the Atlas volume model derives despite Palace painting no
/// `b` stop: `mix(dye, #8de2cf, .22)` on the dark stock.
#[cfg(test)]
pub(crate) fn companion_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    palette::blend(reading.mark, mode_stop(STUDY_B, mode, hue), B_SHARE)
}

/// The accent `Y` the Atlas volume model derives despite Palace painting no
/// `y` stop: `mix(second ink, #d29158, .45)` on the dark stock.
#[cfg(test)]
pub(crate) fn accent_y(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    palette::blend(reading.contour, mode_stop(STUDY_Y, mode, hue), Y_SHARE)
}

/// `colour` held to the target contrast over the plate `reading` paints: AX-02
/// moves a stop only as far as the floor needs.
pub(crate) fn held(colour: u32, reading: Reading, target: f32) -> u32 {
    ink_on_chrome(colour, [reading.ground; 3], target)
}

/// The ink `F`, held to the graphic floor over the paper: the fallback the
/// Atlas `col` rule selects when the accent is dimmer than the `.26` gate.
/// Test-only, because from full colour through to both theme modes the dyed
/// accent stays above the gate, so the proof pins the fallback directly.
#[cfg(test)]
pub(crate) fn light_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    held(ink(reading, mode, hue), reading, palette::GRAPHIC_CONTRAST)
}

/// The host's shape size at `text_size`: the Atlas draws the host at 47 px
/// against the 13 px lower line, [`HOST_SCALE`] times the body.
pub(crate) fn host_size(text_size: f32) -> f32 {
    text_size * HOST_SCALE
}

/// The Atlas `col = lum(A) > .26 ? A : F`: `accent` while its luminance is
/// over [`ACCENT_LUMINANCE_GATE`], otherwise the ink `ink`.
pub(crate) fn marquee_colour(accent: u32, ink: u32) -> u32 {
    if luminance(accent) > ACCENT_LUMINANCE_GATE {
        accent
    } else {
        ink
    }
}

/// The marquee's colour — the frames, the fan bars and the bulbs: the Atlas
/// `col = lum(A) > .26 ? A : F` chosen from the dyed accent `A` (mapped and
/// mixed first) and the ink `F`, then held to the graphic floor over the paper.
pub(crate) fn marquee_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    let chosen = marquee_colour(accent_ink(reading, mode, hue), ink(reading, mode, hue));
    held(chosen, reading, palette::GRAPHIC_CONTRAST)
}

/// The folded tab's accent: the five bars and the inset outline, held to the
/// graphic floor over the paper.
pub(crate) fn mini_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    held(
        accent_ink(reading, mode, hue),
        reading,
        palette::GRAPHIC_CONTRAST,
    )
}

/// The deep ink `D`: on the dark stock it is the study's paper, the reading's
/// ground, which the folded tab's `P` crossbands paint.
pub(crate) fn deep(reading: Reading) -> u32 {
    reading.ground
}

/// Whether the study stock is the dark branch of `volumeInk`: Palace's
/// `#211c27` is a dark stock (`luminance(#211c27) < .32`), so `dark` is true
/// and the field is [`Field::Deep`] in both themes.
#[cfg(test)]
pub(crate) fn study_is_dark() -> bool {
    luminance(STUDY_PAPER) < 0.32
}

/// Where one plate's field stands, in the plate's own pixels: the canvas origin
/// and one sheet unit across and down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Frame {
    /// The canvas origin across the plate.
    pub(crate) x: f32,
    /// The canvas origin down the plate.
    pub(crate) y: f32,
    /// One sheet unit across and down, in logical pixels.
    pub(crate) u: f32,
}

impl Frame {
    /// The expanded plate's frame: the plate's own 390 × 117 canvas at one
    /// unit per plate pixel, centred vertically when a plate has grown for
    /// larger text (AX-02).
    pub(crate) fn expanded(area: Rect) -> Self {
        let u = area.width() / CANVAS_WIDTH;
        let sheet = CANVAS_HEIGHT * u;
        Self {
            x: area.left,
            y: area.top + (area.height() - sheet) / 2.,
            u,
        }
    }

    /// The folded tab's frame: the Atlas's 28 × 28 mini canvas drawn into the
    /// 26 px art box at one scale, one unit being `mark / MINI_BOX` logical
    /// pixels.
    pub(crate) fn tab(metrics: Metrics) -> Self {
        Self {
            x: 0.,
            y: 0.,
            u: metrics.mark / MINI_BOX,
        }
    }

    /// This frame moved to the canvas origin `(ox, oy)`.
    pub(crate) fn at(self, ox: f32, oy: f32) -> Self {
        Self {
            x: self.x + ox,
            y: self.y + oy,
            ..self
        }
    }

    /// A point of the sheet's canvas in the window's pixels.
    pub(crate) fn point(&self, x: f32, y: f32) -> (f32, f32) {
        (self.x + x * self.u, self.y + y * self.u)
    }
}

/// The art canvas in the expanded plate: the whole plate, whose stepped
/// `.folio.t32` shape the treatment draws itself.
pub(crate) fn art_box(rect: Rect) -> Rect {
    rect
}

/// The art box in the folded tab: the 26 px mini canvas box at the tab's
/// leading inset, on the physical left in every locale (D3.33).
pub(crate) fn tab_box(rect: Rect, metrics: Metrics) -> Rect {
    Rect::new(
        rect.left + metrics.inset,
        rect.top + (rect.height() - metrics.mark) / 2.,
        metrics.mark,
        metrics.mark,
    )
}
