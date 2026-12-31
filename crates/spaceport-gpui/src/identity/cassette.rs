// ABOUTME: Cassette's art (PRD §40): the 386 × 114 tape plate, its label stripes, recessed windows and reels.
// ABOUTME: Data and plain geometry: constants, sheet rectangles, reel circles, teeth, hubs and the folded reel.

//! Treatment 15, Cassette (PRD §40): a 386 × 114 px tape plate with 10 px
//! corners (Atlas `.t14:not(.mini) { width: 386px; height: 114px;
//! border-radius: 10px }`), a paper label with two dyed stripes along its
//! lower left, a dark recessed window on the right holding two reels at
//! (268, 53) and (337, 53), nine lamps along the window's foot, and the
//! project and host column 5% in from the leading edge with a 13 px line gap
//! (Atlas `.t14:not(.mini) .main { left: 5%; top: 47%; gap: 13px }`). The
//! reels are drawn in the sheet's 380 × 108 canvas stretched over the plate
//! (Atlas `device()`: `k === 14`).
//!
//! The sheet's construction: the window's dark strip `rect(228, 0, 152, 108)`
//! in the deep ink `mix(dye, black, .68)`; the two paper stripes
//! `rect(0, 91, 228, 6)` in the dye and `rect(0, 98, 228, 4)` in the second
//! ink (`hot`); the outer recess `rect(236, 22, 135, 62)` in black and the
//! inner window `rect(252, 31, 101, 43)` in the deep ink; and two reels at
//! (268, 53) and (337, 53), each an outer disc of 25 in the deep ink with a
//! 1-unit light rim (`mix(dye, white, .77)`), a 21-unit face (the left reel in
//! the dye, the right in the second ink), a 13-unit hub hole in the plate's
//! ground, `F`'s teeth on a 16-unit radius turned by the clock, a 20-unit rim
//! for `F` 1 and 3 (six and eight teeth), a hub disc of radius `[4,10,7,3][C]`
//! in the deep ink, a 22-unit rim of width 5 for `C` 2 and an upright 6 × 46
//! centre bar for `C` 3. Nine 7 × 6 lamps stand along the window's foot at
//! `x = 248 + 13j`, the `F`-th in the dye and the rest in the light ink.
//!
//! `F` selects the tooth count `[3, 6, 4, 8, 5]`; `C` the hub radius
//! `[4, 10, 7, 3]`, with the reinforced rim for 2 and the centre bar for 3
//! (PRD §40). `D` is not read: the sheet draws this treatment from `F`, `C`
//! and the clock alone.
//!
//! The plate is always pale. The Atlas `newInk` sets `dark = [7,8,9,13]
//! .includes(k) || theme === 1 && ![6,11,14].includes(k)`, which is false for
//! `k = 14` in both themes, so the stock is `#f9fbfc` with 16% of the session's
//! dye mixed in on a light or a dark theme in Full colour, and the mapped dye
//! mixed 86% to white in Mono and Tinted. The dark ink is `mix(dye, black,
//! .68)` and the light ink `mix(dye, white, .77)`, derived from the reading's
//! contrasted dye; the second stripe and the right reel's face take the
//! reading's second ink, as Gridline's hot stroke does.
//!
//! AX-02: the reading's own contrast pass already holds the plate's words, the
//! dye, the second ink, the edge and the deep ink over the plate at their
//! floors, and the lit lamp's ink is held to
//! [`GRAPHIC_CONTRAST`](palette::GRAPHIC_CONTRAST) over the deep strip it
//! stands on ([`lamp_lit`]), which the reading's pass does not check. The reel
//! details (teeth, rims, hub and the centre bar) take the Atlas's own `deep`
//! and `light` inks over the faces, as `device()` draws them; for a dark dye
//! even black sits at 2.88:1 on its own dye and for a bright one the light rim
//! at 2.85:1, so those face details are the Atlas's pairs, not re-derived:
//! the reel's silhouette (the face over the deep outer disc), the hub, the
//! lamps and the words clear the floor.
//!
//! The sheet's rectangles are cut to the plate's rounded shape (its 10 px
//! corners less the 1 px border) before they are painted, because GPUI 0.3's
//! overflow clips only to a rectangle: the dark window strip and the lower
//! stripe would otherwise show square corners past the rounding. The text
//! column subtracts that border pixel too, so its lead is the 5% from the
//! plate's outer edge the Atlas states, and the trailing margin lands exactly
//! on the window strip.
//!
//! The reels' teeth turn at 0.88 rad/s: `phase(t) = t·0.88`, reduced in `f64`
//! so a window open for weeks keeps the teeth's place. The hub and the `C` 3
//! centre bar do not turn (PRD §40: "Keep the center bar upright"). A plate
//! that may not animate (ID-05, MT-02) stands at phase zero, where the teeth
//! still tell a three-tooth reel from a five-tooth one. The folded tab draws
//! one reel of 12 px radius in the deep ink with a 10-unit light face, `F`'s
//! teeth on a 7-unit radius at rest, a hub of `[2, 4, 3, 1][C]`, the 11-unit
//! rim of width 5 for `C` 2 and the upright `rect(11, 1, 4, 24)` bar for
//! `C` 3: it never reads a clock and only the expanded plate asks for frames.
//!
//! The Atlas's `.t14:not(.mini) .main { top: 47% }` places the text column's
//! centre 3.4 px above the plate's middle; the app centres it vertically as
//! every other treatment's body does, and the project is shaped semibold in the
//! configured project face whatever the Atlas CSS weight, so the fitted room
//! and the painted words agree. The text column keeps the dark window's strip
//! clear at its trailing edge ([`TEXT_TRAIL`]), so every word stands on the
//! paper label and never over the deep window.
//!
//! Nothing here reads a clock, a title or a palette to decide a form: every
//! constant is PRD §40's or the Atlas's, and the pure functions that read them
//! are pinned by `tests/cassette.rs` without a window. The painter is
//! `cassette/paint.rs`.

