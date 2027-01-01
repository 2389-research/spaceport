// ABOUTME: Fair Isle's art (Atlas volumeArt ix = 14, treatment 30): the 374 × 108 knitted plate, its 62 × 18 stitch field, bright travelling stitch and folded star.
// ABOUTME: Data and plain geometry: the Atlas volume study, the stitch colours, the field and motif geometry, the folded star and the inks.

//! Treatment 30, Fair Isle (D3.30, issue #1994, PRD §55): a 374 × 108 px plate
//! with 2 px corners (Atlas `.folio.t29 { border-radius: 2px }`), one of the
//! volume studies the Atlas draws in its own canvas at the plate's own size
//! (`volumeArt`, `volume[14]`, `k = 29`, `ix = 14`, so the canvas is 374 × 108
//! with no stretch). The card's `ix = k − 15 = 15` is off by one, as the
//! Breakwater card was: the Atlas `volume` table places Fair Isle at
//! `volume[14]`, every treatment's `k` is `treatment − 1 = 29`, and its CSS
//! class is `t29`. The Atlas branch and table are the design's source of
//! truth; PRD §55 is an outline.
//!
//! The expanded plate follows that branch in the Atlas's painting order:
//!
//! - the **stitch field**: 62 columns × 18 rows, each stitch centred at
//!   `(6x + 4, 6y + 3)` and drawn as two 1.6-unit strokes
//!   `(cx − 2, cy − 2) → (cx, cy + 2)` and `(cx + 2, cy − 2) → (cx, cy + 2)`.
//!   The field mirrors about its ninth row (`j = y < 9 ? y : 17 − y`) and
//!   repeats every twelve columns (`i = x % 12`). A stitch is the light ink `F`
//!   at the Atlas's `0x12` alpha (18/255, a ghost stitch) unless:
//!   - `j < 3` (the border bands): `j = 0` and `j = 2` take the accent `A`,
//!     and `j = 1` alternates `F` and the paper `P` on `(x + F) % 2`;
//!   - `x > 37 && j > 2` (the motif at the trailing edge): with
//!     `u = atan2(y − 8.5, x − 49)` (the raw row `y`, not the mirrored `j`), a
//!     stitch takes `F` when `hypot((x − 49) · 0.56, y − 8.5)` is under
//!     `[3.8, 3, 5, 4.4][C] + 2.5 · cos(flare · u + C)` (`flare = [3, 5, 8, 4,
//!     11][F]`), and otherwise takes `F` on the two lattice rules
//!     `(i + 2F) % 6 = j − 3` and `i % 6 = 8 − j`. The Atlas line computes a
//!     third distance `d` (Manhattan for even `F`, a scaled Chebyshev for odd)
//!     and never reads it; this module does not compute it either.
//! - the **bright stitch**: one stitch at `(4 + 6 · (floor(8t) % 62), 9)` in
//!   opaque `F`, drawn after the field. Eight columns a second, wrapping every
//!   62 columns; `y = 9` is the field's own row 1, so at rest it stands on
//!   column 0 at `(4, 9)`.
//! - the **words**: the project line at x = 16
//!   (`type(name, 16, 54, 29, 'Ecz', F, 188)`) above the host line at x = 18
//!   (`mono(detail, 18, 78, 15, F)`).
//!
//! `F` sets the flare and the border alternation; `C` sets the motif radius
//! and its cosine's phase. `D` is not read: the plate is drawn from `F`, `C`
//! and the clock alone.
//!
//! Motion: only the bright stitch moves, at 8 columns a second
//! (`floor(8t) % 62`, one column every eighth of a second). The field, the
//! motif and the words stand still. A plate that may not animate (ID-05, MT-02)
//! stands at its rest frame, column 0 → `(4, 9)`, and the folded tab never
//! reads a clock.
//!
//! The folded tab is the Atlas 28 × 28 mini canvas scaled into the 26 px art
//! box: `burst(14, 14, flare, [6, 3, 9, 7][C], 14)` in the light ink `L`,
//! `disk(14, 14, [3, 1, 5, 6][C], A)` in the accent, and for `C = 3` the 3-unit
//! `disk(14, 14, 3)` in `L` again. It draws no stitch field and no motion.
//!
//! Inks follow the Atlas `volumeInk` for `k = 29`: the row is `#8a1e32
//! #fff1d9 #f6bb7d #71c8c3 #f2e7cb` (paper, ink, a, b, y) with `dark = true`
//! because `luminance(#8a1e32) < .32`, so this is a dark study in both themes
//! and `light = ink` (`L = F`), `deep = paper` (`D = P`). In Full colour the
//! paper is `mix(#8a1e32, dye, .28)`, the ink `mix(#fff1d9, dye, .11)`, the
//! accent `mix(soft, #f6bb7d, .14)` and the companion `mix(dye, #71c8c3, .22)`
//! with `soft = mix(dye, white, .52)`; the row's `y` stop mixes the reading's
//! second ink 45% into `#f2e7cb`. This branch paints neither `b` nor `y`: they
//! live in the volume model and the ink proof alone. `k = 29` is not in the
//! Atlas theme-nudge list `[15, 16, 20, 24, 30]`, so no nudge applies. Mono and
//! Tinted map each study stop through [`mode_stop`] before the blends and keep
//! the shared model's mapped deep ground for the stock, as Flyback and
//! Herbarium do. The study is dark, so [`Field::Deep`] is its field.
//!
//! Deviations from the Atlas canvas, all recorded for review:
//!
//! - **AX-02 contrast floors.** The Atlas's accent `A` can fall below the
//!   shared 3:1 graphic floor over the dyed paper, so [`light_ink`] and
//!   [`star_ink`] hold the painted `F` and `A` to
//!   [`GRAPHIC_CONTRAST`](palette::GRAPHIC_CONTRAST) over the reading's ground
//!   before painting. The 7% ghost stitches are decoration and keep the Atlas
//!   alpha (`F + '12'`) without a floor; they carry the held `F`'s RGB at that
//!   alpha, which is the raw Atlas ink on the dark study in Full colour and
//!   the lifted stop where Mono or Tinted needs it. Text, muted, edge and dye
//!   floors come from the shared [`Reading`].
//! - **Text path.** The Atlas sets the project in its `Ecz` serif and the host
//!   in its `Data` mono. The app draws the project line in the configured
//!   project face at [`PROJECT_SCALE`] (`29 / 15` of the body, semibold) and
//!   the host line in the configured mono face at the body size through the
//!   shared role map, rather than the Atlas `F` inks. The Atlas's `name` is the
//!   model's project line and its `detail` is the model's host, ordinal and
//!   code parts, fitted and elided by the shared measure step rather than
//!   squashed by canvas `maxWidth`; the host line starts two units in from the
//!   project ([`MONO_INDENT`]).
//! - **Text room.** The project's Atlas 188 px maximum is the shared 188 px
//!   room (`TEXT_LEAD = 16`, `TEXT_TRAIL = 170`); the Atlas host line's default
//!   300 px canvas maximum is not used.
//! - **Vertical text.** The two lines are centred as a column with a 9 px line
//!   gap — the Atlas's 24-unit baseline span (54 → 78) less its 15 px host line
//!   — and at 200% text the plate grows with [`V_PAD`] and the canvas centres
//!   vertically, keeping every word inside (AX-02).
//! - **Stacking.** The project and host lines are nodes above the canvas, so
//!   the bright stitch never overprints the title or the host line.
//! - **Fold.** The folded tab keeps the shared 148 × 32 geometry, 5 px corners
//!   (the Atlas `.folio.mini` base radius, which `t29` does not override) and
//!   scales the 28-unit mini canvas into a 26 px art box, as the other volume
//!   studies do.

