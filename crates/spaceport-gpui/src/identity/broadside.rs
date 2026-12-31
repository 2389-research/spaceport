// ABOUTME: Broadside's art (PRD §43): the 390 × 108 Constructivist plate, its disc, diagonal wedges, shards and folded square.
// ABOUTME: Data and plain geometry: constants, the tapered wedges, the shard transforms, the title tilt and the folded shards.

//! Treatment 18, Broadside (PRD §43): a 390 × 108 px Constructivist plate with
//! square corners, drawn in the sheet's 380 × 108 canvas stretched over the
//! plate (Atlas `device()`: `k = 18`).
//!
//! The sheet's construction: a 52-unit disc (26-unit radius) anchored off the
//! left edge at (30, 54) in the dye, with the ordinal printed inside it; two
//! crossing diagonal wedges behind the title — the main diagonal, a tapered
//! band along the title's `-0.172` radian axis from (52, 82) to its 330-unit
//! end, in the dye, and the cross diagonal, a second tapered band through
//! (190, 58) at `0.62` radians in the second ink; the title line along the
//! plate's foot, rotated `-0.172` radians (`TITLE_TILT`); and `1 + F` parallel
//! wedge shards on the right, centred at (362, 46), rotated by
//! `[0, -0.8, 0.7, -0.36, 1.43][F] + 0.73C` (PRD §43). The shards take the
//! dark ink `mix(dye, black, .68)`, while the disc and the main diagonal take
//! the dye.
//!
//! `F` selects the base rotation and, with `1 + F`, the number of parallel
//! shards; `C` rotates the whole shard group a further `0.73` radians each cut.
//! `D` is not read: the sheet draws this treatment from `F`, `C` and the clock
//! alone, as its hash line states.
//!
//! The plate is always pale. A printed broadside needs the dark shards to read
//! against its paper, so the ground is the `#f9fbfc` stock with 16% of the
//! session's dye mixed in on a light or a dark theme in Full colour, and the
//! mapped dye mixed 86% to white in Mono and Tinted, as Cassette's and Truss's
//! paper is. The reading's contrasted dye carries the disc and the main
//! diagonal, its second ink the cross diagonal, and the deep ink the shards.
//! The ordinal inside the disc takes an ink held to the text floor over the
//! dye it is printed on ([`disc_ink`]), and the moving white wedge one held to
//! the graphic floor over the dye it crosses ([`wedge_ink`]), because the
//! reading's own pass checks the words against the plate's ground rather than
//! the dye.
//!
//! The folded tab keeps the shards alone, fitted into a 20-unit square centred
//! in the tab's 26-unit art box: the same `1 + F` cut paper shards at the same
//! rotation, scaled so the rotated group's bounding square is 20 units. The
//! gaps between shards stay proportional (`SHARD_GAP` at the scaled pitch) and
//! stay visible after rotation (at least [`TAB_GAP_MIN`] units for two or more
//! shards), and the large background wedges are suppressed.
//!
//! Motion: a separate white wedge travels through the main diagonal from its
//! leading end to its trailing end on a ping-pong sweep at `WEDGE_RATE` radians
//! a second; the identifying shards never rotate and never move. A plate that
//! may not animate (ID-05, MT-02) stands at phase zero, where the wedge rests
//! at the diagonal's leading end, and the folded tab reads no clock.
//!
//! GPUI 0.3 cannot rotate or condense shaped glyphs, so the `-0.172` radian
//! title carries its tilt on the glyphs' baseline anchors, as Gridline carries
//! its `-0.23` shear, and the configured project face stands in for the
//! condensed face the sheet names.
//!
//! Nothing here reads a clock, a title or a palette to decide a form: every
//! constant is PRD §43's or the plate's own, and the pure functions that read
//! them are pinned by `tests/broadside.rs` without a window. The painter is
//! `broadside/paint.rs`.

use std::sync::OnceLock;
use std::time::Instant;

use spaceport_settings::ColorMode;
use spaceport_settings::contrast::ink_on_chrome;