use std::sync::OnceLock;
use std::time::Instant;

use spaceport_settings::ColorMode;
use spaceport_settings::contrast::ink_on_chrome;

use super::display::Metrics;
use super::measure::Rect;
use super::palette::{self, Reading, Wash};

mod paint;

pub(crate) use paint::body;

/// The treatment ID Cassette draws (PRD §40).
pub(crate) const TREATMENT: u8 = 15;

/// The size the project line is shaped at, against the body's `text_size`: the
/// Atlas draws it `7.4cqw` on the 386 px plate (28.564 px) against the sheet's
/// `4.2cqw` host (16.212 px), 1.7619 times the body (Atlas `.t14 .project` and
/// `.t14 .host`).
pub(crate) const PROJECT_SCALE: f32 = 1.7619;

/// The room the text column takes from the plate's leading edge: the Atlas
/// `.t14:not(.mini) .main { left: 5% }` rule on the 386 px plate.
const LEAD_SHARE: f32 = 0.05;
pub(crate) const TEXT_LEAD: f32 = PLATE_WIDTH * LEAD_SHARE;

/// The room the expanded plate keeps clear at its trailing edge: the dark
/// window's strip on the right, 152 of the sheet's 380 units at the plate's
/// scale (154.4 px), so the words stand on the paper label (PRD §40).
pub(crate) const TEXT_TRAIL: f32 = (CANVAS_WIDTH - WINDOW_X) * PLATE_WIDTH / CANVAS_WIDTH;

/// The padding the expanded plate keeps above and below its two lines when it
/// grows, so a plate grown for larger text never clips them (AX-02).
pub(crate) const V_PAD: f32 = 12.;

/// The plate's 1 px border, which insets the art canvas.
pub(crate) const BORDER: f32 = 1.;

/// Cassette's expanded plate: 386 × 114, 10 px corners, a 13 px line gap and
/// no mark beside the text, because the reels are the plate's own canvas (PRD
/// §40). The width is fixed, so the narrowest and widest plates are one.
pub(crate) const EXPANDED: Metrics = Metrics {
    corners_bottom_right: 10.,
    corners_left: 10.,
    corners_right: 10.,
    gap: 13.,
    height: PLATE_HEIGHT,
    inset: TEXT_LEAD,
    mark: 0.,
    mark_gap: 0.,
    narrowest: PLATE_WIDTH,
    width: PLATE_WIDTH,
    widest: PLATE_WIDTH,
};

/// Cassette's folded tab: 32 px tall, the app's 6 px control radius, with the
/// sheet's 26 px folded reel box leading the initials, host, ordinal and code
/// (PRD §40: "Draw one reel, 12 px radius, with the same teeth").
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
/// §40): 380 × 108, stretched over the 386 × 114 plate.
pub(crate) const CANVAS_WIDTH: f32 = 380.;
pub(crate) const CANVAS_HEIGHT: f32 = 108.;
/// The plate the sheet canvas lands on (PRD §40).
pub(crate) const PLATE_WIDTH: f32 = 386.;
pub(crate) const PLATE_HEIGHT: f32 = 114.;
/// The folded tab's 26 × 26 art box: the sheet's mini `device()` canvas drawn
/// at one unit per logical pixel (the Atlas `.more.mini .device` CSS box is
/// 23 × 22), matching Departures', Waterfall's, Ex Libris's, Gridline's and
/// Truss's boxes.
pub(crate) const TAB_BOX: f32 = 26.;

