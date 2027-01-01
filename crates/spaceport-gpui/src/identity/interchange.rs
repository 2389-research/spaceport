// ABOUTME: Interchange's art (PRD §46): the 399 × 101 wayfinding plate, its station sign and its six-stop route.
// ABOUTME: Data and plain geometry: constants, the arrow table, the housings, the route stops and the folded sign.

//! Treatment 21, Interchange (PRD §46): a 399 × 101 px wayfinding plate with
//! 10 px corners, a 28-unit station sign ahead of the host at (18, 54), the
//! ordinal standing by itself at the far end of the plate, and a six-stop route
//! line below them, drawn in the sheet's 380 × 108 canvas stretched over the
//! plate.
//!
//! The sheet's construction: the sign is the 28-unit box at (18, 54) — a 4-unit
//! inset from the canvas's leading edge and the canvas's own middle down — and
//! `C` picks its housing: a circular disc of 14 units (`C` = 0), a square of 28
//! (`C` = 1), a diamond whose four corners stand 14 units from the centre
//! (`C` = 2) or the concentric round housing, the disc with an 11-unit inner
//! ring 1.6 units wide (`C` = 3). The housing takes the session's dye, and
//! `F`'s arrow stands inside it at a 6-unit reach with a 2.4-unit stroke in the
//! ink [`arrow_ink`] chooses by contrast over that dye.
//!
//! The route is the line the six stops stand on: a polyline from the first stop
//! at (72, 86) through `F`'s detour height at (154, `DETOURS[F]`) to the last
//! stop at (236, 86) (PRD §46: "Draw a six-stop line below, bending away from
//! y=86 between x=72 and 236"). The six 3.5-unit stop discs stand at
//! `x = 72 + 32.8j` on that line, the 2.5-unit stroke runs between them in the
//! dye, and a 5-unit ring of the dye with a 2.6-unit opening of the plate's
//! ground travels the route as its marker.
//!
//! `F` selects the arrow's direction — up, right, down, left or northeast — and
//! the detour height [76, 95, 78, 90, 74]; `C` selects circular, square, diamond
//! or concentric round housing (PRD §46). `D` is not read: the sheet draws this
//! treatment from `F`, `C` and the clock alone.
//!
//! The plate follows the polarity of the interface, as Waybill, Silk, Pennant,
//! Ex Libris and Truss do, so the shared reading's own contrast pass holds the
//! dye over the ground at the graphic floor — the route and the sign both stand
//! in the dye — and [`arrow_ink`] holds the arrow and the inner ring at that
//! floor over the dye. The marker's opening is the plate's own ground, which the
//! same pass already holds against the dye.
//!
//! The text column starts past the sign's 28-unit box and its 8-unit gap (40 of
//! the sheet's 380 units, 42 px on the 399 px plate) and keeps the anchor's own
//! 12 px clear at the far end, where the ordinal stands apart from the host and
//! the code; the project row stops short of that ordinal's own measured width
//! so the two never meet. The words stand above the route's own band
//! ([`ART_BAND`]): the highest anything the route draws reaches is the lowest
//! detour apex less the marker's radius, so the column is centred above the
//! sheet's `ROUTE_TOP` and a plate grown for larger text grows upward from it
//! (AX-02).
//!
//! The plate's figures are PRD §46's own — the 399 × 101 plate, the 28-unit
//! sign, the six stops from x = 72 to x = 236, the y = 86 baseline and the
//! detour heights. What PRD §46 does not state the drawing states here as
//! constants: the 10 px corners, the sheet's 380 × 108 canvas, the sign's 4-unit
//! inset and 8-unit gap, the arrow's 6-unit reach and 2.4-unit stroke, the
//! 11-unit inner ring and the 3.5-unit stop discs.
//!
//! Motion: the marker is interpolated along the route at 50 sheet units a
//! second, one lap at a time (PRD §46). The arrow, the housings, the stops and
//! the folded tab never move: the arrow points where `F` puts it and is
//! independent of any terminal navigation (PRD §46: "Keep the arrow stationary
//! and independent of terminal navigation"). A plate that may not animate
//! (ID-05, MT-02) stands with the marker at the route's first stop.
//!
//! The folded tab shows only the directional sign, at radius 13 in its 26 px
//! box, with the inner ring preserved for `C` = 3 and the diamond's four corners
//! preserved at radius 13 for `C` = 2 (PRD §46), and it reads no clock.
//!
//! Nothing here reads a clock, a title or a palette to decide a form: every
//! constant is PRD §46's or stated here, and the pure functions that read them
//! are pinned by `tests/interchange.rs` without a window. The painter is
//! `interchange/paint.rs`.

