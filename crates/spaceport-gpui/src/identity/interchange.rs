// ABOUTME: Interchange's art (Atlas volumeArt ix = 5, PRD §46): the 399 × 101 plate, its stopIcon, route, stops, marker and inks.
// ABOUTME: Data and plain geometry: constants, the stopIcon's housings and arrow, the route, the marker and the volume inks.

//! Treatment 21, Interchange (PRD §46): the Atlas `volumeArt` branch `ix = 5`
//! (`k = 20`) drawing in its own 399 × 101 canvas at one unit per logical
//! pixel, with 8 px expanded corners (`.folio.t20 { border-radius: 8px }`) and
//! the Atlas's 5 px folded tab corners (`.folio.mini { border-radius: 5px }`,
//! which `t20` does not override).
//!
//! The expanded plate, in the Atlas's painting order:
//!
//! - `stopIcon(43, 40, 28)`: the 28-unit sign at (43, 40) — its centre 15
//!   units in from the leading edge and 12 down — with `C`'s housing in the
//!   accent `A`: a disc of radius 28 (`C` = 0), the square `box(15, 12, 56, 56)`
//!   (`C` = 1), the four-point burst `burst(43, 40, 4, 28·.56, 28)` (`C` = 2)
//!   or the disc with a paper ring at `28·.83` 2.66 units wide (`C` = 3). `F`
//!   then turns the arrow polygon (below) inside it.
//! - `type(host, 85, 47, 41, 'UI', F, 207)`: the host in 41 px type at (85, 47),
//!   207 px wide at most.
//! - `mono(proj, 87, 67, 14)`: the mono row — the project and the pane's code —
//!   at 14 px, 2 px in from the host's origin and standing on y = 67.
//! - `type('#' + num, 313, 54, 24, 'UI', lum(A) < .36 ? L : A, 53)`: the ordinal
//!   by itself at the far end, 24 px at (313, 54), 53 px wide at most, in the
//!   light ink over a dark accent and the accent itself otherwise.
//! - `let y = [76, 95, 78, 90, 74][F]` and the edge-to-edge route
//!   `[[0, 86], [72, 86], [83, y], [188 + 9F, y], [236, 86], [399, 86]]` stroked
//!   in `A` at 5 units.
//! - the six 5-unit stops `disk(x, j, 5, F, P, 2)` at
//!   `[33, 86], [108, y], [164, y], [247, 86], [310, 86], [376, 86]`: filled in
//!   the light ink `F` and ringed in the plate's paper `P` at 2 units.
//! - the marker: `x = (t · 50) % 399`, drawn as `disk(x, y(x), 6, Y, P, 2)` at
//!   the route's own y for `x` (interpolated along the segment that crosses
//!   `x`), and skipped where no route vertex lies ahead (`i < 1`).
//!
//! `F` selects the arrow's rotation `[-1.57, 0, 1.57, π, −.79]` radians about
//! the sign's centre — up, right, down, left and north-east — and with its
//! index the route's detour height and split `188 + 9F`; `C` selects the four
//! housings. `D` is not read: the sheet draws this treatment from `F`, `C` and
//! the clock alone.
//!
//! The arrow is the Atlas's filled polygon
//! `[[−.67r, −.11r], [.12r, −.11r], [.12r, −.51r], [.72r, 0], [.12r, .51r],
//! [.12r, .11r], [−.67r, .11r]]` turned by `F`'s angle: a shaft from −.67r to
//! .12r, .11r either side, and a head .51r either side reaching .72r (20.16
//! units on the 28-unit sign, 9.36 on the folded tab's 13). Its ink is the
//! Atlas's `lum(A) > .34 ? D : L`: the plate's paper `D` over a bright accent
//! and the light ink `L` over a dark one, held to
//! [`GRAPHIC_CONTRAST`](palette::GRAPHIC_CONTRAST) over the accent.
//!
//! Inks follow the Atlas `volumeInk` for `k = 20`: the study's stock is
//! `#101a29` — `lum(#101a29) < .32`, so `dark` is true and the plate stands on
//! this dark paper in both themes — mixed 28% with the session's dye, nudged
//! 6.2% toward white on a dark interface theme (`k = 20` is in the Atlas's
//! `[15, 16, 20, 24, 30]` list). The light ink `F`/`L` is
//! `mix(#f4f7f3, dye, .11)`, the accent `A` the route and the sign take is
//! `mix(soft, #ffb81c, .14)` with `soft = mix(dye, white, .52)`, the third ink
//! `Y` the marker takes is `mix(contour, #f45445, .45)`, and the companion
//! `B` — `mix(dye, #53e0ff, .22)`, which this branch does not paint — is kept
//! for the model proof. `P` (the plate's paper) and `D` (the deep ink) are the
//! reading's own ground, so AX-02's contrast pass holds the stock under the
//! stopped rings. In Mono and Tinted the stock takes the mapped dye mixed 86%
//! toward black, as Contact Sheet's dark stock does, and each study stop is
//! mapped through the colour mode first, so a monochrome plate carries no hue.
//!
//! The AX-02 holds on the art: `A`, `F` and `Y` are each held to
//! [`GRAPHIC_CONTRAST`](palette::GRAPHIC_CONTRAST) over the plate the reading
//! paints, the arrow's ink is held over the accent it stands on, and the
//! ordinal's Atlas ink is held to [`TEXT_CONTRAST`](palette::TEXT_CONTRAST)
//! over the plate. The host, the project and the code take the reading's own
//! text and muted inks (the shared role map) rather than the Atlas's `F`, and
//! the mono row joins the project and the code where the Atlas sets
//! `project + '   #' + ordinal`: the app's display list states the ordinal
//! once, by itself at the far end, so the mono row carries the project and the
//! pane's code and the ordinal is the display list's own `#1` where the Atlas
//! writes `'#' + num` in both `proj` and the far-end `type`. The ordinal is
//! scaled to the Atlas's 53 px maximum width with the window's own shaping
//! (AX-02: a wide glyph or a long ordinal scales rather than clipping).
//!
//! The words keep the Atlas's origins and baselines as line boxes: the host
//! stands 85 px in with its foot at 47, the mono row 87 in with its foot at 67
//! and the ordinal 313 in with its foot at 54, all measured from the plate's
//! own 399 × 101 canvas. The column is held above the route's band
//! ([`ART_BAND`]: the sheet below [`ROUTE_TOP`], 67, where the marker's highest
//! reach stands), and a plate grown for larger text grows upward from that
//! foot, so the words never cross the route (AX-02). The expansion between the
//! host and the mono row is the 6 px that puts a 41 px host's foot on 47 and a
//! 14 px mono row's foot on 67.
//!
//! Motion: the marker is interpolated along the route at 50 sheet units a
//! second, one lap of the 399-unit canvas at a time. The arrow, the housings,
//! the stops and the folded tab never move: the arrow points where `F` puts it
//! and is independent of any terminal navigation (PRD §46: "Keep the arrow
//! stationary and independent of terminal navigation"). A plate that may not
//! animate (ID-05, MT-02) stands at the Atlas's rest frame, the marker at its
//! `t = 0` place (0, 86), and the folded tab draws no route and no marker.
//!
//! The folded tab draws the Atlas's mini `stopIcon(14, 14, 13)` on its own
//! 28 × 28 canvas, one unit per `26 / 28` logical pixels in the 26 px art box,
//! with the same `C` housings and `F` arrow, and reads no clock.
//!
//! Nothing here reads a clock, a title or a palette to decide a form: every
//! constant is the Atlas's or PRD §46's, and the pure functions that read them
//! are pinned by `tests/interchange*.rs` without a window. The painter is
//! `interchange/paint.rs`.