use super::display::Metrics;
use super::measure::Rect;
use super::palette::{self, Reading, Wash};

mod paint;

pub(crate) use paint::body;

/// The treatment ID Broadside draws (PRD §43).
pub(crate) const TREATMENT: u8 = 18;

/// The size the condensed project title is shaped at, against the body's
/// `text_size`: PRD §43's sheet gives no type ratio, so the 390 px plate sets
/// its title 1.8 times the body.
pub(crate) const PROJECT_SCALE: f32 = 1.8;

/// The room the text column takes from the plate's leading edge: the disc's
/// 4-unit margin, 52-unit diameter and 10-unit clearance, 66 sheet units across
/// the canvas.
const TEXT_LEAD_UNITS: f32 = 66.;
pub(crate) const TEXT_LEAD: f32 = TEXT_LEAD_UNITS * PLATE_WIDTH / CANVAS_WIDTH;

/// The room the expanded plate keeps clear at its trailing edge for the shard
/// group: 56 sheet units from the right, wider than the group's 34.5-unit
/// reach, so the fitted title never runs under a shard.
const TEXT_TRAIL_UNITS: f32 = 56.;
pub(crate) const TEXT_TRAIL: f32 = TEXT_TRAIL_UNITS * PLATE_WIDTH / CANVAS_WIDTH;

/// The padding the expanded plate keeps above and below its two lines when it
/// grows, so a plate grown for larger text never clips them (AX-02).
pub(crate) const V_PAD: f32 = 12.;

/// The plate's 1 px border, which insets the art canvas.
pub(crate) const BORDER: f32 = 1.;

/// The top of the host-and-code line along the plate's head, in plate pixels.
pub(crate) const HEAD_TOP: f32 = 8.;

/// How far above the plate's foot the tilted title's baseline runs (PRD §43:
/// "Keep the project along the foot").
pub(crate) const TITLE_FOOT: f32 = 16.;

/// The title's ascent share kept below the baseline by the title box.
pub(crate) const TITLE_DESCENT: f32 = 0.3;

/// The share of the disc's box the ordinal's run may use across and down, so
/// the printed number stays inside the circle at any text scale (AX-02).
pub(crate) const ORDINAL_WIDTH_SHARE: f32 = 0.72;
pub(crate) const ORDINAL_HEIGHT_SHARE: f32 = 0.5;

/// Broadside's expanded plate: 390 × 108, square corners, a 6 px line gap and
/// no mark beside the text, because the disc, wedges and shards are the plate's
/// own canvas (PRD §43). The width is fixed, so the narrowest and widest plates
/// are one.
pub(crate) const EXPANDED: Metrics = Metrics {
    corners_bottom_right: 0.,
    corners_left: 0.,
    corners_right: 0.,
    gap: 6.,
    height: PLATE_HEIGHT,
    inset: TEXT_LEAD,
    mark: 0.,
    mark_gap: 0.,
    narrowest: PLATE_WIDTH,
    width: PLATE_WIDTH,
    widest: PLATE_WIDTH,
};

/// Broadside's folded tab: 32 px tall, the app's 6 px control radius, with the
/// sheet's 26 px shard box leading the initials, host, ordinal and code (PRD
/// §43: "Fit the same cut paper shards into a 20-unit square").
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
/// §43): 380 × 108, stretched over the 390 × 108 plate.
pub(crate) const CANVAS_WIDTH: f32 = 380.;
pub(crate) const CANVAS_HEIGHT: f32 = 108.;
/// The plate the sheet canvas lands on (PRD §43).
pub(crate) const PLATE_WIDTH: f32 = 390.;
pub(crate) const PLATE_HEIGHT: f32 = 108.;
/// The folded tab's 26 × 26 art box: the sheet's mini canvas drawn at one unit
/// per logical pixel, matching Rose Window's, Cassette's and Gridline's boxes.
pub(crate) const TAB_BOX: f32 = 26.;
/// The square the folded shards are fitted into, centred in the tab's art box
/// (PRD §43: "Fit the same cut paper shards into a 20-unit square").
pub(crate) const TAB_SQUARE: f32 = 20.;

