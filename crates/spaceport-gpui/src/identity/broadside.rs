// ABOUTME: Broadside's art (PRD §43): the 390 × 108 Constructivist plate, its disc, corridor wedges, shards and folded square.
// ABOUTME: Data and plain geometry: constants, the corridor wedges, the shard transforms, the title tilt and the folded shards.

//! Treatment 18, Broadside (PRD §43): a 390 × 108 px Constructivist plate with
//! square corners, drawn in the sheet's 380 × 108 canvas stretched over the
//! plate (Atlas `device()`: `k = 17`).
//!
//! The sheet's construction: a 52-unit disc (26-unit radius) anchored off the
//! left edge at (30, 54) in the dye, with the ordinal printed inside it; the
//! host-and-code line along the plate's head; the project title along the
//! foot, rotated `-0.172` radians (`TITLE_TILT`); two crossing diagonal wedges
//! in the clear corridor above the head line and below the title's
//! `-0.172` radian top edge — the main diagonal, a tapered wedge in the dye
//! whose lower edge runs at the title's tilt (or more steeply where the room
//! ends first), and the cross diagonal, a second-ink band descending across
//! it; and `1 + F` parallel wedge shards on the
//! right, centred at (362, 46), rotated by `[0, -0.8, 0.7, -0.36, 1.43][F] +
//! 0.73C` (PRD §43). The shards take the dark ink `mix(dye, black, .68)`,
//! while the disc and the main diagonal take the dye.
//!
//! `F` selects the base rotation and, with `1 + F`, the number of parallel
//! shards; `C` rotates the whole shard group a further `0.73` radians each cut.
//! `D` is not read: the sheet draws this treatment from `F`, `C` and the clock
//! alone, as its hash line states.
//!
//! The plate is always pale. A printed broadside needs the dark shards to read
//! against its paper, so the ground is the `#f9fbfc` stock with 16% of the
//! session's dye mixed in on a light or a dark theme in Full colour, and the
//! mapped dye mixed 86% to white in Mono and Tinted, as Cassette's, Punchcard's
//! and Gridline's paper is. The reading's contrasted dye carries the disc and
//! the main diagonal, its second ink the cross diagonal, and the deep ink the
//! shards. The wedges live in the corridor [`corridor`] between the head line
//! and the title's own `-0.172` radian top edge, so the title and the head line
//! always stand on the plate's plain stock: AX-02's backing rule holds the
//! words to [`TEXT_CONTRAST`](palette::TEXT_CONTRAST) over `reading.ground`
//! without one ink having to clear a dark dye and the pale stock at once. The
//! white wedge is held to
//! [`GRAPHIC_CONTRAST`](palette::GRAPHIC_CONTRAST) over both the dye and the
//! second ink it crosses ([`wedge_ink`]), and the ordinal inside the disc takes
//! an ink held to the
//! text floor over the dye ([`disc_ink`]) — or the reading's text over the
//! stock where an exhausted workspace draws no disc at all ([`ordinal_ink`]).
//!
//! The corridor and the offsets scale with the plate: the head line sits at
//! [`head_top`] and the title's baseline at [`title_anchor`], both proportional
//! to the plate's height, and a plate whose text outgrows the sheet's body
//! reserves the tilted title's full-room rise below the head line
//! ([`tilted_height`]), so at 200% text a full-room title still clears the
//! head band. The leading room is 66 sheet units past the disc; the trailing
//! room is 90 sheet units, both clear of the shard group and wide enough for
//! the tilted title to fit under its own cleared corridor.
//!
//! The folded tab keeps the shards alone, fitted into a 20-unit square centred
//! in the tab's 26-unit art box: the same `1 + F` cut paper shards at the same
//! rotation, scaled so the rotated group's bounding square is 20 units. The
//! gaps between shards stay proportional (`SHARD_GAP` at the scaled pitch) and
//! stay visible after rotation (at least [`TAB_GAP_MIN`] units for two or more
//! shards), and the large background wedges are suppressed.
//!
//! Motion: a separate white wedge travels through the corridor from its
//! leading end to its trailing end on a ping-pong sweep at `WEDGE_RATE` radians
//! a second, clipped to the corridor and painted above both corridor wedges
//! with its ink held to the graphic floor over both; the identifying shards
//! never rotate and never move. A plate that may not animate (ID-05, MT-02) stands at phase
//! zero, where the wedge rests at the diagonal's leading end, and the folded
//! tab reads no clock.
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
use super::measure::{self, Rect};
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

