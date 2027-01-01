// ABOUTME: Afterimage's art (PRD §45): the 379 × 108 op-art plate, its warped checker field, nameplate and folded checker.
// ABOUTME: Data and plain geometry: constants, the tile and warp tables, checker cells and the folded checker.

//! Treatment 20, Afterimage (PRD §45): a 379 × 108 px plate with 10 px
//! corners, a warped checker field over the whole plate, a 240 × 84 opaque
//! rounded nameplate centred at (69.5, 12), the host and a smaller project and
//! ordinal centred on the plate, and a folded tab whose 28 × 28 art box holds a
//! square checker of `2 + F` cells per side rotated about its centre.
//!
//! The checker field is a tiling of `tile × tile` cells warped by a separable
//! displacement in the sheet's own pixels (`CANVAS_WIDTH` × `CANVAS_HEIGHT` =
//! 379 × 108): the vertical displacement is a sine across x, reversed for odd
//! `F`; the horizontal displacement is a sine across y with `C`'s amplitude
//! `[10, 2, 24, 5]`, plus `C`'s shear `[0, -0.4, 0, 0.55]` about y = 54. `F`
//! selects the tile size `[32, 23, 17, 12, 9]`. The grid extends two cells past
//! the clip, plus the warp's reach, so the rounded clip never shows an edge.
//! `D` is not read: the sheet draws this treatment from `F`, `C` and the clock
//! alone.
//!
//! The dark checks are the deep ink `mix(dye, black, .68)`; the light checks
//! are the plate's lightly dyed paper, as is the opaque nameplate that backs
//! the words. The plate is always pale like Cassette's: the paper is the
//! `#f7f2e8` stock with 16% of the session's dye mixed in on a light or a dark
//! theme in Full colour, and the mapped dye mixed 86% to white in Mono and
//! Tinted. The words take the shared reading's text inks over that paper, and
//! the plate's edge the reading's edge, so every floor holds in both themes.
//!
//! The folded tab draws `2 + F` cells per side in the 28 × 28 box, rotated
//! about its centre by `0.39 · C` radians and clipped to the inner 26 × 26
//! square so a partial check keeps a 2 px light margin of paper. It reads no
//! clock.
//!
//! Motion: the phase advances 0.52 rad/s in the expanded field behind the
//! nameplate; the nameplate is opaque, so nothing moves behind the words, and a
//! plate that may not animate (ID-05, MT-02) stands at phase zero where its
//! checks still tell every form and cut apart. The folded tab draws the fixed
//! phase-zero checker.
//!
//! Nothing here reads a clock, a title or a palette to decide a form: the prose
//! sheet gives the tile sizes, amplitudes, shear and rate, and the 108-unit
//! wavelength, 10-unit vertical swing, paper stock and corner radii are this
//! drawing's constants, pinned by `tests/afterimage*.rs` without a window. The
//! painter is `afterimage/paint.rs`.

use std::sync::OnceLock;
use std::time::Instant;

use spaceport_settings::ColorMode;

use super::display::Metrics;
use super::measure::Rect;
use super::palette::{self, Reading, Wash};

mod paint;

pub(crate) use paint::body;

/// The treatment ID Afterimage draws (PRD §45).
pub(crate) const TREATMENT: u8 = 20;

/// The size the project line is shaped at, against the body's `text_size`: the
/// host is the large line and the project is smaller, so the project is shaped
/// at three quarters of the body (PRD §45: "Center the host and smaller
/// project/ordinal on the plate").
pub(crate) const PROJECT_SCALE: f32 = 0.75;

/// The plate the sheet draws on (PRD §45).
pub(crate) const PLATE_WIDTH: f32 = 379.;
pub(crate) const PLATE_HEIGHT: f32 = 108.;

/// The sheet's canvas is the plate's own pixels: 379 × 108, one unit per
/// logical pixel (PRD §45).
pub(crate) const CANVAS_WIDTH: f32 = PLATE_WIDTH;
pub(crate) const CANVAS_HEIGHT: f32 = PLATE_HEIGHT;