use std::sync::OnceLock;
use std::time::Instant;

use spaceport_settings::contrast::ink_on_chrome;
use spaceport_settings::{ColorMode, Theme, Tint};

use super::display::{Density, Metrics};
use super::measure::Rect;
use super::palette::{self, Field, Reading, Wash};

/// The painted plate — the stitch field, the bright stitch and the folded
/// star — lives beside this file in `paint.rs`, so the model here holds no GPUI
/// type.
mod paint;

pub(crate) use paint::body;

/// The treatment ID Fair Isle draws (D3.30, issue #1994).
pub(crate) const TREATMENT: u8 = 30;

/// The size the project line is shaped at, against the body's `text_size`:
/// the Atlas draws the project name at 29 px and the host line at 15 px on the
/// 374 px plate (Atlas `type(name, 16, 54, 29, 'Ecz', F, 188)` and
/// `mono(detail, 18, 78, 15, F)`), 1.9333… times the body.
pub(crate) const PROJECT_SCALE: f32 = 29. / 15.;

/// The room the text column takes from the plate's leading edge: the Atlas
/// sets the project at x = 16.
pub(crate) const TEXT_LEAD: f32 = 16.;

/// The Atlas sets the host line at x = 18, two units in from the project
/// inside the same column (`mono(detail, 18, 78, 15, F)`).
pub(crate) const MONO_LEAD: f32 = 18.;