/// The disc's centre in the sheet's canvas and its 26-unit radius: "Anchor a
/// 52 px disc off the left edge and print the ordinal inside it" (PRD §43).
pub(crate) const DISC_CENTRE: (f32, f32) = (30., 54.);
pub(crate) const DISC_RADIUS: f32 = 26.;
/// How many points the disc is sampled into, as the neighbours sample theirs.
pub(crate) const CIRCLE_SAMPLES: usize = 64;

/// The title's tilt in radians (PRD §43: "a −0.172 radian condensed title").
pub(crate) const TITLE_TILT: f32 = -0.172;
/// The title's baseline anchor on the standard 380 × 108 sheet: 66 units in
/// from the leading edge and 16 units up from the foot.
#[cfg(test)]
pub(crate) const TITLE_ANCHOR: (f32, f32) = (TEXT_LEAD_UNITS, CANVAS_HEIGHT - TITLE_FOOT);

/// The main diagonal wedge: a tapered band along [`TITLE_TILT`] from (52, 82),
/// 330 units long, 13 units half-width at the start and 24 at the end (PRD §43:
/// "Cross diagonal wedges behind a −0.172 radian condensed title"; "Use the dye
/// on the disc and main diagonal").
pub(crate) const MAIN_START: (f32, f32) = (52., 82.);
pub(crate) const MAIN_LENGTH: f32 = 330.;
pub(crate) const MAIN_HALF_START: f32 = 13.;
pub(crate) const MAIN_HALF_END: f32 = 24.;

/// The cross diagonal wedge: a tapered band through (190, 58) at `0.62`
/// radians, 260 units long, 5 units half-width at its leading end and 16 at its
/// trailing end, crossing the main diagonal behind the title.
pub(crate) const CROSS_CENTRE: (f32, f32) = (190., 58.);
pub(crate) const CROSS_ANGLE: f32 = 0.62;
pub(crate) const CROSS_LENGTH: f32 = 260.;
pub(crate) const CROSS_HALF_START: f32 = 5.;
pub(crate) const CROSS_HALF_END: f32 = 16.;

/// The shard group's centre in the sheet's canvas (PRD §43: "centered at
/// (362,46)").
pub(crate) const SHARD_CENTRE: (f32, f32) = (362., 46.);
/// `F`'s five base rotations in radians (PRD §43: `[0, −0.8, 0.7, −0.36,
/// 1.43][F]`).
pub(crate) const SHARD_ANGLES: [f32; 5] = [0., -0.8, 0.7, -0.36, 1.43];
/// The rotation `C` adds to the shard group, `0.73C` (PRD §43).
pub(crate) const SHARD_CUT_ROTATION: f32 = 0.73;
/// One shard before rotation: a wedge 34 units long, 8 units across its outer
/// edge, with a 5-unit gap to its parallel neighbour.
pub(crate) const SHARD_LENGTH: f32 = 34.;
pub(crate) const SHARD_WIDTH: f32 = 8.;
pub(crate) const SHARD_GAP: f32 = 5.;
pub(crate) const SHARD_PITCH: f32 = SHARD_WIDTH + SHARD_GAP;
/// The most shards `F` creates: `1 + F` for the sheet's five forms.
#[cfg(test)]
pub(crate) const SHARDS: usize = 5;
/// The least gap between two folded shards, in the tab's art-box units, that a
/// proof counts as visible after rotation (PRD §43: "Keep gaps visible after
/// rotation").
#[cfg(test)]
pub(crate) const TAB_GAP_MIN: f32 = 1.;

/// The moving white wedge: a wedge 16 units along the diagonal and 6 units
/// across, travelling the main diagonal's length on a ping-pong sweep at
/// `WEDGE_RATE` radians a second (PRD §43: "Move a separate white wedge through
/// the diagonal").
pub(crate) const WEDGE_LENGTH: f32 = 16.;
pub(crate) const WEDGE_HALF: f32 = 6.;
pub(crate) const WEDGE_RATE: f64 = 0.85;

