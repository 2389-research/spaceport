// ABOUTME: Confetti's art (PRD §44): the 366 × 105 Memphis plate, its dot rail, paper label, zigzag and cropped disc.
// ABOUTME: Data and plain geometry: constants, the five motifs, the four backings, the rim, the bounce and the folded tab.

//! Treatment 19, Confetti (PRD §44): a 366 × 105 px Memphis Milano plate with
//! square corners, a 70-unit left rail filled with dots, a slightly tilted
//! paper label over the decorative field, a bob of `F`'s motif on `C`'s backing
//! at (102, 39), and the far end reserved for a zigzag and a cropped second-ink
//! disc.
//!
//! The PRD's illustrated figure and the Spaceport-Session-Atlas prototype are
//! not available in this checkout, so the geometry here is read from §44's
//! text: the plate and rail sizes, the five `F` forms (a ringed circle, a
//! six-point burst, nested tilted squares, an outlined triangle or paired
//! dots), the four `C` cuts (plain ground, a contrasting square, three lines or
//! a dark disc), the folded tab's 11-unit motif, and the 7-unit bounce about
//! y = 39. Every other constant — the label's tilt, the dot pitch, the motif
//! centre, the zigzag's pitch, the cropped disc's radius and the bounce rate —
//! is this module's own design choice, recorded here so the drawing stays
//! discoverable without the figure.
//!
//! The plate sits on a light paper field in both themes: Full colour lays 18%
//! of the session dye into the `#f5f0e2` paper (`VS-05`'s family 16–35 rule:
//! "Mix 18% A into light stock"), and Mono and Tinted derive the field and the
//! paper label from the mapped dye so the tonal order — field, then the paler
//! label — survives whichever colourway is on. The label is `#fefcf6` with 4%
//! of the dye in Full colour and a hairline of the session dye around it, so it
//! reads as a paper label on the field in every mode. `F`'s motif is drawn in
//! the session dye on the field (or on `C`'s backing), its counters are the
//! paper stock, and `C`'s square, lines and cropped disc take the second ink
//! held to [`GRAPHIC_CONTRAST`](palette::GRAPHIC_CONTRAST) over the field; the
//! dark disc takes the deep ink `mix(dye, black, .68)`. The expanded words stand
//! on the paper label rather than the field, so the project line and the host
//! line take [`label_text`] and [`label_muted`], each held to
//! [`TEXT_CONTRAST`](palette::TEXT_CONTRAST) over the label's stock: MT-02's
//! opaque step keeps the label while dropping the session's wash, and the
//! reading's own text and muted inks are checked against the plate's ground
//! alone. The label's height follows the word column ([`label_half_height`]) so
//! both lines stay inside it at 200% text, capped so the tilted corners stay
//! inside the plate.
//!
//! The fold and the rim: `F`'s motif is inverted against `C`'s backing — the
//! dark dye of fixture 20's burst merges with the deep dark disc — so when the
//! motif ink and the backing ink sit under the graphic floor, a rim in the
//! reading's stock is drawn around the motif's own silhouette before the motif
//! is painted. That is what keeps the burst and dark-disc pair's outer contour
//! (PRD §44: "Review the burst and dark-disc pair for loss of its outer
//! contour"). The rim is clipped to the backing's own shape ([`clip_to_rect`]):
//! a solid square or dark disc covers the whole silhouette, while `C` 2's three
//! thin bars take it only across the bars, so the stock rim never paints over
//! the field. The folded tab draws the same `C` backing and the motif at radius
//! 11 on the same field, leaving out the dot field, the zigzag and the cropped
//! disc (PRD §44: "Draw the motif at radius 11 on the same backing. Leave out
//! the field of dots"); the rim follows the same rule at the tab's own size.
//!
//! Motion: the motif bounces by [`BOUNCE`] units about y = [`MOTIF_Y`] (39) at
//! [`BOUNCE_RATE`] radians a second, and stands at the midpoint y = 39 when a
//! plate may not animate (ID-05, MT-02), at phase zero and in the folded tab
//! (PRD §44: "Bounce the motif by 7 units about y=39. Freeze at the midpoint").
//! `C`'s backing does not bounce, so the disc and the square stay put under the
//! moving motif, and the painter reads [`scene_bounce`] for the plate's density
//! and cadence.
//!
//! `D` is not read: the sheet draws this treatment from `F`, `C` and the clock
//! alone, as its neighbours do. Nothing here reads a clock, a title or a
//! palette to decide a form: the pure functions are pinned by `tests/confetti.rs`
//! without a window. The painter is `confetti/paint.rs`.

