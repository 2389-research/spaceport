// ABOUTME: Afterimage's art (Atlas volumeArt ix = 4): the 379 × 108 op-art plate, its warped checker field, pill nameplate and folded checker.
// ABOUTME: Data and plain geometry: the Atlas warp, tile table, loop bounds, checker cells and the folded checker.

//! Treatment 20, Afterimage: a 379 × 108 px plate with a 48 px left and a 5 px
//! right corner radius (Atlas `.folio.t19 { border-radius: 48px 5px 5px 48px }`),
//! drawn in the Atlas `volumeArt()` canvas (`volume[4]`, `k = 19`, `ix = 4`, so
//! the canvas is 379 × 108 at one unit per logical pixel).
//!
//! The expanded plate follows the Atlas `ix === 4` branch verbatim:
//!
//! - the checker field tiles `s × s` cells with `s = [32, 23, 17, 12, 9][F]`
//!   and fills `(i + j)` even cells only, in `F` (the ink). Its grid runs from
//!   `i, j = −2` while `i < 2 + 379 / s` and `j < 2 + 108 / s` (the Atlas loop
//!   bounds, exclusive at the upper end). Every corner goes through
//!   `warp(x, y, t)`: `x + sin(y · .055 + t) · [10, 2, 24, 5][C] + (y − 54) ·
//!   [0, −.4, 0, .55][C]` and `y + (F odd ? −1 : 1) · (8 · sin(x · .063 + t + F)
//!   + 6 · cos(x · .023 + y · .033))`;
//! - the opaque paper pill `bevel(14, 12, 240, 84, P)` (a radius-42 rounded
//!   rectangle) sits over the checks;
//! - the host is centred at `(132, 54)` in 40 px type with a 188 px maximum
//!   width, and the project and ordinal line `name / num2` is centred at
//!   `(132, 78)` in 14 px type with a 190 px maximum width, both in the ink.
//!
//! The folded tab draws the Atlas mini canvas in its 28 × 28 box: the checker
//! of `F + 2` cells per side, turned about `(14, 14)` by `C · .39` radians and
//! clipped to the 28 × 28 box. `D` is not read: this treatment draws from `F`,
//! `C` and the clock alone.
//!
//! Inks follow the Atlas `volumeInk` for `k = 19`: the row is `#fcfaf4 #141418
//! #fc4a21 #3422e8 #fbed38` (paper, ink, a, b, y) with `dark = false`, so the
//! plate is a light study in both themes. In Full colour the paper is
//! `mix(#fcfaf4, dye, .18)` and the ink `mix(#141418, dye, .11)`; the row's a,
//! b and y exist in the Atlas palette but this branch paints neither. `k = 19`
//! is not in the Atlas theme-nudge list `[15, 16, 20, 24, 30]`, so no nudge is
//! applied. Mono and Tinted follow the shared palette ramp: the paper is the
//! mapped dye mixed 86% toward white, and the fixed ink stop is mapped by
//! [`mode_stop`] before it is mixed so a monochrome plate carries no hue.
//!
//! AX-02 and the app's model add four things the Atlas canvas does not have:
//! the host and the project/ordinal line are the shared display list's
//! [`Role::Host`](super::display::Role::Host), `display.project` and
//! [`Role::Ordinal`](super::display::Role::Ordinal) parts, fitted by the shared
//! measure step (the host is elided to [`HOST_MAX_WIDTH`], the project to
//! [`LINE_MAX_WIDTH`] less the separator and ordinal); the words take the
//! reading's text inks over the opaque pill so both hold `TEXT_CONTRAST`, and
//! the host keeps the muted role ink; a plate whose lines outgrow the 108 px
//! sheet grows vertically with [`V_PAD`] and the pill grows with it; and the
//! printed ordinal is the display's `#n` rather than the Atlas `num2`, as every
//! treatment prints the model's wording. The expanded plate prints only the host
//! and the `project / ordinal` line the Atlas branch draws; `Role::Code` stays in
//! the display list for the accessible wording and the folded tab's line. The
//! folded tab keeps the shared 148 × 32 tab geometry and its 28 px art box,
//! with the Atlas `.folio.mini:is(.t21,.t19,.30)` 26 px pill corners and 5 px
//! leading inset (the trailing inset shares it: our tab has one inset).
//!
//! Motion: the field's phase advances `0.52` rad/s (`t = 0.52 · elapsed`,
//! reduced in `f64`), frozen at phase 0 where the plate may not animate
//! (ID-05, MT-02) and on the folded tab; the pill and words never move. The
//! painter is `afterimage/paint.rs`.

