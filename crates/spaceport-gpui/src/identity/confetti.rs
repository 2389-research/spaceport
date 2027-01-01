// ABOUTME: Confetti's art (Atlas volumeArt ix = 3, PRD §44): the 366 × 105 plate, its dot rail, tilted label, motif, backing and far end.
// ABOUTME: Data and plain geometry: the Atlas field, inks, dots, label slabs, motifs, backings, bounce and folded tab.

//! Treatment 19, Confetti (PRD §44): the Atlas `volumeArt()` branch
//! `ix = 3` (`k = 18`, so the Atlas CSS class is `t18`), drawn in its own
//! 366 × 105 canvas at one unit per logical pixel with square corners: Atlas
//! `.folio.t18 { border-radius: 0 }` gives the expanded plate 0 px corners.
//!
//! The expanded plate follows the Atlas `if (ix === 3)` branch in order:
//!
//! - the field fill: `mode ? P : id % 2 ? '#a4e8ea' : '#ffb1c8'`, so a lit
//!   Mono or Tinted plate takes the paper `P` and Full colour takes the
//!   literal studio pastel — odd `F` teal `#a4e8ea`, even `F` pink `#ffb1c8`;
//! - the 70-unit left rail `box(0, 0, 70, H, Y)` in the yellow `Y`;
//! - the dot field `dots(9, 6, 56, 96, 9, 1.7, F)`: eleven rows and seven
//!   columns, odd rows inset 4.5, 77 ink dots of radius 1.7;
//! - the cropped second-ink disc `disk(339, 79, 54, B)`, its right and foot
//!   past the plate's edges;
//! - six slanted ink lines `ln(215 + 18i, 0, 228 + 18i, 22, F, 3)`;
//! - the tilted label `at(180, 50, −.035)`: two ink slabs
//!   `box(−114, −32, 237, 78)` and `box(−119, −37, 234, 76)`, the paper face
//!   `box(−116, −34, 228, 70)` in `L` (the paper `P`), and the two centred
//!   words `center(name, −2, 0, 31, 'Jost', D, 219)` and
//!   `center(detail, −3, 22, 16, 'Data', D, 216)` with baselines 22 apart;
//! - the open zigzag `poly([[266, 81], [280, 59], [294, 76], [307, 55],
//!   [321, 72], [336, 52], [351, 67]], null, Y, 5)`;
//! - the motif `confetti(33, 39 + 7·sin(2t), 22)`: the backing first, then
//!   the form, bouncing by 7 units about y = 39 at 2 radians a second.
//!
//! The folded tab draws the Atlas mini canvas `W = H = 28` in its 26 px art
//! box, one canvas unit per `26 / 28` logical pixels (as Flyback's 28-unit
//! mini does): `case 3: confetti(14, 14, 11)`, with the Atlas mini's square
//! corners (`.folio.mini:is(.t15,.t16,.t17,.t18,.t22,.t31,.t33) {
//! border-radius: 0 }`) and the app's 8 px leading inset and 32 px tall,
//! 112..240 wide (148 by default) tab. No rail, dots, disc, lines, label or
//! zigzag are drawn there.
//!
//! `confetti(x, y, r)` is the same for both densities: `C = 1` draws the
//! `2r × 2r` square in `B`; `C = 2` three 3-unit ink lines `2r` long at
//! `y ± .66r`; `C = 3` an ink disc of radius `1.2r`; and `F` draws `0` the
//! accent disc with an ink ring of width `.16r`, `1` the six-point ink burst
//! with its first point east and valleys at `.52r`, `2` two `.5`-radian
//! squares (outer `.8r` ink, inner `.53r` yellow), `3` the accent triangle
//! with its base on `y + r`, apex on `y − r` and a 2-unit ink stroke, or `4`
//! the diagonal pair of `.57r` accent discs at `(x ± .4r, y ± .4r)` with
//! 1.6-unit ink rings. `D` is not read: the branch draws from `F`, `C` and
//! the clock alone.
//!
//! Inks follow the Atlas `volumeInk` for `k = 18`: the row is `#ffb5cf
//! #161426 #16c9ba #7346db #ffe63b` (paper, ink, a, b, y) and `dark =
//! lum(#ffb5cf) < .32` is false, so the study is light: `light = L = P`
//! and `deep = D = F`. In Full colour `P = mix(#ffb5cf, dye, .18)`, `F =
//! mix(#161426, dye, .11)`, `A = mix(dye, #16c9ba, .14)` (the Atlas
//! `dark ? soft : dye` takes the dye on a light study), `B = mix(soft,
//! #7346db, .22)` and `Y = mix(contour, #ffe63b, .45)`, where `soft = mix(dye,
//! white, .52)` and `contour` is the reading's second ink (as Flyback's
//! `accent_ink`). Each study stop is mapped through `mode_stop` into Mono's
//! neutral ramp or Tinted's hue ramp before the blend, so a monochrome plate
//! carries no hue; `k = 18` is not in the Atlas theme-nudge list `[15, 16,
//! 20, 24, 30]`, so no nudge applies.
//!
//! AX-02 keeps four things the Atlas canvas does not have:
//!
//! - the expanded words stand on the label's paper face and take
//!   [`label_text`] and [`label_muted`] held to
//!   [`TEXT_CONTRAST`](palette::TEXT_CONTRAST) over that face, where the Atlas
//!   draws both lines in `D` (= `F`) with no floor;
//! - the paper `P` is `Reading`'s own stock, so the shared contrast pass may
//!   lift it (and the dye) until the plate's inks read: the raw Atlas mix is
//!   [`paper`] and the painted paper is `reading.stock`;
//! - the burst and the nested squares over an ink backing (`C = 2`'s bars and
//!   `C = 3`'s disc, both `F`) are the same ink at 1:1, so the motif would
//!   lose its outer contour; those two forms keep a paper rim
//!   ([`rim_width`] units, clipped to `C = 2`'s bars) where the Atlas pair
//!   genuinely fails [`GRAPHIC_CONTRAST`](palette::GRAPHIC_CONTRAST). The
//!   other forms keep their accent fill inside the ink contour; the pastel
//!   stops `A` and `B` are painted as the branch draws them, and `Y` takes
//!   the graphic floor against the ink `F` whose dots and inner square stand
//!   on it (the floor only moves a `Y` that fails, as a tint ramp can leave
//!   it). The reading's edge answers at least one side at the graphic floor,
//!   as a pastel paper on a dark page leaves no grey clearing both;
//! - the Atlas's `name` is the model's `display.project`; its `detail` is
//!   the model's own host line parts (host, ordinal and code) rather than
//!   `host + '  #' + num`. One 219 px column — the Atlas project maximum —
//!   centred at x = 178 holds both lines: [`TEXT_LEAD`] is 68.5 px, the
//!   trailing room 78.5 px, and [`EXPANDED`]'s gap is `22 − 16 = 6`. The
//!   column is centred horizontally and anchored to the label face's centre
//!   in plate pixels. GPUI 0.3 cannot rotate shaped glyphs, so the words stay
//!   horizontal inside the tilted face. At 200% text the plate grows until
//!   the face's scaled 70-unit height, less the tilt's rise, holds the column
//!   with [`LABEL_V_PAD`] to spare (AX-02).
//!
//! Motion: the motif bounces by [`BOUNCE`] units about y = [`MOTIF_Y`] (39)
//! at [`BOUNCE_RATE`] radians a second, and stands at y = 39 where a plate may
//! not animate (ID-05, MT-02), at phase zero and in the folded tab. The
//! painter is `confetti/paint.rs`.