/// The centre the warp and the folded checker turn about: half the 379 × 108
/// plate, which is also y = 54, the shear's own origin (PRD §45).
pub(crate) const CENTRE: (f32, f32) = (PLATE_WIDTH / 2., PLATE_HEIGHT / 2.);
pub(crate) const SHEAR_ORIGIN: f32 = 54.;

/// The opaque nameplate on the checker field: 240 × 84 at (69.5, 12), rounded
/// with the app's 10 px corner radius, with a 10 px text pad inside it (PRD
/// §45: "a 240 × 84 opaque rounded nameplate").
pub(crate) const NAMEPLATE_WIDTH: f32 = 240.;
pub(crate) const NAMEPLATE_HEIGHT: f32 = 84.;
pub(crate) const NAMEPLATE_LEFT: f32 = (PLATE_WIDTH - NAMEPLATE_WIDTH) / 2.;
pub(crate) const NAMEPLATE_TOP: f32 = (PLATE_HEIGHT - NAMEPLATE_HEIGHT) / 2.;
pub(crate) const NAMEPLATE_RADIUS: f32 = 10.;
pub(crate) const NAMEPLATE_PAD: f32 = 10.;

/// The room the centred text column takes from each plate edge: the
/// nameplate's margin plus its own pad, so the fitted words never cross the
/// nameplate and sit centred on the plate (PRD §45: "Center the host and
/// smaller project/ordinal on the plate").
pub(crate) const TEXT_LEAD: f32 = NAMEPLATE_LEFT + NAMEPLATE_PAD;
pub(crate) const TEXT_TRAIL: f32 = TEXT_LEAD;

/// The padding the expanded plate keeps above and below its two lines when it
/// grows, so a plate grown for larger text never clips them (AX-02).
pub(crate) const V_PAD: f32 = 12.;

/// The plate's 1 px border, which insets the art canvas.
pub(crate) const BORDER: f32 = 1.;

/// Afterimage's expanded plate: 379 × 108, 10 px corners, a 6 px line gap and
/// no mark beside the text, because the warped checker field is the plate's
/// own canvas (PRD §45). The width is fixed, so the narrowest and widest
/// plates are one.
pub(crate) const EXPANDED: Metrics = Metrics {
    corners_bottom_right: 10.,
    corners_left: 10.,
    corners_right: 10.,
    gap: 6.,
    height: PLATE_HEIGHT,
    inset: TEXT_LEAD,
    mark: 0.,
    mark_gap: 0.,
    narrowest: PLATE_WIDTH,
    width: PLATE_WIDTH,
    widest: PLATE_WIDTH,
};

/// Afterimage's folded tab: 32 px tall, the app's 6 px control radius, with the
/// sheet's 28 × 28 checker box leading the initials, host, ordinal and code
/// (PRD §45: "Clip to 28 × 28").
pub(crate) const TAB: Metrics = Metrics {
    corners_bottom_right: 6.,
    corners_left: 6.,
    corners_right: 6.,
    gap: 7.,
    height: 32.,
    inset: 8.,
    mark: 28.,
    mark_gap: 7.,
    narrowest: 112.,
    width: 148.,
    widest: 240.,
};

/// The folded tab's 28 × 28 checker box and the 2 px light margin it keeps on
/// partial checks (PRD §45: "Clip to 28 × 28 and preserve light margins on
/// partial checks").
pub(crate) const TAB_BOX: f32 = 28.;
pub(crate) const TAB_MARGIN: f32 = 2.;

/// `F`'s five tile sizes (PRD §45: "[32,23,17,12,9]").
pub(crate) const TILE_SIZES: [f32; 5] = [32., 23., 17., 12., 9.];

/// `C`'s horizontal sine amplitudes (PRD §45: "[10,2,24,5]").
pub(crate) const SINE_AMPLITUDES: [f32; 4] = [10., 2., 24., 5.];