/// The two units the host line is set in from the project ([`MONO_LEAD`]
/// against [`TEXT_LEAD`]).
pub(crate) const MONO_INDENT: f32 = MONO_LEAD - TEXT_LEAD;

/// The Atlas project line's 188 px maximum width (`type(..., 188)`), which is
/// the shared project room.
pub(crate) const NAME_MAX: f32 = 188.;

/// The room the expanded plate keeps clear at its trailing edge: 374 − 16 −
/// 188, so the project and host lines share the Atlas 188-unit column and the
/// motif remains clear on the right.
pub(crate) const TEXT_TRAIL: f32 = PLATE_WIDTH - TEXT_LEAD - NAME_MAX;

/// The Atlas project line's baseline on the 108-unit plate
/// (`type(name, 16, 54, 29, …)`).
#[cfg(test)]
pub(crate) const PROJECT_BASELINE: f32 = 54.;

/// The Atlas host line's baseline on the 108-unit plate
/// (`mono(detail, 18, 78, 15)`).
#[cfg(test)]
pub(crate) const MONO_BASELINE: f32 = 78.;

/// The 15 px host line the Atlas sets on the 108-unit plate; the 9 px gap is
/// the 24-unit baseline span less that line.
#[cfg(test)]
pub(crate) const HOST_LINE: f32 = 15.;

/// The padding the expanded plate keeps above and below its two lines when it
/// grows, so a plate grown for larger text never clips them (AX-02).
pub(crate) const V_PAD: f32 = 12.;

/// The plate's 1 px border, which insets the art canvas.
pub(crate) const BORDER: f32 = 1.;

/// Fair Isle's expanded plate: 374 × 108, 2 px corners
/// (`.folio.t29 { border-radius: 2px }`), a 9 px line gap between the 29 px
/// project line's foot at y = 54 and the 15 px host line's foot at y = 78, and
/// no mark beside the text, because the stitch field is the plate's own canvas.
/// The width is fixed, so the narrowest and widest plates are one.
pub(crate) const EXPANDED: Metrics = Metrics {
    corners_bottom_right: 2.,
    corners_left: 2.,
    corners_right: 2.,
    gap: 9.,
    height: PLATE_HEIGHT,
    inset: TEXT_LEAD,
    mark: 0.,
    mark_gap: 0.,
    narrowest: PLATE_WIDTH,
    width: PLATE_WIDTH,
    widest: PLATE_WIDTH,
};

/// Fair Isle's folded tab: 32 px tall, the Atlas `.folio.mini` 5 px corners
/// (which `.folio.t29` does not override), with the 28 × 28 mini canvas drawn
/// in the 26 px art box that leads the initials, host, ordinal and code.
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