use std::sync::OnceLock;
use std::time::Instant;

use spaceport_settings::contrast::ink_on_chrome;

use super::display::Metrics;
use super::measure::Rect;
use super::palette::{self, Reading};

mod paint;

pub(crate) use paint::body;

/// The treatment ID Interchange draws (PRD §46).
pub(crate) const TREATMENT: u8 = 21;

/// The size the project line is shaped at, against the body's `text_size`: the
/// plate draws the project `7.7cqw` (30.723 px) against the host's `4.4cqw`
/// (17.556 px), 1.75 times the body.
pub(crate) const PROJECT_SCALE: f32 = 1.75;

/// The room the text column takes from the plate's leading edge: the station
/// sign's 28-unit box at its 4-unit inset and the 8-unit gap ahead of the host,
/// 40 of the sheet's 380 units — 42 px on the 399 px plate.
const LEAD_UNITS: f32 = SIGN_INSET + 2. * SIGN_RADIUS + SIGN_GAP;
pub(crate) const TEXT_LEAD: f32 = LEAD_UNITS * PLATE_WIDTH / CANVAS_WIDTH;

/// The room the expanded plate keeps clear at its trailing edge: the anchor's
/// own 12 px, where the ordinal stands by itself.
pub(crate) const TEXT_TRAIL: f32 = 12.;

/// The padding the expanded plate keeps above and below its two lines when it
/// grows, so a plate grown for larger text never clips them (AX-02).
pub(crate) const V_PAD: f32 = 12.;

/// The plate's 1 px border, which insets the art canvas.
pub(crate) const BORDER: f32 = 1.;

/// Interchange's expanded plate: 399 × 101, 10 px corners, an 8 px line gap and
/// no mark beside the text, because the sign and the route are the plate's own
/// canvas (PRD §46). The width is fixed, so the narrowest and widest plates are
/// one.
pub(crate) const EXPANDED: Metrics = Metrics {
    corners_bottom_right: 10.,
    corners_left: 10.,
    corners_right: 10.,
    gap: 8.,
    height: PLATE_HEIGHT,
    inset: TEXT_LEAD,
    mark: 0.,
    mark_gap: 0.,
    narrowest: PLATE_WIDTH,
    width: PLATE_WIDTH,
    widest: PLATE_WIDTH,
};

/// Interchange's folded tab: 32 px tall, the app's 6 px control radius, with
/// the directional sign alone in a 26 px box at radius 13 leading the initials,
/// host, ordinal and code (PRD §46: "Show only the directional sign at radius
/// 13").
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

/// The sheet's canvas, which the wayfinding device draws in (PRD §46): 380 ×
/// 108, stretched over the 399 × 101 plate.
pub(crate) const CANVAS_WIDTH: f32 = 380.;
pub(crate) const CANVAS_HEIGHT: f32 = 108.;
/// The plate the sheet canvas lands on (PRD §46).
pub(crate) const PLATE_WIDTH: f32 = 399.;
pub(crate) const PLATE_HEIGHT: f32 = 101.;
/// The folded tab's 26 × 26 art box: the sheet's sign drawn at one unit per
/// logical pixel, matching Departures', Waterfall's, Ex Libris's, Gridline's,
/// Truss's, Rose Window's and Cassette's 26 px boxes.
pub(crate) const TAB_BOX: f32 = 26.;