use std::sync::OnceLock;
use std::time::Instant;

use spaceport_settings::contrast::{ink_on_chrome, ratio};
use spaceport_settings::{ColorMode, Tint};

use super::display::{Density, Metrics};
use super::measure::Rect;
use super::palette::{self, Reading, Wash};

mod paint;

pub(crate) use paint::body;

/// The treatment ID Confetti draws (PRD §44).
pub(crate) const TREATMENT: u8 = 19;

/// The Atlas lower line's 16 px against the project's 31 px: the project
/// draws at `31 / 16 = 1.9375` times the body (Atlas `center(name, −2, 0, 31,
/// 'Jost', D, 219)`, `center(detail, −3, 22, 16, 'Data', D, 216)`).
pub(crate) const PROJECT_SIZE: f32 = 31.;
pub(crate) const DETAIL_SIZE: f32 = 16.;
pub(crate) const PROJECT_SCALE: f32 = PROJECT_SIZE / DETAIL_SIZE;

/// The two lines' Atlas baselines are 22 px apart and the lower line is
/// [`DETAIL_SIZE`] tall, so the gap between their line boxes is `22 − 16 = 6`
/// (Atlas y = 0 and y = 22 in the label's frame).
pub(crate) const BASELINE_SPAN: f32 = 22.;
pub(crate) const LINE_GAP: f32 = BASELINE_SPAN - DETAIL_SIZE;

/// The one centred text column: the Atlas project maximum 219 px, centred at
/// x = 178 (`180 − 2`), spanning 68.5..287.5 inside the 228-unit label face
/// (x = 64..292 in the plate's canvas), leaving 68.5 px lead and 78.5 px trail.
pub(crate) const TEXT_COLUMN_WIDTH: f32 = 219.;
pub(crate) const TEXT_CENTRE_X: f32 = 178.;
pub(crate) const TEXT_LEAD: f32 = TEXT_CENTRE_X - TEXT_COLUMN_WIDTH / 2.;
pub(crate) const TEXT_TRAIL: f32 = PLATE_WIDTH - TEXT_CENTRE_X - TEXT_COLUMN_WIDTH / 2.;

/// The padding the expanded plate keeps above and below its two lines when it
/// grows (AX-02).
pub(crate) const V_PAD: f32 = 12.;

/// The vertical breathing room inside the label face at 200% text (AX-02).
pub(crate) const LABEL_V_PAD: f32 = 2.;

/// The plate's 1 px border, which insets the art canvas.
pub(crate) const BORDER: f32 = 1.;

/// The plate's expanded corners: square (Atlas `k = 18` is `t18`, and
/// `.folio.t18 { border-radius: 0 }`).
pub(crate) const CORNER_LEFT: f32 = 0.;
pub(crate) const CORNER_RIGHT: f32 = 0.;

/// Confetti's expanded plate: 366 × 105, the Atlas square corners, the 6 px
/// line gap and no mark beside the text, because the rail, label, zigzag and
/// motif are the plate's own canvas. The width is fixed, so the narrowest and
/// widest plates are one.
pub(crate) const EXPANDED: Metrics = Metrics {
    corners_bottom_right: CORNER_RIGHT,
    corners_left: CORNER_LEFT,
    corners_right: CORNER_RIGHT,
    gap: LINE_GAP,
    height: PLATE_HEIGHT,
    inset: TEXT_LEAD,
    mark: 0.,
    mark_gap: 0.,
    narrowest: PLATE_WIDTH,
    width: PLATE_WIDTH,
    widest: PLATE_WIDTH,
};