/// The room the expanded plate keeps clear at its trailing edge: 90 sheet
/// units from the right (92.37 px), which clears the shard group's 34.5-unit
/// reach and bounds the tilted title's full-room rise below its corridor at
/// the sheet's body size.
const TEXT_TRAIL_UNITS: f32 = 90.;
pub(crate) const TEXT_TRAIL: f32 = TEXT_TRAIL_UNITS * PLATE_WIDTH / CANVAS_WIDTH;

/// The padding the expanded plate keeps above and below its two lines when it
/// grows, so a plate grown for larger text never clips them (AX-02).
pub(crate) const V_PAD: f32 = 12.;

/// The plate's 1 px border, which insets the art canvas.
pub(crate) const BORDER: f32 = 1.;

/// The top of the host-and-code line along the plate's head at the 108 px
/// plate, scaled with the plate's height by [`head_top`].
pub(crate) const HEAD_TOP: f32 = 8.;

/// How far above the plate's foot the tilted title's baseline runs at the
/// 108 px plate (PRD §43: "Keep the project along the foot"), scaled with the
/// plate's height by [`title_foot`].
pub(crate) const TITLE_FOOT: f32 = 16.;

/// The share of the title's size its box keeps below the tilted baseline.
pub(crate) const TITLE_DESCENT: f32 = 0.3;

/// The share of the disc's box the ordinal's run may use across and down, so
/// the printed number stays inside the circle at any text scale (AX-02).
pub(crate) const ORDINAL_WIDTH_SHARE: f32 = 0.72;
pub(crate) const ORDINAL_HEIGHT_SHARE: f32 = 0.5;

/// The clearance between the corridor's wedges and the head line and title's
/// top edge, so no wedge ever reaches a word's line box (AX-02).
pub(crate) const WEDGE_CLEARANCE: f32 = 2.;

/// The cross diagonal's points as fractions of the corridor triangle's edges:
/// its upper end starts and ends along the top edge, and its lower end starts
/// and ends along the corridor's lower (title-adjacent) edge, so the band
/// descends across the main wedge.
pub(crate) const CROSS_TOP_START: f32 = 0.30;
pub(crate) const CROSS_TOP_END: f32 = 0.44;
pub(crate) const CROSS_LOWER_START: f32 = 0.50;
pub(crate) const CROSS_LOWER_END: f32 = 0.64;

/// The share of the corridor the moving white wedge's sweep starts and ends
/// at: the wedge stays inside the corridor's tapering end.
pub(crate) const WEDGE_START: f32 = 0.12;
pub(crate) const WEDGE_END: f32 = 0.78;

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
/// The title's baseline anchor on the standard 380 × 108 sheet canvas: 66
/// units in from the leading edge and 16 units up from the foot.
#[cfg(test)]
pub(crate) const TITLE_ANCHOR: (f32, f32) = (TEXT_LEAD_UNITS, CANVAS_HEIGHT - TITLE_FOOT);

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
/// across, travelling the corridor's main wedge on a ping-pong sweep at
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

/// The drawing operations one plate paints, at most: the disc, the two corridor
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

/// The room the expanded plate leaves its words between the lead and the
/// trailing margin.
pub(crate) fn text_room(rect: Rect) -> f32 {
    (rect.width() - TEXT_LEAD - TEXT_TRAIL).max(0.)
}

/// The top of the head line on `rect`: [`HEAD_TOP`] at the 108 px plate scaled
/// with the plate's height (AX-02).
pub(crate) fn head_top(rect: Rect) -> f32 {
    rect.top + HEAD_TOP * rect.height() / PLATE_HEIGHT
}

/// The titled baseline's height on `rect`: [`TITLE_FOOT`] up from the plate's
/// foot, scaled with the plate's height (AX-02).
pub(crate) fn title_foot(rect: Rect) -> f32 {
    rect.bottom - TITLE_FOOT * rect.height() / PLATE_HEIGHT
}