/// The 28-unit station sign ahead of the host: a 4-unit inset from the canvas's
/// leading edge, a 14-unit radius and the canvas's own middle down — its centre
/// is (18, 54) (PRD §46).
pub(crate) const SIGN_INSET: f32 = 4.;
pub(crate) const SIGN_RADIUS: f32 = 14.;
pub(crate) const SIGN_CENTRE: (f32, f32) = (SIGN_INSET + SIGN_RADIUS, CANVAS_HEIGHT / 2.);
/// The gap between the sign's box and the host the lead leaves.
pub(crate) const SIGN_GAP: f32 = 8.;
/// The arrow inside the expanded sign: a 6-unit reach either side of the sign's
/// centre and a 2.4-unit stroke, so even the northeast arrow's 8.49-unit
/// diagonal reach stays inside the concentric housing's ring.
pub(crate) const ARROW_REACH: f32 = 6.;
pub(crate) const ARROW_STROKE: f32 = 2.4;
/// The `C` 3 concentric housing's inner ring: an 11-unit radius about the sign's
/// centre, 1.6 units wide, outside the arrow's reach and inside the 14-unit
/// sign.
pub(crate) const RING_RADIUS: f32 = 11.;
pub(crate) const RING_STROKE: f32 = 1.6;

/// The folded tab's sign in its 26-unit mini canvas: the sheet's sign centred
/// at (13, 13) at radius 13 (PRD §46), the arrow's 5.5-unit reach and 2.2-unit
/// stroke, and the 10-unit inner ring the concentric housing preserves.
pub(crate) const TAB_CENTRE: (f32, f32) = (13., 13.);
pub(crate) const TAB_SIGN_RADIUS: f32 = 13.;
pub(crate) const TAB_ARROW_REACH: f32 = 5.5;
pub(crate) const TAB_ARROW_STROKE: f32 = 2.2;
pub(crate) const TAB_RING_RADIUS: f32 = 10.;

/// The six-stop line below the words: six stops from x = 72 to x = 236 on the
/// baseline y = 86, on a 32.8-unit pitch (PRD §46).
pub(crate) const STOPS: usize = 6;
pub(crate) const STOP_START: f32 = 72.;
pub(crate) const STOP_END: f32 = 236.;
pub(crate) const STOP_PITCH: f32 = (STOP_END - STOP_START) / (STOPS as f32 - 1.);
pub(crate) const STOP_RADIUS: f32 = 3.5;
pub(crate) const ROUTE_Y: f32 = 86.;
pub(crate) const ROUTE_STROKE: f32 = 2.5;
/// Where the detour turns: the middle of the line, x = 154.
pub(crate) const DETOUR_X: f32 = (STOP_START + STOP_END) / 2.;
/// `F`'s detour heights: the line bends from y = 86 to this y at x = 154 (PRD
/// §46: "[76,95,78,90,74]").
pub(crate) const DETOURS: [f32; 5] = [76., 95., 78., 90., 74.];
/// The marker's ring: a 5-unit disc of the dye with a 2.6-unit opening of the
/// plate's ground.
pub(crate) const MARKER_RADIUS: f32 = 5.;
pub(crate) const MARKER_HOLE: f32 = 2.6;
/// The highest anything the route draws reaches in the sheet: the lowest detour
/// apex ([`DETOURS`]' 74) less [`MARKER_RADIUS`], 69. The words stand above it.
pub(crate) const ROUTE_TOP: f32 = 74. - MARKER_RADIUS;
/// The band the route takes from the plate's foot, in logical pixels: the sheet
/// below [`ROUTE_TOP`], 39 of its 108 units, at the plate's vertical scale. The
/// text column leaves it clear and [`expanded_height`](super::measure::expanded_height)
/// grows the plate by it when the words outgrow the standard one.
pub(crate) const ART_BAND: f32 = (CANVAS_HEIGHT - ROUTE_TOP) * PLATE_HEIGHT / CANVAS_HEIGHT;
/// The marker travels the route at 50 sheet units a second (PRD §46).
pub(crate) const MARKER_RATE: f64 = 50.;
/// How many points a disc is sampled into, as Ex Libris and Cassette sample
/// theirs.
pub(crate) const CIRCLE_SAMPLES: usize = 64;