/// The off-white paper stock the plate stands on in Full colour.
pub(crate) const STOCK: u32 = 0xF9FBFC;
/// The dye's share into the stock in Full colour.
pub(crate) const STOCK_SHARE: f32 = 0.16;
/// How much white the mapped dye mixes toward in Mono and Tinted.
pub(crate) const MODE_STOCK_SHARE: f32 = 0.86;
/// How far the dark ink mixes the dye toward black: the Atlas `deep`.
pub(crate) const DEEP_SHARE: f32 = 0.68;
/// The literal white the moving wedge is drawn from before it is held to the
/// graphic floor over the dye.
pub(crate) const WHITE: u32 = 0xFFFFFF;

/// The drawing operations one plate paints, at most: the disc, the two diagonal
/// wedges and the moving white wedge, plus `1 + F` shards. An explicit bounded
/// proxy, not a frame time: glyph rasterisation is the text system's cache and
/// the native frame and GPU cost stays owed on #1384.
#[cfg(test)]
pub(crate) const MAX_PRIMITIVES: usize = 4 + SHARDS;

/// The form index `F` draws: zero outside the sheet's five forms.
pub(crate) fn clamped_form(form: u8) -> u8 {
    if form < 5 { form } else { 0 }
}

/// The cut index `C` draws: zero outside the sheet's four cuts.
pub(crate) fn clamped_cut(cut: u8) -> u8 {
    if cut < 4 { cut } else { 0 }
}

/// How many parallel shards `F` creates: `1 + F` (PRD §43).
pub(crate) fn shard_count(form: u8) -> usize {
    1 + usize::from(clamped_form(form))
}

/// The rotation `F` and `C` give the whole shard group:
/// `[0, −0.8, 0.7, −0.36, 1.43][F] + 0.73C` radians (PRD §43).
pub(crate) fn shard_angle(form: u8, cut: u8) -> f32 {
    SHARD_ANGLES[usize::from(clamped_form(form))] + SHARD_CUT_ROTATION * f32::from(clamped_cut(cut))
}

/// A point of the sheet's canvas at `radius` from `centre` in direction
/// `angle` (screen coordinates, y down).
pub(crate) fn polar(centre: (f32, f32), radius: f32, angle: f32) -> (f32, f32) {
    (
        centre.0 + radius * angle.cos(),
        centre.1 + radius * angle.sin(),
    )
}

/// The disc's outline about [`DISC_CENTRE`], sampled [`CIRCLE_SAMPLES`] times
/// from angle zero.
pub(crate) fn disc() -> Vec<(f32, f32)> {
    (0..CIRCLE_SAMPLES)
        .map(|sample| {
            let turn = std::f32::consts::TAU * sample as f32 / CIRCLE_SAMPLES as f32;
            polar(DISC_CENTRE, DISC_RADIUS, turn)
        })
        .collect()
}

/// The unit vector at `angle` and its perpendicular, clockwise in screen
/// coordinates.
fn axis(angle: f32) -> ((f32, f32), (f32, f32)) {
    let (sin, cos) = angle.sin_cos();
    ((cos, sin), (-sin, cos))
}

/// `point` rotated about `centre` by `angle` radians (positive clockwise on
/// screen).
pub(crate) fn rotate(point: (f32, f32), centre: (f32, f32), angle: f32) -> (f32, f32) {
    let (p, _) = axis(angle);
    let (dx, dy) = (point.0 - centre.0, point.1 - centre.1);
    (
        centre.0 + dx * p.0 - dy * p.1,
        centre.1 + dx * p.1 + dy * p.0,
    )
}

/// A tapered band: a wedge from `start`, `length` units along `angle`, with
/// half-width `half_start` at its leading end and `half_end` at its trailing
/// end, four corners clockwise from the leading end's `+` side.
pub(crate) fn tapered_band(
    start: (f32, f32),
    length: f32,
    angle: f32,
    half_start: f32,
    half_end: f32,
) -> [(f32, f32); 4] {
    let ((ux, uy), (nx, ny)) = axis(angle);
    let end = (start.0 + ux * length, start.1 + uy * length);
    [
        (start.0 + nx * half_start, start.1 + ny * half_start),
        (end.0 + nx * half_end, end.1 + ny * half_end),
        (end.0 - nx * half_end, end.1 - ny * half_end),
        (start.0 - nx * half_start, start.1 - ny * half_start),
    ]
}