/// The head line's band on `rect`: the fitted line from the lead across
/// [`text_room`], at the body's own line height. The words stand on the plain
/// plate, and the corridor keeps every wedge clear of this band (AX-02).
pub(crate) fn head_band(rect: Rect, text_size: f32) -> Rect {
    Rect::new(
        rect.left + TEXT_LEAD,
        head_top(rect),
        text_room(rect),
        measure::body_height(text_size),
    )
}

/// The title's baseline anchor on `rect`, in `rect`'s own coordinates: the
/// text lead across and [`title_foot`] up from the plate's foot.
pub(crate) fn title_anchor(rect: Rect) -> (f32, f32) {
    (rect.left + TEXT_LEAD, title_foot(rect))
}

/// How far the tilted title's baseline rises across `run`: `run` times the
/// tangent of [`TITLE_TILT`].
pub(crate) fn title_rise(run: f32) -> f32 {
    run * TITLE_TILT.tan().abs()
}

/// The tilted title's full-room band on `rect`: the parallelogram the fitted
/// run can ink, from the `-0.172` radian baseline's ascent to its descent.
/// Words stand on the plain plate, so no wedge may intersect it (AX-02).
#[cfg(test)]
pub(crate) fn title_band(rect: Rect, text_size: f32) -> [(f32, f32); 4] {
    let origin = title_anchor(rect);
    let run = text_room(rect);
    let size = text_size * PROJECT_SCALE;
    let (sin, cos) = TITLE_TILT.sin_cos();
    let up = (sin, -cos);
    let down = (-sin, cos);
    let desc = size * TITLE_DESCENT;
    let top_left = (origin.0 + up.0 * size, origin.1 + up.1 * size);
    let top_right = (top_left.0 + cos * run, top_left.1 + sin * run);
    let bottom_right = (
        origin.0 + cos * run + down.0 * desc,
        origin.1 + sin * run + down.1 * desc,
    );
    let bottom_left = (origin.0 + down.0 * desc, origin.1 + down.1 * desc);
    [top_left, top_right, bottom_right, bottom_left]
}

/// The clear corridor above the title and below the head line, in `rect`'s own
/// coordinates: `A` the top-left corner, `B` the top-right and `C` the
/// bottom-left. Its top edge sits [`WEDGE_CLEARANCE`] below the head band, and
/// its lower edge runs at [`TITLE_TILT`] (or steeper, when the room ends first)
/// from [`WEDGE_CLEARANCE`] above the title's top edge, so the main diagonal
/// wedge fits only the plain ground.
pub(crate) fn corridor(rect: Rect, text_size: f32) -> [(f32, f32); 3] {
    let lead = rect.left + TEXT_LEAD;
    let top = head_band(rect, text_size).bottom + WEDGE_CLEARANCE;
    let lower = title_anchor(rect).1 - text_size * PROJECT_SCALE - WEDGE_CLEARANCE;
    let drop = lower - top;
    let reach = if drop > 0. {
        (drop / TITLE_TILT.tan().abs()).min(text_room(rect))
    } else {
        0.
    };
    let bottom = if drop > 0. { lower } else { top };
    [(lead, top), (lead + reach, top), (lead, bottom)]
}

/// The main diagonal wedge along the title's axis, in the dye (PRD §43: "Use
/// the dye on the disc and main diagonal"): the corridor above the title.
pub(crate) fn main_diagonal(rect: Rect, text_size: f32) -> [(f32, f32); 3] {
    corridor(rect, text_size)
}

/// A point `share` of the way from `from` to `to`.
fn lerp(from: (f32, f32), to: (f32, f32), share: f32) -> (f32, f32) {
    (
        from.0 + (to.0 - from.0) * share,
        from.1 + (to.1 - from.1) * share,
    )
}

/// The cross diagonal wedge, in the second ink (PRD §43: "Cross diagonal
/// wedges"): a band of the corridor's convex combinations descending from its
/// upper end on the top edge to its lower end on the corridor's lower edge, so
/// its four corners stay inside the plain ground and it crosses the main
/// diagonal in the opposite direction.
pub(crate) fn cross_diagonal(rect: Rect, text_size: f32) -> [(f32, f32); 4] {
    let [top_left, top_right, lower_left] = corridor(rect, text_size);
    [
        lerp(top_left, top_right, CROSS_TOP_START),
        lerp(top_left, top_right, CROSS_TOP_END),
        lerp(lower_left, top_right, CROSS_LOWER_END),
        lerp(lower_left, top_right, CROSS_LOWER_START),
    ]
}