/// The dark window's full-height strip on the right of the plate: `rect(228,
/// 0, 152, 108)` in the deep ink (Atlas `device()` `k === 14`).
pub(crate) const WINDOW_X: f32 = 228.;
/// The paper label's two dyed stripes: `rect(0, 91, 228, 6)` in the dye and
/// `rect(0, 98, 228, 4)` in the second ink.
pub(crate) const STRIPE_ONE_TOP: f32 = 91.;
pub(crate) const STRIPE_ONE_HEIGHT: f32 = 6.;
pub(crate) const STRIPE_TWO_TOP: f32 = 98.;
pub(crate) const STRIPE_TWO_HEIGHT: f32 = 4.;
pub(crate) const STRIPE_RIGHT: f32 = 228.;
/// The recessed window: `rect(236, 22, 135, 62)` in black around the inner
/// window `rect(252, 31, 101, 43)` in the deep ink.
pub(crate) const RECESS: (f32, f32, f32, f32) = (236., 22., 135., 62.);
pub(crate) const INNER_WINDOW: (f32, f32, f32, f32) = (252., 31., 101., 43.);
/// The two reels' centres: `(268, 53)` and `(337, 53)` (PRD §40).
pub(crate) const REEL_CENTRES: [(f32, f32); 2] = [(268., 53.), (337., 53.)];
/// The reels' radii: the outer disc (25), its 1-unit light rim, the face (21)
/// and the hub hole (13).
pub(crate) const REEL_OUTER: f32 = 25.;
pub(crate) const REEL_RIM: f32 = 1.;
pub(crate) const REEL_FACE: f32 = 21.;
pub(crate) const HUB_HOLE: f32 = 13.;
/// `F`'s tooth ring: the teeth stand on a 16-unit radius, 3.5 units across, or
/// 5 across for the three-tooth reel (Atlas `teeth === 3 ? 5 : 3.5`).
pub(crate) const TOOTH_RADIUS: f32 = 16.;
pub(crate) const TOOTH_SPARSE: f32 = 3.5;
pub(crate) const TOOTH_DENSE: f32 = 5.;
/// The reinforced rim `F` 1 and 3 (six and eight teeth) draw: 20 units about
/// the reel, 2 units wide, in the light ink.
pub(crate) const REINFORCED_RIM: f32 = 20.;
pub(crate) const REINFORCED_RIM_STROKE: f32 = 2.;
/// `C`'s hub radii, the reinforced rim for `C` 2 and the centre bar for `C` 3.
pub(crate) const HUB_RADII: [f32; 4] = [4., 10., 7., 3.];
pub(crate) const HUB_RIM: f32 = 22.;
pub(crate) const HUB_RIM_STROKE: f32 = 5.;
pub(crate) const BAR_WIDTH: f32 = 6.;
pub(crate) const BAR_TOP: f32 = 30.;
pub(crate) const BAR_HEIGHT: f32 = 46.;
/// The teeth turn at 0.88 rad/s (PRD §40).
pub(crate) const TOOTH_RATE: f64 = 0.88;
/// `F`'s five tooth counts (PRD §40: "[3,6,4,8,5] teeth").
pub(crate) const TEETH: [u8; 5] = [3, 6, 4, 8, 5];
/// The nine lamps along the window's foot: `rect(248 + 13j, 91, 7, 6)`.
pub(crate) const LAMPS: usize = 9;
pub(crate) const LAMP_X: f32 = 248.;
pub(crate) const LAMP_PITCH: f32 = 13.;
pub(crate) const LAMP_TOP: f32 = 91.;
pub(crate) const LAMP_WIDTH: f32 = 7.;
pub(crate) const LAMP_HEIGHT: f32 = 6.;