use std::sync::OnceLock;
use std::time::Instant;

use spaceport_settings::ColorMode;
use spaceport_settings::contrast::{ink_on_chrome, ratio};

use super::display::{Density, Metrics};
use super::measure::{Rect, body_height};
use super::palette::{self, Reading, Wash};

mod paint;

pub(crate) use paint::body;

/// The treatment ID Confetti draws (PRD §44).
pub(crate) const TREATMENT: u8 = 19;

/// The size the project line is shaped at, against the body's `text_size`:
/// 1.7 times the body, so the fitted room and the painted words agree. The
/// PRD's figure is unavailable, so this is the study's own proportion.
pub(crate) const PROJECT_SCALE: f32 = 1.7;

/// The room the text column takes from the plate's leading edge: the 70-unit
/// rail, the 52-unit motif backing and the 6-unit gaps leave 134, and the
/// paper label pads the text 8 units further in.
pub(crate) const TEXT_LEAD: f32 = RAIL_WIDTH + 72.;

/// The room the expanded plate keeps clear at its trailing edge: the far end's
/// 68 units (the zigzag and the cropped disc) and the paper label's 8-unit pad.
pub(crate) const TEXT_TRAIL: f32 = 76.;

/// The padding the expanded plate keeps above and below its two lines when it
/// grows, so a plate grown for larger text never clips them (AX-02).
pub(crate) const V_PAD: f32 = 12.;

/// The plate's 1 px border, which insets the art canvas.
pub(crate) const BORDER: f32 = 1.;

/// Confetti's expanded plate: 366 × 105, square corners like the wave's study
/// plate, a 6 px line gap and no mark beside the text, because the dots, the
/// motif, the label and the far end are the plate's own canvas (PRD §44). The
/// width is fixed, so the narrowest and widest plates are one.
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

/// Confetti's folded tab: 32 px tall, square corners like the plate, with the
/// 26 px motif box leading the initials, host, ordinal and code (PRD §44:
/// "Draw the motif at radius 11 on the same backing").
pub(crate) const TAB: Metrics = Metrics {
    corners_bottom_right: 0.,
    corners_left: 0.,
    corners_right: 0.,
    gap: 7.,
    height: 32.,
    inset: 8.,
    mark: 26.,
    mark_gap: 7.,
    narrowest: 112.,
    width: 148.,
    widest: 240.,
};

/// The plate the art canvas draws in: the plate's own size, so one canvas unit
/// is one logical pixel on the fixed-width plate and the stretched height of a
/// grown plate scales the art with it.
pub(crate) const PLATE_WIDTH: f32 = 366.;
pub(crate) const PLATE_HEIGHT: f32 = 105.;
pub(crate) const CANVAS_WIDTH: f32 = PLATE_WIDTH;
pub(crate) const CANVAS_HEIGHT: f32 = PLATE_HEIGHT;

/// The folded tab's 26 × 26 art box: the motif's mini canvas drawn at one unit
/// per logical pixel, matching the neighbours' 26 px boxes.
pub(crate) const TAB_BOX: f32 = 26.;

/// The 70-unit left rail (PRD §44: "Fill the 70-unit left rail with dots").
pub(crate) const RAIL_WIDTH: f32 = 70.;

/// The dot field: five columns and seven rows on a 14-unit pitch, starting at
/// (7, 8), with 3.5-unit dots, so the 70-unit rail is filled and every dot sits
/// inside the plate's border.
pub(crate) const DOT_COLUMNS: usize = 5;
pub(crate) const DOT_ROWS: usize = 7;
pub(crate) const DOTS: usize = DOT_COLUMNS * DOT_ROWS;
pub(crate) const DOT_RADIUS: f32 = 3.5;
pub(crate) const DOT_X: f32 = 7.;
pub(crate) const DOT_Y: f32 = 8.;
pub(crate) const DOT_PITCH_X: f32 = 14.;
pub(crate) const DOT_PITCH_Y: f32 = 14.;

/// The motif's centre across the plate and its rest line: (102, 39). The 39 is
/// PRD §44's bounce axis ("about y=39"); 102 puts the motif and its 26-unit
/// backing in the 6-unit gap between the 70-unit rail and the paper label.
pub(crate) const MOTIF_X: f32 = RAIL_WIDTH + 32.;
pub(crate) const MOTIF_Y: f32 = 39.;