/// Confetti's folded tab: 32 px tall, the Atlas mini's square corners
/// (`.folio.mini:is(.t15,.t16,.t17,.t18,.t22,.t31,.t33) { border-radius: 0 }`),
/// the app's 8 px leading inset and the 26 px art box in which the 28-unit
/// mini canvas is scaled.
pub(crate) const TAB: Metrics = Metrics {
    corners_bottom_right: TAB_CORNER,
    corners_left: TAB_CORNER,
    corners_right: TAB_CORNER,
    gap: 7.,
    height: 32.,
    inset: 8.,
    mark: 26.,
    mark_gap: 7.,
    narrowest: 112.,
    width: 148.,
    widest: 240.,
};

/// The Atlas `t18` mini's square corners (`.folio.t18 { border-radius: 0 }`).
pub(crate) const TAB_CORNER: f32 = 0.;

/// The plate the art canvas draws in: the plate's own size, so one canvas unit
/// is one logical pixel across the fixed 366 px width, and the stretched
/// height of a grown plate scales the art's y with it.
pub(crate) const PLATE_WIDTH: f32 = 366.;
pub(crate) const PLATE_HEIGHT: f32 = 105.;
pub(crate) const CANVAS_WIDTH: f32 = PLATE_WIDTH;
pub(crate) const CANVAS_HEIGHT: f32 = PLATE_HEIGHT;

/// The Atlas mini canvas (`W = mini ? 28 : …`) drawn in the tab's 26 px box.
pub(crate) const TAB_BOX: f32 = 28.;

/// The 70-unit left rail (`box(0, 0, 70, H, Y)`).
pub(crate) const RAIL_WIDTH: f32 = 70.;

/// The dot field `dots(9, 6, 56, 96, 9, 1.7, F)`: 7 columns (i = 0..54 step 9)
/// and 11 rows (j = 0..90 step 9), odd rows offset 4.5, radius 1.7.
pub(crate) const DOT_COLUMNS: usize = 7;
pub(crate) const DOT_ROWS: usize = 11;
pub(crate) const DOTS: usize = DOT_COLUMNS * DOT_ROWS;
pub(crate) const DOT_RADIUS: f32 = 1.7;
pub(crate) const DOT_X: f32 = 9.;
pub(crate) const DOT_Y: f32 = 6.;
pub(crate) const DOT_PITCH: f32 = 9.;

/// The six slanted ink lines `ln(215 + 18i, 0, 228 + 18i, 22, F, 3)`.
pub(crate) const STROKE_LINES: usize = 6;
pub(crate) const LINE_X: f32 = 215.;
pub(crate) const LINE_STEP: f32 = 18.;
pub(crate) const LINE_SKEW: f32 = 13.;
pub(crate) const LINE_HEIGHT: f32 = 22.;
pub(crate) const LINE_STROKE: f32 = 3.;

/// The motif's centre and rest line: (33, 39), the Atlas `confetti(33, 39 +
/// 7·sin(2t), 22)`, and the folded tab's `confetti(14, 14, 11)`.
pub(crate) const MOTIF_X: f32 = 33.;
pub(crate) const MOTIF_Y: f32 = 39.;
pub(crate) const TAB_CENTRE: (f32, f32) = (14., 14.);

/// The bounce: 7 units about y = 39 at 2 radians a second, standing at the
/// midpoint y = 39 when a plate may not animate or is folded.
pub(crate) const BOUNCE: f32 = 7.;
pub(crate) const BOUNCE_RATE: f64 = 2.;

/// The motif's radius: 22 expanded, 11 in the folded tab.
pub(crate) const MOTIF_RADIUS: f32 = 22.;
pub(crate) const TAB_MOTIF_RADIUS: f32 = 11.;

/// `C = 3`'s ink disc radius: `1.2r` (26.4 expanded, 13.2 in the tab).
pub(crate) const DISC_RADIUS: f32 = 1.2;

/// `C = 2`'s three lines: pitch `.66r` and 3-unit strokes.
pub(crate) const LINE_PITCH: f32 = 0.66;
pub(crate) const LINE_THICKNESS: f32 = 3.;

/// The tilted label at `at(180, 50, −.035)`: two ink slabs and the paper face,
/// each a local box in that frame.
pub(crate) const LABEL_CENTRE: (f32, f32) = (180., 50.);
pub(crate) const LABEL_TILT: f32 = -0.035;
pub(crate) const LABEL_SLABS: [(f32, f32, f32, f32); 3] = [
    (-114., -32., 237., 78.),
    (-119., -37., 234., 76.),
    (-116., -34., 228., 70.),
];
pub(crate) const LABEL_FACE_WIDTH: f32 = 228.;
pub(crate) const LABEL_FACE_HEIGHT: f32 = 70.;

/// The far end's zigzag: seven explicit Atlas points, stroked 5 units wide in
/// `Y`.
pub(crate) const ZIGZAG: [(f32, f32); 7] = [
    (266., 81.),
    (280., 59.),
    (294., 76.),
    (307., 55.),
    (321., 72.),
    (336., 52.),
    (351., 67.),
];
pub(crate) const ZIGZAG_WIDTH: f32 = 5.;

/// The cropped second-ink disc `disk(339, 79, 54, B)`.
pub(crate) const CROPPED_CENTRE: (f32, f32) = (339., 79.);
pub(crate) const CROPPED_RADIUS: f32 = 54.;

/// How many points a disc is sampled into.
pub(crate) const CIRCLE_SAMPLES: usize = 64;