/// The folded tab's one reel in the sheet's 26-unit mini canvas: its centre
/// (13, 13), a 12-unit outer disc in the deep ink, a 10-unit light face, `F`'s
/// teeth on a 7-unit radius at rest (2.5 units across, or 1.65 for the six-
/// and eight-tooth reels), a hub of `[2, 4, 3, 1][C]`, the 11-unit rim of width
/// 5 for `C` 2 and the upright `rect(11, 1, 4, 24)` centre bar for `C` 3.
pub(crate) const TAB_CENTRE: f32 = 13.;
pub(crate) const TAB_OUTER: f32 = 12.;
pub(crate) const TAB_FACE: f32 = 10.;
pub(crate) const TAB_TOOTH_RADIUS: f32 = 7.;
pub(crate) const TAB_TOOTH_SPARSE: f32 = 2.5;
pub(crate) const TAB_TOOTH_DENSE: f32 = 1.65;
pub(crate) const TAB_HUB_RADII: [f32; 4] = [2., 4., 3., 1.];
pub(crate) const TAB_RIM: f32 = 11.;
pub(crate) const TAB_RIM_STROKE: f32 = 5.;
pub(crate) const TAB_BAR: (f32, f32, f32, f32) = (11., 1., 4., 24.);

/// How many points a disc is sampled into, as Ex Libris samples its circles.
pub(crate) const CIRCLE_SAMPLES: usize = 64;
/// The ink the recess's outer frame is drawn in (Atlas `black`).
pub(crate) const BLACK: u32 = 0x000000;
/// The off-white stock the pale plate stands on in Full colour: the Atlas
/// `newInk` stock for `k = 14` (`#f9fbfc`).
pub(crate) const STOCK: u32 = 0xF9FBFC;
/// The dye's share into the stock in Full colour (Atlas `mix(stock, a, .16)`).
pub(crate) const STOCK_SHARE: f32 = 0.16;
/// How much white the mapped dye mixes toward on the pale plate in Mono and
/// Tinted (Atlas `newInk` `mix(a, white, .86)`).
pub(crate) const MODE_STOCK_SHARE: f32 = 0.86;
/// How far the dark ink mixes the dye toward black: the Atlas `deep`.
pub(crate) const DEEP_SHARE: f32 = 0.68;
/// How far the light ink mixes the dye toward white: the Atlas `light`.
pub(crate) const LIGHT_SHARE: f32 = 0.77;

/// The drawing operations one plate paints, at most: the window strip, two
/// stripes, two windows, nine lamps and, per reel, the outer disc's fill and
/// stroke, the face, the hub hole, the teeth, the reinforced rim, the hub and
/// either the hub rim or the centre bar (never both). An explicit bounded
/// proxy, not a frame time: glyph rasterisation is the text system's cache and
/// the native frame and GPU cost stays owed on #1384.
#[cfg(test)]
pub(crate) const MAX_PRIMITIVES: usize = 1 + 2 + 2 + LAMPS + 2 * (2 + 1 + 1 + 8 + 1 + 1 + 1);

/// The form index `F` draws: zero outside the sheet's five forms.
pub(crate) fn clamped_form(form: u8) -> u8 {
    if form < 5 { form } else { 0 }
}

/// The cut index `C` draws: zero outside the sheet's four cuts.
pub(crate) fn clamped_cut(cut: u8) -> u8 {
    if cut < 4 { cut } else { 0 }
}

/// The tooth count `F` draws (PRD §40: "[3,6,4,8,5] teeth").
pub(crate) fn teeth(form: u8) -> u8 {
    TEETH[usize::from(clamped_form(form))]
}

/// The tooth radius `F` draws: 5 units across for the three-tooth reel and
/// 3.5 for the rest (Atlas `teeth === 3 ? 5 : 3.5`).
pub(crate) fn tooth_radius(form: u8) -> f32 {
    if teeth(form) == 3 {
        TOOTH_DENSE
    } else {
        TOOTH_SPARSE
    }
}

/// The folded tab's tooth radius: 1.65 units for the six- and eight-tooth
/// reels and 2.5 for the rest (Atlas `n > 5 ? 1.65 : 2.5`).
pub(crate) fn tab_tooth_radius(form: u8) -> f32 {
    if teeth(form) > 5 {
        TAB_TOOTH_DENSE
    } else {
        TAB_TOOTH_SPARSE
    }
}

/// Whether `F` draws the reinforced rim: the six- and eight-tooth reels, `F`
/// 1 and 3 (Atlas `id === 1 || id === 3`).
pub(crate) fn reinforced(form: u8) -> bool {
    matches!(clamped_form(form), 1 | 3)
}

/// The hub radius `C` draws on the expanded reels (PRD §40: "[4,10,7,3]").
pub(crate) fn hub_radius(cut: u8) -> f32 {
    HUB_RADII[usize::from(clamped_cut(cut))]
}