/// The plate the volume art draws in: the canvas is the plate's own size
/// (`info = volume[14] = [.., 374, 108]`), so one unit is one logical pixel and
/// there is nothing to stretch.
pub(crate) const PLATE_WIDTH: f32 = 374.;
pub(crate) const PLATE_HEIGHT: f32 = 108.;
pub(crate) const CANVAS_WIDTH: f32 = PLATE_WIDTH;
pub(crate) const CANVAS_HEIGHT: f32 = PLATE_HEIGHT;

/// The Atlas's 28 × 28 mini canvas for the volume studies (`W = mini ? 28 : …`).
pub(crate) const MINI_BOX: f32 = 28.;

/// How many points a disc is sampled into.
pub(crate) const CIRCLE_SAMPLES: usize = 64;

/// The stitch field: 62 columns × 18 rows at a 6-unit pitch, the first stitch
/// centred at (4, 3), each stitch two 1.6-unit arms reaching 2 units either
/// side and down from its shoulder.
pub(crate) const STITCH_COLUMNS: usize = 62;
pub(crate) const STITCH_ROWS: usize = 18;
pub(crate) const STITCH_PITCH_X: f32 = 6.;
pub(crate) const STITCH_PITCH_Y: f32 = 6.;
pub(crate) const STITCH_X_BASE: f32 = 4.;
pub(crate) const STITCH_Y_BASE: f32 = 3.;
pub(crate) const STITCH_DX: f32 = 2.;
pub(crate) const STITCH_DY: f32 = 2.;
pub(crate) const STITCH_STROKE: f32 = 1.6;

/// How many strokes one stitch is: its two arms.
pub(crate) const STITCH_STROKES: usize = 2;

/// The field's mirror axis: `j = y < 9 ? y : 17 − y`, so the ninth and tenth
/// rows both fold onto `j = 8`.
pub(crate) const MIRROR_ROWS: usize = 9;

/// The border band's three folded rows (`j < 3`): `j = 0` and `j = 2` take the
/// accent and `j = 1` alternates the light ink and the paper.
pub(crate) const BORDER_ROWS: usize = 3;

/// The band repeats every twelve columns (`i = x % 12`).
pub(crate) const PATTERN_WIDTH: usize = 12;

/// The first column of the trailing motif (`x > 37` in the Atlas branch).
pub(crate) const MOTIF_FIRST_COLUMN: usize = 38;

/// The motif's centre and horizontal squash: `atan2(y − 8.5, x − 49)` and
/// `hypot((x − 49) · 0.56, y − 8.5)`, in the Atlas's double precision.
pub(crate) const MOTIF_CENTRE_X: f64 = 49.;
pub(crate) const MOTIF_CENTRE_Y: f64 = 8.5;
pub(crate) const MOTIF_X_SCALE: f64 = 0.56;

/// The motif's four outer radii `[3.8, 3, 5, 4.4][C]`.
pub(crate) const CUT_RADII: [f64; 4] = [3.8, 3., 5., 4.4];

/// The lobe amplitude of the motif's cosine: `+ 2.5 · cos(flare · u + C)`.
pub(crate) const FLARE_AMPLITUDE: f64 = 2.5;

/// The Atlas `flare = [3, 5, 8, 4, 11][F]`: the mini burst's point count `n`
/// (it draws `2n` vertices) and the motif's cosine frequency.
pub(crate) const FLARE: [usize; 5] = [3, 5, 8, 4, 11];

/// The ghost stitch's alpha: the Atlas writes `F + '12'`, 18 out of 255
/// (7%), a decoration exempt from the graphic floor.
pub(crate) const GHOST_ALPHA: u32 = 0x12;

/// The bright stitch's row on the canvas (`y = 9`, the field's own row 1) and
/// how fast it walks the 62 columns: `floor(8t) % 62`, eight columns a second.
pub(crate) const BRIGHT_ROW: f32 = 9.;
pub(crate) const BRIGHT_RATE: f64 = 8.;