/// The `F` forms' proportions of the motif's radius.
pub(crate) const RING_STROKE: f32 = 0.16;
pub(crate) const BURST_INNER: f32 = 0.52;
pub(crate) const SQUARE_OUTER: f32 = 0.8;
pub(crate) const SQUARE_INNER: f32 = 0.53;
pub(crate) const SQUARE_TILT: f32 = 0.5;
pub(crate) const TRIANGLE_STROKE: f32 = 2.;
pub(crate) const PAIR_OFFSET: f32 = 0.4;
pub(crate) const PAIR_RADIUS: f32 = 0.57;
pub(crate) const PAIR_STROKE: f32 = 1.6;

/// The rim kept only where the burst or the nested squares' outer ink stands
/// on the same ink backing (`C = 2` or `C = 3`): 1 unit expanded, .5 in the
/// tab, so the rim stays inside the `1.2r` disc even at the outer square's
/// corners.
pub(crate) const RIM: f32 = 1.;
pub(crate) const TAB_RIM: f32 = 0.5;

/// The Atlas `volumeInk` row for `k = 18`: paper, ink, a, b and y.
pub(crate) const STUDY_PAPER: u32 = 0xFFB5CF;
pub(crate) const STUDY_INK: u32 = 0x161426;
pub(crate) const STUDY_A: u32 = 0x16C9BA;
pub(crate) const STUDY_B: u32 = 0x7346DB;
pub(crate) const STUDY_Y: u32 = 0xFFE63B;

/// The Full-colour field's literal pastels: odd `F` teal, even `F` pink.
pub(crate) const FIELD_ODD: u32 = 0xA4E8EA;
pub(crate) const FIELD_EVEN: u32 = 0xFFB1C8;

/// The `volumeInk` blends for `k = 18`: paper 18%, ink 11%, soft 52%, a 14%,
/// b 22% and y 45%.
pub(crate) const PAPER_DYE_SHARE: f32 = 0.18;
pub(crate) const INK_DYE_SHARE: f32 = 0.11;
pub(crate) const SOFT_SHARE: f32 = 0.52;
pub(crate) const A_SHARE: f32 = 0.14;
pub(crate) const B_SHARE: f32 = 0.22;
pub(crate) const Y_SHARE: f32 = 0.45;

/// The drawing operations one expanded plate paints at most: the field, the
/// rail, 77 dots, the cropped disc, six lines, three label slabs, the zigzag,
/// the worst backing (`C = 2`'s three bars), the clipped rim (three bars) and
/// the nested squares' two fills. An explicit bounded proxy, not a frame time:
/// glyph rasterisation is the text system's cache and the native frame and GPU
/// cost stays owed on #1384.
#[cfg(test)]
pub(crate) const MAX_PRIMITIVES: usize = DOTS + 1 + 1 + 1 + STROKE_LINES + 3 + 1 + 3 + 3 + 2;

/// The form index `F` draws: zero outside the sheet's five forms.
pub(crate) fn clamped_form(form: u8) -> u8 {
    if form < 5 { form } else { 0 }
}

/// The cut index `C` draws: zero outside the sheet's four cuts.
pub(crate) fn clamped_cut(cut: u8) -> u8 {
    if cut < 4 { cut } else { 0 }
}

/// Which of `F`'s five motifs the session hash draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Form {
    /// `F` = 0: an accent disc with an ink ring.
    RingedCircle,
    /// `F` = 1: a six-point ink burst, its first point east.
    SixPointBurst,
    /// `F` = 2: two `.5`-radian squares, ink outer and yellow inner.
    NestedTiltedSquares,
    /// `F` = 3: an accent triangle with a 2-unit ink stroke.
    OutlinedTriangle,
    /// `F` = 4: a diagonal pair of accent discs with ink rings.
    PairedDots,
}

/// The form `F` selects.
pub(crate) fn form_of(form: u8) -> Form {
    match clamped_form(form) {
        1 => Form::SixPointBurst,
        2 => Form::NestedTiltedSquares,
        3 => Form::OutlinedTriangle,
        4 => Form::PairedDots,
        _ => Form::RingedCircle,
    }
}

/// Which of `C`'s four backings stands behind the motif.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Cut {
    /// `C` = 0: the plate's own ground, no backing shape.
    PlainGround,
    /// `C` = 1: a `2r × 2r` square in `B`.
    ContrastingSquare,
    /// `C` = 2: three lines in `F`.
    ThreeLines,
    /// `C` = 3: an ink disc of radius `1.2r`.
    DarkDisc,
}

/// The cut `C` selects.
pub(crate) fn cut_of(cut: u8) -> Cut {
    match clamped_cut(cut) {
        1 => Cut::ContrastingSquare,
        2 => Cut::ThreeLines,
        3 => Cut::DarkDisc,
        _ => Cut::PlainGround,
    }
}

/// The motif's radius at `density`: 22 expanded, 11 in the folded tab.
pub(crate) fn motif_radius(density: Density) -> f32 {
    match density {
        Density::Expanded => MOTIF_RADIUS,
        Density::Tab => TAB_MOTIF_RADIUS,
    }
}

/// The motif's centre at `density`: the expanded plate's (33, 39) or the mini
/// canvas's (14, 14).
pub(crate) fn motif_centre(density: Density) -> (f32, f32) {
    match density {
        Density::Expanded => (MOTIF_X, MOTIF_Y),
        Density::Tab => TAB_CENTRE,
    }
}

/// The `C = 1` square's half-extent at `density`: the motif's radius.
#[cfg(test)]
pub(crate) fn backing_half(density: Density) -> f32 {
    motif_radius(density)
}