/// The bounce: 7 units about y = 39 at 1.4 radians a second (PRD §44 gives the
/// distance, not the rate), standing at the midpoint y = 39 when a plate may
/// not animate or is folded.
pub(crate) const BOUNCE: f32 = 7.;
pub(crate) const BOUNCE_RATE: f64 = 1.4;

/// The motif's radius: 15 on the expanded plate and 11 in the folded tab (PRD
/// §44: "Draw the motif at radius 11").
pub(crate) const MOTIF_RADIUS: f32 = 15.;
pub(crate) const TAB_MOTIF_RADIUS: f32 = 11.;

/// The `C` backing's half-extent about (102, 39): a 26-unit disc radius or a
/// 52 × 52 square, which holds the 15-unit motif and its bounce and rim inside
/// it on the expanded plate, and a 13-unit disc radius or 26 × 26 square in the
/// tab.
pub(crate) const BACKING: f32 = 26.;
pub(crate) const TAB_BACKING: f32 = 13.;

/// `C` 2's three lines: 52 units across the expanded backing at y = 39 − 14,
/// 39 and 39 + 14, 3 units thick, or 26 units across the tab on an 8-unit pitch
/// and 2 units thick.
pub(crate) const LINE_PITCH: f32 = 14.;
pub(crate) const LINE_THICKNESS: f32 = 3.;
pub(crate) const TAB_LINE_PITCH: f32 = 8.;
pub(crate) const TAB_LINE_THICKNESS: f32 = 2.;

/// The slightly tilted paper label over the decorative field: the text column's
/// bounds plus an 8-unit pad on each side, x = 134..298, tilted −0.035 radians
/// (about two degrees) about its centre across the plate, with a 1.5-unit
/// hairline of the session dye around it. Its height follows the word column
/// ([`label_half_height`]): [`LABEL_V_PAD`] pixels of padding above and below
/// the two lines, capped so the tilted label stays [`LABEL_EDGE`] pixels inside
/// the plate's 105-unit canvas.
pub(crate) const LABEL_LEFT: f32 = 134.;
pub(crate) const LABEL_RIGHT: f32 = 298.;
pub(crate) const LABEL_V_PAD: f32 = 10.86;
pub(crate) const LABEL_EDGE: f32 = 1.;
pub(crate) const LABEL_TILT: f32 = -0.035;
pub(crate) const LABEL_STROKE: f32 = 1.5;

/// The far end's zigzag: seven points from x = 304 on a 9-unit pitch, alternating
/// y = 18 and y = 27, stroked 3 units wide in the session dye.
pub(crate) const ZIGZAG_X: f32 = 304.;
pub(crate) const ZIGZAG_STEP: f32 = 9.;
pub(crate) const ZIGZAG: usize = 7;
pub(crate) const ZIGZAG_TOP: f32 = 18.;
pub(crate) const ZIGZAG_BOTTOM: f32 = 27.;
pub(crate) const ZIGZAG_WIDTH: f32 = 3.;

/// The far end's cropped second-ink disc: a 24-unit radius disc centred on the
/// plate's right edge at (366, 68), cropped by the art box at the right edge and
/// clear of the label and the zigzag.
pub(crate) const CROPPED_CENTRE: (f32, f32) = (366., 68.);
pub(crate) const CROPPED_RADIUS: f32 = 24.;

/// How many points a disc is sampled into, as Ex Libris, Cassette and Rose
/// Window sample theirs.
pub(crate) const CIRCLE_SAMPLES: usize = 64;

/// The five `F` forms' proportions of the motif's radius: the ringed circle's
/// counter and inner dot, the burst's inner vertices and centre counter, the
/// nested squares' outer half-diagonal, counter and inner half-sides, the
/// outlined triangle's counter, and the paired dots' radius and offset.
pub(crate) const RING_COUNTER: f32 = 0.625;
pub(crate) const RING_INNER: f32 = 0.28;
pub(crate) const BURST_INNER: f32 = 0.44;
pub(crate) const BURST_COUNTER: f32 = 0.22;
pub(crate) const SQUARE_HALF: f32 = std::f32::consts::FRAC_1_SQRT_2;
pub(crate) const SQUARE_COUNTER: f32 = 0.47;
pub(crate) const SQUARE_INNER: f32 = 0.28;
pub(crate) const SQUARE_TILT: f32 = 0.3;
pub(crate) const TRIANGLE_COUNTER: f32 = 0.66;
pub(crate) const PAIR_RADIUS: f32 = 0.5;
pub(crate) const PAIR_OFFSET: f32 = 0.5;