/// The fitted plate height when the text outgrows the sheet's body: the head
/// line, the tilted title's full-room rise beneath its corridor and the
/// foot's inset, with [`HEAD_TOP`] and [`TITLE_FOOT`] scaled with the plate's
/// height, so a full-room title at 200% text still clears the head band
/// (AX-02).
pub(crate) fn tilted_height(text_size: f32) -> f32 {
    let share = (HEAD_TOP + TITLE_FOOT) / PLATE_HEIGHT;
    let needed = text_size * PROJECT_SCALE
        + title_rise(text_room(Rect::new(0., 0., PLATE_WIDTH, PLATE_HEIGHT)))
        + measure::body_height(text_size)
        + 2. * WEDGE_CLEARANCE;
    needed / (1. - share)
}

/// The point `advance` along the tilted title's baseline from `origin`, in the
/// same coordinates `origin` gives.
pub(crate) fn title_point(origin: (f32, f32), advance: f32) -> (f32, f32) {
    let (sin, cos) = TITLE_TILT.sin_cos();
    (origin.0 + advance * cos, origin.1 + advance * sin)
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

/// The signed area of a polygon: positive when its vertices run clockwise in
/// screen coordinates (y down).
fn signed_area(points: &[(f32, f32)]) -> f32 {
    let mut sum = 0.;
    for index in 0..points.len() {
        let (x1, y1) = points[index];
        let (x2, y2) = points[(index + 1) % points.len()];
        sum += x1 * y2 - x2 * y1;
    }
    sum * 0.5
}

/// Where the segment `p`–`q` crosses the infinite edge `a`–`b`.
fn crossing(p: (f32, f32), q: (f32, f32), a: (f32, f32), b: (f32, f32)) -> (f32, f32) {
    let d = (q.0 - p.0, q.1 - p.1);
    let e = (b.0 - a.0, b.1 - a.1);
    let denominator = d.0 * e.1 - d.1 * e.0;
    if denominator.abs() < f32::EPSILON {
        return q;
    }
    let t = ((a.0 - p.0) * e.1 - (a.1 - p.1) * e.0) / denominator;
    (p.0 + d.0 * t, p.1 + d.1 * t)
}

/// The part of `subject` inside the convex `clip` polygon (Sutherland–Hodgman),
/// in the polygon's own coordinates. The clip is oriented clockwise in screen
/// coordinates before clipping, whatever order its vertices arrive in.
pub(crate) fn clip_convex(subject: &[(f32, f32)], clip: &[(f32, f32)]) -> Vec<(f32, f32)> {
    if subject.len() < 3 || clip.len() < 3 {
        return Vec::new();
    }
    let mut clip = clip.to_vec();
    if signed_area(&clip) < 0. {
        clip.reverse();
    }
    let mut output = subject.to_vec();
    for index in 0..clip.len() {
        if output.is_empty() {
            break;
        }
        let a = clip[index];
        let b = clip[(index + 1) % clip.len()];
        // Clockwise in screen coordinates (y down): the interior lies where
        // this cross product is positive.
        let inside = |point: (f32, f32)| {
            (b.0 - a.0) * (point.1 - a.1) - (b.1 - a.1) * (point.0 - a.0) >= -1e-4
        };
        let mut next: Vec<(f32, f32)> = Vec::with_capacity(output.len() + 2);
        for current in 0..output.len() {
            let point = output[current];
            let previous = output[(current + output.len() - 1) % output.len()];
            match (inside(point), inside(previous)) {
                (true, true) => next.push(point),
                (true, false) => {
                    next.push(crossing(previous, point, a, b));
                    next.push(point);
                }
                (false, true) => next.push(crossing(previous, point, a, b)),
                (false, false) => {}
            }
        }
        output = next;
    }
    output
}

/// Whether `a` and `b` share any area at all, both convex polygons in the same
/// coordinates.
#[cfg(test)]
pub(crate) fn overlaps_convex(a: &[(f32, f32)], b: &[(f32, f32)]) -> bool {
    let clipped = clip_convex(a, b);
    clipped.len() >= 3 && signed_area(&clipped).abs() > 1e-4
}

/// How far the moving white wedge has travelled along the corridor at `phase`:
/// zero at the sweep's start and one at its end.
pub(crate) fn wedge_progress(phase: f32) -> f32 {
    0.5 - 0.5 * phase.cos()
}

/// The moving white wedge at `phase`, in `rect`'s own coordinates: a wedge
/// pointing along the `-0.172` radian axis at [`wedge_progress`] of the
/// corridor's sweep, scaled to the corridor's height there and clipped inside
/// the corridor, so it travels through the corridor's wedges and never leaves
/// the plain ground to reach the words. It is separate from the identifying
/// shards and never rotates them.
pub(crate) fn wedge(rect: Rect, text_size: f32, phase: f32) -> Vec<(f32, f32)> {
    let [top_left, top_right, lower_left] = corridor(rect, text_size);
    let drop = lower_left.1 - top_left.1;
    let reach = top_right.0 - top_left.0;
    if drop <= 0. || reach <= 0. {
        return Vec::new();
    }
    let share = WEDGE_START + (WEDGE_END - WEDGE_START) * wedge_progress(phase);
    let height = drop * (1. - share);
    let centre = (top_left.0 + share * reach, top_left.1 + height / 2.);
    let half = WEDGE_HALF * (height / drop).min(1.);
    let (sin, cos) = TITLE_TILT.sin_cos();
    let point = |along: f32, across: f32| {
        (
            centre.0 + cos * along - sin * across,
            centre.1 + sin * along + cos * across,
        )
    };
    let triangle = [
        point(-WEDGE_LENGTH / 2., -half),
        point(-WEDGE_LENGTH / 2., half),
        point(WEDGE_LENGTH / 2., 0.),
    ];
    clip_convex(&triangle, &[top_left, top_right, lower_left])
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

/// The ink the ordinal inside the drawn disc takes: the stock lightened or
/// darkened to [`TEXT_CONTRAST`](palette::TEXT_CONTRAST) over the dye the disc
/// is filled with (AX-02), since the reading's own pass checks the words
/// against the plate's ground rather than the dye.
pub(crate) fn disc_ink(reading: Reading) -> u32 {
    ink_on_chrome(reading.stock, [reading.mark; 3], palette::TEXT_CONTRAST)
}

/// The ink the ordinal takes when the plate draws its art (`drawn`) or when an
/// exhausted workspace draws no disc at all: over the drawn disc the dye's held
/// ink ([`disc_ink`]), otherwise the reading's own text against the plate's
/// ground, so an exhausted plate never inks its ordinal against a dye that was
/// not painted (H-06, AX-02).
pub(crate) fn ordinal_ink(drawn: bool, reading: Reading) -> u32 {
    if drawn {
        disc_ink(reading)
    } else {
        reading.text
    }
}

/// The ink the moving white wedge takes: the literal white held to
/// [`GRAPHIC_CONTRAST`](palette::GRAPHIC_CONTRAST) over both the dye and the
/// second ink its corridor sweep crosses, so it stays visible on either wedge
/// in every mode and theme (AX-02).
pub(crate) fn wedge_ink(reading: Reading) -> u32 {
    ink_on_chrome(
        WHITE,
        [reading.mark, reading.contour, reading.contour],
        palette::GRAPHIC_CONTRAST,
    )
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
    /// the plate, as the Atlas canvas fills the badge. A plate grown for larger
    /// text stretches the canvas with it, so the disc and shards keep their
    /// canvas bounds (AX-02).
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
/// ordinal is centred in, 52 units across the canvas at the plate's scale. The
/// painter draws the disc through `Frame::expanded(plate)`, so this box uses
/// the same frame and the ordinal sits exactly on the painted disc.
pub(crate) fn disc_box(rect: Rect) -> Rect {
    let frame = Frame::expanded(rect);
    let (cx, cy) = frame.point(DISC_CENTRE.0, DISC_CENTRE.1);
    let rx = DISC_RADIUS * frame.ux;
    let ry = DISC_RADIUS * frame.uy;
    Rect::new(cx - rx, cy - ry, 2. * rx, 2. * ry)
}