use std::sync::OnceLock;
use std::time::Instant;

use spaceport_settings::contrast::{ink_on_chrome, luminance};
use spaceport_settings::{ColorMode, Theme, Tint};

use super::display::Metrics;
use super::measure::Rect;
use super::palette::{self, Reading, Wash};

mod paint;

pub(crate) use paint::body;

/// The treatment ID Interchange draws (PRD §46).
pub(crate) const TREATMENT: u8 = 21;

/// The size the mono row is shaped at, against the body's `text_size`: the
/// Atlas sets it `mono(proj, 87, 67, 14)` against its 14 px body, so the row is
/// `1.0 × text_size`.
pub(crate) const PROJECT_SCALE: f32 = 1.0;

/// The size the host is shaped at, against the body's `text_size`: the Atlas
/// draws it 41 px against the 14 px body, `41 / 14`.
pub(crate) const HOST_SCALE: f32 = 41. / 14.;

/// The size the ordinal is shaped at, against the body's `text_size`: the
/// Atlas draws it 24 px against the 14 px body, `24 / 14`.
pub(crate) const ORDINAL_SCALE: f32 = 24. / 14.;

/// The host's shape size at `text_size` (Atlas `type(host, 85, 47, 41, …)`).
pub(crate) fn host_size(text_size: f32) -> f32 {
    text_size * HOST_SCALE
}

/// The ordinal's shape size at `text_size` (Atlas `type('#' + num, 313, 54,
/// 24, …)`).
pub(crate) fn ordinal_size(text_size: f32) -> f32 {
    text_size * ORDINAL_SCALE
}