/// The folded star on the Atlas 28 × 28 mini canvas: `burst(14, 14, flare,
/// [6, 3, 9, 7][C], 14)` about (14, 14), the `[3, 1, 5, 6][C]` accent disc and,
/// only for `C = 3`, the 3-unit light core disc.
pub(crate) const MINI_CENTRE: f32 = 14.;
pub(crate) const MINI_OUTER: f32 = 14.;
pub(crate) const MINI_INNER_RADII: [f32; 4] = [6., 3., 9., 7.];
pub(crate) const MINI_DISK_RADII: [f32; 4] = [3., 1., 5., 6.];
pub(crate) const MINI_CORE_CUT: u8 = 3;
pub(crate) const MINI_CORE_RADIUS: f32 = 3.;

/// The Atlas's volume study palette for `k = 29`, in the table's order: paper,
/// ink, a, b and y (`'8a1e32 fff1d9 f6bb7d 71c8c3 f2e7cb'`).
pub(crate) const STUDY_PAPER: u32 = 0x008A_1E32;
pub(crate) const STUDY_INK: u32 = 0x00FF_F1D9;
pub(crate) const STUDY_A: u32 = 0x00F6_BB7D;
/// The companion `b` the Atlas volume model derives; this branch paints no `b`
/// stop, so only the model proof reads it.
#[cfg(test)]
pub(crate) const STUDY_B: u32 = 0x0071_C8C3;
/// The fifth stop the Atlas volume model derives; this branch paints no `y`
/// stop, so only the model proof reads it.
#[cfg(test)]
pub(crate) const STUDY_Y: u32 = 0x00F2_E7CB;

/// How far the session's dye mixes into the study's dark stock and ink (Atlas
/// `volumeInk` for `k = 29` on its dark stock: paper `mix(paper, dye, .28)`,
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
/// The Atlas theme-nudge list is `[15, 16, 20, 24, 30]`; `k = 29` is not in it,
/// so the stock stays the same in both interface themes.
#[cfg(test)]
pub(crate) const THEME_NUDGE_LIST: [u8; 5] = [15, 16, 20, 24, 30];

/// The drawing operations one expanded plate paints, at most: every one of the
/// 62 × 18 stitches is two open strokes and the bright stitch adds two more. An
/// explicit bounded proxy, not a frame time — the native frame and GPU cost
/// stays owed on #1384, and batching the arms of one colour into a single path
/// (four paths a repaint instead of 2234) is a follow-up for that measurement.
#[cfg(test)]
pub(crate) const MAX_PRIMITIVES: usize =
    STITCH_COLUMNS * STITCH_ROWS * STITCH_STROKES + STITCH_STROKES;