use std::sync::OnceLock;
use std::time::Instant;

use spaceport_settings::{ColorMode, Tint};

use super::display::Metrics;
use super::measure::Rect;
use super::palette::{self, Reading, Wash};

mod paint;

pub(crate) use paint::body;

/// The treatment ID Afterimage draws (PRD §45).
pub(crate) const TREATMENT: u8 = 20;

/// The size the project line is shaped at, against the body's `text_size`: the
/// Atlas draws the lower `name / num2` line at 14 px, the body's own baseline.
pub(crate) const PROJECT_SCALE: f32 = 1.;

/// The Atlas host's 40 px against the 14 px baseline, [`HOST_SCALE`] times the
/// body.
pub(crate) const HOST_SIZE: f32 = 40.;
pub(crate) const LINE_SIZE: f32 = 14.;
pub(crate) const HOST_SCALE: f32 = HOST_SIZE / LINE_SIZE;

/// The plate the sheet draws on (Atlas `volumeArt` canvas `volume[4]`).
pub(crate) const PLATE_WIDTH: f32 = 379.;
pub(crate) const PLATE_HEIGHT: f32 = 108.;

/// The sheet's canvas is the plate's own pixels: 379 × 108, one unit per
/// logical pixel.
pub(crate) const CANVAS_WIDTH: f32 = PLATE_WIDTH;
pub(crate) const CANVAS_HEIGHT: f32 = PLATE_HEIGHT;

/// The plate's expanded corner radii: 48 px on the two left corners and 5 px
/// on the two right ones (Atlas `.folio.t19 { border-radius: 48px 5px 5px 48px }`).
pub(crate) const CORNER_LEFT: f32 = 48.;
pub(crate) const CORNER_RIGHT: f32 = 5.;

/// The shear's origin down the plate: `(y − 54) · shear`.
pub(crate) const SHEAR_ORIGIN: f32 = 54.;

/// The opaque paper pill over the checker field: `bevel(14, 12, 240, 84, P)`,
/// a radius-42 rounded rectangle.
pub(crate) const NAMEPLATE_LEFT: f32 = 14.;
pub(crate) const NAMEPLATE_TOP: f32 = 12.;
pub(crate) const NAMEPLATE_WIDTH: f32 = 240.;
pub(crate) const NAMEPLATE_HEIGHT: f32 = 84.;
pub(crate) const NAMEPLATE_RADIUS: f32 = 42.;

/// Where the two centred lines stand on the sheet: both centred at x = 132,
/// the host baseline at y = 54 and the project/ordinal baseline at y = 78
/// (Atlas `center(host, 132, 54, 40, ..., 188)` and `center(name + ' / ' +
/// num2, 132, 78, 14, ..., 190)`).
pub(crate) const TEXT_CENTRE_X: f32 = 132.;
pub(crate) const HOST_BASELINE: f32 = 54.;
pub(crate) const LINE_BASELINE: f32 = 78.;

/// The Atlas maximum widths of the two lines.
pub(crate) const HOST_MAX_WIDTH: f32 = 188.;
pub(crate) const LINE_MAX_WIDTH: f32 = 190.;

/// The separator between the project and the ordinal on the lower line
/// (`name + ' / ' + num2`).
pub(crate) const SEPARATOR: &str = " / ";

/// The room the lower line's 190 px maximum takes from the plate's edges: its
/// left at x = 132 − 95 = 37 and its right at x = 132 + 95 = 227, leaving
/// 152 px on the trailing edge.
pub(crate) const TEXT_LEAD: f32 = TEXT_CENTRE_X - LINE_MAX_WIDTH / 2.;
pub(crate) const TEXT_TRAIL: f32 = PLATE_WIDTH - TEXT_CENTRE_X - LINE_MAX_WIDTH / 2.;

/// The padding the expanded plate keeps above and below its two lines when it
/// grows, so a plate grown for larger text never clips them (AX-02).
pub(crate) const V_PAD: f32 = 12.;

/// The plate's 1 px border, which insets the art canvas.
pub(crate) const BORDER: f32 = 1.;