/// The main diagonal wedge along the title's axis, in the dye.
pub(crate) fn main_diagonal() -> [(f32, f32); 4] {
    tapered_band(
        MAIN_START,
        MAIN_LENGTH,
        TITLE_TILT,
        MAIN_HALF_START,
        MAIN_HALF_END,
    )
}

/// The cross diagonal wedge through the plate's middle, in the second ink.
pub(crate) fn cross_diagonal() -> [(f32, f32); 4] {
    let ((ux, uy), _) = axis(CROSS_ANGLE);
    let start = (
        CROSS_CENTRE.0 - ux * CROSS_LENGTH / 2.,
        CROSS_CENTRE.1 - uy * CROSS_LENGTH / 2.,
    );
    tapered_band(
        start,
        CROSS_LENGTH,
        CROSS_ANGLE,
        CROSS_HALF_START,
        CROSS_HALF_END,
    )
}

/// The perpendicular offsets of `form`'s parallel shards: `1 + F` offsets
/// centred on the group's axis and spaced one `SHARD_PITCH` apart.
pub(crate) fn shard_offsets(form: u8) -> Vec<f32> {
    let count = shard_count(form);
    let span = (count as f32 - 1.) / 2.;
    (0..count)
        .map(|shard| (shard as f32 - span) * SHARD_PITCH)
        .collect()
}

/// `form`'s parallel shards before rotation, centred on the group's origin:
/// each a wedge with its 8-unit outer edge on the `+x` side and its point on
/// the `-x` side, at its perpendicular offset.
pub(crate) fn shard_local(form: u8) -> Vec<[(f32, f32); 3]> {
    let half = SHARD_LENGTH / 2.;
    shard_offsets(form)
        .into_iter()
        .map(|offset| {
            [
                (half, offset - SHARD_WIDTH / 2.),
                (half, offset + SHARD_WIDTH / 2.),
                (-half, offset),
            ]
        })
        .collect()
}

/// `form`'s shards rotated about the group's centre by `shard_angle(form, cut)`
/// in the sheet's canvas: the identifying shards, which motion never turns.
pub(crate) fn shards(form: u8, cut: u8) -> Vec<[(f32, f32); 3]> {
    let angle = shard_angle(form, cut);
    shard_local(form)
        .into_iter()
        .map(|triangle| {
            triangle.map(|point| {
                let turned = rotate(point, (0., 0.), angle);
                (SHARD_CENTRE.0 + turned.0, SHARD_CENTRE.1 + turned.1)
            })
        })
        .collect()
}

/// The scale that fits `form`'s rotated shards into the tab's 20-unit square:
/// the rotated group's largest half-extent on either axis becomes 10 units.
pub(crate) fn tab_scale(form: u8, cut: u8) -> f32 {
    let angle = shard_angle(form, cut);
    let mut extent = 0.0_f32;
    for triangle in shard_local(form) {
        for point in triangle {
            let turned = rotate(point, (0., 0.), angle);
            extent = extent.max(turned.0.abs()).max(turned.1.abs());
        }
    }
    if extent <= f32::EPSILON {
        return 1.;
    }
    (TAB_SQUARE / 2.) / extent
}

/// `form`'s shards fitted into the 20-unit square centred in the tab's 26-unit
/// art box: the same cut paper shards at the same rotation, scaled by
/// [`tab_scale`].
pub(crate) fn tab_shards(form: u8, cut: u8) -> Vec<[(f32, f32); 3]> {
    let angle = shard_angle(form, cut);
    let scale = tab_scale(form, cut);
    let centre = (TAB_BOX / 2., TAB_BOX / 2.);
    shard_local(form)
        .into_iter()
        .map(|triangle| {
            triangle.map(|point| {
                let turned = rotate(point, (0., 0.), angle);
                (centre.0 + turned.0 * scale, centre.1 + turned.1 * scale)
            })
        })
        .collect()
}