/// How many draw operations one plate paints for `density`: every form and cut
/// paints the whole 62 × 18 field and the bright stitch; the folded tab paints
/// its burst, its accent disc and, for `C = 3`, its core disc. A bounded proxy,
/// never a timing.
#[cfg(test)]
pub(crate) fn primitive_count(form: u8, cut: u8, density: Density) -> usize {
    let _ = clamped_form(form);
    match density {
        Density::Expanded => MAX_PRIMITIVES,
        Density::Tab => 2 + usize::from(clamped_cut(cut) == MINI_CORE_CUT),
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

/// The Atlas `flare = [3, 5, 8, 4, 11][F]` for `form`.
pub(crate) fn flare(form: u8) -> usize {
    FLARE[usize::from(clamped_form(form))]
}

/// The motif's outer radius `[3.8, 3, 5, 4.4][C]`.
pub(crate) fn cut_radius(cut: u8) -> f64 {
    CUT_RADII[usize::from(clamped_cut(cut))]
}

/// One stitch's colour in the field, as the Atlas branch chooses it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Stitch {
    /// The accent `A`: the two outer border rows.
    Accent,
    /// The light ink `F` at the Atlas's `0x12` alpha: the field's ghost.
    Ghost,
    /// The light ink `F` at full opacity: the motif, the alternating border
    /// row and the bright stitch.
    Light,
    /// The paper `P`, the reading's own ground: the knitted holes in the border.
    Paper,
}

/// The mirrored row index `j = y < 9 ? y : 17 − y`.
pub(crate) fn mirror_row(row: usize) -> usize {
    let y = row.min(STITCH_ROWS - 1);
    if y < MIRROR_ROWS {
        y
    } else {
        STITCH_ROWS - 1 - y
    }
}

/// The band column index `i = x % 12`.
pub(crate) fn pattern_column(column: usize) -> usize {
    column % PATTERN_WIDTH
}

/// Whether the motif's radius reaches `(column, row)`: `hypot((x − 49) · 0.56,
/// y − 8.5) < [3.8, 3, 5, 4.4][C] + 2.5 · cos(flare · u + C)` with
/// `u = atan2(y − 8.5, x − 49)` on the raw row `y`.
fn motif_reaches(form: u8, cut: u8, column: usize, row: usize) -> bool {
    let x = column.min(STITCH_COLUMNS - 1) as f64;
    let y = row.min(STITCH_ROWS - 1) as f64;
    let angle = (y - MOTIF_CENTRE_Y).atan2(x - MOTIF_CENTRE_X);
    let reach = ((x - MOTIF_CENTRE_X) * MOTIF_X_SCALE).hypot(y - MOTIF_CENTRE_Y);
    let limit = cut_radius(cut)
        + FLARE_AMPLITUDE * (flare(form) as f64 * angle + f64::from(clamped_cut(cut))).cos();
    reach < limit
}

/// The colour of the stitch at `(column, row)` for `form` and `cut`: the
/// Atlas's `if (j < 3) …` border, then the `x > 37 && j > 2` motif, and a ghost
/// stitch everywhere else. Out-of-range columns and rows clamp to the field.
pub(crate) fn stitch_kind(form: u8, cut: u8, column: usize, row: usize) -> Stitch {
    let form = clamped_form(form);
    let column = column.min(STITCH_COLUMNS - 1);
    let row = row.min(STITCH_ROWS - 1);
    let j = mirror_row(row);
    if j < BORDER_ROWS {
        return if j == 0 || j == 2 {
            Stitch::Accent
        } else if (column + usize::from(form)) % 2 == 1 {
            Stitch::Light
        } else {
            Stitch::Paper
        };
    }
    // The border test returned above, so `j > 2` holds for every stitch below.
    if column >= MOTIF_FIRST_COLUMN {
        if motif_reaches(form, cut, column, row) {
            return Stitch::Light;
        }
        let i = pattern_column(column);
        if (i + 2 * usize::from(form)) % 6 == j - 3 || i % 6 == 8 - j {
            return Stitch::Light;
        }
    }
    Stitch::Ghost
}

/// The `(column, row)` stitch's centre `(6x + 4, 6y + 3)` on the plate's
/// canvas; out-of-range indices clamp to the field.
pub(crate) fn stitch_centre(column: usize, row: usize) -> (f32, f32) {
    let column = column.min(STITCH_COLUMNS - 1);
    let row = row.min(STITCH_ROWS - 1);
    (
        STITCH_X_BASE + STITCH_PITCH_X * column as f32,
        STITCH_Y_BASE + STITCH_PITCH_Y * row as f32,
    )
}

/// One stitch's two arms about `centre`:
/// `(cx − 2, cy − 2) → (cx, cy + 2)` and `(cx + 2, cy − 2) → (cx, cy + 2)`.
pub(crate) fn stitch_strokes(centre: (f32, f32)) -> [((f32, f32), (f32, f32)); STITCH_STROKES] {
    let foot = (centre.0, centre.1 + STITCH_DY);
    [
        ((centre.0 - STITCH_DX, centre.1 - STITCH_DY), foot),
        ((centre.0 + STITCH_DX, centre.1 - STITCH_DY), foot),
    ]
}

/// The bright stitch's centre for `column`:
/// `(4 + 6 · column, 9)`; out-of-range columns clamp to the field.
pub(crate) fn bright_centre(column: u8) -> (f32, f32) {
    let column = usize::from(column).min(STITCH_COLUMNS - 1);
    (STITCH_X_BASE + STITCH_PITCH_X * column as f32, BRIGHT_ROW)
}

/// The Atlas `burst(x, y, n, a, b, f)`: a closed polygon of `2n` vertices at
/// `i · π / n` about `centre`, each alternating radius `inner` (odd) and `outer`
/// (even), so the first vertex stands east at the outer radius.
pub(crate) fn burst_points(
    centre: (f32, f32),
    count: usize,
    inner: f32,
    outer: f32,
) -> Vec<(f32, f32)> {
    let count = count.max(1);
    let step = std::f32::consts::PI / count as f32;
    (0..count * 2)
        .map(|index| {
            let radius = if index % 2 == 1 { inner } else { outer };
            let angle = index as f32 * step;
            (
                centre.0 + radius * angle.cos(),
                centre.1 + radius * angle.sin(),
            )
        })
        .collect()
}

/// The folded tab's star polygon: `burst(14, 14, flare, [6, 3, 9, 7][C], 14)`
/// on the 28-unit mini canvas, filled in the light ink.
pub(crate) fn mini_burst(form: u8, cut: u8) -> Vec<(f32, f32)> {
    burst_points(
        (MINI_CENTRE, MINI_CENTRE),
        flare(form),
        MINI_INNER_RADII[usize::from(clamped_cut(cut))],
        MINI_OUTER,
    )
}

/// The folded star's accent disc radius `[3, 1, 5, 6][C]`.
pub(crate) fn mini_disk_radius(cut: u8) -> f32 {
    MINI_DISK_RADII[usize::from(clamped_cut(cut))]
}

/// Whether `cut` draws the folded star's 3-unit light core disc: only `C = 3`.
pub(crate) fn mini_has_core(cut: u8) -> bool {
    clamped_cut(cut) == MINI_CORE_CUT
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

/// When this process first drew a Fair Isle plate: one clock across every
/// window and every repaint.
fn epoch() -> Instant {
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    *EPOCH.get_or_init(crate::motion::now)
}

/// The bright stitch's column at `elapsed` seconds: `floor(8 · elapsed) mod
/// 62`, so eight columns a second, wrapping every 62 columns.
pub(crate) fn column_at(elapsed: f64) -> u8 {
    if !elapsed.is_finite() || elapsed <= 0. {
        return 0;
    }
    ((elapsed * BRIGHT_RATE).floor() % STITCH_COLUMNS as f64) as u8
}

/// The bright stitch's column now: zero where the plate may not animate
/// (ID-05, MT-02) or on the folded tab, which never reads a clock, and
/// `floor(8t) mod 62` otherwise.
pub(crate) fn column(animates: bool, density: Density) -> u8 {
    if !animates || density != Density::Expanded {
        return 0;
    }
    let elapsed = crate::motion::now()
        .saturating_duration_since(epoch())
        .as_secs_f64();
    column_at(elapsed)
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

/// The study's paper for `dye` in Full colour: `mix(#8a1e32, dye, .28)` (Atlas
/// `volumeInk` on the dark stock; `k = 29` is not in the Atlas theme-nudge
/// list, so no theme nudge applies).
pub(crate) fn paper(dye: u32) -> u32 {
    palette::blend(STUDY_PAPER, dye, PAPER_DYE_SHARE)
}

/// The plate's stock for a session's wash, before AX-02's contrast pass: the
/// Atlas `volumeInk` for `k = 29` stands on its own dark paper in Full colour
/// (`mix(#8a1e32, dye, .28)`) and keeps the shared model's mapped deep ground
/// in Mono and Tinted. The stock field is the plate itself: the field shows
/// the stock around its stitches.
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

/// The study's ink `F` for `reading` in `mode`: `mix(#fff1d9, dye, .11)`, with
/// the study's ink stop mapped into the colour mode first.
pub(crate) fn ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    palette::blend(mode_stop(STUDY_INK, mode, hue), reading.mark, INK_DYE_SHARE)
}

/// The dyed accent `A` the border and the folded star take:
/// `mix(soft, #f6bb7d, .14)` on the dark stock, with the study's stop mapped
/// into the colour mode first.
pub(crate) fn accent_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    palette::blend(soft(reading), mode_stop(STUDY_A, mode, hue), A_SHARE)
}

/// The companion `B` the Atlas volume model derives despite Fair Isle painting
/// no `b` stop: `mix(dye, #71c8c3, .22)` on the dark stock.
#[cfg(test)]
pub(crate) fn companion_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    palette::blend(reading.mark, mode_stop(STUDY_B, mode, hue), B_SHARE)
}

