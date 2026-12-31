// ABOUTME: Pennant's art (PRD §31): a flag cloth cut into a 340 × 89 plate, its seam and second-ink strip.
// ABOUTME: Data and plain geometry: the sheet's tables, the clipped polygons and the sheen, without a window.

//! Treatment 06, Pennant (PRD §31): a 340 × 89 px plate with square corners
//! and a notch cut into its left edge (the flag tail), the label on the quiet
//! side of the hoist, and a flag cloth of dye and pale ink in a 111 × 108 local
//! field with a dark vertical seam at its right edge and a four-unit strip of
//! the second ink beyond the seam.
//!
//! The session hash picks the rest: `F` selects the cloth's charge (chevron
//! with eye, checks, diagonal roundel, horizontal stripes or a five-point
//! star) and `C` its division (none, a 24-unit hoist, two 17-unit horizontal
//! borders or a diagonal sash). The dye `R` paints the cloth and its dark and
//! pale inks are its own mixes: `mix(dye, white, .77)` for the pale ink and
//! `mix(dye, black, .68)` for the dark one.
//!
//! The sheet's canvas is 380 × 108 and the Atlas stretches it over the 340 ×
//! 89 plate (`.t5` sizes the plate; `device()` draws in 380 × 108), so one
//! sheet unit across is 340/380 of a pixel and one down is 89/108: the field
//! lands at 99.32 × 89.00 plate pixels, its seam at 93.05..99.32 and the strip
//! at 99.32..102.89. The text column starts at 34% of the plate (115.6 px),
//! the project line at 8.9% of the plate width (30.26 px, weight 700, the
//! sheet's Space face) and the host line at 15 px.
//!
//! The cloth's sheen drifts at 1.55 rad/s across x 12..96 over the cloth only
//! (the 104 units before the seam), laid as bands of white whose alpha follows
//! the sheet's `#0001 → #ffffff44 → #0002` gradient. A plate that may not
//! animate (ID-05, MT-02) stands at phase zero, where the sheet's own gradient
//! is half-way through its run. The plate keeps the polarity of the interface
//! like Callsign and Silk — [`Field`](super::palette::Field) comes from the
//! theme, never forced deep.
//!
//! Nothing here chooses a colour, a size or a form the §31 sheet does not; the
//! pure functions that read them are pinned by `tests/pennant.rs` without a
//! window.

use std::sync::OnceLock;
use std::time::Instant;

use gpui::{
    AnyElement, Bounds, FontWeight, PathBuilder, Pixels, Window, canvas, div, point, prelude::*,
    px, rgb, rgba,
};
use spaceport_widgets::fonts::StyledFont;

use super::display::{Density, Metrics, Style};
use super::measure::{Placement, Rect};
use super::paint::Ink;
use super::palette::{self, Reading};

/// The treatment ID Pennant draws (PRD §31).
pub(crate) const TREATMENT: u8 = 6;

/// The size the project line is shaped at, against the body's `text_size`: the
/// sheet draws it at 30.26 px on a 340 px plate (`8.9cqw`), against a 15 px
/// host, 2.0173 times the body, and the app keeps that ratio so it follows the
/// reader's text scale (PRD §31).
pub(crate) const PROJECT_SCALE: f32 = 2.0173;

/// Where the text column starts, from the plate's leading edge: 34% of the
/// 340 px plate, the Atlas `.t5 .main { left: 34% }` rule (PRD §31: the label
/// on the quiet side of the hoist).
pub(crate) const TEXT_LEAD: f32 = 115.6;

/// The room the expanded plate keeps clear of the text at its trailing edge:
/// the sheet has no right padding beside the flag's strip, so the plate keeps
/// Callsign's 12 px (PRD §31).
pub(crate) const TEXT_TRAIL: f32 = 12.;

/// The padding the expanded plate keeps above and below its two lines: the
/// plate's inset is its text lead, so its vertical padding is the anchor's own
/// 12 px and a plate grows before its text reaches its edge (AX-02).
pub(crate) const V_PAD: f32 = 12.;

/// The plate's 1 px border, which insets the art canvas and the words.
pub(crate) const BORDER: f32 = 1.;