/// The rim drawn about the motif when its ink and `C`'s backing ink merge: 2
/// units on the expanded plate (the 15-unit motif plus the 7-unit bounce plus
/// the rim stays inside the 26-unit backing) and 1 unit in the 26 px tab.
pub(crate) const RIM: f32 = 2.;
pub(crate) const TAB_RIM: f32 = 1.;

/// The light paper stocks: `#f5f0e2` for the decorative field and `#fefcf6` for
/// the paper label.
pub(crate) const PAPER: u32 = 0xF5F0E2;
pub(crate) const LABEL_PAPER: u32 = 0xFEFCF6;
/// How far the session dye mixes into the field and the label in Full colour:
/// VS-05's 18% into light stock for the field, and 4% into the label so the
/// two papers stay distinct.
pub(crate) const PAPER_DYE_SHARE: f32 = 0.18;
pub(crate) const LABEL_DYE_SHARE: f32 = 0.04;
/// How far the mapped dye mixes toward white for the field and the label in
/// Mono and Tinted, keeping the label paler than the field in both.
pub(crate) const MODE_FIELD_SHARE: f32 = 0.78;
pub(crate) const MODE_LABEL_SHARE: f32 = 0.97;
/// How far the deep ink mixes the dye toward black, the Atlas `deep`.
pub(crate) const DEEP_SHARE: f32 = 0.68;

/// The drawing operations one expanded plate paints at most: the 35 dots, `C`'s
/// backing (at most three lines), a possible rim (clipped to at most three bars
/// for the paired dots' two outlines, six fills), the motif (at most three
/// fills with the rim), the zigzag, the cropped disc and the paper label's fill
/// and hairline. An explicit bounded proxy, not a frame time: glyph
/// rasterisation is the text system's cache and the native frame and GPU cost
/// stays owed on #1384.
#[cfg(test)]
pub(crate) const MAX_PRIMITIVES: usize = DOTS + 3 + 3 * 2 + 2 + 1 + 1 + 2;

/// The form index `F` draws: zero outside the sheet's five forms.
pub(crate) fn clamped_form(form: u8) -> u8 {
    if form < 5 { form } else { 0 }
}

/// The cut index `C` draws: zero outside the sheet's four cuts.
pub(crate) fn clamped_cut(cut: u8) -> u8 {
    if cut < 4 { cut } else { 0 }
}

/// Which of `F`'s five motifs the session hash draws (PRD §44: "F chooses a
/// ringed circle, six-point burst, nested tilted squares, outlined triangle or
/// paired dots").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Form {
    /// `F` = 0: a dyed disc with a stock counter ring and a dyed centre dot.
    RingedCircle,
    /// `F` = 1: a six-point star with a stock centre counter.
    SixPointBurst,
    /// `F` = 2: two squares tilted in opposite directions inside a stock
    /// counter square.
    NestedTiltedSquares,
    /// `F` = 3: an upward triangle drawn as a dyed outline around a stock
    /// interior.
    OutlinedTriangle,
    /// `F` = 4: two dyed dots side by side.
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

/// Which of `C`'s four backings stands behind the motif (PRD §44: "C selects
/// plain ground, contrasting square, three lines or a dark disc").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Cut {
    /// `C` = 0: the plate's own field, no backing shape.
    PlainGround,
    /// `C` = 1: a contrasting square in the second ink.
    ContrastingSquare,
    /// `C` = 2: three lines in the second ink.
    ThreeLines,
    /// `C` = 3: a dark disc in the deep ink.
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

/// The motif's radius at `density`: 15 on the expanded plate and 11 in the
/// folded tab.
pub(crate) fn motif_radius(density: Density) -> f32 {
    match density {
        Density::Expanded => MOTIF_RADIUS,
        Density::Tab => TAB_MOTIF_RADIUS,
    }
}

/// The motif's centre at `density`: the expanded plate's (102, 39) or the tab's
/// 26-unit box centre (13, 13).
pub(crate) fn motif_centre(density: Density) -> (f32, f32) {
    match density {
        Density::Expanded => (MOTIF_X, MOTIF_Y),
        Density::Tab => (TAB_BOX / 2., TAB_BOX / 2.),
    }
}

/// The `C` backing's half-extent at `density`: 26 expanded, 13 in the tab.
pub(crate) fn backing_half(density: Density) -> f32 {
    match density {
        Density::Expanded => BACKING,
        Density::Tab => TAB_BACKING,
    }
}

/// The rim's width at `density`: 2 expanded, 1 in the tab.
pub(crate) fn rim_width(density: Density) -> f32 {
    match density {
        Density::Expanded => RIM,
        Density::Tab => TAB_RIM,
    }
}