/// The accent `Y` the Atlas volume model derives despite Fair Isle painting no
/// `y` stop: `mix(second ink, #f2e7cb, .45)` on the dark stock.
#[cfg(test)]
pub(crate) fn accent_y(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    palette::blend(reading.contour, mode_stop(STUDY_Y, mode, hue), Y_SHARE)
}

/// `colour` held to [`GRAPHIC_CONTRAST`](palette::GRAPHIC_CONTRAST) over the
/// plate `reading` paints: AX-02 moves a stop only as far as the floor needs.
pub(crate) fn held(colour: u32, reading: Reading, target: f32) -> u32 {
    ink_on_chrome(colour, [reading.ground; 3], target)
}

/// The painted light ink `F`: the motif, the alternating border row, the bright
/// stitch and the folded star, held to the graphic floor over the paper.
pub(crate) fn light_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    held(ink(reading, mode, hue), reading, palette::GRAPHIC_CONTRAST)
}

/// The painted accent `A`: the two outer border rows and the folded star's
/// disc, held to the graphic floor over the paper.
pub(crate) fn star_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    held(
        accent_ink(reading, mode, hue),
        reading,
        palette::GRAPHIC_CONTRAST,
    )
}

/// The deep ink `D`: on the dark stock it is the study's paper, the reading's
/// ground, which the border's `P` stitches paint so they read as knitted holes.
pub(crate) fn deep(reading: Reading) -> u32 {
    reading.ground
}