/// The `C = 3` disc's radius at `density`: `1.2r`.
#[cfg(test)]
pub(crate) fn backing_disc_radius(density: Density) -> f32 {
    motif_radius(density) * DISC_RADIUS
}

/// The rim's width at `density`: 1 expanded, .5 in the tab.
pub(crate) fn rim_width(density: Density) -> f32 {
    match density {
        Density::Expanded => RIM,
        Density::Tab => TAB_RIM,
    }
}

/// The `index`-th dot of the left rail, row by row: seven columns on a
/// 9-unit pitch from (9, 6), odd rows inset 4.5.
pub(crate) fn dot(index: usize) -> (f32, f32) {
    let column = index % DOT_COLUMNS;
    let row = index / DOT_COLUMNS;
    let inset = if row.is_multiple_of(2) {
        0.
    } else {
        DOT_PITCH / 2.
    };
    (
        DOT_X + column as f32 * DOT_PITCH + inset,
        DOT_Y + row as f32 * DOT_PITCH,
    )
}

/// The six slanted lines: `(215 + 18i, 0)` to `(228 + 18i, 22)` for `i = 0..6`.
pub(crate) fn slanted_lines() -> [((f32, f32), (f32, f32)); STROKE_LINES] {
    let mut lines = [((0., 0.), (0., 0.)); STROKE_LINES];
    for (index, line) in lines.iter_mut().enumerate() {
        let x = LINE_X + index as f32 * LINE_STEP;
        *line = ((x, 0.), (x + LINE_SKEW, LINE_HEIGHT));
    }
    lines
}

/// A point at `radius` from `centre` in direction `angle`.
pub(crate) fn polar(centre: (f32, f32), radius: f32, angle: f32) -> (f32, f32) {
    (
        centre.0 + radius * angle.cos(),
        centre.1 + radius * angle.sin(),
    )
}

/// A circle about `centre` in the sheet's canvas, sampled [`CIRCLE_SAMPLES`]
/// times from angle zero.
pub(crate) fn circle(centre: (f32, f32), radius: f32) -> Vec<(f32, f32)> {
    (0..CIRCLE_SAMPLES)
        .map(|sample| {
            let turn = std::f32::consts::TAU * sample as f32 / CIRCLE_SAMPLES as f32;
            polar(centre, radius, turn)
        })
        .collect()
}

/// Four corners clockwise from the upper left, for a rectangle in the sheet's
/// canvas.
fn rect_corners(x: f32, y: f32, width: f32, height: f32) -> [(f32, f32); 4] {
    [
        (x, y),
        (x + width, y),
        (x + width, y + height),
        (x, y + height),
    ]
}

/// `centre`'s rectangle `width` by `height`, turned `angle` radians clockwise
/// about the centre, clockwise from the unrotated upper left.
pub(crate) fn rotated_rect(
    centre: (f32, f32),
    width: f32,
    height: f32,
    angle: f32,
) -> [(f32, f32); 4] {
    let (half_width, half_height) = (width / 2., height / 2.);
    let (sin, cos) = angle.sin_cos();
    let turn = |(x, y): (f32, f32)| (centre.0 + x * cos - y * sin, centre.1 + x * sin + y * cos);
    [
        turn((-half_width, -half_height)),
        turn((half_width, -half_height)),
        turn((half_width, half_height)),
        turn((-half_width, half_height)),
    ]
}

/// The point `(x, y)` of the label's frame `at(180, 50, −.035)` in the plate's
/// canvas.
pub(crate) fn label_point(x: f32, y: f32) -> (f32, f32) {
    let (sin, cos) = LABEL_TILT.sin_cos();
    (
        LABEL_CENTRE.0 + x * cos - y * sin,
        LABEL_CENTRE.1 + x * sin + y * cos,
    )
}

/// The three slabs of the tilted label — two ink slabs then the paper face —
/// each as four corners clockwise in the plate's canvas.
pub(crate) fn label_slabs() -> [[(f32, f32); 4]; 3] {
    LABEL_SLABS.map(|(x, y, width, height)| {
        let centre = label_point(x + width / 2., y + height / 2.);
        rotated_rect(centre, width, height, LABEL_TILT)
    })
}

/// The paper face's centre in the plate's canvas: the label frame's local
/// `(−2, 1)`.
pub(crate) fn label_face_centre() -> (f32, f32) {
    label_point(
        LABEL_SLABS[2].0 + LABEL_FACE_WIDTH / 2.,
        LABEL_SLABS[2].1 + LABEL_FACE_HEIGHT / 2.,
    )
}

/// Whether `point` — in the plate's canvas units — lies inside the label's
/// paper face.
#[cfg(test)]
pub(crate) fn inside_label_face(point: (f32, f32)) -> bool {
    let (sin, cos) = LABEL_TILT.sin_cos();
    let centre = label_face_centre();
    let (dx, dy) = (point.0 - centre.0, point.1 - centre.1);
    let along = dx * cos + dy * sin;
    let across = -dx * sin + dy * cos;
    along.abs() <= LABEL_FACE_WIDTH / 2. + 1e-3 && across.abs() <= LABEL_FACE_HEIGHT / 2. + 1e-3
}

/// The far end's zigzag: the Atlas's seven points.
pub(crate) fn zigzag() -> [(f32, f32); 7] {
    ZIGZAG
}

/// The cropped second-ink disc about (339, 79) at 54-unit radius.
pub(crate) fn cropped_disc() -> Vec<(f32, f32)> {
    circle(CROPPED_CENTRE, CROPPED_RADIUS)
}