/// The room the text column takes from the plate's leading edge: the Atlas
/// sets the host at x = 85.
pub(crate) const TEXT_LEAD: f32 = 85.;
/// The Atlas sets the mono row at x = 87, two units in from the host inside
/// the same column.
pub(crate) const MONO_LEAD: f32 = 87.;
/// The two units the mono row is set in from the host ([`MONO_LEAD`] against
/// [`TEXT_LEAD`]).
pub(crate) const MONO_INDENT: f32 = MONO_LEAD - TEXT_LEAD;
/// The ordinal's own origin at the far end of the plate (`type('#' + num, 313,
/// …)`).
pub(crate) const ORDINAL_X: f32 = 313.;
/// The ordinal's 53 px maximum width (Atlas `type(…, 53)`), which AX-02 scales
/// the ordinal to fit.
pub(crate) const ORDINAL_MAX_WIDTH: f32 = 53.;
/// The host's 207 px maximum width (Atlas `type(host, …, 207)`).
pub(crate) const HOST_MAX_WIDTH: f32 = 207.;
/// The room the expanded plate keeps clear at its trailing edge: the ordinal's
/// own box from x = 313, 86 px.
pub(crate) const TEXT_TRAIL: f32 = PLATE_WIDTH - ORDINAL_X;

/// The padding the expanded plate keeps at the top when it grows for larger
/// text, so a grown plate never clips its words (AX-02).
pub(crate) const V_PAD: f32 = 12.;

/// The plate's 1 px border, which insets the art canvas.
pub(crate) const BORDER: f32 = 1.;

/// The host's line foot on the 101-unit plate (Atlas baseline 47), which the
/// 6 px gap and the mono row's 67 place the column on.
#[cfg(test)]
pub(crate) const HOST_BASELINE: f32 = 47.;
/// The mono row's line foot on the 101-unit plate (Atlas baseline 67).
pub(crate) const MONO_BASELINE: f32 = 67.;
/// The ordinal's line foot on the 101-unit plate (Atlas baseline 54).
pub(crate) const ORDINAL_BASELINE: f32 = 54.;
/// How far the ordinal's foot stands above the mono row's: 67 − 54, so a
/// standard plate puts the ordinal's box at 30..54 while the mono row stands
/// at 53..67.
pub(crate) const ORDINAL_LIFT: f32 = MONO_BASELINE - ORDINAL_BASELINE;

/// Interchange's expanded plate: 399 × 101, 8 px corners
/// (`.folio.t20 { border-radius: 8px }`), a 6 px gap between the 41 px host's
/// foot and the 14 px mono row's foot, and no mark beside the text, because
/// the sign and the route are the plate's own canvas. The width is fixed, so
/// the narrowest and widest plates are one.
pub(crate) const EXPANDED: Metrics = Metrics {
    corners_bottom_right: 8.,
    corners_left: 8.,
    corners_right: 8.,
    gap: 6.,
    height: PLATE_HEIGHT,
    inset: TEXT_LEAD,
    mark: 0.,
    mark_gap: 0.,
    narrowest: PLATE_WIDTH,
    width: PLATE_WIDTH,
    widest: PLATE_WIDTH,
};

/// Interchange's folded tab: 32 px tall, the Atlas's 5 px corners
/// (`.folio.mini { border-radius: 5px }`, which `t20` does not override), with
/// the sheet's `stopIcon(14, 14, 13)` drawn in the 26 px art box that leads
/// the initials, host, ordinal and code.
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

/// The plate the Atlas's `volumeArt` branch draws Interchange in: the canvas
/// is the plate's own size (Atlas `W = info[4]`, 399 × 101), so one unit is
/// one logical pixel and there is nothing to stretch.
pub(crate) const PLATE_WIDTH: f32 = 399.;
pub(crate) const PLATE_HEIGHT: f32 = 101.;
pub(crate) const CANVAS_WIDTH: f32 = PLATE_WIDTH;
pub(crate) const CANVAS_HEIGHT: f32 = PLATE_HEIGHT;

/// The Atlas's 28 × 28 mini canvas for the volume studies (`W = mini ? 28 : …`).
pub(crate) const TAB_BOX: f32 = 28.;

/// The expanded `stopIcon(43, 40, 28)`: its centre 15 units in from the
/// leading edge and 12 down, and its 28-unit radius.
pub(crate) const SIGN_CENTRE: (f32, f32) = (43., 40.);
pub(crate) const SIGN_RADIUS: f32 = 28.;

/// The folded tab's mini `stopIcon(14, 14, 13)` on the 28 × 28 canvas.
pub(crate) const TAB_CENTRE: (f32, f32) = (14., 14.);
pub(crate) const TAB_SIGN_RADIUS: f32 = 13.;

/// The `C` = 2 burst: four points, its valleys at `.56` of the sign's radius
/// (Atlas `burst(x, y, 4, r·.56, r, A)`).
pub(crate) const BURST_POINTS: usize = 4;
pub(crate) const BURST_INNER: f32 = 0.56;

/// The `C` = 3 concentric housing's ring: a `r·.83` radius, `r·.095` wide
/// (Atlas `disk(x, y, r·.83, null, P, r·.095)`).
pub(crate) const RING_RADIUS: f32 = 0.83;
pub(crate) const RING_STROKE: f32 = 0.095;