/// The `index`-th dot of the left rail, row by row: five columns on a 14-unit
/// pitch from (7, 8).
pub(crate) fn dot(index: usize) -> (f32, f32) {
    let column = index % DOT_COLUMNS;
    let row = index / DOT_COLUMNS;
    (
        DOT_X + column as f32 * DOT_PITCH_X,
        DOT_Y + row as f32 * DOT_PITCH_Y,
    )
}

/// A point at `radius` from `centre` in direction `angle`.
pub(crate) fn polar(centre: (f32, f32), radius: f32, angle: f32) -> (f32, f32) {
    (
        centre.0 + radius * angle.cos(),
        centre.1 + radius * angle.sin(),
    )
}

/// A circle about `centre` in the sheet's canvas, sampled [`CIRCLE_SAMPLES`]
/// times from angle zero (as Ex Libris, Cassette and Rose Window sample).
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

/// The word column's height at `text_size`: the project line, the line gap and
/// the host line, as the measure step grows the plate.
pub(crate) fn column_height(text_size: f32) -> f32 {
    body_height(PROJECT_SCALE * text_size) + body_height(text_size) + EXPANDED.gap
}

/// The paper label's half-height in the plate's canvas units for a
/// `plate_height`-pixel plate whose word column is `column_height` pixels tall:
/// the column's half-height plus [`LABEL_V_PAD`] pixels of padding, capped so
/// the tilted label's corners stay [`LABEL_EDGE`] pixels inside the plate.
pub(crate) fn label_half_height(plate_height: f32, column_height: f32) -> f32 {
    let uy = plate_height / CANVAS_HEIGHT;
    let wanted = (column_height / 2. + LABEL_V_PAD) / uy;
    let tilt_rise = (LABEL_RIGHT - LABEL_LEFT) / 2. * LABEL_TILT.abs().sin();
    let cap = CANVAS_HEIGHT / 2. - tilt_rise - LABEL_EDGE / uy;
    wanted.min(cap)
}

/// The slightly tilted paper label's four corners in the plate's canvas: the
/// word column's bounds padded [`LABEL_V_PAD`] above and below, turned
/// [`LABEL_TILT`] about the plate's vertical centre.
pub(crate) fn label_quad(plate_height: f32, column_height: f32) -> [(f32, f32); 4] {
    let half = label_half_height(plate_height, column_height);
    rotated_rect(
        ((LABEL_LEFT + LABEL_RIGHT) / 2., CANVAS_HEIGHT / 2.),
        LABEL_RIGHT - LABEL_LEFT,
        2. * half,
        LABEL_TILT,
    )
}

/// Whether `point` — in the plate's canvas units — lies inside the paper label
/// drawn for `plate_height` and `column_height`.
#[cfg(test)]
pub(crate) fn inside_label(point: (f32, f32), plate_height: f32, column_height: f32) -> bool {
    let (sin, cos) = LABEL_TILT.sin_cos();
    let dx = point.0 - (LABEL_LEFT + LABEL_RIGHT) / 2.;
    let dy = point.1 - CANVAS_HEIGHT / 2.;
    let along = dx * cos + dy * sin;
    let across = -dx * sin + dy * cos;
    let half_width = (LABEL_RIGHT - LABEL_LEFT) / 2.;
    let half_height = label_half_height(plate_height, column_height);
    along.abs() <= half_width + 1e-4 && across.abs() <= half_height + 1e-4
}

/// The far end's zigzag: seven points from x = 304 on a 9-unit pitch,
/// alternating y = 18 and y = 27.
pub(crate) fn zigzag() -> Vec<(f32, f32)> {
    (0..ZIGZAG)
        .map(|index| {
            let y = if index % 2 == 0 {
                ZIGZAG_TOP
            } else {
                ZIGZAG_BOTTOM
            };
            (ZIGZAG_X + index as f32 * ZIGZAG_STEP, y)
        })
        .collect()
}

/// The cropped second-ink disc about (366, 68) at 24-unit radius: half of it
/// reaches past the plate's right edge and the art box crops it.
pub(crate) fn cropped_disc() -> Vec<(f32, f32)> {
    circle(CROPPED_CENTRE, CROPPED_RADIUS)
}

/// The ringed circle's three radii: the outer disc, its stock counter ring and
/// its dyed centre dot.
pub(crate) fn ringed(radius: f32) -> (f32, f32, f32) {
    (radius, radius * RING_COUNTER, radius * RING_INNER)
}