/// The drawing operations one plate paints, at most: the route's stroke, six
/// stop discs, the marker's two discs, the sign's housing, the `C` 3 inner ring
/// and the arrow's three strokes. An explicit bounded proxy, not a frame time:
/// glyph rasterisation is the text system's cache and the native frame and GPU
/// cost stays owed on #1384.
#[cfg(test)]
pub(crate) const MAX_PRIMITIVES: usize = 1 + STOPS + 2 + 1 + 1 + 3;

/// The form index `F` draws: zero outside the sheet's five directions.
pub(crate) fn clamped_form(form: u8) -> u8 {
    if form < 5 { form } else { 0 }
}

/// The cut index `C` draws: zero outside the sheet's four housings.
pub(crate) fn clamped_cut(cut: u8) -> u8 {
    if cut < 4 { cut } else { 0 }
}

/// `F`'s five directions, in the sheet's order (PRD §46: "up, right, down, left
/// or northeast").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Direction {
    /// `F` = 0: the arrow up the sign.
    Up,
    /// `F` = 1: the arrow to the right.
    Right,
    /// `F` = 2: the arrow down the sign.
    Down,
    /// `F` = 3: the arrow to the left.
    Left,
    /// `F` = 4: the arrow up and to the right.
    NorthEast,
}

/// The direction `F` draws (PRD §46: "F selects up, right, down, left or
/// northeast").
pub(crate) fn direction(form: u8) -> Direction {
    match clamped_form(form) {
        1 => Direction::Right,
        2 => Direction::Down,
        3 => Direction::Left,
        4 => Direction::NorthEast,
        _ => Direction::Up,
    }
}

/// The detour height `F` bends the line to at x = 154 (PRD §46: "[76,95,78,90,
/// 74]").
pub(crate) fn detour(form: u8) -> f32 {
    DETOURS[usize::from(clamped_form(form))]
}