/// Pennant's expanded plate: 340 × 89, square corners with the notch cut into
/// the left edge (drawn from [`plate_points`]), a 6 px line gap and no mark
/// beside the text, because the flag cloth is the plate's own canvas (PRD §31).
/// The width is fixed, so the narrowest and widest plates are one.
pub(crate) const EXPANDED: Metrics = Metrics {
    corners_bottom_right: 0.,
    corners_left: 0.,
    corners_right: 0.,
    gap: 6.,
    height: 89.,
    inset: TEXT_LEAD,
    mark: 0.,
    mark_gap: 0.,
    narrowest: 340.,
    width: 340.,
    widest: 340.,
};

/// Pennant's folded tab: 32 px tall, the app's 6 px control radius, with the
/// sheet's 26 px flag box leading the initials, host, ordinal and code (PRD
/// §31: the flag field alone scaled to 26 px).
pub(crate) const TAB: Metrics = Metrics {
    corners_bottom_right: 6.,
    corners_left: 6.,
    corners_right: 6.,
    gap: 4.,
    height: 32.,
    inset: 8.,
    mark: 26.,
    mark_gap: 8.,
    narrowest: 112.,
    width: 148.,
    widest: 240.,
};

/// The sheet's canvas size, which `device()` draws in for every treatment
/// (PRD §31): 380 × 108, stretched over the plate.
pub(crate) const CANVAS_WIDTH: f32 = 380.;
pub(crate) const CANVAS_HEIGHT: f32 = 108.;

/// The plate the sheet canvas lands on: 340 × 89 (PRD §31).
pub(crate) const PLATE_WIDTH: f32 = 340.;
pub(crate) const PLATE_HEIGHT: f32 = 89.;

/// The flag cloth's local field, in sheet units: 111 × 108 (PRD §31 §31
/// "Draw in a 111 × 108 local field").
pub(crate) const FIELD_WIDTH: f32 = 111.;
pub(crate) const FIELD_HEIGHT: f32 = 108.;

/// The dark vertical seam at the cloth's right edge and the strip of the
/// second ink beyond it, in sheet units (PRD §31).
pub(crate) const SEAM_LEFT: f32 = 104.;
pub(crate) const SEAM_WIDTH: f32 = 7.;
pub(crate) const STRIP_WIDTH: f32 = 4.;

/// The flag tail's notch: 5% of the plate width, at mid height (the Atlas
/// `.t5` clip-path).
pub(crate) const NOTCH_SHARE: f32 = 0.05;
/// Where the notch bites deepest, down the canvas: mid height.
pub(crate) const NOTCH_Y: f32 = CANVAS_HEIGHT / 2.;

/// The cloth's sheen: the span it crosses in sheet units, the rate it drifts
/// at in radians a second, the bands it is laid in and the gradient's peak and
/// trough alpha out of 255 (PRD §31; the sheet's `#0001 → #ffffff44 → #0002`).
pub(crate) const SHEEN_LEFT: f32 = 12.;
pub(crate) const SHEEN_RIGHT: f32 = 96.;
pub(crate) const SHEEN_RATE: f32 = 1.55;
pub(crate) const SHEEN_BANDS: usize = 14;
const SHEEN_EDGE: f32 = 1.;
const SHEEN_MID: f32 = 0x44 as f32;

/// The pale ink the cloth's charge is drawn in: the dye toward white (PRD §31;
/// `mix(a, white, .77)` in the sheet).
pub(crate) const CLOTH_LIGHT: f32 = 0.77;
/// The dark ink the division, the seam and the eye are drawn in: the dye
/// toward black (`mix(a, black, .68)` in the sheet).
pub(crate) const CLOTH_DEEP: f32 = 0.68;

/// The folded tab's own scale of the field: the Atlas draws a 26 × 26 mini
/// canvas with `scale(.246, .24)` before the same flag (PRD §31: "Scale the
/// flag field alone to 26 px").
pub(crate) const TAB_SCALE_X: f32 = 0.246;
pub(crate) const TAB_SCALE_Y: f32 = 0.24;
/// The tab art box the scale above is stated against.
pub(crate) const TAB_BOX: f32 = 26.;

/// How many points a disk is drawn with: every disk in the flag is small
/// enough that 28 points read as a circle at the plate's scale.
const DISK_POINTS: usize = 28;