/// A star of twelve alternating vertices about `centre` from angle −π/2: six
/// points on `outer` and six valleys on `inner`, the first point up.
pub(crate) fn burst(centre: (f32, f32), outer: f32, inner: f32) -> Vec<(f32, f32)> {
    let step = std::f32::consts::TAU / 12.;
    (0..12)
        .map(|vertex| {
            let radius = if vertex % 2 == 0 { outer } else { inner };
            polar(
                centre,
                radius,
                -std::f32::consts::FRAC_PI_2 + vertex as f32 * step,
            )
        })
        .collect()
}

/// The six-point burst at `radius`: its points on `radius` and its valleys on
/// `radius` × [`BURST_INNER`].
pub(crate) fn burst_points(centre: (f32, f32), radius: f32) -> Vec<(f32, f32)> {
    burst(centre, radius, radius * BURST_INNER)
}

/// The burst's stock centre counter radius.
pub(crate) fn burst_counter(radius: f32) -> f32 {
    radius * BURST_COUNTER
}

/// A square's half-side whose corners stand on `radius`: `radius / √2`, so the
/// nested squares' extent matches the other forms' radius.
pub(crate) fn square_half(radius: f32) -> f32 {
    radius * SQUARE_HALF
}

/// The outer tilted square's half-side at `radius`.
pub(crate) fn square_outer(radius: f32) -> f32 {
    square_half(radius)
}

/// The stock counter square's half-side at `radius`.
pub(crate) fn square_counter(radius: f32) -> f32 {
    radius * SQUARE_COUNTER
}

/// The inner tilted square's half-side at `radius`.
pub(crate) fn square_inner(radius: f32) -> f32 {
    radius * SQUARE_INNER
}

/// A square about `centre` with half-side `half`, turned `angle` radians.
pub(crate) fn square_points(centre: (f32, f32), half: f32, angle: f32) -> [(f32, f32); 4] {
    rotated_rect(centre, 2. * half, 2. * half, angle)
}

/// An upward triangle inscribed in a circle of `radius` about `centre`:
/// vertices at −π/2, −π/2 + 2π/3 and −π/2 + 4π/3.
pub(crate) fn triangle(centre: (f32, f32), radius: f32) -> Vec<(f32, f32)> {
    let step = std::f32::consts::TAU / 3.;
    (0..3)
        .map(|vertex| {
            polar(
                centre,
                radius,
                -std::f32::consts::FRAC_PI_2 + vertex as f32 * step,
            )
        })
        .collect()
}

/// The outlined triangle's stock interior circumradius.
pub(crate) fn triangle_counter(radius: f32) -> f32 {
    radius * TRIANGLE_COUNTER
}

/// The paired dots' two centres and radius: at `centre` ± `radius` ×
/// [`PAIR_OFFSET`] across, each dot of `radius` × [`PAIR_RADIUS`].
pub(crate) fn paired(centre: (f32, f32), radius: f32) -> [((f32, f32), f32); 2] {
    let offset = radius * PAIR_OFFSET;
    let dot = radius * PAIR_RADIUS;
    [
        ((centre.0 - offset, centre.1), dot),
        ((centre.0 + offset, centre.1), dot),
    ]
}

/// `C`'s contrasting square at `centre`: an axis-aligned square of `half` about
/// the centre.
pub(crate) fn backing_square(centre: (f32, f32), half: f32) -> [(f32, f32); 4] {
    rotated_rect(centre, 2. * half, 2. * half, 0.)
}

/// `C`'s three lines at `centre`: three horizontal bars `2 × half` long and
/// `thickness` tall, at `centre.1` − `pitch`, `centre.1` and `centre.1` +
/// `pitch`.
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

/// `C`'s dark disc at `centre`: a circle of `half` about the centre.
pub(crate) fn backing_disc(centre: (f32, f32), half: f32) -> Vec<(f32, f32)> {
    circle(centre, half)
}

/// `points` cut to the axis-aligned rectangle `rect` (four corners clockwise
/// from the upper left): Sutherland–Hodgman against the rectangle's four edges,
/// so `C` 2's rim is painted only across its three line bars and never over the
/// field. A polygon that misses the rectangle answers empty.
pub(crate) fn clip_to_rect(points: &[(f32, f32)], rect: &[(f32, f32); 4]) -> Vec<(f32, f32)> {
    let (left, top) = (rect[0].0, rect[0].1);
    let (right, bottom) = (rect[2].0, rect[2].1);
    let clipped = clip_half_plane(points, true, left, true);
    let clipped = clip_half_plane(&clipped, true, right, false);
    let clipped = clip_half_plane(&clipped, false, top, true);
    clip_half_plane(&clipped, false, bottom, false)
}