/// The hub radius `C` draws in the folded tab (PRD §40: "[2,4,3,1]").
pub(crate) fn tab_hub_radius(cut: u8) -> f32 {
    TAB_HUB_RADII[usize::from(clamped_cut(cut))]
}

/// Four points clockwise from the upper left, for a rectangle in the sheet's
/// canvas.
fn corners(x: f32, y: f32, width: f32, height: f32) -> [(f32, f32); 4] {
    [
        (x, y),
        (x + width, y),
        (x + width, y + height),
        (x, y + height),
    ]
}

/// The dark window's full-height strip: `rect(228, 0, 152, 108)` in the deep
/// ink.
pub(crate) fn window_strip() -> [(f32, f32); 4] {
    corners(WINDOW_X, 0., CANVAS_WIDTH - WINDOW_X, CANVAS_HEIGHT)
}

/// The first paper stripe: `rect(0, 91, 228, 6)` in the session dye.
pub(crate) fn stripe_dye() -> [(f32, f32); 4] {
    corners(0., STRIPE_ONE_TOP, STRIPE_RIGHT, STRIPE_ONE_HEIGHT)
}

/// The second paper stripe: `rect(0, 98, 228, 4)` in the second ink.
pub(crate) fn stripe_second() -> [(f32, f32); 4] {
    corners(0., STRIPE_TWO_TOP, STRIPE_RIGHT, STRIPE_TWO_HEIGHT)
}

/// The outer recess: `rect(236, 22, 135, 62)` in black.
pub(crate) fn recess() -> [(f32, f32); 4] {
    let (x, y, width, height) = RECESS;
    corners(x, y, width, height)
}

/// The inner dark window: `rect(252, 31, 101, 43)` in the deep ink.
pub(crate) fn inner_window() -> [(f32, f32); 4] {
    let (x, y, width, height) = INNER_WINDOW;
    corners(x, y, width, height)
}

/// Lamp `index`'s block along the window's foot: `rect(248 + 13j, 91, 7, 6)`.
pub(crate) fn lamp(index: usize) -> [(f32, f32); 4] {
    corners(
        LAMP_X + index as f32 * LAMP_PITCH,
        LAMP_TOP,
        LAMP_WIDTH,
        LAMP_HEIGHT,
    )
}

/// The lit lamp's ink on the window's dark strip: the session's dye held to
/// [`GRAPHIC_CONTRAST`](palette::GRAPHIC_CONTRAST) over the deep ink (AX-02),
/// since the reading's own contrast pass checks the dye against the paper
/// stock rather than the dark strip the lamps stand on.
pub(crate) fn lamp_lit(reading: Reading) -> u32 {
    let deep = deep(reading);
    ink_on_chrome(reading.mark, [deep; 3], palette::GRAPHIC_CONTRAST)
}

/// The ink lamp `index` takes: the `F`-th in the dye and the rest in the light
/// ink (Atlas `j === id ? a : light`).
pub(crate) fn lamp_ink(index: usize, form: u8, reading: Reading) -> u32 {
    if index == usize::from(clamped_form(form)) {
        lamp_lit(reading)
    } else {
        light(reading)
    }
}

/// The centre-bar rectangle for `C` 3: `rect(centre_x − 3, 30, 6, 46)`.
pub(crate) fn hub_bar(centre_x: f32) -> [(f32, f32); 4] {
    corners(centre_x - BAR_WIDTH / 2., BAR_TOP, BAR_WIDTH, BAR_HEIGHT)
}

/// The `index`-th reel's centre on the expanded plate: (268, 53) by the label
/// stripe and (337, 53) by the window's right.
pub(crate) fn reel_centre(index: usize) -> (f32, f32) {
    REEL_CENTRES.get(index).copied().unwrap_or(REEL_CENTRES[0])
}

/// One reel's face ink: the left reel in the dye and the right in the second
/// ink (Atlas `x === 268 ? a : hot`).
pub(crate) fn reel_face(index: usize, reading: Reading) -> u32 {
    if index == 0 {
        reading.mark
    } else {
        reading.contour
    }
}

/// The tooth centres about `centre` on `radius`, at `angle`: `point(centre,
/// radius, angle + j·TAU / teeth)` (Atlas `point(x, 53, 16, t·0.88 + j·TAU /
/// teeth)`).
pub(crate) fn tooth_centres(
    centre: (f32, f32),
    radius: f32,
    form: u8,
    angle: f32,
) -> Vec<(f32, f32)> {
    let count = teeth(form);
    let turn = std::f32::consts::TAU / f32::from(count);
    (0..count)
        .map(|j| {
            let a = angle + f32::from(j) * turn;
            (centre.0 + radius * a.cos(), centre.1 + radius * a.sin())
        })
        .collect()
}