/// One arrow's strokes in the unit box [-1, 1]² with y down: the shaft first,
/// then the two arrowhead strokes. The vertical arrows carry chevron heads, the
/// horizontal ones a chevron and the northeast arrow a square corner at its tip,
/// as Departures' set draws them.
pub(crate) fn strokes(direction: Direction) -> [[(f32, f32); 2]; 3] {
    const CHEVRON: f32 = 0.4;
    const HEAD: f32 = 0.55;
    const CORNER: f32 = 0.35;
    match direction {
        Direction::Up => [
            [(0., 1.), (0., -1.)],
            [(-HEAD, -CHEVRON), (0., -1.)],
            [(HEAD, -CHEVRON), (0., -1.)],
        ],
        Direction::Down => [
            [(0., -1.), (0., 1.)],
            [(-HEAD, CHEVRON), (0., 1.)],
            [(HEAD, CHEVRON), (0., 1.)],
        ],
        Direction::Right => [
            [(-1., 0.), (1., 0.)],
            [(CORNER, -HEAD), (1., 0.)],
            [(CORNER, HEAD), (1., 0.)],
        ],
        Direction::Left => [
            [(1., 0.), (-1., 0.)],
            [(-CORNER, -HEAD), (-1., 0.)],
            [(-CORNER, HEAD), (-1., 0.)],
        ],
        Direction::NorthEast => [
            [(-1., 1.), (1., -1.)],
            [(1., -CORNER), (1., -1.)],
            [(CORNER, -1.), (1., -1.)],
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

/// How far one arrow's farthest point stands from the sign's centre: the
/// square root of two against `reach` for the northeast arrow and `reach` for
/// the four cardinal ones.
#[cfg(test)]
pub(crate) fn arrow_reach_box(direction: Direction, reach: f32) -> f32 {
    match direction {
        Direction::NorthEast => reach * std::f32::consts::SQRT_2,
        _ => reach,
    }
}

/// The sign's housing, in the sheet's own units (PRD §46: "circular, square,
/// diamond or concentric round housing").
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Housing {
    /// `C` = 0, and the disc of `C` = 3's concentric round housing: a disc of
    /// `radius` about `centre`.
    Disc { centre: (f32, f32), radius: f32 },
    /// `C` = 1: a square of side 2·`radius` centred on `centre`.
    Square { centre: (f32, f32), radius: f32 },
    /// `C` = 2: a diamond whose four corners stand `radius` from `centre`.
    Diamond { centre: (f32, f32), radius: f32 },
}

/// The housing `C` draws about `centre`: circular, square, diamond or the
/// concentric round housing, whose disc is [`Housing::Disc`] and whose inner
/// ring [`ring`] says to draw (PRD §46).
pub(crate) fn housing(cut: u8, centre: (f32, f32), radius: f32) -> Housing {
    match clamped_cut(cut) {
        1 => Housing::Square { centre, radius },
        2 => Housing::Diamond { centre, radius },
        _ => Housing::Disc { centre, radius },
    }
}

/// Whether `C` draws the concentric round housing's inner ring: `C` = 3, on the
/// expanded plate and, preserved, in the folded tab (PRD §46).
pub(crate) fn ring(cut: u8) -> bool {
    clamped_cut(cut) == 3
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

/// A square of side 2·`radius` centred on `centre`, clockwise from the upper
/// left.
pub(crate) fn square(centre: (f32, f32), radius: f32) -> [(f32, f32); 4] {
    [
        (centre.0 - radius, centre.1 - radius),
        (centre.0 + radius, centre.1 - radius),
        (centre.0 + radius, centre.1 + radius),
        (centre.0 - radius, centre.1 + radius),
    ]
}

/// A diamond whose four corners stand `radius` from `centre`, clockwise from
/// the upper corner (PRD §46: "the four corners of the diamond").
pub(crate) fn diamond(centre: (f32, f32), radius: f32) -> [(f32, f32); 4] {
    [
        (centre.0, centre.1 - radius),
        (centre.0 + radius, centre.1),
        (centre.0, centre.1 + radius),
        (centre.0 - radius, centre.1),
    ]
}

/// The six-stop route for `form`: from the first stop at (72, 86) to `F`'s
/// detour height at x = 154 and back to the last stop at (236, 86) (PRD §46:
/// "Draw a six-stop line below, bending away from y=86 between x=72 and 236").
pub(crate) fn route(form: u8) -> [(f32, f32); 3] {
    [
        (STOP_START, ROUTE_Y),
        (DETOUR_X, detour(form)),
        (STOP_END, ROUTE_Y),
    ]
}

/// The `index`-th stop's place along the line: `x = 72 + 32.8j` (PRD §46).
pub(crate) fn stop_x(index: usize) -> f32 {
    STOP_START + index as f32 * STOP_PITCH
}

/// The y the route stands at `x`: the straight line from the first stop to
/// `F`'s detour height and back to the last, and the baseline outside them.
pub(crate) fn route_y(form: u8, x: f32) -> f32 {
    if x <= STOP_START || x >= STOP_END {
        return ROUTE_Y;
    }
    let half = DETOUR_X - STOP_START;
    let share = if x <= DETOUR_X {
        (x - STOP_START) / half
    } else {
        (STOP_END - x) / half
    };
    ROUTE_Y + share * (detour(form) - ROUTE_Y)
}

/// The six stops of `form`'s route, standing on the line at [`stop_x`].
pub(crate) fn stops(form: u8) -> Vec<(f32, f32)> {
    (0..STOPS)
        .map(|index| {
            let x = stop_x(index);
            (x, route_y(form, x))
        })
        .collect()
}

/// The length of `form`'s route in sheet units: the two segments from the first
/// stop through the detour to the last.
pub(crate) fn route_length(form: u8) -> f32 {
    let route = route(form);
    route
        .windows(2)
        .map(|pair| {
            let (a, b) = (pair[0], pair[1]);
            ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt()
        })
        .sum()
}

/// The point `distance` sheet units along `form`'s route from its first stop,
/// clamped to the route's ends.
pub(crate) fn along(form: u8, distance: f32) -> (f32, f32) {
    let route = route(form);
    let mut left = distance.max(0.);
    for pair in route.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let length = ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt();
        if length > 0. && left <= length {
            let share = left / length;
            return (a.0 + (b.0 - a.0) * share, a.1 + (b.1 - a.1) * share);
        }
        left -= length;
    }
    route[route.len() - 1]
}

/// Where the marker stands `elapsed` seconds after the plate was first drawn:
/// [`MARKER_RATE`] units a second along `form`'s route, one lap at a time (PRD
/// §46: "Interpolate a marker along the route at 50 units/s").
pub(crate) fn marker_at(form: u8, elapsed: f64) -> (f32, f32) {
    let length = f64::from(route_length(form));
    let travelled = if length > 0. {
        (elapsed * MARKER_RATE).rem_euclid(length)
    } else {
        0.
    };
    along(form, travelled as f32)
}

/// When this process first drew an Interchange plate: one clock across every
/// window and every repaint.
fn epoch() -> Instant {
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    *EPOCH.get_or_init(crate::motion::now)
}

/// Where the marker stands now: the route's first stop where the plate may not
/// animate (ID-05, MT-02), and [`MARKER_RATE`] units a second along the route
/// otherwise.
pub(crate) fn marker(form: u8, animates: bool) -> (f32, f32) {
    if !animates {
        return along(form, 0.);
    }
    let elapsed = crate::motion::now()
        .saturating_duration_since(epoch())
        .as_secs_f64();
    marker_at(form, elapsed)
}

/// The ink the arrow and the `C` 3 inner ring take over the dyed sign: the
/// plate's own ground, moved off the dye only as far as
/// [`GRAPHIC_CONTRAST`](palette::GRAPHIC_CONTRAST) needs (PRD §46: "choose arrow
/// ink by contrast"), so the arrow reads over the sign in every theme and
/// colour mode.
pub(crate) fn arrow_ink(reading: Reading) -> u32 {
    ink_on_chrome(reading.ground, [reading.mark; 3], palette::GRAPHIC_CONTRAST)
}

/// How many drawing operations one plate paints for `form` and `cut` at
/// `density`: a bounded proxy (at most [`MAX_PRIMITIVES`]), never a timing.
#[cfg(test)]
pub(crate) fn primitive_count(_form: u8, cut: u8, density: super::display::Density) -> usize {
    let ring = usize::from(ring(cut));
    match density {
        super::display::Density::Expanded => 1 + STOPS + 2 + 1 + ring + 3,
        super::display::Density::Tab => 1 + ring + 3,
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
    /// The expanded plate's frame: the sheet's 380 × 108 canvas over the plate's
    /// width at the plate's own vertical scale, anchored to the plate's foot so
    /// the route keeps its band and a plate grown for larger text grows above
    /// the art (PRD §46, AX-02).
    pub(crate) fn expanded(area: Rect) -> Self {
        let height = area.width() / PLATE_WIDTH * PLATE_HEIGHT;
        Self {
            x: area.left,
            y: area.bottom - height,
            ux: area.width() / CANVAS_WIDTH,
            uy: height / CANVAS_HEIGHT,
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

/// The art canvas in the expanded plate: the whole plate inside its 1 px border
/// (PRD §46).
pub(crate) fn art_box(rect: Rect) -> Rect {
    Rect::new(
        rect.left + BORDER,
        rect.top + BORDER,
        rect.width() - 2. * BORDER,
        rect.height() - 2. * BORDER,
    )
}

/// The art box in the folded tab: the 26 px sign box at the tab's leading inset,
/// on the physical left in every locale (PRD §46).
pub(crate) fn tab_box(rect: Rect, metrics: Metrics) -> Rect {
    Rect::new(
        rect.left + metrics.inset,
        rect.top + (rect.height() - metrics.mark) / 2.,
        metrics.mark,
        metrics.mark,
    )
}