/// `points` kept on the `keep_greater` side of the vertical (`x_axis`) or
/// horizontal line at `bound`, with the edge crossings interpolated.
fn clip_half_plane(
    points: &[(f32, f32)],
    x_axis: bool,
    bound: f32,
    keep_greater: bool,
) -> Vec<(f32, f32)> {
    if points.is_empty() {
        return Vec::new();
    }
    let coord = |p: (f32, f32)| if x_axis { p.0 } else { p.1 };
    let inside = |p: (f32, f32)| {
        let value = coord(p);
        if keep_greater {
            value >= bound
        } else {
            value <= bound
        }
    };
    let mut out = Vec::with_capacity(points.len() + 2);
    for index in 0..points.len() {
        let p = points[index];
        let q = points[(index + 1) % points.len()];
        let (p_in, q_in) = (inside(p), inside(q));
        if p_in {
            out.push(p);
        }
        if p_in != q_in {
            let (p_value, q_value) = (coord(p), coord(q));
            let t = if (q_value - p_value).abs() < f32::EPSILON {
                0.
            } else {
                (bound - p_value) / (q_value - p_value)
            };
            out.push((p.0 + (q.0 - p.0) * t, p.1 + (q.1 - p.1) * t));
        }
    }
    out
}

/// The silhouette of `form`'s motif grown by `width` about the motif's centre,
/// painted in the rim ink before the motif when the motif and backing merge:
/// one outline per shape the form consists of (two for the paired dots).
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
        Form::OutlinedTriangle => vec![triangle(centre, radius + 2. * width)],
        Form::PairedDots => paired(centre, radius)
            .iter()
            .map(|&(dot_centre, dot)| circle(dot_centre, dot + width))
            .collect(),
    }
}

/// When this process first drew a Confetti plate: one clock across every window
/// and every repaint.
fn epoch() -> Instant {
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    *EPOCH.get_or_init(crate::motion::now)
}

/// The motif's bounce offset `elapsed` seconds after the plate was first drawn:
/// [`BOUNCE`] times the sine of [`BOUNCE_RATE`] radians a second, reduced to
/// one turn in `f64` before the cast so a window open for weeks keeps the
/// bounce bounded (PRD §44).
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

/// The motif's bounce offset now: frozen at zero, the midpoint y = 39, where the
/// plate may not animate (ID-05, MT-02), and oscillating within ±[`BOUNCE`]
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

/// The scene's bounce offset for `density` and `animates`, read by the painter:
/// zero in the folded tab and where the plate may not animate, and the running
/// [`bounce`] on the expanded plate.
pub(crate) fn scene_bounce(density: Density, animates: bool) -> f32 {
    match density {
        Density::Expanded => bounce(animates),
        Density::Tab => 0.,
    }
}

/// The ink the expanded project line and the prominent parts take on the paper
/// label: the reading's text held to
/// [`TEXT_CONTRAST`](palette::TEXT_CONTRAST) over the label's stock, since the
/// expanded words stand on the label rather than the field the reading's own
/// contrast pass checks.
pub(crate) fn label_text(reading: Reading) -> u32 {
    ink_on_chrome(reading.text, [reading.stock; 3], palette::TEXT_CONTRAST)
}

/// The ink the expanded host and code take on the paper label: the reading's
/// muted text held to [`TEXT_CONTRAST`](palette::TEXT_CONTRAST) over the
/// label's stock.
pub(crate) fn label_muted(reading: Reading) -> u32 {
    ink_on_chrome(reading.muted, [reading.stock; 3], palette::TEXT_CONTRAST)
}

/// The dark ink `C` 3's disc takes: the reading's dye mixed 68% toward black,
/// the Atlas `deep`.
pub(crate) fn deep(reading: Reading) -> u32 {
    palette::blend(reading.mark, 0x000000, DEEP_SHARE)
}

/// The second ink `C`'s square and lines and the far end's cropped disc take,
/// held to [`GRAPHIC_CONTRAST`](palette::GRAPHIC_CONTRAST) over the decorative
/// field: the shared reading holds `contour` over the paper label's stock, not
/// over the ground these shapes stand on.
pub(crate) fn second(reading: Reading) -> u32 {
    ink_on_chrome(
        reading.contour,
        [reading.ground; 3],
        palette::GRAPHIC_CONTRAST,
    )
}