/// The accent disc's ink ring width at `radius`: `.16r`.
pub(crate) fn ring_width(radius: f32) -> f32 {
    radius * RING_STROKE
}

/// The six-point burst about `centre`, its first point east, points at
/// `outer` (even vertices) and valleys at `inner` (odd vertices).
pub(crate) fn burst(centre: (f32, f32), outer: f32, inner: f32) -> Vec<(f32, f32)> {
    (0..12)
        .map(|vertex| {
            let radius = if vertex % 2 == 0 { outer } else { inner };
            let angle = vertex as f32 * std::f32::consts::PI / 6.;
            polar(centre, radius, angle)
        })
        .collect()
}

/// The six-point burst at `radius`: points at `radius`, valleys at `.52r`.
pub(crate) fn burst_points(centre: (f32, f32), radius: f32) -> Vec<(f32, f32)> {
    burst(centre, radius, radius * BURST_INNER)
}

/// The outer tilted square's half-side at `radius`: `.8r`.
pub(crate) fn square_outer(radius: f32) -> f32 {
    radius * SQUARE_OUTER
}

/// The inner tilted square's half-side at `radius`: `.53r`.
pub(crate) fn square_inner(radius: f32) -> f32 {
    radius * SQUARE_INNER
}

/// A square about `centre` with half-side `half`, turned `angle` radians.
pub(crate) fn square_points(centre: (f32, f32), half: f32, angle: f32) -> [(f32, f32); 4] {
    rotated_rect(centre, 2. * half, 2. * half, angle)
}

/// The triangle `poly([[x − r, y + r], [x + r, y + r], [x, y − r]], A, F, 2)`.
pub(crate) fn triangle(centre: (f32, f32), radius: f32) -> [(f32, f32); 3] {
    [
        (centre.0 - radius, centre.1 + radius),
        (centre.0 + radius, centre.1 + radius),
        (centre.0, centre.1 - radius),
    ]
}

/// The paired dots: at `(centre ± .4r, centre ± .4r)` diagonally, each of
/// radius `.57r`.
pub(crate) fn paired(centre: (f32, f32), radius: f32) -> [((f32, f32), f32); 2] {
    let offset = radius * PAIR_OFFSET;
    let dot = radius * PAIR_RADIUS;
    [
        ((centre.0 - offset, centre.1 - offset), dot),
        ((centre.0 + offset, centre.1 + offset), dot),
    ]
}

/// `C`'s contrasting square at `centre`: an axis-aligned square of `half`.
pub(crate) fn backing_square(centre: (f32, f32), half: f32) -> [(f32, f32); 4] {
    rotated_rect(centre, 2. * half, 2. * half, 0.)
}

/// `C`'s three lines at `centre`: `2 × half` long, `thickness` tall, at
/// `centre.1 ± pitch` and `centre.1`.
pub(crate) fn backing_lines(
    centre: (f32, f32),
    half: f32,
    pitch: f32,
    thickness: f32,
) -> [[(f32, f32); 4]; 3] {
    let mut lines = [[(0., 0.); 4]; 3];
    for (index, line) in lines.iter_mut().enumerate() {
        let y = centre.1 + (index as f32 - 1.) * pitch - thickness / 2.;
        *line = rect_corners(centre.0 - half, y, 2. * half, thickness);
    }
    lines
}

/// `C`'s ink disc at `centre`: a circle of `radius` (`1.2r`).
pub(crate) fn backing_disc(centre: (f32, f32), radius: f32) -> Vec<(f32, f32)> {
    circle(centre, radius)
}

/// The silhouette of `form`'s motif grown by `width` about the motif's centre:
/// one outline per shape the form consists of, painted in the paper rim
/// before the motif where the Atlas pair would merge.
pub(crate) fn rim_outline(
    form: u8,
    centre: (f32, f32),
    radius: f32,
    width: f32,
) -> Vec<Vec<(f32, f32)>> {
    match form_of(form) {
        Form::RingedCircle => vec![circle(centre, radius + width)],
        Form::SixPointBurst => vec![burst(centre, radius + width, radius * BURST_INNER + width)],
        Form::NestedTiltedSquares => {
            vec![square_points(centre, square_outer(radius) + width, SQUARE_TILT).to_vec()]
        }
        Form::OutlinedTriangle => vec![triangle(centre, radius + width).to_vec()],
        Form::PairedDots => paired(centre, radius)
            .iter()
            .map(|&(dot_centre, dot)| circle(dot_centre, dot + width))
            .collect(),
    }
}

/// When this process first drew a Confetti plate: one clock across every
/// window and every repaint.
fn epoch() -> Instant {
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    *EPOCH.get_or_init(crate::motion::now)
}

/// The motif's bounce offset `elapsed` seconds after the plate was first drawn:
/// [`BOUNCE`] times the sine of [`BOUNCE_RATE`] radians a second, reduced to
/// one turn in `f64` before the cast.
pub(crate) fn bounce_at(elapsed: f64) -> f32 {
    let angle = ((elapsed * BOUNCE_RATE) % std::f64::consts::TAU) as f32;
    angle.sin() * BOUNCE
}

/// The motif's bounce offset for `animates` at `elapsed` seconds: zero, the
/// midpoint y = 39, where the plate may not animate, and [`bounce_at`] where it
/// may.
pub(crate) fn bounce_elapsed(animates: bool, elapsed: f64) -> f32 {
    if animates { bounce_at(elapsed) } else { 0. }
}