/// `C`'s shears about y = 54 (PRD §45: "[0,−0.4,0,0.55]").
pub(crate) const SHEARS: [f32; 4] = [0., -0.4, 0., 0.55];

/// How many cells the checker grid extends past the clip (PRD §45: "Extend two
/// cells past the clip").
pub(crate) const EXTENDED_CELLS: i32 = 2;

/// The vertical sine's swing across x: the prose sheet states the reversal for
/// odd `F` without a magnitude, and this drawing swings 10 px.
pub(crate) const VERTICAL_AMPLITUDE: f32 = 10.;

/// The warp's wavelength in sheet units: one full sine over the plate's
/// 108-unit height.
pub(crate) const WAVELENGTH: f32 = 108.;

/// How fast the checker field's phase advances: 0.52 rad/s (PRD §45: "Advance
/// phase by 0.52 rad/s only behind the plate").
pub(crate) const PHASE_RATE: f64 = 0.52;

/// The folded tab's checker: `2 + F` cells per side (PRD §45), rotated about
/// its centre by `0.39 · C` radians (PRD §45).
pub(crate) const TAB_CELLS: u8 = 2;
pub(crate) const TAB_ROTATION: f32 = 0.39;

/// How many points one rounded corner is sampled into, as Cassette's plate is.
pub(crate) const CORNER_STEPS: usize = 12;

/// The off-white paper the pale plate and the nameplate stand on: the stock
/// with 16% of the session's dye mixed in Full colour (PRD §45: "lightly dyed
/// paper").
pub(crate) const PAPER: u32 = 0xF7F2E8;
pub(crate) const STOCK_SHARE: f32 = 0.16;
/// How much white the mapped dye mixes toward on the pale paper in Mono and
/// Tinted (as Cassette's pale stock does).
pub(crate) const MODE_STOCK_SHARE: f32 = 0.86;
/// How far the dark checks mix the dye toward black: the Atlas `deep`.
pub(crate) const DEEP_SHARE: f32 = 0.68;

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

/// One dark check of the folded tab, already rotated and clipped to the inner
/// margin box, in the 28 × 28 art box's own units.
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

/// The tile size `F` draws (PRD §45: "[32,23,17,12,9]").
pub(crate) fn tile_size(form: u8) -> f32 {
    TILE_SIZES[usize::from(clamped_form(form))]
}

/// The horizontal sine amplitude `C` draws (PRD §45: "[10,2,24,5]").
pub(crate) fn sine_amplitude(cut: u8) -> f32 {
    SINE_AMPLITUDES[usize::from(clamped_cut(cut))]
}

/// The shear `C` draws about y = 54 (PRD §45: "[0,−0.4,0,0.55]").
pub(crate) fn shear(cut: u8) -> f32 {
    SHEARS[usize::from(clamped_cut(cut))]
}

/// The sign the vertical displacement takes: reversed for odd `F` (PRD §45).
pub(crate) fn vertical_sign(form: u8) -> f32 {
    if clamped_form(form) % 2 == 1 { -1. } else { 1. }
}

/// Where the warp sends the unwarped grid point `(x, y)`: the horizontal sine
/// and shear across y, and the vertical sine across x, at `phase` (PRD §45).
pub(crate) fn warp(x: f32, y: f32, form: u8, cut: u8, phase: f32) -> (f32, f32) {
    let wave = std::f32::consts::TAU / WAVELENGTH;
    let horizontal = sine_amplitude(cut) * (wave * (y - SHEAR_ORIGIN) + phase).sin()
        + shear(cut) * (y - SHEAR_ORIGIN);
    let vertical = vertical_sign(form) * VERTICAL_AMPLITUDE * (wave * (x - CENTRE.0) + phase).sin();
    (x + horizontal, y + vertical)
}