/// `C`'s backing ink on `reading`, or `None` for the plain ground.
pub(crate) fn backing_ink(cut: u8, reading: Reading) -> Option<u32> {
    match cut_of(cut) {
        Cut::PlainGround => None,
        Cut::ContrastingSquare | Cut::ThreeLines => Some(second(reading)),
        Cut::DarkDisc => Some(deep(reading)),
    }
}

/// Whether the motif's dye and `C`'s backing ink merge under the graphic floor,
/// so the motif needs a rim to keep its outer contour (PRD §44: "Keep a
/// contrasting rim when the motif and backing would merge").
pub(crate) fn merges(cut: u8, reading: Reading) -> bool {
    match backing_ink(cut, reading) {
        Some(backing) => ratio(reading.mark, backing) < palette::GRAPHIC_CONTRAST,
        None => false,
    }
}

/// The rim ink over `backing`: the reading's stock, moved only as far as it has
/// to clear [`GRAPHIC_CONTRAST`](palette::GRAPHIC_CONTRAST) against both the
/// motif's dye and `backing`. The painter clips the rim to the backing's own
/// shape, so for `C` 2 it is painted only across the three bars and never over
/// the field.
pub(crate) fn rim_ink(reading: Reading, backing: u32) -> u32 {
    ink_on_chrome(
        reading.stock,
        [reading.mark, backing, reading.mark],
        palette::GRAPHIC_CONTRAST,
    )
}

/// The plate's stock for a session's wash: the light `#f5f0e2` field with 18%
/// of the dye and the `#fefcf6` label with 4% in Full colour, or the mapped dye
/// mixed 78% and 97% to white in Mono and Tinted, so the label stays paler
/// than the field in every colourway. The stock field is the paper label; the
/// counters take it too.
pub(crate) fn stock(wash: Wash, mode: ColorMode) -> Wash {
    let (ground, stock) = match mode {
        ColorMode::Full => (
            palette::blend(PAPER, wash.mark, PAPER_DYE_SHARE),
            palette::blend(LABEL_PAPER, wash.mark, LABEL_DYE_SHARE),
        ),
        ColorMode::Monochrome | ColorMode::Tinted => (
            palette::blend(wash.mark, 0xffffff, MODE_FIELD_SHARE),
            palette::blend(wash.mark, 0xffffff, MODE_LABEL_SHARE),
        ),
    };
    Wash {
        ground,
        stock,
        ..wash
    }
}

/// How many drawing operations one plate paints for `form` and `cut` at
/// `density`, never more than [`MAX_PRIMITIVES`]: the dots, `C`'s backing, a
/// possible rim, the motif, the far end and the label on the expanded plate, or
/// `C`'s backing, the rim and the motif in the folded tab. A bounded proxy,
/// never a timing.
#[cfg(test)]
pub(crate) fn primitive_count(form: u8, cut: u8, density: Density) -> usize {
    let form_ops = match form_of(form) {
        Form::RingedCircle | Form::NestedTiltedSquares => 3,
        Form::SixPointBurst | Form::OutlinedTriangle | Form::PairedDots => 2,
    };
    let cut_ops = match cut_of(cut) {
        Cut::PlainGround => 0,
        Cut::ContrastingSquare | Cut::DarkDisc => 1,
        Cut::ThreeLines => 3,
    };
    let outlines = match form_of(form) {
        Form::PairedDots => 2,
        _ => 1,
    };
    let rim = match cut_of(cut) {
        Cut::PlainGround => 0,
        Cut::ContrastingSquare | Cut::DarkDisc => outlines,
        Cut::ThreeLines => 3 * outlines,
    };
    match density {
        Density::Expanded => DOTS + cut_ops + rim + form_ops + 1 + 1 + 2,
        Density::Tab => cut_ops + rim + form_ops,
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

    /// The folded tab's frame: the 26 × 26 mini canvas in the tab's 26 px art
    /// box, one unit per logical pixel.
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
/// border (PRD §44).
pub(crate) fn art_box(rect: Rect) -> Rect {
    Rect::new(
        rect.left + BORDER,
        rect.top + BORDER,
        rect.width() - 2. * BORDER,
        rect.height() - 2. * BORDER,
    )
}

/// The art box in the folded tab: the 26 px motif box at the tab's leading
/// inset, on the physical left in every locale (PRD §44).
pub(crate) fn tab_box(rect: Rect, metrics: Metrics) -> Rect {
    Rect::new(
        rect.left + metrics.inset,
        rect.top + (rect.height() - metrics.mark) / 2.,
        metrics.mark,
        metrics.mark,
    )
}