/// The gap between the host line and the project/ordinal line: the Atlas
/// baselines are 24 px apart (54 to 78) and the lower line box is [`LINE_SIZE`]
/// tall at the sheet's size, leaving 10 px between the two line boxes.
pub(crate) const BASELINE_SPAN: f32 = LINE_BASELINE - HOST_BASELINE;
pub(crate) const LINE_GAP: f32 = BASELINE_SPAN - LINE_SIZE;

/// Afterimage's expanded plate: 379 × 108, a 48 px left and 5 px right corner
/// radius, the projected 190 px text column's lead and trail, and no mark
/// beside the text, because the warped checker field is the plate's own canvas.
/// The width is fixed, so the narrowest and widest plates are one.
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

/// Afterimage's folded tab: 32 px tall, the Atlas `.folio.mini` `t19` pill
/// (`border-radius: 26px`, clamped to a full pill by the 32 px height) with
/// the Atlas `padding-left: 5px` as its leading inset, and the sheet's 28 × 28
/// checker box leading the host, project, ordinal and code. Our tab has one
/// inset for both ends, so the trailing inset is 5 too (AX-02).
pub(crate) const TAB: Metrics = Metrics {
    corners_bottom_right: 26.,
    corners_left: 26.,
    corners_right: 26.,
    gap: 7.,
    height: 32.,
    inset: 5.,
    mark: 28.,
    mark_gap: 7.,
    narrowest: 112.,
    width: 148.,
    widest: 240.,
};

/// The folded tab's 28 × 28 checker box, clipped to the box itself.
pub(crate) const TAB_BOX: f32 = 28.;

/// `F`'s five tile sizes (`s = [32, 23, 17, 12, 9][id]`).
pub(crate) const TILE_SIZES: [f32; 5] = [32., 23., 17., 12., 9.];

/// `C`'s horizontal sine amplitudes (`[10, 2, 24, 5][cut]`).
pub(crate) const SINE_AMPLITUDES: [f32; 4] = [10., 2., 24., 5.];

/// `C`'s shears about y = 54 (`[0, −.4, 0, .55][cut]`).
pub(crate) const SHEARS: [f32; 4] = [0., -0.4, 0., 0.55];

/// How many cells the checker loop starts before the plate and reaches past it:
/// `for (i = −2; i < 2 + W / s; i++)`, and the same for `j` and `H`.
pub(crate) const EXTENDED_CELLS: i32 = 2;

/// The Atlas warp's angular frequencies and amplitudes: `sin(y · .055 + t)`,
/// `sin(x · .063 + t + F)` at 8 and `cos(x · .023 + y · .033)` at 6.
pub(crate) const HORIZONTAL_FREQUENCY: f32 = 0.055;
pub(crate) const VERTICAL_FREQUENCY: f32 = 0.063;
pub(crate) const VERTICAL_COS_X_FREQUENCY: f32 = 0.023;
pub(crate) const VERTICAL_COS_Y_FREQUENCY: f32 = 0.033;
pub(crate) const VERTICAL_SINE_AMPLITUDE: f32 = 8.;
pub(crate) const VERTICAL_COS_AMPLITUDE: f32 = 6.;

/// How fast the checker field's phase advances: `field(.52 · t)`, so 0.52
/// rad/s (PRD §45).
pub(crate) const PHASE_RATE: f64 = 0.52;

/// The folded tab's checker: `F + 2` cells per side, rotated about `(14, 14)`
/// by `C · .39` radians.
pub(crate) const TAB_CELLS: u8 = 2;
pub(crate) const TAB_ROTATION: f32 = 0.39;

/// How many points one rounded corner is sampled into, as Cassette's plate is.
pub(crate) const CORNER_STEPS: usize = 12;

/// The Atlas `volumeInk` stock and ink for `k = 19`: the row is `#fcfaf4
/// #141418 #fc4a21 #3422e8 #fbed38`, and this light study mixes the paper 18%
/// and the ink 11% toward the session's dye in Full colour. Mono and Tinted
/// map the dye's pale ramp 86% toward white, as Cassette's stock does.
pub(crate) const PAPER: u32 = 0xFCFAF4;
pub(crate) const STUDY_INK: u32 = 0x141418;
pub(crate) const PAPER_DYE_SHARE: f32 = 0.18;
pub(crate) const INK_DYE_SHARE: f32 = 0.11;
pub(crate) const MODE_STOCK_SHARE: f32 = 0.86;