/// `colour` as the `rrggbbaa` value GPUI's `rgba()` paints at `alpha` out of
/// 255, so an Atlas alpha suffix (`F + '12'`) is built deliberately rather than
/// mistaken for an opaque palette colour.
pub(crate) fn paint_with_alpha(colour: u32, alpha: u32) -> u32 {
    ((colour & 0x00ff_ffff) << 8) | (alpha & 0xff)
}

/// The ghost stitch: the light ink `F` at the Atlas's `0x12` (18/255) alpha.
pub(crate) fn ghost_ink(light: u32) -> u32 {
    paint_with_alpha(light, GHOST_ALPHA)
}

/// Whether the study stock is the dark branch of `volumeInk`: Fair Isle's
/// `#8a1e32` is a dark stock (`luminance(#8a1e32) < .32`), so `dark` is true
/// and the field is [`Field::Deep`] in both themes.
#[cfg(test)]
pub(crate) fn study_is_dark() -> bool {
    spaceport_settings::contrast::luminance(STUDY_PAPER) < 0.32
}

/// Where one plate's field stands, in the plate's own pixels: the canvas
/// origin and one sheet unit across and down.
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
    /// The expanded plate's frame: the plate's own 374 × 108 canvas at one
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

/// The art canvas in the expanded plate: the whole plate inside its 1 px
/// border (D3.30).
pub(crate) fn art_box(rect: Rect) -> Rect {
    Rect::new(
        rect.left + BORDER,
        rect.top + BORDER,
        rect.width() - 2. * BORDER,
        rect.height() - 2. * BORDER,
    )
}

/// The art box in the folded tab: the 26 px mini canvas box at the tab's
/// leading inset, on the physical left in every locale (D3.30).
pub(crate) fn tab_box(rect: Rect, metrics: Metrics) -> Rect {
    Rect::new(
        rect.left + metrics.inset,
        rect.top + (rect.height() - metrics.mark) / 2.,
        metrics.mark,
        metrics.mark,
    )
}