/// The arrow polygon's proportions of the sign's radius: the tail at `−.67r`,
/// the shoulder at `.12r`, the shaft `.11r` either side, the head `.51r`
/// either side and the tip at `.72r` (Atlas
/// `[[−.67r, −.11r], [.12r, −.11r], [.12r, −.51r], [.72r, 0], [.12r, .51r],
/// [.12r, .11r], [−.67r, .11r]]`).
pub(crate) const ARROW_TAIL: f32 = -0.67;
pub(crate) const ARROW_SHOULDER: f32 = 0.12;
pub(crate) const ARROW_THICKNESS: f32 = 0.11;
pub(crate) const ARROW_HEAD: f32 = 0.51;
pub(crate) const ARROW_REACH: f32 = 0.72;

/// `F`'s five arrow rotations in radians (Atlas `[-1.57, 0, 1.57, PI, -.79]`):
/// up, right, down, left and north-east, turning the right-pointing polygon
/// about the sign's centre.
pub(crate) const ARROW_ANGLES: [f32; 5] = [-1.57, 0., 1.57, std::f32::consts::PI, -0.79];

/// The route's baseline y, its stroke weight (Atlas `poly(route, null, A, 5)`)
/// and the x it leaves and returns to the baseline.
pub(crate) const ROUTE_Y: f32 = 86.;
pub(crate) const ROUTE_STROKE: f32 = 5.;
pub(crate) const ROUTE_LEAD_X: f32 = 72.;
pub(crate) const ROUTE_BEND_X: f32 = 83.;
pub(crate) const ROUTE_SPLIT_BASE: f32 = 188.;
pub(crate) const ROUTE_SPLIT_STEP: f32 = 9.;
pub(crate) const ROUTE_RETURN_X: f32 = 236.;

/// `F`'s detour heights: the line bends from y = 86 to this y between x = 83
/// and x = 188 + 9F (PRD §46: "[76, 95, 78, 90, 74]").
pub(crate) const DETOURS: [f32; 5] = [76., 95., 78., 90., 74.];

/// The six stops the route crosses: `[33, 108, 164, 247, 310, 376]` across,
/// 5 units in radius, ringed at 2 (Atlas `disk(x, j, 5, F, P, 2)`).
pub(crate) const STOPS: usize = 6;
pub(crate) const STOP_XS: [f32; 6] = [33., 108., 164., 247., 310., 376.];
pub(crate) const STOP_RADIUS: f32 = 5.;
pub(crate) const STOP_STROKE: f32 = 2.;

/// The marker: a 6-unit disc ringed at 2, travelling the route at 50 sheet
/// units a second across the canvas's 399 (Atlas `disk(x, …, 6, Y, P, 2)` and
/// `x = (t · 50) % 399`).
pub(crate) const MARKER_RADIUS: f32 = 6.;
pub(crate) const MARKER_STROKE: f32 = 2.;
pub(crate) const MARKER_RATE: f64 = 50.;

/// The highest anything on the route reaches in the 101-unit sheet: the lowest
/// detour (74) less the marker's 6-unit disc and half its 2-unit ring, 67.
/// The words stand above it.
pub(crate) const ROUTE_TOP: f32 = 74. - MARKER_RADIUS - MARKER_STROKE / 2.;
/// The band the route takes from the plate's foot: the sheet below
/// [`ROUTE_TOP`], 34 px. The text column leaves it clear and
/// [`expanded_height`](super::measure::expanded_height) grows the plate by it
/// when the words outgrow the standard one.
pub(crate) const ART_BAND: f32 = PLATE_HEIGHT - ROUTE_TOP;

/// How many points a disc is sampled into.
pub(crate) const CIRCLE_SAMPLES: usize = 64;

/// The Atlas's volume study palette for `k = 20`, in the table's order: paper,
/// ink, a, b and y (`'101a29 f4f7f3 ffb81c 53e0ff f45445'`).
pub(crate) const STUDY_PAPER: u32 = 0x0010_1A29;
pub(crate) const STUDY_INK: u32 = 0x00F4_F7F3;
pub(crate) const STUDY_A: u32 = 0x00FF_B81C;
/// The companion stop the Atlas volume model derives: Interchange's branch
/// paints no `b`, so only the model proof reads it.
#[cfg(test)]
pub(crate) const STUDY_B: u32 = 0x0053_E0FF;
pub(crate) const STUDY_Y: u32 = 0x00F4_5445;

/// How far the session's dye mixes into the study's stock and ink (Atlas
/// `volumeInk` for `k = 20` on its dark stock: paper `mix(paper, dye, .28)`,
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
pub(crate) const Y_SHARE: f32 = 0.45;
/// How far a dark theme nudges the stock: `k = 20` is in the Atlas's
/// `[15, 16, 20, 24, 30]` list, so on a dark interface theme
/// `paper = mix(paper, white, .062)`. The Atlas's own `dark` (the stock's
/// luminance, `lum(#101a29) < .32`, always true here) is a different switch
/// from the interface theme its `theme &&` guard reads, so the nudge always
/// goes toward white and never toward black.
pub(crate) const THEME_NUDGE: f32 = 0.062;
/// How far the mapped dye mixes toward black for Mono and Tinted, as Contact
/// Sheet's dark stock does.
pub(crate) const MODE_STOCK_SHARE: f32 = 0.86;