/// One checker cell of the expanded field: its grid indices, whether it is a
/// dark check, and its four warped corners in the sheet's canvas.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Check {
    /// The grid column, from the extended range.
    pub(crate) col: i32,
    /// The grid row, from the extended range.
    pub(crate) row: i32,
    /// Whether the cell is a dark check (the other cells show paper).
    pub(crate) dark: bool,
    /// The cell's four warped corners, clockwise from the upper left.
    pub(crate) corners: [(f32, f32); 4],
}

/// One dark check of the folded tab, already rotated and clipped to the
/// 28 × 28 box, in the art box's own units.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TabCheck {
    /// The grid column.
    pub(crate) col: i32,
    /// The grid row.
    pub(crate) row: i32,
    /// The clipped polygon's corners, clockwise.
    pub(crate) corners: Vec<(f32, f32)>,
}

/// The form index `F` draws: zero outside the sheet's five forms.
pub(crate) fn clamped_form(form: u8) -> u8 {
    if form < 5 { form } else { 0 }
}

/// The cut index `C` draws: zero outside the sheet's four cuts.
pub(crate) fn clamped_cut(cut: u8) -> u8 {
    if cut < 4 { cut } else { 0 }
}

/// The tile size `F` draws (`[32, 23, 17, 12, 9]`).
pub(crate) fn tile_size(form: u8) -> f32 {
    TILE_SIZES[usize::from(clamped_form(form))]
}

/// The horizontal sine amplitude `C` draws (`[10, 2, 24, 5]`).
pub(crate) fn sine_amplitude(cut: u8) -> f32 {
    SINE_AMPLITUDES[usize::from(clamped_cut(cut))]
}

/// The shear `C` draws about y = 54 (`[0, −.4, 0, .55]`).
pub(crate) fn shear(cut: u8) -> f32 {
    SHEARS[usize::from(clamped_cut(cut))]
}

/// The sign the vertical displacement takes: reversed for odd `F`
/// (`(id % 2 ? -1 : 1)`).
pub(crate) fn vertical_sign(form: u8) -> f32 {
    if clamped_form(form) % 2 == 1 { -1. } else { 1. }
}

/// The host's shape size at `text_size`: the Atlas draws the host at 40 px
/// against the 14 px baseline, [`HOST_SCALE`] times the body.
pub(crate) fn host_size(text_size: f32) -> f32 {
    text_size * HOST_SCALE
}

/// Where the warp sends the unwarped grid point `(x, y)` at `phase` (the
/// Atlas `t`): the horizontal sine and shear about y = 54, and the vertical
/// sine and cosine with the `F` parity sign and `F` phase offset.
pub(crate) fn warp(x: f32, y: f32, form: u8, cut: u8, phase: f32) -> (f32, f32) {
    let horizontal = sine_amplitude(cut) * (y * HORIZONTAL_FREQUENCY + phase).sin()
        + (y - SHEAR_ORIGIN) * shear(cut);
    let vertical = vertical_sign(form)
        * (VERTICAL_SINE_AMPLITUDE
            * (x * VERTICAL_FREQUENCY + phase + f32::from(clamped_form(form))).sin()
            + VERTICAL_COS_AMPLITUDE
                * (x * VERTICAL_COS_X_FREQUENCY + y * VERTICAL_COS_Y_FREQUENCY).cos());
    (x + horizontal, y + vertical)
}

/// The grid indices the checker spans for `form`: the Atlas loop `i = −2`
/// while `i < 2 + W / s` and `j = −2` while `j < 2 + H / s`, returned as the
/// half-open ranges `(min_i, max_i, min_j, max_j)`.
pub(crate) fn grid_range(form: u8) -> (i32, i32, i32, i32) {
    let tile = tile_size(form);
    let min = -EXTENDED_CELLS;
    let max_i = (EXTENDED_CELLS as f32 + PLATE_WIDTH / tile).ceil() as i32;
    let max_j = (EXTENDED_CELLS as f32 + PLATE_HEIGHT / tile).ceil() as i32;
    (min, max_i, min, max_j)
}