/// `F` gives the charge: chevron with eye, checks, diagonal roundel, horizontal
/// stripes or a five-point star (PRD §31).
pub(crate) const FORMS: u8 = 5;

/// `C` gives the division: none, a 24-unit hoist, two 17-unit horizontal
/// borders or a diagonal sash (PRD §31).
pub(crate) const CUTS: u8 = 4;

/// The hoist's width and the borders' height, in sheet units (PRD §31).
pub(crate) const HOIST: f32 = 24.;
pub(crate) const BORDER_BAND: f32 = 17.;

/// The charge's geometry, in sheet units (PRD §31; the Atlas `device()` block).
pub(crate) const CHEVRON: [(f32, f32); 6] = [
    (0., 0.),
    (41., 0.),
    (111., 54.),
    (41., 108.),
    (0., 108.),
    (68., 54.),
];
pub(crate) const EYE: (f32, f32, f32) = (45., 54., 11.);
pub(crate) const CHECK_PITCH: (f32, f32) = (28., 27.);
pub(crate) const ROUNDEL: [(f32, f32); 3] = [(0., 0.), (111., 108.), (0., 108.)];
pub(crate) const ROUNDEL_DISK: (f32, f32, f32) = (58., 54., 25.);
pub(crate) const ROUNDEL_EYE: (f32, f32, f32) = (58., 54., 13.);
pub(crate) const STRIPE_PITCH: f32 = 28.;
pub(crate) const STRIPE_HEIGHT: f32 = 12.;
pub(crate) const STRIPE_SPAN: f32 = 104.;
pub(crate) const STAR: (f32, f32, f32, f32, f32) = (57., 54., 5., 20., 48.);
pub(crate) const SASH: [(f32, f32); 4] = [(0., 0.), (30., 0.), (104., 78.), (104., 108.)];

/// What a piece of the flag is drawn in (PRD §31).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Wear {
    /// The dye itself: the cloth, and the eye of the diagonal roundel.
    Cloth,
    /// The pale ink: the charge.
    Light,
    /// The dark ink: the division, the seam and the chevron's eye.
    Deep,
    /// The second ink: the strip beyond the seam.
    Second,
}

/// One closed shape of the flag, in the sheet's 380 × 108 canvas, already cut
/// to the plate's notched shape.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Piece {
    /// What the shape is drawn in.
    pub(crate) wear: Wear,
    /// Its outline, in the sheet's canvas.
    pub(crate) points: Vec<(f32, f32)>,
}

/// One vertical band of the cloth's sheen: where it starts and ends in the
/// sheet's canvas and the alpha of the white it lays out of 255.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Band {
    /// The band's left edge.
    pub(crate) x0: f32,
    /// The band's right edge.
    pub(crate) x1: f32,
    /// The white it lays, out of 255.
    pub(crate) alpha: u8,
}

/// The charge index `F` draws: zero outside the sheet's five forms.
pub(crate) fn clamped_form(form: u8) -> u8 {
    if form < FORMS { form } else { 0 }
}

/// The division index `C` draws: zero outside the sheet's four cuts.
pub(crate) fn clamped_cut(cut: u8) -> u8 {
    if cut < CUTS { cut } else { 0 }
}

/// The plate's outline in the sheet's canvas: the 380 × 108 rectangle with the
/// flag tail cut out of its left edge.
pub(crate) fn plate_points() -> Vec<(f32, f32)> {
    vec![
        (0., 0.),
        (CANVAS_WIDTH, 0.),
        (CANVAS_WIDTH, CANVAS_HEIGHT),
        (0., CANVAS_HEIGHT),
        (CANVAS_WIDTH * NOTCH_SHARE, NOTCH_Y),
    ]
}