/// The accent luminance above which the Atlas's arrow takes the deep paper `D`
/// rather than the light ink `L` (`lum(A) > .34 ? D : L`).
pub(crate) const ARROW_LUM: f32 = 0.34;
/// The accent luminance below which the Atlas's ordinal takes the light ink
/// `L` rather than the accent `A` (`lum(A) < .36 ? L : A`).
pub(crate) const ORDINAL_LUM: f32 = 0.36;

/// The drawing operations one plate paints, at most: the route's stroke, the
/// six stops' fills and rings, the marker's fill and ring, the sign's housing,
/// the `C` = 3 ring and the arrow's filled polygon. An explicit bounded proxy,
/// not a frame time: glyph rasterisation is the text system's cache and the
/// native frame and GPU cost stays owed on #1384.
#[cfg(test)]
pub(crate) const MAX_PRIMITIVES: usize = 1 + 2 * STOPS + 2 + 1 + 1 + 1;

/// How many drawing operations one plate paints for `form` and `cut` at
/// `density`: the route, six ringed stops and the ringed marker in the
/// expanded plate, the housing, the `C` = 3 ring and the arrow in either. A
/// bounded proxy, never a timing.
#[cfg(test)]
pub(crate) fn primitive_count(_form: u8, cut: u8, density: super::display::Density) -> usize {
    let ring = usize::from(ring(cut));
    match density {
        super::display::Density::Expanded => 1 + 2 * STOPS + 2 + 1 + ring + 1,
        super::display::Density::Tab => 1 + ring + 1,
    }
}

/// The form index `F` draws: zero outside the sheet's five forms.
pub(crate) fn clamped_form(form: u8) -> u8 {
    if form < 5 { form } else { 0 }
}

/// The cut index `C` draws: zero outside the sheet's four housings.
pub(crate) fn clamped_cut(cut: u8) -> u8 {
    if cut < 4 { cut } else { 0 }
}

/// The angle `F` turns the arrow by, in radians (Atlas `[-1.57, 0, 1.57, PI,
/// -.79]`).
pub(crate) fn arrow_angle(form: u8) -> f32 {
    ARROW_ANGLES[usize::from(clamped_form(form))]
}

/// The detour height `F` bends the line to between x = 83 and x = 188 + 9F
/// (PRD §46: "[76, 95, 78, 90, 74]").
pub(crate) fn detour(form: u8) -> f32 {
    DETOURS[usize::from(clamped_form(form))]
}

/// `point` turned about `centre` by `angle` radians, clockwise on screen.
pub(crate) fn rotate(point: (f32, f32), centre: (f32, f32), angle: f32) -> (f32, f32) {
    let (sin, cos) = angle.sin_cos();
    let (dx, dy) = (point.0 - centre.0, point.1 - centre.1);
    (
        centre.0 + dx * cos - dy * sin,
        centre.1 + dx * sin + dy * cos,
    )
}

/// The Atlas arrow polygon in the sign's own units, pointing right: the shaft
/// from `−.67r` to `.12r` (`±.11r`) and the head from `.12r` (`±.51r`) to the
/// tip at `.72r`.
pub(crate) fn arrow_outline(radius: f32) -> [(f32, f32); 7] {
    [
        (ARROW_TAIL * radius, -ARROW_THICKNESS * radius),
        (ARROW_SHOULDER * radius, -ARROW_THICKNESS * radius),
        (ARROW_SHOULDER * radius, -ARROW_HEAD * radius),
        (ARROW_REACH * radius, 0.),
        (ARROW_SHOULDER * radius, ARROW_HEAD * radius),
        (ARROW_SHOULDER * radius, ARROW_THICKNESS * radius),
        (ARROW_TAIL * radius, ARROW_THICKNESS * radius),
    ]
}

/// The arrow polygon about `centre`, turned by `form`'s angle: up, right,
/// down, left or north-east.
pub(crate) fn arrow(centre: (f32, f32), radius: f32, form: u8) -> [(f32, f32); 7] {
    let angle = arrow_angle(form);
    arrow_outline(radius).map(|(x, y)| rotate((centre.0 + x, centre.1 + y), centre, angle))
}

/// The sign's housing, in the Atlas `stopIcon`'s four cuts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Housing {
    /// `C` = 0: the disc of radius `r` in the accent.
    Disc,
    /// `C` = 1: the square `box(x − r, y − r, 2r, 2r)` in the accent.
    Square,
    /// `C` = 2: `burst(x, y, 4, r·.56, r)` in the accent.
    Burst,
    /// `C` = 3: the disc with the paper ring at `r·.83`, `r·.095` wide.
    Ringed,
}