/// Every checker cell of the expanded grid, in grid order, its four corners
/// sent through [`warp`] at `phase`. A cell is dark when its column and row
/// sum even, which is the Atlas's `(i + j) % 2 === 0`.
pub(crate) fn checks(form: u8, cut: u8, phase: f32) -> Vec<Check> {
    let (min_i, max_i, min_j, max_j) = grid_range(form);
    let tile = tile_size(form);
    let mut cells =
        Vec::with_capacity(((max_i - min_i).max(0) * (max_j - min_j).max(0)).max(0) as usize);
    for col in min_i..max_i {
        for row in min_j..max_j {
            let x0 = col as f32 * tile;
            let x1 = x0 + tile;
            let y0 = row as f32 * tile;
            let y1 = y0 + tile;
            let corners = [
                warp(x0, y0, form, cut, phase),
                warp(x1, y0, form, cut, phase),
                warp(x1, y1, form, cut, phase),
                warp(x0, y1, form, cut, phase),
            ];
            cells.push(Check {
                col,
                row,
                dark: (col + row).rem_euclid(2) == 0,
                corners,
            });
        }
    }
    cells
}

/// The pill's rectangle in `rect`'s pixels: 240 px wide at x = 14 and 84 px
/// tall at y = 12 on the standard plate, growing vertically with a plate grown
/// for larger text so the words never leave the opaque paper (AX-02).
pub(crate) fn nameplate_box(rect: Rect) -> Rect {
    let height = NAMEPLATE_HEIGHT.max(rect.height() - 2. * NAMEPLATE_TOP);
    Rect::new(
        rect.left + NAMEPLATE_LEFT,
        rect.top + NAMEPLATE_TOP,
        NAMEPLATE_WIDTH,
        height,
    )
}

/// The pill's four corners in the standard sheet's canvas: `bevel(14, 12, 240,
/// 84, P)`.
#[cfg(test)]
pub(crate) fn nameplate() -> [(f32, f32); 4] {
    [
        (NAMEPLATE_LEFT, NAMEPLATE_TOP),
        (NAMEPLATE_LEFT + NAMEPLATE_WIDTH, NAMEPLATE_TOP),
        (
            NAMEPLATE_LEFT + NAMEPLATE_WIDTH,
            NAMEPLATE_TOP + NAMEPLATE_HEIGHT,
        ),
        (NAMEPLATE_LEFT, NAMEPLATE_TOP + NAMEPLATE_HEIGHT),
    ]
}

/// The folded tab's cell count per side: `F + 2`.
pub(crate) fn tab_cells(form: u8) -> usize {
    usize::from(TAB_CELLS + clamped_form(form))
}

/// The folded tab's cell size in the 28 × 28 box.
pub(crate) fn tab_cell_size(form: u8) -> f32 {
    TAB_BOX / tab_cells(form) as f32
}