/// `points` cut to the half-plane where `keep(x, y) >= 0`, by the plain
/// Sutherland–Hodgman walk.
fn clip(points: &[(f32, f32)], keep: impl Fn(f32, f32) -> f32) -> Vec<(f32, f32)> {
    let mut out = Vec::with_capacity(points.len());
    for (index, &current) in points.iter().enumerate() {
        let previous = points[(index + points.len() - 1) % points.len()];
        let (here, there) = (keep(current.0, current.1), keep(previous.0, previous.1));
        if here >= 0. {
            if there < 0. {
                let t = there / (there - here);
                out.push((
                    previous.0 + (current.0 - previous.0) * t,
                    previous.1 + (current.1 - previous.1) * t,
                ));
            }
            out.push(current);
        } else if there >= 0. {
            let t = there / (there - here);
            out.push((
                previous.0 + (current.0 - previous.0) * t,
                previous.1 + (current.1 - previous.1) * t,
            ));
        }
    }
    out
}

/// `points` cut to the plate's notched shape: one polygon on the quiet side of
/// the notch, and one in the tail's own wedge, which together cover the shape
/// without overlapping (so a translucent band and an opaque fill both draw
/// once).
pub(crate) fn on_plate(points: &[(f32, f32)]) -> Vec<Vec<(f32, f32)>> {
    // The removed tail is where the canvas is left of both notch lines; the
    // kept shape is everything else.
    let reach = CANVAS_WIDTH * NOTCH_SHARE;
    let first = |x: f32, y: f32| reach * (y / NOTCH_Y).min(1.) - x;
    let second = |x: f32, y: f32| reach * (1. - (y - NOTCH_Y).abs() / NOTCH_Y) - x;
    let quiet = clip(points, |x, y| -first(x, y));
    let tail = clip(&clip(points, first), |x, y| -second(x, y));
    [quiet, tail]
        .into_iter()
        .filter(|part| part.len() >= 3)
        .collect()
}

/// A disk of radius `radius` around `(cx, cy)` as a polygon, in the sheet's
/// canvas.
fn disk(cx: f32, cy: f32, radius: f32) -> Vec<(f32, f32)> {
    (0..DISK_POINTS)
        .map(|step| {
            let turn = std::f32::consts::TAU * step as f32 / DISK_POINTS as f32;
            (cx + radius * turn.cos(), cy + radius * turn.sin())
        })
        .collect()
}

/// The rectangle `(x, y, width, height)` as a polygon, in the sheet's canvas.
fn rect(x: f32, y: f32, width: f32, height: f32) -> Vec<(f32, f32)> {
    vec![
        (x, y),
        (x + width, y),
        (x + width, y + height),
        (x, y + height),
    ]
}

/// The five-point star's outline around `(cx, cy)`: ten points alternating
/// between its outer and inner reach, the first pointing up.
fn star(cx: f32, cy: f32, points: usize, inner: f32, outer: f32) -> Vec<(f32, f32)> {
    (0..points * 2)
        .map(|step| {
            let turn =
                -std::f32::consts::FRAC_PI_2 + std::f32::consts::PI * step as f32 / points as f32;
            let reach = if step % 2 == 0 { outer } else { inner };
            (cx + turn.cos() * reach, cy + turn.sin() * reach)
        })
        .collect()
}

/// The cloth's charge for `form`, in sheet units: what `F` selects (PRD §31).
pub(crate) fn charge(form: u8) -> Vec<(Wear, Vec<(f32, f32)>)> {
    match clamped_form(form) {
        0 => vec![
            (Wear::Light, CHEVRON.to_vec()),
            (Wear::Deep, disk(EYE.0, EYE.1, EYE.2)),
        ],
        1 => {
            let mut checks = Vec::new();
            for row in 0..4 {
                for column in 0..4 {
                    if (row + column) % 2 == 0 {
                        checks.push((
                            Wear::Light,
                            rect(
                                column as f32 * CHECK_PITCH.0,
                                row as f32 * CHECK_PITCH.1,
                                CHECK_PITCH.0,
                                CHECK_PITCH.1,
                            ),
                        ));
                    }
                }
            }
            checks
        }
        2 => vec![
            (Wear::Light, ROUNDEL.to_vec()),
            (
                Wear::Deep,
                disk(ROUNDEL_DISK.0, ROUNDEL_DISK.1, ROUNDEL_DISK.2),
            ),
            (
                Wear::Cloth,
                disk(ROUNDEL_EYE.0, ROUNDEL_EYE.1, ROUNDEL_EYE.2),
            ),
        ],
        3 => (0..4)
            .map(|row| {
                (
                    Wear::Light,
                    rect(0., row as f32 * STRIPE_PITCH, STRIPE_SPAN, STRIPE_HEIGHT),
                )
            })
            .collect(),
        _ => vec![(
            Wear::Light,
            star(STAR.0, STAR.1, STAR.2 as usize, STAR.3, STAR.4),
        )],
    }
}