/// The housing `C` draws (Atlas `stopIcon`: disc, square, burst or the
/// concentric round housing).
pub(crate) fn housing(cut: u8) -> Housing {
    match clamped_cut(cut) {
        1 => Housing::Square,
        2 => Housing::Burst,
        3 => Housing::Ringed,
        _ => Housing::Disc,
    }
}

/// Whether `C` draws the concentric round housing's paper ring: `C` = 3, on
/// the expanded plate and, preserved, in the folded tab.
pub(crate) fn ring(cut: u8) -> bool {
    housing(cut) == Housing::Ringed
}

/// The housing's filled silhouette about `centre`: the disc for `C` = 0 and 3,
/// the square for `C` = 1, the burst for `C` = 2.
pub(crate) fn hub(cut: u8, centre: (f32, f32), radius: f32) -> Vec<(f32, f32)> {
    match housing(cut) {
        Housing::Disc | Housing::Ringed => circle(centre, radius),
        Housing::Square => square(centre, radius).to_vec(),
        Housing::Burst => burst(centre, radius),
    }
}

/// A circle of `radius` about `centre` in the sheet's canvas, sampled
/// [`CIRCLE_SAMPLES`] times from angle zero.
pub(crate) fn circle(centre: (f32, f32), radius: f32) -> Vec<(f32, f32)> {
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

/// The `C` = 1 housing: a square of side 2·`radius` about `centre`, clockwise
/// from the upper left (Atlas `box(x − r, y − r, 2r, 2r)`).
pub(crate) fn square(centre: (f32, f32), radius: f32) -> [(f32, f32); 4] {
    [
        (centre.0 - radius, centre.1 - radius),
        (centre.0 + radius, centre.1 - radius),
        (centre.0 + radius, centre.1 + radius),
        (centre.0 - radius, centre.1 + radius),
    ]
}

/// The `C` = 2 housing: the Atlas `burst(x, y, 4, r·.56, r)` — eight vertices,
/// the outer radius `r` on even `i` and the valley `r·.56` on odd `i`
/// alternating the inner radius `r·.56` and the outer `r` at `i · π / 4` from
/// angle zero.
pub(crate) fn burst(centre: (f32, f32), radius: f32) -> Vec<(f32, f32)> {
    (0..2 * BURST_POINTS)
        .map(|index| {
            let angle = index as f32 * std::f32::consts::PI / BURST_POINTS as f32;
            // The Atlas `burst` puts `b` (the outer radius `r`) on even `i`
            // and `a` (the valley `r·.56`) on odd `i` (`i % 2 ? a : b`).
            let reach = if index % 2 == 0 {
                radius
            } else {
                radius * BURST_INNER
            };
            (
                centre.0 + reach * angle.cos(),
                centre.1 + reach * angle.sin(),
            )
        })
        .collect()
}

/// The edge-to-edge route for `form`: `[[0, 86], [72, 86], [83, y],
/// [188 + 9F, y], [236, 86], [399, 86]]` with `y = DETOURS[F]`.
pub(crate) fn route(form: u8) -> [(f32, f32); 6] {
    let y = detour(form);
    let split = ROUTE_SPLIT_BASE + f32::from(clamped_form(form)) * ROUTE_SPLIT_STEP;
    [
        (0., ROUTE_Y),
        (ROUTE_LEAD_X, ROUTE_Y),
        (ROUTE_BEND_X, y),
        (split, y),
        (ROUTE_RETURN_X, ROUTE_Y),
        (CANVAS_WIDTH, ROUTE_Y),
    ]
}

/// The six stops `form` draws: the Atlas's
/// `[[33, 86], [108, y], [164, y], [247, 86], [310, 86], [376, 86]]`.
pub(crate) fn stops(form: u8) -> [(f32, f32); STOPS] {
    let y = detour(form);
    [
        (STOP_XS[0], ROUTE_Y),
        (STOP_XS[1], y),
        (STOP_XS[2], y),
        (STOP_XS[3], ROUTE_Y),
        (STOP_XS[4], ROUTE_Y),
        (STOP_XS[5], ROUTE_Y),
    ]
}

/// Where the marker stands on `form`'s route at sheet x: the Atlas
/// `route.findIndex(q => q[0] > x)`, interpolating along the segment that
/// crosses `x` between its two vertices, and `None` where no route vertex lies
/// ahead (`i < 1`, before the route's first vertex or past its last).
pub(crate) fn marker_x(form: u8, x: f32) -> Option<(f32, f32)> {
    let route = route(form);
    let next = route.iter().position(|q| q.0 > x)?;
    if next < 1 {
        return None;
    }
    let (a, b) = route[next - 1];
    let (u, v) = route[next];
    Some((x, b + (x - a) / (u - a) * (v - b)))
}

/// Where the marker stands `elapsed` seconds after the plate was first drawn:
/// `x = (t · 50) % 399`, then [`marker_x`] along `form`'s route.
pub(crate) fn marker_at(form: u8, elapsed: f64) -> Option<(f32, f32)> {
    let x = (elapsed * MARKER_RATE).rem_euclid(f64::from(CANVAS_WIDTH)) as f32;
    marker_x(form, x)
}

/// When this process first drew an Interchange plate: one clock across every
/// window and every repaint.
fn epoch() -> Instant {
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    *EPOCH.get_or_init(crate::motion::now)
}

/// Where the marker stands now: at the Atlas's rest frame (`t = 0`, the marker
/// at (0, 86)) where the plate may not animate (ID-05, MT-02), and
/// [`MARKER_RATE`] units a second along the route otherwise.
pub(crate) fn marker(form: u8, animates: bool) -> Option<(f32, f32)> {
    if !animates {
        return marker_at(form, 0.);
    }
    let elapsed = crate::motion::now()
        .saturating_duration_since(epoch())
        .as_secs_f64();
    marker_at(form, elapsed)
}

/// The plate's deep ink `D`: on `k = 20`'s dark stock the deep ink is the
/// study's paper, the reading's own ground, which AX-02's contrast pass may
/// have nudged darker so every other ink reads over it.
pub(crate) fn deep(reading: Reading) -> u32 {
    reading.ground
}

/// The soft ink: the dye mixed 52% toward white, the Atlas `p.b`.
pub(crate) fn soft(reading: Reading) -> u32 {
    palette::blend(reading.mark, 0xffffff, SOFT_SHARE)
}

/// The pigment `colour` mapped into `mode`'s ramp: unchanged in Full colour,
/// the neutral value in Monochrome and `hue`'s ramp in Tinted (VS-06), so the
/// study's own stops leave no hue in a monochrome plate.
pub(crate) fn mode_stop(colour: u32, mode: ColorMode, hue: u32) -> u32 {
    match mode {
        ColorMode::Full => colour,
        ColorMode::Monochrome => palette::neutral(colour),
        ColorMode::Tinted => palette::tinted(colour, hue),
    }
}

/// The hue a tint names: the custom colour, or the theme's accent for
/// [`Tint::Theme`], as [`palette::Wash::of`] reads it.
pub(crate) fn hue(tint: Tint, theme: &Theme) -> u32 {
    match tint {
        Tint::Custom(colour) => colour,
        Tint::Theme => theme.primary(),
    }
}

/// The light ink `F`/`L` for `reading` in `mode`: `mix(#f4f7f3, dye, .11)`,
/// with the study's ink stop mapped into the colour mode first.
pub(crate) fn light_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    palette::blend(mode_stop(STUDY_INK, mode, hue), reading.mark, INK_DYE_SHARE)
}