/// The gap between two adjacent folded shards after the fit and the rotation:
/// `SHARD_GAP` at the tab's scale.
#[cfg(test)]
pub(crate) fn tab_gap(form: u8, cut: u8) -> f32 {
    SHARD_GAP * tab_scale(form, cut)
}

/// How far the tilted title's baseline rises across `run`: `run` times the
/// tangent of [`TITLE_TILT`].
pub(crate) fn title_rise(run: f32) -> f32 {
    run * TITLE_TILT.tan().abs()
}

/// The scale that fits an ordinal `width` by `height` into the disc's
/// `box_width` by `box_height`: at most one, never growing a short run, so the
/// printed number stays inside the circle at any text scale (AX-02).
pub(crate) fn ordinal_scale(width: f32, height: f32, box_width: f32, box_height: f32) -> f32 {
    if width <= 0. || height <= 0. {
        return 1.;
    }
    (box_width * ORDINAL_WIDTH_SHARE / width)
        .min(box_height * ORDINAL_HEIGHT_SHARE / height)
        .min(1.)
}

/// The point `advance` along the tilted title's baseline from `origin`, in the
/// same coordinates `origin` gives.
pub(crate) fn title_point(origin: (f32, f32), advance: f32) -> (f32, f32) {
    let (sin, cos) = TITLE_TILT.sin_cos();
    (origin.0 + advance * cos, origin.1 + advance * sin)
}

/// The title's baseline anchor on `rect`, in `rect`'s own coordinates: the
/// text lead across and [`TITLE_FOOT`] up from the plate's foot.
pub(crate) fn title_anchor(rect: Rect) -> (f32, f32) {
    (rect.left + TEXT_LEAD, rect.bottom - TITLE_FOOT)
}

/// How far the moving white wedge has travelled along the main diagonal at
/// `phase`: zero at the diagonal's leading end and one at its trailing end.
pub(crate) fn wedge_progress(phase: f32) -> f32 {
    0.5 - 0.5 * phase.cos()
}

/// The moving wedge at `phase`, in the sheet's canvas: a wedge centred where
/// the main diagonal's axis stands at [`wedge_progress`], pointing along the
/// diagonal. It is separate from the identifying shards and never rotates them.
pub(crate) fn wedge(phase: f32) -> [(f32, f32); 3] {
    let ((ux, uy), (nx, ny)) = axis(TITLE_TILT);
    let travelled = MAIN_LENGTH * wedge_progress(phase);
    let centre = (MAIN_START.0 + ux * travelled, MAIN_START.1 + uy * travelled);
    let local = [
        (-WEDGE_LENGTH / 2., -WEDGE_HALF),
        (-WEDGE_LENGTH / 2., WEDGE_HALF),
        (WEDGE_LENGTH / 2., 0.),
    ];
    local.map(|(along, across)| {
        (
            centre.0 + ux * along + nx * across,
            centre.1 + uy * along + ny * across,
        )
    })
}

/// When this process first drew a Broadside plate: one clock across every
/// window and every repaint.
fn epoch() -> Instant {
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    *EPOCH.get_or_init(crate::motion::now)
}

/// The sweep's phase `elapsed` seconds after the plate was first drawn:
/// [`WEDGE_RATE`] radians a second, reduced to one turn in `f64` before the
/// cast so a window open for weeks never loses the wedge's place (PRD §43).
pub(crate) fn phase_at(elapsed: f64) -> f32 {
    ((elapsed * WEDGE_RATE) % std::f64::consts::TAU) as f32
}

/// The sweep's phase now: frozen at zero, the rest frame, where the plate may
/// not animate (ID-05, MT-02), and advancing [`WEDGE_RATE`] radians a second
/// otherwise.
pub(crate) fn phase(animates: bool) -> f32 {
    if !animates {
        return 0.;
    }
    let elapsed = crate::motion::now()
        .saturating_duration_since(epoch())
        .as_secs_f64();
    phase_at(elapsed)
}