/// The motif's bounce offset now: frozen at zero, the midpoint y = 39, where
/// the plate may not animate (ID-05, MT-02), and oscillating within ±[`BOUNCE`]
/// around it otherwise.
pub(crate) fn bounce(animates: bool) -> f32 {
    if !animates {
        return 0.;
    }
    let elapsed = crate::motion::now()
        .saturating_duration_since(epoch())
        .as_secs_f64();
    bounce_elapsed(animates, elapsed)
}

/// The scene's bounce offset for `density` and `animates`: zero in the folded
/// tab and where the plate may not animate, and the running [`bounce`] on the
/// expanded plate.
pub(crate) fn scene_bounce(density: Density, animates: bool) -> f32 {
    match density {
        Density::Expanded => bounce(animates),
        Density::Tab => 0.,
    }
}

/// The tint hue a wash means: the custom colour, or the theme's accent for
/// [`Tint::Theme`], as the palette reads it.
pub(crate) fn hue(tint: Tint, accent: u32) -> u32 {
    match tint {
        Tint::Custom(colour) => colour,
        Tint::Theme => accent,
    }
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

/// The raw Atlas paper `P` for `dye` in `mode`: `mix(mode_stop(#ffb5cf),
/// dye, .18)`. [`stock`] hands this to `Reading`, whose contrast pass may
/// lift it; the painted face is `reading.stock`.
pub(crate) fn paper(dye: u32, mode: ColorMode, hue: u32) -> u32 {
    palette::blend(mode_stop(STUDY_PAPER, mode, hue), dye, PAPER_DYE_SHARE)
}

/// The soft ink: the reading's dye mixed 52% toward white.
pub(crate) fn soft(reading: Reading) -> u32 {
    palette::blend(reading.mark, 0xffffff, SOFT_SHARE)
}

/// The Atlas ink `F`: `mix(mode_stop(#161426), dye, .11)`. It paints the
/// dots, the slanted lines, the label slabs, `C = 2`/`C = 3`'s backings and
/// the ink contours of every form.
pub(crate) fn ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    palette::blend(mode_stop(STUDY_INK, mode, hue), reading.mark, INK_DYE_SHARE)
}

/// The Atlas accent `A`: `mix(dark ? soft : dye, mode_stop(#16c9ba), .14)`,
/// which is `mix(dye, …)` on this light study (`dark = false`).
pub(crate) fn accent(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    palette::blend(reading.mark, mode_stop(STUDY_A, mode, hue), A_SHARE)
}

/// The Atlas companion `B`: `mix(soft, mode_stop(#7346db), .22)`, the `C = 1`
/// square and the cropped disc.
pub(crate) fn companion(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    palette::blend(soft(reading), mode_stop(STUDY_B, mode, hue), B_SHARE)
}

/// The Atlas yellow `Y`: `mix(contour, mode_stop(#ffe63b), .45)`, the rail,
/// the zigzag and the nested squares' inner face, held to the graphic floor
/// against the ink `F` whose dots and inner square stand on it (AX-02). The
/// floor is applied to the Atlas mix and only moves a colour that fails it,
/// which a tint ramp can leave near `F`.
pub(crate) fn third(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    let atlas = palette::blend(reading.contour, mode_stop(STUDY_Y, mode, hue), Y_SHARE);
    ink_on_chrome(
        atlas,
        [ink(reading, mode, hue); 3],
        palette::GRAPHIC_CONTRAST,
    )
}

/// The plate's field for `form`: the Full-colour literal (odd `F` teal, even
/// `F` pink) or the paper `P` in Mono and Tinted.
pub(crate) fn field(form: u8, paper: u32, mode: ColorMode) -> u32 {
    match mode {
        ColorMode::Full => {
            if clamped_form(form) % 2 == 1 {
                FIELD_ODD
            } else {
                FIELD_EVEN
            }
        }
        ColorMode::Monochrome | ColorMode::Tinted => paper,
    }
}

/// The ink the expanded project line takes on the label's paper face: the
/// reading's text held to [`TEXT_CONTRAST`](palette::TEXT_CONTRAST) over the
/// face's stock.
pub(crate) fn label_text(reading: Reading) -> u32 {
    ink_on_chrome(reading.text, [reading.stock; 3], palette::TEXT_CONTRAST)
}

/// The ink the expanded host line takes on the label's paper face: the
/// reading's muted text held to [`TEXT_CONTRAST`](palette::TEXT_CONTRAST) over
/// the face's stock.
pub(crate) fn label_muted(reading: Reading) -> u32 {
    ink_on_chrome(reading.muted, [reading.stock; 3], palette::TEXT_CONTRAST)
}

/// `C`'s backing ink: `B` for the square, `F` for the three lines and the ink
/// disc, and `None` for the plain ground.
pub(crate) fn backing_ink(cut: u8, reading: Reading, mode: ColorMode, hue: u32) -> Option<u32> {
    match cut_of(cut) {
        Cut::PlainGround => None,
        Cut::ContrastingSquare => Some(companion(reading, mode, hue)),
        Cut::ThreeLines | Cut::DarkDisc => Some(ink(reading, mode, hue)),
    }
}

/// Whether `form`'s outer ink would merge with `C`'s backing: only the burst
/// and the nested squares' outer square are wholly the ink `F`, so they keep a
/// rim when the backing is also `F` (`C = 2` and `C = 3`); the other forms
/// keep a contrasting accent fill inside their ink contour.
pub(crate) fn needs_rim(form: u8, cut: u8, reading: Reading, mode: ColorMode, hue: u32) -> bool {
    let Some(backing) = backing_ink(cut, reading, mode, hue) else {
        return false;
    };
    matches!(
        form_of(form),
        Form::SixPointBurst | Form::NestedTiltedSquares
    ) && ratio(ink(reading, mode, hue), backing) < palette::GRAPHIC_CONTRAST
}