/// The accent `A` the route and the `stopIcon`'s housing take:
/// `mix(soft, #ffb81c, .14)`, with the study's stop mapped into the colour mode
/// first.
pub(crate) fn accent_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    palette::blend(soft(reading), mode_stop(STUDY_A, mode, hue), A_SHARE)
}

/// The third ink `Y` the marker takes: `mix(contour, #f45445, .45)`, with the
/// study's stop mapped into the colour mode first.
pub(crate) fn marker_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    palette::blend(reading.contour, mode_stop(STUDY_Y, mode, hue), Y_SHARE)
}

/// The companion `B` the Atlas volume model derives despite Interchange
/// painting no `b` stop: `mix(dye, #53e0ff, .22)` on the dark stock.
#[cfg(test)]
pub(crate) fn companion_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    palette::blend(reading.mark, mode_stop(STUDY_B, mode, hue), B_SHARE)
}

/// `colour` held to [`GRAPHIC_CONTRAST`](palette::GRAPHIC_CONTRAST) over the
/// plate `reading` paints: AX-02 moves a stop only as far as the floor needs.
fn held(colour: u32, reading: Reading, target: f32) -> u32 {
    ink_on_chrome(colour, [reading.ground; 3], target)
}

/// The route's stroke and the sign's housing: the Atlas accent `A`, held to
/// the graphic floor over the plate.
pub(crate) fn route_stroke(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    held(
        accent_ink(reading, mode, hue),
        reading,
        palette::GRAPHIC_CONTRAST,
    )
}

/// The six stops' fill and the arrow's light pole: the Atlas light ink `F`,
/// held to the graphic floor over the plate.
pub(crate) fn stop_fill(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    held(
        light_ink(reading, mode, hue),
        reading,
        palette::GRAPHIC_CONTRAST,
    )
}

/// The marker's fill: the Atlas third ink `Y`, held to the graphic floor over
/// the plate.
pub(crate) fn marker_fill(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    held(
        marker_ink(reading, mode, hue),
        reading,
        palette::GRAPHIC_CONTRAST,
    )
}

/// The arrow's ink over the accent `accent`: the Atlas's `lum(A) > .34 ? D :
/// L`, held to the graphic floor over the accent it stands on (AX-02).
pub(crate) fn arrow_ink(reading: Reading, mode: ColorMode, hue: u32, accent: u32) -> u32 {
    let atlas = if luminance(accent) > ARROW_LUM {
        deep(reading)
    } else {
        light_ink(reading, mode, hue)
    };
    ink_on_chrome(atlas, [accent; 3], palette::GRAPHIC_CONTRAST)
}