/// The dark ink the shards take: the reading's dye mixed 68% toward black, the
/// Atlas `deep` (PRD §43: "dark ink on the shards").
pub(crate) fn deep(reading: Reading) -> u32 {
    palette::blend(reading.mark, 0x000000, DEEP_SHARE)
}

/// The ink the ordinal inside the disc takes: the stock lightened or darkened
/// to [`TEXT_CONTRAST`](palette::TEXT_CONTRAST) over the dye the disc is filled
/// with (AX-02), since the reading's own pass checks the words against the
/// plate's ground rather than the dye.
pub(crate) fn disc_ink(reading: Reading) -> u32 {
    ink_on_chrome(reading.stock, [reading.mark; 3], palette::TEXT_CONTRAST)
}

/// The ink the moving white wedge takes: the literal white held to
/// [`GRAPHIC_CONTRAST`](palette::GRAPHIC_CONTRAST) over the dye it crosses, so
/// a bright dye still shows the separate wedge (AX-02).
pub(crate) fn wedge_ink(reading: Reading) -> u32 {
    ink_on_chrome(WHITE, [reading.mark; 3], palette::GRAPHIC_CONTRAST)
}

/// The plate's stock for a session's wash, before AX-02's contrast pass: the
/// printed broadside is pale in both themes, so the `#f9fbfc` stock with 16% of
/// the dye in Full colour and the mapped dye mixed 86% to white in Mono and
/// Tinted. The stock field is the ground itself: the tab's shard box carries no
/// separate stock over the plate.
pub(crate) fn stock(wash: Wash, mode: ColorMode) -> Wash {
    let ground = match mode {
        ColorMode::Full => palette::blend(STOCK, wash.mark, STOCK_SHARE),
        ColorMode::Monochrome | ColorMode::Tinted => {
            palette::blend(wash.mark, 0xffffff, MODE_STOCK_SHARE)
        }
    };
    Wash {
        ground,
        stock: ground,
        ..wash
    }
}

/// How many drawing operations one plate paints for `form` and `cut` at
/// `density`: a bounded proxy (at most [`MAX_PRIMITIVES`]), never a timing.
#[cfg(test)]
pub(crate) fn primitive_count(form: u8, cut: u8, density: super::display::Density) -> usize {
    let _ = cut;
    let count = shard_count(form);
    match density {
        super::display::Density::Expanded => 4 + count,
        super::display::Density::Tab => count,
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
    /// the plate's art box, as the Atlas canvas fills the badge. A plate grown
    /// for larger text stretches the canvas with it, so the disc and shards
    /// keep their canvas bounds (AX-02).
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

/// The art canvas in the expanded plate: the whole plate inside its 1 px
/// border (PRD §43).
pub(crate) fn art_box(rect: Rect) -> Rect {
    Rect::new(
        rect.left + BORDER,
        rect.top + BORDER,
        rect.width() - 2. * BORDER,
        rect.height() - 2. * BORDER,
    )
}

/// The art box in the folded tab: the 26 px shard box at the tab's leading
/// inset, on the physical left in every locale (PRD §43).
pub(crate) fn tab_box(rect: Rect, metrics: Metrics) -> Rect {
    Rect::new(
        rect.left + metrics.inset,
        rect.top + (rect.height() - metrics.mark) / 2.,
        metrics.mark,
        metrics.mark,
    )
}

/// The disc's bounding box on `rect`, in `rect`'s own coordinates: the box the
/// ordinal is centred in, 52 units across the canvas at the plate's scale.
pub(crate) fn disc_box(rect: Rect) -> Rect {
    let frame = Frame::expanded(art_box(rect));
    let (cx, cy) = frame.point(DISC_CENTRE.0, DISC_CENTRE.1);
    let rx = DISC_RADIUS * frame.ux;
    let ry = DISC_RADIUS * frame.uy;
    Rect::new(cx - rx, cy - ry, 2. * rx, 2. * ry)
}