/// The cloth's division for `cut`, in sheet units: what `C` selects (PRD §31).
pub(crate) fn division(cut: u8) -> Vec<(Wear, Vec<(f32, f32)>)> {
    match clamped_cut(cut) {
        1 => vec![(Wear::Deep, rect(0., 0., HOIST, FIELD_HEIGHT))],
        2 => vec![
            (Wear::Deep, rect(0., 0., SEAM_LEFT, BORDER_BAND)),
            (
                Wear::Deep,
                rect(0., FIELD_HEIGHT - BORDER_BAND, SEAM_LEFT, BORDER_BAND),
            ),
        ],
        3 => vec![(Wear::Deep, SASH.to_vec())],
        _ => Vec::new(),
    }
}

/// The flag in the sheet's canvas, in draw order: the cloth, the charge, the
/// division, the seam and the strip, each cut to the plate's notched shape.
pub(crate) fn pieces(form: u8, cut: u8) -> Vec<Piece> {
    let mut drawn: Vec<(Wear, Vec<(f32, f32)>)> =
        vec![(Wear::Cloth, rect(0., 0., FIELD_WIDTH, FIELD_HEIGHT))];
    drawn.extend(charge(form));
    drawn.extend(division(cut));
    drawn.push((Wear::Deep, rect(SEAM_LEFT, 0., SEAM_WIDTH, FIELD_HEIGHT)));
    drawn.push((
        Wear::Second,
        rect(SEAM_LEFT + SEAM_WIDTH, 0., STRIP_WIDTH, FIELD_HEIGHT),
    ));
    drawn
        .into_iter()
        .flat_map(|(wear, points)| {
            on_plate(&points)
                .into_iter()
                .map(move |points| Piece { wear, points })
        })
        .collect()
}

/// The cloth's sheen at `phase` radians: a linear gradient across
/// [`SHEEN_LEFT`]..[`SHEEN_RIGHT`] whose brightest stop sits at
/// `0.5 + 0.25 sin(phase)` of the run, laid out as [`SHEEN_BANDS`] bands of
/// white whose alpha follows the sheet's own stops (PRD §31).
pub(crate) fn sheen(phase: f32) -> Vec<Band> {
    let run = SHEEN_RIGHT - SHEEN_LEFT;
    let peak = 0.5 + 0.25 * phase.sin();
    let middle = SHEEN_LEFT + run * peak;
    (0..SHEEN_BANDS)
        .map(|band| {
            let x0 = SHEEN_LEFT + run * band as f32 / SHEEN_BANDS as f32;
            let x1 = SHEEN_LEFT + run * (band + 1) as f32 / SHEEN_BANDS as f32;
            let at = (x0 + x1) / 2.;
            let alpha = if at <= middle {
                let share =
                    ((at - SHEEN_LEFT) / (middle - SHEEN_LEFT).max(f32::EPSILON)).clamp(0., 1.);
                SHEEN_EDGE + (SHEEN_MID - SHEEN_EDGE) * share
            } else {
                let share =
                    ((at - middle) / (SHEEN_RIGHT - middle).max(f32::EPSILON)).clamp(0., 1.);
                SHEEN_MID + (SHEEN_EDGE - SHEEN_MID) * share
            };
            Band {
                x0,
                x1,
                alpha: alpha.round().clamp(0., 255.) as u8,
            }
        })
        .collect()
}

/// Where one plate's flag stands, in the plate's own pixels: the canvas's
/// origin, and one sheet unit across and down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Frame {
    /// The canvas origin across the plate.
    pub(crate) x: f32,
    /// The canvas origin down the plate.
    pub(crate) y: f32,
    /// One sheet unit across, in logical pixels.
    pub(crate) ux: f32,
    /// One sheet unit down, in logical pixels.
    pub(crate) uy: f32,
}