/// The ordinal's ink over the plate: the Atlas's `lum(A) < .36 ? L : A`, held
/// to the text floor over the plate (AX-02).
pub(crate) fn ordinal_ink(reading: Reading, mode: ColorMode, hue: u32, accent: u32) -> u32 {
    let atlas = if luminance(accent) < ORDINAL_LUM {
        light_ink(reading, mode, hue)
    } else {
        accent
    };
    held(atlas, reading, palette::TEXT_CONTRAST)
}

/// The largest scale in `0..=1` at which an ordinal shaped `width` wide fits
/// the Atlas's [`ORDINAL_MAX_WIDTH`] maximum, as the canvas's `fillText`
/// maximum width fits it (AX-02: a wide glyph or long ordinal scales rather
/// than clipping).
pub(crate) fn ordinal_fit(width: f32) -> f32 {
    if width <= 0. || ORDINAL_MAX_WIDTH <= 0. {
        return 0.;
    }
    (ORDINAL_MAX_WIDTH / width).min(1.)
}

/// The room the mono row — the project and the pane's code — takes from its
/// 87 px origin to the ordinal's own box at 313, less the gap before the
/// ordinal: 220 px.
pub(crate) fn mono_room() -> f32 {
    ORDINAL_X - MONO_LEAD - EXPANDED.gap
}

/// The study's paper for `dye` in Full colour: `mix(#101a29, dye, .28)`, mixed
/// 6.2% toward white on a dark theme (Atlas `volumeInk` for `k = 20` under its
/// `theme` guard, where the study's stock is dark).
pub(crate) fn paper(dye: u32, dark_theme: bool) -> u32 {
    let mixed = palette::blend(STUDY_PAPER, dye, PAPER_DYE_SHARE);
    if dark_theme {
        palette::blend(mixed, 0xffffff, THEME_NUDGE)
    } else {
        mixed
    }
}

/// The plate's stock for a session's wash, before AX-02's contrast pass: the
/// Atlas `volumeInk` for `k = 20` stands on its own dark paper in Full colour
/// (`mix(#101a29, dye, .28)`, nudged toward white on a dark theme), and takes
/// the mapped dye mixed 86% toward black in Mono and Tinted, as Contact Sheet's
/// dark stock does.
pub(crate) fn stock(wash: Wash, mode: ColorMode, dark_theme: bool) -> Wash {
    let ground = match mode {
        ColorMode::Full => paper(wash.mark, dark_theme),
        ColorMode::Monochrome | ColorMode::Tinted => {
            palette::blend(wash.mark, 0x000000, MODE_STOCK_SHARE)
        }
    };
    Wash {
        ground,
        stock: ground,
        ..wash
    }
}

/// Where one plate's study stands, in the plate's own pixels: the canvas origin
/// and one canvas unit across and down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Frame {
    /// The canvas origin across the plate.
    pub(crate) x: f32,
    /// The canvas origin down the plate.
    pub(crate) y: f32,
    /// One canvas unit in logical pixels, across and down.
    pub(crate) u: f32,
}

impl Frame {
    /// The expanded plate's frame: the plate's own 399 × 101 canvas, one unit
    /// per plate pixel, standing on the plate's foot so a plate grown for
    /// larger text grows above the art (AX-02).
    pub(crate) fn expanded(area: Rect) -> Self {
        let u = area.width() / CANVAS_WIDTH;
        Self {
            x: area.left,
            y: area.bottom - CANVAS_HEIGHT * u,
            u,
        }
    }

    /// The folded tab's frame: the Atlas's 28 × 28 mini canvas drawn into the
    /// 26 px art box at one scale, one unit being `mark / TAB_BOX` logical
    /// pixels.
    pub(crate) fn tab(metrics: Metrics) -> Self {
        Self {
            x: 0.,
            y: 0.,
            u: metrics.mark / TAB_BOX,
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

    /// A point of the canvas in the window's pixels.
    pub(crate) fn point(&self, x: f32, y: f32) -> (f32, f32) {
        (self.x + x * self.u, self.y + y * self.u)
    }
}

/// The art canvas in the expanded plate: the whole plate inside its 1 px border
/// (Atlas `volumeArt` `ix = 5`).
pub(crate) fn art_box(rect: Rect) -> Rect {
    Rect::new(
        rect.left + BORDER,
        rect.top + BORDER,
        rect.width() - 2. * BORDER,
        rect.height() - 2. * BORDER,
    )
}

/// The art box in the folded tab: the 26 px sign box at the tab's leading inset,
/// on the physical left in every locale.
pub(crate) fn tab_box(rect: Rect, metrics: Metrics) -> Rect {
    Rect::new(
        rect.left + metrics.inset,
        rect.top + (rect.height() - metrics.mark) / 2.,
        metrics.mark,
        metrics.mark,
    )
}