/// The folded tab's tooth centres at rest: `point(13, 13, 7, j·TAU / teeth)`
/// (Atlas mini `device()` block, `k === 14`).
pub(crate) fn tab_tooth_centres(form: u8) -> Vec<(f32, f32)> {
    tooth_centres((TAB_CENTRE, TAB_CENTRE), TAB_TOOTH_RADIUS, form, 0.)
}

/// The folded tab's centre bar for `C` 3: `rect(11, 1, 4, 24)`.
pub(crate) fn tab_bar() -> [(f32, f32); 4] {
    let (x, y, width, height) = TAB_BAR;
    corners(x, y, width, height)
}

/// A circle about `centre` in the sheet's canvas, sampled [`CIRCLE_SAMPLES`]
/// times from angle zero (as Ex Libris samples its seal disc).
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

/// How many drawing operations one plate paints for `form` and `cut` at
/// `density`: a bounded proxy (at most [`MAX_PRIMITIVES`]), never a timing.
#[cfg(test)]
pub(crate) fn primitive_count(form: u8, cut: u8, density: super::display::Density) -> usize {
    let cut = clamped_cut(cut);
    match density {
        super::display::Density::Expanded => {
            let count = usize::from(teeth(form));
            let rim = usize::from(reinforced(form));
            let hub_rim = usize::from(cut == 2);
            let bar = usize::from(cut == 3);
            1 + 2 + 2 + LAMPS + 2 * (2 + 1 + 1 + count + rim + 1 + hub_rim + bar)
        }
        super::display::Density::Tab => {
            3 + usize::from(teeth(form)) + usize::from(cut == 2) + usize::from(cut == 3)
        }
    }
}

/// When this process first drew a Cassette plate: one clock across every
/// window and every repaint.
fn epoch() -> Instant {
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    *EPOCH.get_or_init(crate::motion::now)
}

/// The teeth's angle `elapsed` seconds after the plate was first drawn:
/// [`TOOTH_RATE`] radians a second, reduced to one turn in `f64` before the
/// cast so a window open for weeks never loses the teeth's place (PRD §40).
pub(crate) fn phase_at(elapsed: f64) -> f32 {
    ((elapsed * TOOTH_RATE) % std::f64::consts::TAU) as f32
}

/// The teeth's angle now: frozen at zero, the rest frame, where the plate may
/// not animate (ID-05, MT-02), and advancing [`TOOTH_RATE`] radians a second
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

/// The dark ink the window strip, the recess's inner window, the reels' outer
/// discs, teeth, hubs and the centre bar take: the reading's dye mixed 68%
/// toward black, the Atlas `deep`.
pub(crate) fn deep(reading: Reading) -> u32 {
    palette::blend(reading.mark, 0x000000, DEEP_SHARE)
}

/// The light ink the reel rims, the unlit lamps and the folded tab's face take:
/// the reading's dye mixed 77% toward white, the Atlas `light`.
pub(crate) fn light(reading: Reading) -> u32 {
    palette::blend(reading.mark, 0xffffff, LIGHT_SHARE)
}

/// The plate's stock for a session's wash, before AX-02's contrast pass: the
/// Atlas `newInk` for `k = 14` is pale in both themes (`[6,11,14]`), so the
/// `#f9fbfc` stock with 16% of the dye in Full colour and the mapped dye mixed
/// 86% to white in Mono and Tinted. The stock field is the ground itself: the
/// folded reel box carries no separate stock over the plate.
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
    /// for larger text stretches the canvas with it, so the reels keep their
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
/// border (PRD §40).
pub(crate) fn art_box(rect: Rect) -> Rect {
    Rect::new(
        rect.left + BORDER,
        rect.top + BORDER,
        rect.width() - 2. * BORDER,
        rect.height() - 2. * BORDER,
    )
}

/// The art box in the folded tab: the 26 px reel box at the tab's leading
/// inset, on the physical left in every locale (PRD §40).
pub(crate) fn tab_box(rect: Rect, metrics: Metrics) -> Rect {
    Rect::new(
        rect.left + metrics.inset,
        rect.top + (rect.height() - metrics.mark) / 2.,
        metrics.mark,
        metrics.mark,
    )
}