/// The grid indices the checker spans for `form` and `cut`: the cells cover
/// the plate plus [`EXTENDED_CELLS`] cells plus the warp's own reach, so the
/// clip never shows an edge.
pub(crate) fn grid_range(form: u8, cut: u8) -> (i32, i32, i32, i32) {
    let tile = tile_size(form);
    let reach_x = sine_amplitude(cut) + shear(cut).abs() * SHEAR_ORIGIN;
    let reach_y = VERTICAL_AMPLITUDE;
    let margin_x = EXTENDED_CELLS as f32 * tile + reach_x;
    let margin_y = EXTENDED_CELLS as f32 * tile + reach_y;
    let min_i = (-margin_x / tile).floor() as i32;
    let max_i = ((PLATE_WIDTH + margin_x) / tile).ceil() as i32;
    let min_j = (-margin_y / tile).floor() as i32;
    let max_j = ((PLATE_HEIGHT + margin_y) / tile).ceil() as i32;
    (min_i, max_i, min_j, max_j)
}

/// Every checker cell of the expanded grid, in grid order, its four corners
/// sent through [`warp`] at `phase`. A cell is dark when its column and row
/// sum even.
pub(crate) fn checks(form: u8, cut: u8, phase: f32) -> Vec<Check> {
    let (min_i, max_i, min_j, max_j) = grid_range(form, cut);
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

/// The nameplate's rectangle in `rect`'s pixels: 240 px wide, 84 px tall on the
/// standard plate and growing with a plate grown for larger text so the words
/// never leave it (AX-02).
pub(crate) fn nameplate_box(rect: Rect) -> Rect {
    let height = NAMEPLATE_HEIGHT.max(rect.height() - 2. * NAMEPLATE_TOP);
    Rect::new(
        rect.left + (rect.width() - NAMEPLATE_WIDTH) / 2.,
        rect.top + (rect.height() - height) / 2.,
        NAMEPLATE_WIDTH,
        height,
    )
}

/// The nameplate's four corners in the standard sheet's canvas (PRD §45: 240
/// × 84 centred on the 379 × 108 plate).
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

/// The part of the nameplate its rounded corners always cover: the rectangle
/// inset by [`NAMEPLATE_RADIUS`], so a check whose corners lie inside it is
/// wholly hidden behind the opaque nameplate.
fn nameplate_cover() -> Rect {
    Rect::new(
        NAMEPLATE_LEFT + NAMEPLATE_RADIUS,
        NAMEPLATE_TOP + NAMEPLATE_RADIUS,
        NAMEPLATE_WIDTH - 2. * NAMEPLATE_RADIUS,
        NAMEPLATE_HEIGHT - 2. * NAMEPLATE_RADIUS,
    )
}

/// The folded tab's cell count per side: `2 + F` (PRD §45).
pub(crate) fn tab_cells(form: u8) -> usize {
    usize::from(TAB_CELLS + clamped_form(form))
}

/// The folded tab's cell size in the 28 × 28 box.
pub(crate) fn tab_cell_size(form: u8) -> f32 {
    TAB_CHECKER / tab_cells(form) as f32
}

/// The folded tab's checker square: 28 × 28, the same square the clip holds.
pub(crate) const TAB_CHECKER: f32 = TAB_BOX;

/// The angle `C` rotates the folded checker by: 0.39 · C radians (PRD §45).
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

/// The folded tab's dark checks: `2 + F` cells per side, rotated about the
/// 28 × 28 box's centre by `0.39 · C` radians and clipped to the inner 26 × 26
/// square, so every partial check keeps the 2 px light margin (PRD §45).
pub(crate) fn tab_checks(form: u8, cut: u8) -> Vec<TabCheck> {
    let cells = tab_cells(form);
    let cell = tab_cell_size(form);
    let angle = tab_rotation(cut);
    let centre = (TAB_BOX / 2., TAB_BOX / 2.);
    let left = TAB_MARGIN;
    let right = TAB_BOX - TAB_MARGIN;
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
            let clipped = clip_rect(&corners, left, left, right, right);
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

/// The rounded rectangle inside `left..right` × `top..bottom` with `radius`
/// corners, sampled [`CORNER_STEPS`] times per corner, clockwise from the
/// upper left.
pub(crate) fn rounded_box(
    left: f32,
    top: f32,
    right: f32,
    bottom: f32,
    radius: f32,
) -> Vec<(f32, f32)> {
    let radius = radius.max(0.);
    let mut points = Vec::with_capacity(4 * (CORNER_STEPS + 1));
    let quarter = std::f32::consts::FRAC_PI_2;
    let half = std::f32::consts::PI;
    for (cx, cy, from, to) in [
        (left + radius, top + radius, half, half + quarter),
        (right - radius, top + radius, -quarter, 0.),
        (right - radius, bottom - radius, 0., quarter),
        (left + radius, bottom - radius, quarter, half),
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
/// border, its 10 px corners reduced to the inner radius, clockwise.
pub(crate) fn plate_clip() -> Vec<(f32, f32)> {
    rounded_box(
        BORDER,
        BORDER,
        PLATE_WIDTH - BORDER,
        PLATE_HEIGHT - BORDER,
        (EXPANDED.corners_left - BORDER).max(0.),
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

/// Whether `points`' bounding box lies inside `rect`.
fn inside(points: &[(f32, f32)], rect: Rect) -> bool {
    bounds(points).is_some_and(|(min_x, min_y, max_x, max_y)| {
        min_x >= rect.left && max_x <= rect.right && min_y >= rect.top && max_y <= rect.bottom
    })
}

/// The dark checks the expanded plate paints at `phase`: clipped to the
/// rounded plate shape and dropping the checks the opaque nameplate wholly
/// covers. The polygons are in the sheet's canvas units.
pub(crate) fn plate_checks(form: u8, cut: u8, phase: f32) -> Vec<Vec<(f32, f32)>> {
    let shape = plate_clip();
    let cover = nameplate_cover();
    let mut painted = Vec::new();
    for check in checks(form, cut, phase) {
        if !check.dark {
            continue;
        }
        if !touches(&check.corners, 0., 0., PLATE_WIDTH, PLATE_HEIGHT) {
            continue;
        }
        if inside(&check.corners, cover) {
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
/// drawn: 0.52 rad/s, reduced in `f64` before the cast so a window open for
/// weeks keeps its place (PRD §45).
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

/// The dark check ink: the reading's dye mixed 68% toward black, the Atlas
/// `deep`.
pub(crate) fn deep(reading: Reading) -> u32 {
    palette::blend(reading.mark, 0x000000, DEEP_SHARE)
}

/// The plate's paper stock for a session's wash, before AX-02's contrast pass:
/// the paper stock with 16% of the dye in Full colour and the mapped dye mixed
/// 86% to white in Mono and Tinted. The nameplate is the same paper.
pub(crate) fn stock(wash: Wash, mode: ColorMode) -> Wash {
    let ground = match mode {
        ColorMode::Full => palette::blend(PAPER, wash.mark, STOCK_SHARE),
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

/// The bounded number of drawing operations one plate paints: the most dark
/// checks that can ever touch the plate (400, at F = 4 and C = 3, counting the
/// warp's reach on the extended grid), plus the opaque nameplate on the
/// expanded plate. An explicit bounded proxy, not a frame time: the native
/// frame and GPU cost stays owed on #1384.
#[cfg(test)]
pub(crate) const MAX_PRIMITIVES: usize = 401;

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
/// border (PRD §45).
pub(crate) fn art_box(rect: Rect) -> Rect {
    Rect::new(
        rect.left + BORDER,
        rect.top + BORDER,
        rect.width() - 2. * BORDER,
        rect.height() - 2. * BORDER,
    )
}

/// The art box in the folded tab: the 28 px checker box at the tab's leading
/// inset, on the physical left in every locale (PRD §45).
pub(crate) fn tab_box(rect: Rect, metrics: Metrics) -> Rect {
    Rect::new(
        rect.left + metrics.inset,
        rect.top + (rect.height() - metrics.mark) / 2.,
        metrics.mark,
        metrics.mark,
    )
}