/// The angle `C` rotates the folded checker by: `0.39 · C` radians.
pub(crate) fn tab_rotation(cut: u8) -> f32 {
    TAB_ROTATION * f32::from(clamped_cut(cut))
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

/// The folded tab's dark checks: `F + 2` cells per side, rotated about
/// `(14, 14)` by `0.39 · C` radians and clipped to the 28 × 28 box.
pub(crate) fn tab_checks(form: u8, cut: u8) -> Vec<TabCheck> {
    let cells = tab_cells(form);
    let cell = tab_cell_size(form);
    let angle = tab_rotation(cut);
    let centre = (TAB_BOX / 2., TAB_BOX / 2.);
    let mut checks = Vec::new();
    for col in 0..cells {
        for row in 0..cells {
            if (col + row) % 2 != 0 {
                continue;
            }
            let x0 = col as f32 * cell;
            let y0 = row as f32 * cell;
            let corners = [
                (x0, y0),
                (x0 + cell, y0),
                (x0 + cell, y0 + cell),
                (x0, y0 + cell),
            ]
            .map(|point| rotate(point, centre, angle));
            let clipped = clip_rect(&corners, 0., 0., TAB_BOX, TAB_BOX);
            if clipped.len() >= 3 {
                checks.push(TabCheck {
                    col: col as i32,
                    row: row as i32,
                    corners: clipped,
                });
            }
        }
    }
    checks
}

/// The rounded rectangle inside `left..right` × `top..bottom` with `left_radius`
/// and `right_radius` corners, sampled [`CORNER_STEPS`] times per corner,
/// clockwise from the upper left.
pub(crate) fn rounded_box(
    left: f32,
    top: f32,
    right: f32,
    bottom: f32,
    left_radius: f32,
    right_radius: f32,
) -> Vec<(f32, f32)> {
    let left_radius = left_radius.max(0.);
    let right_radius = right_radius.max(0.);
    let mut points = Vec::with_capacity(4 * (CORNER_STEPS + 1));
    let quarter = std::f32::consts::FRAC_PI_2;
    let half = std::f32::consts::PI;
    for (cx, cy, radius, from, to) in [
        (
            left + left_radius,
            top + left_radius,
            left_radius,
            half,
            half + quarter,
        ),
        (
            right - right_radius,
            top + right_radius,
            right_radius,
            -quarter,
            0.,
        ),
        (
            right - right_radius,
            bottom - right_radius,
            right_radius,
            0.,
            quarter,
        ),
        (
            left + left_radius,
            bottom - left_radius,
            left_radius,
            quarter,
            half,
        ),
    ] {
        for step in 0..=CORNER_STEPS {
            let angle = from + (to - from) * step as f32 / CORNER_STEPS as f32;
            points.push((cx + radius * angle.cos(), cy + radius * angle.sin()));
        }
    }
    points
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

/// The part of the convex `subject` polygon inside the convex clockwise `clip`
/// polygon (Sutherland–Hodgman).
pub(crate) fn clip_convex(subject: &[(f32, f32)], clip: &[(f32, f32)]) -> Vec<(f32, f32)> {
    let mut output: Vec<(f32, f32)> = subject.to_vec();
    for index in 0..clip.len() {
        if output.is_empty() {
            break;
        }
        let a = clip[index];
        let b = clip[(index + 1) % clip.len()];
        // Clockwise in screen coordinates (y down): the interior lies where
        // this cross product is positive.
        let inside = |p: (f32, f32)| (b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0) >= -1e-4;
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

/// The part of `subject` inside the axis-aligned box `left..right` ×
/// `top..bottom`.
fn clip_rect(
    subject: &[(f32, f32)],
    left: f32,
    top: f32,
    right: f32,
    bottom: f32,
) -> Vec<(f32, f32)> {
    let box_ = [(left, top), (right, top), (right, bottom), (left, bottom)];
    clip_convex(subject, &box_)
}

/// The canvas's rounded plate shape: the 379 × 108 plate inside its 1 px
/// border, its 48 px left and 5 px right corners reduced by the border, clockwise.
pub(crate) fn plate_clip() -> Vec<(f32, f32)> {
    rounded_box(
        BORDER,
        BORDER,
        PLATE_WIDTH - BORDER,
        PLATE_HEIGHT - BORDER,
        (EXPANDED.corners_left - BORDER).max(0.),
        (EXPANDED.corners_right - BORDER).max(0.),
    )
}

/// The smallest `left`, `top`, `right`, `bottom` of `points`.
pub(crate) fn bounds(points: &[(f32, f32)]) -> Option<(f32, f32, f32, f32)> {
    let first = points.first()?;
    let mut found = (first.0, first.1, first.0, first.1);
    for &(x, y) in points {
        found.0 = found.0.min(x);
        found.1 = found.1.min(y);
        found.2 = found.2.max(x);
        found.3 = found.3.max(y);
    }
    Some(found)
}

/// Whether `points`' bounding box shares any area with `left..right` ×
/// `top..bottom`.
fn touches(points: &[(f32, f32)], left: f32, top: f32, right: f32, bottom: f32) -> bool {
    bounds(points).is_some_and(|(min_x, min_y, max_x, max_y)| {
        min_x < right && left < max_x && min_y < bottom && top < max_y
    })
}

/// The dark checks the expanded plate paints at `phase`: the Atlas `(i + j)`
/// even cells clipped to the rounded plate shape, in the sheet's canvas units.
pub(crate) fn plate_checks(form: u8, cut: u8, phase: f32) -> Vec<Vec<(f32, f32)>> {
    let shape = plate_clip();
    let mut painted = Vec::new();
    for check in checks(form, cut, phase) {
        if !check.dark {
            continue;
        }
        if !touches(&check.corners, 0., 0., PLATE_WIDTH, PLATE_HEIGHT) {
            continue;
        }
        let clipped = clip_convex(&check.corners, &shape);
        if clipped.len() >= 3 {
            painted.push(clipped);
        }
    }
    painted
}

/// When this process first drew an Afterimage plate: one clock across every
/// window and every repaint.
fn epoch() -> Instant {
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    *EPOCH.get_or_init(crate::motion::now)
}

/// The checker field's phase `elapsed` seconds after the plate was first
/// drawn: `0.52 · elapsed`, reduced in `f64` before the cast so a window open
/// for weeks keeps its place.
pub(crate) fn phase_at(elapsed: f64) -> f32 {
    ((elapsed * PHASE_RATE) % std::f64::consts::TAU) as f32
}

/// The checker field's phase now: frozen at zero, the rest frame, where the
/// plate may not animate (ID-05, MT-02), and advancing 0.52 rad/s otherwise.
pub(crate) fn phase(animates: bool) -> f32 {
    if !animates {
        return 0.;
    }
    let elapsed = crate::motion::now()
        .saturating_duration_since(epoch())
        .as_secs_f64();
    phase_at(elapsed)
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
/// the neutral value in Monochrome and `hue`'s ramp in Tinted (PRD VS-06), so
/// the Atlas ink stop leaves no hue in a monochrome plate.
pub(crate) fn mode_stop(colour: u32, mode: ColorMode, hue: u32) -> u32 {
    match mode {
        ColorMode::Full => colour,
        ColorMode::Monochrome => palette::neutral(colour),
        ColorMode::Tinted => palette::tinted(colour, hue),
    }
}

/// The dark check ink: the Atlas `ink = mix(#141418, dye, .11)` over the
/// reading's contrasted dye, with the fixed ink stop mapped into the colour
/// mode first so Mono stays neutral and Tinted stays one hue.
pub(crate) fn check_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    palette::blend(mode_stop(STUDY_INK, mode, hue), reading.mark, INK_DYE_SHARE)
}

/// The plate's paper stock for a session's wash, before AX-02's contrast pass:
/// `mix(#fcfaf4, dye, .18)` in Full colour and the mapped dye mixed 86% to
/// white in Mono and Tinted. The pill is the same paper.
pub(crate) fn stock(wash: Wash, mode: ColorMode) -> Wash {
    let ground = match mode {
        ColorMode::Full => palette::blend(PAPER, wash.mark, PAPER_DYE_SHARE),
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

/// The bounded number of drawing operations one plate paints: every dark check
/// the Atlas loop can put in the grid (376 at F = 4, the 47 × 16 even cells of
/// `i = −2..44`, `j = −2..13`) plus the opaque pill on the expanded plate. An
/// explicit bounded proxy, not a frame time: the native frame and GPU cost
/// stays owed on #1384.
#[cfg(test)]
pub(crate) const MAX_PRIMITIVES: usize = 377;

/// How many drawing operations one plate paints at the rest frame, a bounded
/// proxy (at most [`MAX_PRIMITIVES`]), never a timing.
#[cfg(test)]
pub(crate) fn primitive_count(form: u8, cut: u8, density: super::display::Density) -> usize {
    match density {
        super::display::Density::Expanded => plate_checks(form, cut, 0.).len() + 1,
        super::display::Density::Tab => tab_checks(form, cut).len(),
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
    /// The expanded plate's frame: the 379 × 108 canvas over the plate's art
    /// box. A plate grown for larger text stretches the canvas with it (AX-02).
    pub(crate) fn expanded(area: Rect) -> Self {
        Self {
            x: area.left,
            y: area.top,
            ux: area.width() / CANVAS_WIDTH,
            uy: area.height() / CANVAS_HEIGHT,
        }
    }

    /// The folded tab's frame: the 28 × 28 mini canvas in the tab's 28 px art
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
/// border.
pub(crate) fn art_box(rect: Rect) -> Rect {
    Rect::new(
        rect.left + BORDER,
        rect.top + BORDER,
        rect.width() - 2. * BORDER,
        rect.height() - 2. * BORDER,
    )
}

/// The art box in the folded tab: the 28 px checker box at the tab's leading
/// inset, on the physical left in every locale.
pub(crate) fn tab_box(rect: Rect, metrics: Metrics) -> Rect {
    Rect::new(
        rect.left + metrics.inset,
        rect.top + (rect.height() - metrics.mark) / 2.,
        metrics.mark,
        metrics.mark,
    )
}