impl Frame {
    /// The expanded plate's frame: the sheet's 380 × 108 canvas stretched over
    /// the 340 × 89 plate, so across is the plate's width and down is the
    /// height that width gives the plate (PRD §31). A plate grown for larger
    /// text keeps that vertical scale, so the flag does not stretch with it.
    pub(crate) fn expanded(area: Rect) -> Self {
        let ux = area.width() / CANVAS_WIDTH;
        Self {
            x: area.left,
            y: area.top,
            ux,
            uy: (area.width() * PLATE_HEIGHT / PLATE_WIDTH) / CANVAS_HEIGHT,
        }
    }

    /// The folded tab's frame: the sheet's 26 × 26 mini canvas in the tab's
    /// 26 px art box (PRD §31).
    pub(crate) fn tab(metrics: Metrics) -> Self {
        let scale = metrics.mark / TAB_BOX;
        Self {
            x: 0.,
            y: 0.,
            ux: TAB_SCALE_X * scale,
            uy: TAB_SCALE_Y * scale,
        }
    }

    /// This frame as the canvas at `(ox, oy)` draws it: the plate's pixels
    /// shifted into the window's own coordinates.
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
/// border (PRD §31).
pub(crate) fn flag_box(rect: Rect) -> Rect {
    Rect::new(
        rect.left + BORDER,
        rect.top + BORDER,
        rect.width() - 2. * BORDER,
        rect.height() - 2. * BORDER,
    )
}

/// The art box in the folded tab: the sheet's 26 px box at the tab's leading
/// inset, on the physical left in every locale (PRD §31: "Never mirror the flag
/// with the locale").
pub(crate) fn tab_flag_box(rect: Rect, metrics: Metrics) -> Rect {
    Rect::new(
        rect.left + metrics.inset,
        rect.top + (rect.height() - metrics.mark) / 2.,
        metrics.mark,
        metrics.mark,
    )
}

/// The ink `wear` draws in over `reading`: the dye for the cloth, and for the
/// pale, dark and second inks the dyes' own mixes toward white and black, and
/// the reading's second ink (PRD §31).
pub(crate) fn ink(wear: Wear, reading: Reading) -> u32 {
    match wear {
        Wear::Cloth => reading.mark,
        Wear::Light => palette::blend(reading.mark, 0xffffff, CLOTH_LIGHT),
        Wear::Deep => palette::blend(reading.mark, 0x000000, CLOTH_DEEP),
        Wear::Second => reading.contour,
    }
}

/// When this process first drew a Pennant plate: one clock across every window
/// and every repaint.
fn epoch() -> Instant {
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    *EPOCH.get_or_init(crate::motion::now)
}

/// The sheen's phase `elapsed` seconds after the plate was first drawn:
/// [`SHEEN_RATE`] radians a second, reduced to one turn in `f64` before the
/// cast so a window open for weeks never loses the sheen's place (PRD §31).
pub(crate) fn phase_at(elapsed: f64) -> f32 {
    ((elapsed * f64::from(SHEEN_RATE)) % std::f64::consts::TAU) as f32
}

/// The sheen's phase now: frozen at zero, the sheet's own frame, where the
/// plate may not animate (ID-05, MT-02), and advancing [`SHEEN_RATE`] radians
/// a second otherwise.
pub(crate) fn phase(animates: bool) -> f32 {
    if !animates {
        return 0.;
    }
    let elapsed = crate::motion::now()
        .saturating_duration_since(epoch())
        .as_secs_f64();
    phase_at(elapsed)
}

/// Whether `(x, y)` of a `width` × `height` plate is inside its notched shape:
/// the 5% flag tail cut into the left edge (PRD §31). The proofs read it; the
/// drawing cuts the shapes themselves with [`on_plate`].
#[cfg(test)]
pub(crate) fn inside_plate(x: f32, y: f32, width: f32, height: f32) -> bool {
    if x < 0. || y < 0. || x > width || y > height {
        return false;
    }
    // Zero depth at the top and bottom edges, deepest at mid height.
    let depth = width
        * NOTCH_SHARE
        * (1. - (y - height / 2.).abs() / (height / 2.).max(f32::EPSILON)).clamp(0., 1.);
    x >= depth
}

/// Everything one plate's canvas paints, as plain data: the form `F`, the cut
/// `C`, the sheen's phase and the shapes `F` and `C` resolve.
#[derive(Clone, Debug)]
struct Sketch {
    /// The plate's density: the flag cloth or the tab's miniature.
    density: Density,
    /// Where the flag stands in the plate.
    frame: Frame,
    /// The flag's shapes, cut to the plate's notched shape.
    pieces: Vec<Piece>,
    /// The sheen's bands; empty in the folded tab, which draws no sheen.
    bands: Vec<Band>,
}

/// Where the flag's canvas stands for `placement`, from the canvas's own
/// origin: the canvas is pinned to the destination mask, so the frame never
/// follows the handoff's moving clip (MT-01).
pub(crate) fn frame_of(placement: &Placement, metrics: Metrics) -> Frame {
    match placement.display.density {
        Density::Expanded => {
            let rect = placement.rect;
            Frame::expanded(Rect::new(0., 0., rect.width(), rect.height()))
        }
        Density::Tab => Frame::tab(metrics),
    }
}

/// The scene one plate draws from `ink`, or `None` where the workspace holds
/// every slot and there is no form or cut to draw (H-06).
fn sketch(placement: &Placement, metrics: Metrics, ink: &Ink<'_>) -> Option<Sketch> {
    let display = &placement.display;
    let inputs = display.commit.art.inputs?;
    let frame = frame_of(placement, metrics);
    let phase = phase(ink.animates);
    Some(Sketch {
        density: display.density,
        frame,
        bands: match display.density {
            Density::Expanded => sheen(phase),
            Density::Tab => Vec::new(),
        },
        pieces: pieces(inputs.form, inputs.cut),
    })
}

/// The Pennant body inside `paint::badge`'s plate: the flag's canvas covering
/// the plate (or the tab's 26 px art box), and the words in the column the
/// lead leaves.
pub(crate) fn body(
    placement: &Placement,
    metrics: Metrics,
    reading: Reading,
    ink: &Ink<'_>,
    plate: Rect,
) -> AnyElement {
    // The mask is the canvas in the window's coordinates; the badge's 1 px
    // border shifts every child inward by that pixel, so the element subtracts
    // it to sit exactly on the canvas the measure step returned.
    let mask = Rect::new(
        placement.mask.left - plate.left - BORDER,
        placement.mask.top - plate.top - BORDER,
        placement.mask.width(),
        placement.mask.height(),
    );
    let box_ = div()
        .debug_selector(|| "identity-mark".into())
        .absolute()
        .left(px(mask.left))
        .top(px(mask.top))
        .w(px(mask.width()))
        .h(px(mask.height()))
        .overflow_hidden();
    let box_ = match sketch(placement, metrics, ink) {
        Some(scene) => box_.child(flag(scene, reading)),
        None => box_,
    };
    div()
        .child(box_)
        .child(words(placement, metrics, reading, ink, plate))
        .into_any_element()
}

/// The expanded plate's words or the folded tab's line, in the column the flag
/// leaves.
fn words(
    placement: &Placement,
    metrics: Metrics,
    reading: Reading,
    ink: &Ink<'_>,
    plate: Rect,
) -> AnyElement {
    let display = &placement.display;
    let rect = placement.rect;
    let line = div().flex().items_center().gap(px(metrics.gap)).children(
        display
            .line
            .iter()
            .map(|part| super::paint::part_of(part.role, &part.shaped(), reading, ink)),
    );
    let column = match &display.project {
        Some(project) => div()
            .flex()
            .flex_col()
            .gap(px(metrics.gap))
            .child(project_line(project, reading, ink))
            .child(line),
        None => div().flex().child(line),
    };
    let (lead, trail) = match display.density {
        Density::Expanded => (TEXT_LEAD, TEXT_TRAIL),
        Density::Tab => (
            metrics.inset + metrics.mark + metrics.mark_gap,
            metrics.inset,
        ),
    };
    div()
        .absolute()
        .left(px(rect.left - plate.left))
        .top(px(rect.top - plate.top))
        .w(px(rect.width()))
        .h(px(rect.height()))
        .flex()
        .items_center()
        .pl(px(lead))
        .pr(px(trail))
        .child(column)
        .into_any_element()
}

/// The expanded plate's project line: the configured project face at
/// [`PROJECT_SCALE`] the body size, at the bold weight the measure step shapes
/// it in, so the fitted room and the painted words agree (PRD §31).
fn project_line(project: &str, reading: Reading, ink: &Ink<'_>) -> AnyElement {
    div()
        .debug_selector(|| "identity-project".into())
        .flex_none()
        .text_size(px(Style::Pennant.project_size(ink.text_size)))
        .text_font(ink.project)
        .font_weight(FontWeight::BOLD)
        .text_color(rgb(reading.text))
        .whitespace_nowrap()
        .child(crate::sidebar::label_text(project))
        .into_any_element()
}

/// The flag's canvas inside the mask box, under `identity-pennant`.
fn flag(scene: Sketch, reading: Reading) -> AnyElement {
    div()
        .debug_selector(|| "identity-pennant".into())
        .absolute()
        .size_full()
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| paint(bounds, window, &scene, reading),
            )
            .absolute()
            .size_full(),
        )
        .into_any_element()
}