/// The paper rim ink over `backing`: the reading's stock, moved only as far as
/// it has to clear [`GRAPHIC_CONTRAST`](palette::GRAPHIC_CONTRAST) against the
/// motif's ink and the backing it is clipped to.
pub(crate) fn rim_ink(reading: Reading, motif: u32, backing: u32) -> u32 {
    ink_on_chrome(
        reading.stock,
        [motif, backing, motif],
        palette::GRAPHIC_CONTRAST,
    )
}

/// The plate's paper stock for `wash` in `mode`: the Atlas `P`, both field and
/// label face, before `Reading`'s AX-02 contrast pass.
pub(crate) fn stock(wash: Wash, mode: ColorMode, hue: u32) -> Wash {
    let ground = paper(wash.mark, mode, hue);
    Wash {
        ground,
        stock: ground,
        ..wash
    }
}

/// The word column's height at `text_size`: the project line, the gap and the
/// host line, as the measure step grows the plate.
pub(crate) fn column_height(text_size: f32) -> f32 {
    PROJECT_SCALE * text_size + text_size + EXPANDED.gap
}

/// The vertical band the tilted label face leaves an axis-aligned column
/// [`TEXT_COLUMN_WIDTH`] wide, in the canvas's own units: the face's 70-unit
/// height less the tilt's rise across the column (`219 · sin|tilt|`), divided
/// by `cos|tilt|`, so the whole column stays inside the rotated face at any
/// y-scale.
pub(crate) fn label_band_canvas() -> f32 {
    let (sin, cos) = LABEL_TILT.abs().sin_cos();
    (LABEL_FACE_HEIGHT - TEXT_COLUMN_WIDTH * sin) / cos
}

/// The printed room of the label's paper face at `plate_height`: the tilted
/// band after the expanded frame's y-scale, less [`LABEL_V_PAD`] above and
/// below in plate pixels (AX-02).
pub(crate) fn label_band(plate_height: f32) -> f32 {
    label_band_canvas() * plate_height / CANVAS_HEIGHT - 2. * LABEL_V_PAD
}

/// The expanded plate's height for a word column `column_height` tall: the
/// standard 105 unless the scaled paper face cannot hold the column with
/// [`LABEL_V_PAD`] to spare (AX-02).
pub(crate) fn expanded_height(column_height: f32) -> f32 {
    let needed = (column_height + 2. * LABEL_V_PAD) * CANVAS_HEIGHT / label_band_canvas();
    PLATE_HEIGHT.max(needed)
}

/// The drawing operations one plate paints for `form` and `cut` at `density`,
/// never more than [`MAX_PRIMITIVES`]: the expanded base (field, rail, dots,
/// cropped disc, lines, slabs, zigzag), `C`'s backing, the rim where it applies
/// and the form's fills and strokes. A bounded proxy, never a timing.
#[cfg(test)]
pub(crate) fn primitive_count(form: u8, cut: u8, density: Density) -> usize {
    let backing = match cut_of(cut) {
        Cut::PlainGround => 0,
        Cut::ContrastingSquare | Cut::DarkDisc => 1,
        Cut::ThreeLines => 3,
    };
    let rim = if matches!(
        form_of(form),
        Form::SixPointBurst | Form::NestedTiltedSquares
    ) && matches!(cut_of(cut), Cut::ThreeLines | Cut::DarkDisc)
    {
        match cut_of(cut) {
            Cut::ThreeLines => 3,
            _ => 1,
        }
    } else {
        0
    };
    let form_ops = match form_of(form) {
        Form::RingedCircle | Form::NestedTiltedSquares | Form::OutlinedTriangle => 2,
        Form::SixPointBurst => 1,
        Form::PairedDots => 4,
    };
    let base = DOTS + 1 + 1 + 1 + STROKE_LINES + 3 + 1;
    match density {
        Density::Expanded => base + backing + rim + form_ops,
        Density::Tab => backing + rim + form_ops,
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
    /// The expanded plate's frame: the 366 × 105 canvas stretched over the
    /// plate, one unit across per pixel on the fixed width and the grown height
    /// scaling the art with it (AX-02).
    pub(crate) fn expanded(area: Rect) -> Self {
        Self {
            x: area.left,
            y: area.top,
            ux: area.width() / CANVAS_WIDTH,
            uy: area.height() / CANVAS_HEIGHT,
        }
    }

    /// The folded tab's frame: the 28 × 28 mini canvas in the tab's 26 px art
    /// box, one canvas unit per `mark / 28` logical pixels.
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
/// border.
pub(crate) fn art_box(rect: Rect) -> Rect {
    Rect::new(
        rect.left + BORDER,
        rect.top + BORDER,
        rect.width() - 2. * BORDER,
        rect.height() - 2. * BORDER,
    )
}

/// The art box in the folded tab: the 26 px art box at the tab's 8 px leading
/// inset, on the physical left in every locale.
pub(crate) fn tab_box(rect: Rect, metrics: Metrics) -> Rect {
    Rect::new(
        rect.left + metrics.inset,
        rect.top + (rect.height() - metrics.mark) / 2.,
        metrics.mark,
        metrics.mark,
    )
}

/// The expanded plate's height at `text_size`: the standard 105 unless the
/// scaled paper face cannot hold the word column and the tilt's rise with
/// [`LABEL_V_PAD`] to spare (AX-02).
pub(crate) fn plate_height(text_size: f32) -> f32 {
    expanded_height(column_height(text_size))
}