/// Fills `points` — already in the window's pixels — with `colour`.
fn fill(window: &mut Window, points: &[(f32, f32)], colour: u32) {
    if points.len() < 3 {
        return;
    }
    let mut builder = PathBuilder::fill();
    for (index, &(x, y)) in points.iter().enumerate() {
        let to = point(px(x), px(y));
        if index == 0 {
            builder.move_to(to);
        } else {
            builder.line_to(to);
        }
    }
    builder.close();
    if let Ok(path) = builder.build() {
        window.paint_path(path, rgb(colour));
    }
}

/// Strokes `points` — already in the window's pixels — in `colour`.
fn stroke(window: &mut Window, points: &[(f32, f32)], colour: u32, width: f32) {
    if points.len() < 2 {
        return;
    }
    let mut builder = PathBuilder::stroke(px(width));
    for (index, &(x, y)) in points.iter().enumerate() {
        let to = point(px(x), px(y));
        if index == 0 {
            builder.move_to(to);
        } else {
            builder.line_to(to);
        }
    }
    builder.close();
    if let Ok(path) = builder.build() {
        window.paint_path(path, rgb(colour));
    }
}

/// Paints the flag: the plate's own shape first when this density draws it,
/// then the cloth, the charge, the division, the seam, the strip and the
/// sheen's bands (PRD §31).
fn paint(bounds: Bounds<Pixels>, window: &mut Window, scene: &Sketch, reading: Reading) {
    let (ox, oy) = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
    let frame = scene.frame.at(ox, oy);
    let place = |points: &[(f32, f32)]| -> Vec<(f32, f32)> {
        points.iter().map(|&(x, y)| frame.point(x, y)).collect()
    };
    if scene.density == Density::Expanded {
        // The plate a badge with corners cannot draw: square corners and the
        // flag tail's notch, filled with the reading's ground and stroked once
        // in its edge.
        let plate = place(&plate_points());
        fill(window, &plate, reading.ground);
        stroke(window, &plate, reading.edge, BORDER);
    }
    for piece in &scene.pieces {
        let colour = ink(piece.wear, reading);
        if frame.ux == 0. {
            continue;
        }
        fill(window, &place(&piece.points), colour);
    }
    if !scene.bands.is_empty() {
        for band in &scene.bands {
            let band_points = rect(band.x0, 0., band.x1 - band.x0, CANVAS_HEIGHT);
            for part in on_plate(&band_points) {
                let filled = place(&part);
                let colour = (0xffffff << 8) | u32::from(band.alpha.max(1));
                fill_alpha(window, &filled, colour);
            }
        }
    }
}

/// Fills `points` — already in the window's pixels — with a colour whose low
/// byte is its alpha.
fn fill_alpha(window: &mut Window, points: &[(f32, f32)], colour: u32) {
    if points.len() < 3 {
        return;
    }
    let mut builder = PathBuilder::fill();
    for (index, &(x, y)) in points.iter().enumerate() {
        let to = point(px(x), px(y));
        if index == 0 {
            builder.move_to(to);
        } else {
            builder.line_to(to);
        }
    }
    builder.close();
    if let Ok(path) = builder.build() {
        window.paint_path(path, rgba(colour));
    }
}
