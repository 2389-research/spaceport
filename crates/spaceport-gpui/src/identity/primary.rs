// ABOUTME: Primary's art (PRD §41): the 362 × 104 Bauhaus plate, its quadrant study and the five forms.
// ABOUTME: Data and plain geometry: the Atlas volume-art house, the shape table, the cuts and the inks.

//! Treatment 16, Primary (PRD §41): a 362 × 104 px plate with square corners
//! (Atlas `.folio:not(.mini){width:var(--w);aspect-ratio:var(--r)}` and
//! `.folio.t15{border-radius:0}`), one of the volume studies the Atlas draws in
//! its own canvas at the plate's own size (`volumeArt`, `ix = k − 15 = 0`, so
//! the canvas is 362 × 104 with no stretch).
//!
//! The expanded plate, in the Atlas's painting order: a 96 × 88 framed study at
//! the left of the plate (`box(8, 8, 96, 88, F)`) with `C` foot marks under it
//! on the baseline edge (`box(10 + 20q, 96, 12, 6, F)` for `q < C`); the paper
//! panel inside the frame (`box(10, 10, 92, 84, P)`); the companion quadrant
//! (`box(F odd ? 10 : 56, 10, 46, 42, B)`); the accent triangle up from the
//! foot (`poly([[10,94],[56,94],[56,52]], Y)`); the contrasting quadrant
//! (`box(56, 52, 46, 42, F)`); the form at `(F odd ? 78 : 35, 31)` with radius
//! 20; the lower disc `disk(79, 73, 15, P)`; the project name at `(119, 47)` in
//! the project face at 35 px; and the host line at `(121, 79)` at 17 px.
//!
//! `F` picks the form and the figure's centre: 0 circle, 1 triangle, 2
//! perforated square, 3 semicircle, 4 diamond (`primary()` in the Atlas); the
//! centre sits at x = 78 for an odd form and 35 for an even one. `C` cuts it: 0
//! solid, 1 a horizontal channel `box(x−r, y−4, 2r, 4, P)`, 2 two vertical
//! channels `box(x + q·r, y−r, r/5, 2r, P)` for `q ∈ {−.4, .2}`, 3 a circular
//! eye `disk(x, y − .31r, .33r, F, P, 1)`. `D` is not read: the volume studies
//! draw from `F` and `C` alone.
//!
//! Motion: only the little rule on the lower disc turns, `at(79, 73, t·0.84)`
//! drawing `box(−15, −1.5, 30, 3, F)` (PRD §41: "Spin only the little rule on
//! the lower disc"). Everything else stands still, so the plate reads the same
//! at any phase.
//!
//! The folded tab is the Atlas's 28 × 28 mini canvas (`W = mini ? 28 : …`):
//! the heavy baseline `box(0, 19, 28, 8, F)`, the form at `(14, 10)` radius 10,
//! and `C` square bites `box(3 + 9q, 20, 5, 6, P)` out of the baseline
//! (PRD §41: "Place the figure over a heavy baseline. Remove C square bites
//! from the baseline").
//!
//! Inks follow the Atlas `volumeInk`: the plate is the study's own stock
//! `#f5ecd7` with 18% of the session's dye blended in, nudged 6.2% toward
//! black in a dark theme (the Atlas applies that nudge to treatments 16, 17,
//! 21, 25 and 31 only); the ink is `#141419` with 11% of the dye; the dye
//! quadrant mixes the session's dye 14% into `#e33826`; the companion mixes
//! the soft ink 22% into `#163e97`; the accent mixes the reading's third ink
//! 45% into `#ffb900`. In Mono and Tinted the plate and the marks keep the
//! same tonal order through the palette's own ramp.

use std::sync::OnceLock;
use std::time::Instant;

use spaceport_settings::ColorMode;

use super::display::{Density, Metrics};
use super::measure::Rect;
use super::palette::{self, Field, Reading, Wash};

/// The painted plate — the frame, the quadrants, the form, the disc and the
/// tab — lives beside this file in `paint.rs`, so the model here holds no GPUI
/// type.
mod paint;

pub(crate) use paint::body;

/// The treatment ID Primary draws (PRD §41).
pub(crate) const TREATMENT: u8 = 16;

/// The size the project line is shaped at, against the body's `text_size`:
/// the Atlas draws the project name at 35 px and the host line at 17 px on the
/// 362 px plate (Atlas `type(name, 119, 47, 35, 'Jost', F, 206)` and
/// `mono(detail, 121, 79, 17)`), 2.0588 times the body.
pub(crate) const PROJECT_SCALE: f32 = 2.0588;

/// The room the text column takes from the plate's leading edge: the study at
/// (8, 8) is 96 wide, and the Atlas sets the project name at x = 119.
pub(crate) const TEXT_LEAD: f32 = 119.;
/// The room the expanded plate keeps clear at its trailing edge.
pub(crate) const TEXT_TRAIL: f32 = 12.;

/// The padding the expanded plate keeps above and below its two lines when it
/// grows, so a plate grown for larger text never clips them (AX-02).
pub(crate) const V_PAD: f32 = 12.;

/// The plate's 1 px border, which insets the art canvas.
pub(crate) const BORDER: f32 = 1.;

/// Primary's expanded plate: 362 × 104, square corners, a 10 px line gap and
/// no mark beside the text, because the framed study is the plate's own canvas
/// (PRD §41). The width is fixed, so the narrowest and widest plates are one.
pub(crate) const EXPANDED: Metrics = Metrics {
    corners_bottom_right: 0.,
    corners_left: 0.,
    corners_right: 0.,
    gap: 10.,
    height: PLATE_HEIGHT,
    inset: TEXT_LEAD,
    mark: 0.,
    mark_gap: 0.,
    narrowest: PLATE_WIDTH,
    width: PLATE_WIDTH,
    widest: PLATE_WIDTH,
};

/// Primary's folded tab: 32 px tall, square corners, with the sheet's 28 × 28
/// mini canvas drawn in the 26 px art box that leads the initials, host,
/// ordinal and code (PRD §41).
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

/// The plate the volume art draws in: the canvas is the plate's own size
/// (Atlas `W = mini ? 28 : info[4]`, `info = [.., 362, 104]`), so one unit is
/// one logical pixel and there is nothing to stretch.
pub(crate) const PLATE_WIDTH: f32 = 362.;
pub(crate) const PLATE_HEIGHT: f32 = 104.;
pub(crate) const CANVAS_WIDTH: f32 = PLATE_WIDTH;
pub(crate) const CANVAS_HEIGHT: f32 = PLATE_HEIGHT;

/// The Atlas's mini canvas for the volume studies (Atlas `W = mini ? 28 : …`).
pub(crate) const MINI_BOX: f32 = 28.;

/// How many points a disc is sampled into.
pub(crate) const CIRCLE_SAMPLES: usize = 64;

/// The framed study at the plate's left: `box(8, 8, 96, 88, F)`.
pub(crate) const FRAME: (f32, f32, f32, f32) = (8., 8., 96., 88.);
/// The paper panel inside the frame: `box(10, 10, 92, 84, P)`.
pub(crate) const PANEL: (f32, f32, f32, f32) = (10., 10., 92., 84.);
/// One quadrant inside the panel: 46 × 42, at x = 10 for an odd form and
/// 56 for an even one, y = 10 for the companion and y = 52 for the
/// contrasting block (Atlas `box(id%2 ? 10 : 56, 10, 46, 42, B)` and
/// `box(56, 52, 46, 42, F)`).
pub(crate) const QUADRANT: (f32, f32) = (46., 42.);
pub(crate) const QUADRANT_TOP: f32 = 10.;
pub(crate) const QUADRANT_LOW: f32 = 52.;
/// The accent triangle up from the foot: `poly([[10,94],[56,94],[56,52]], Y)`.
pub(crate) const TRIANGLE: [(f32, f32); 3] = [(10., 94.), (56., 94.), (56., 52.)];
/// A `C` foot mark on the baseline edge: 12 × 6 at y = 96, the q — th at
/// x = 10 + 20q (Atlas `box(10 + q*20, 96, 12, 6, F)` for `q < cut`).
pub(crate) const FOOT: (f32, f32) = (12., 6.);
pub(crate) const FOOT_X: f32 = 10.;
pub(crate) const FOOT_STEP: f32 = 20.;
pub(crate) const FOOT_Y: f32 = 96.;

/// The form's centre down the plate and its radius: the Atlas draws it at
/// `(F odd ? 78 : 35, 31)` with radius 20 (`primary(cx, 31, 20)`).
pub(crate) const FIGURE_Y: f32 = 31.;
pub(crate) const FIGURE_RADIUS: f32 = 20.;
/// The two x positions the form takes, by `F`'s parity (PRD §41: "Shift the
/// center to x=78 for odd F and 35 otherwise").
pub(crate) const FIGURE_X_ODD: f32 = 78.;
pub(crate) const FIGURE_X_EVEN: f32 = 35.;

/// The lower disc: `disk(79, 73, 15, P)`.
pub(crate) const DISC_CENTRE: (f32, f32) = (79., 73.);
pub(crate) const DISC_RADIUS: f32 = 15.;

/// The `C` cuts of the form: the horizontal channel's 4-unit band at `y − 4`,
/// the two vertical channels at `q ∈ {−.4, .2}` of a fifth of the radius
/// across, and the circular eye at `y − .31r` of radius `.33r` (Atlas
/// `primary()`).
pub(crate) const CHANNEL_HEIGHT: f32 = 4.;
pub(crate) const CHANNEL_ACROSS: [f32; 2] = [-0.4, 0.2];
pub(crate) const CHANNEL_WIDTH: f32 = 0.2;
pub(crate) const EYE_DROP: f32 = 0.31;
pub(crate) const EYE_RADIUS: f32 = 0.33;
/// The perforated square's opening is `.62` of the form's radius, and the
/// diamond is a square of side `√2·r` turned `π/4` (Atlas `disk(x, y, r*.62,
/// P)` and `at(x, y, PI/4, () => box(-r*.71, -r*.71, 1.42*r, 1.42*r, A))`).
pub(crate) const SQUARE_OPENING: f32 = 0.62;
pub(crate) const DIAMOND_HALF: f32 = 0.71;

/// The little rule on the lower disc: `box(−15, −1.5, 30, 3, F)` turned at
/// `0.84` radians a second (Atlas `animate = t => at(79, 73, t*.84, () =>
/// box(-15, -1.5, 30, 3, F))`; PRD §41: "Spin only the little rule on the
/// lower disc").
pub(crate) const RULE: (f32, f32, f32, f32) = (-15., -1.5, 30., 3.);
pub(crate) const RULE_RATE: f64 = 0.84;

/// The folded tab's mini canvas in its own 28-unit space: the baseline
/// `box(0, 19, 28, 8, F)`, the form at `(14, 10)` radius 10, and the bites
/// `box(3 + 9q, 20, 5, 6, P)` for `q < cut`.
pub(crate) const TAB_BASELINE: (f32, f32, f32, f32) = (0., 19., 28., 8.);
pub(crate) const TAB_FIGURE: (f32, f32) = (14., 10.);
pub(crate) const TAB_RADIUS: f32 = 10.;
pub(crate) const TAB_BITE: (f32, f32) = (5., 6.);
pub(crate) const TAB_BITE_X: f32 = 3.;
pub(crate) const TAB_BITE_STEP: f32 = 9.;
pub(crate) const TAB_BITE_Y: f32 = 20.;

/// The Atlas's study stock, ink, dye and companion (volume `'f5ecd7 141419
/// e33826 163e97 ffb900'`, read as paper, ink, dye, companion and accent).
pub(crate) const STUDY_PAPER: u32 = 0x00F5_ECD7;
pub(crate) const STUDY_INK: u32 = 0x141419;
pub(crate) const STUDY_DYE: u32 = 0x00E3_3826;
pub(crate) const STUDY_COMPANION: u32 = 0x0016_3E97;
pub(crate) const STUDY_ACCENT: u32 = 0x00FF_B900;

/// How far the session's dye mixes into the study's stock and ink (Atlas
/// `volumeInk`: paper `mix(paper, dye, .18)`, ink `mix(ink, dye, .11)`).
pub(crate) const PAPER_DYE_SHARE: f32 = 0.18;
pub(crate) const INK_DYE_SHARE: f32 = 0.11;
/// How far a dark theme nudges the stock toward black (Atlas `volumeInk`:
/// `theme && [15,16,20,24,30].includes(k)` → `mix(paper, black, .062)`).
pub(crate) const DARK_THEME_NUDGE: f32 = 0.062;
/// How far the session's ink mixes into the study's dye and companion (Atlas
/// `a = mix(dark ? soft : dye, a, .14)` and `b = mix(dark ? dye : soft, b,
/// .22)`, with `dark` false for this light study).
pub(crate) const DYE_DYE_SHARE: f32 = 0.14;
pub(crate) const COMPANION_SHARE: f32 = 0.22;
/// How far the reading's third ink mixes into the study's accent (Atlas
/// `y = mix(other, y, .45)`).
pub(crate) const ACCENT_SHARE: f32 = 0.45;
/// How far the soft ink mixes the dye toward white (the Atlas `p.b` the
/// companion starts from).
pub(crate) const SOFT_SHARE: f32 = 0.52;

/// The drawing operations one expanded plate paints, at most, over every form
/// and cut: an explicit bounded proxy, not a frame time — the native frame and
/// GPU cost stays owed on #1384.
#[cfg(test)]
pub(crate) const MAX_PRIMITIVES: usize = 1 + 1 + 1 + 2 + 1 + 3 + 2 + 2 + 1 + 1;

/// How many draw operations one plate paints for `form`, `cut` and `density`:
/// the stock, frame, panel, the two quadrants, the triangle, the foot marks
/// and the form, its cut, the disc and the rule (or the tab's baseline, bites
/// and form). A bounded proxy, never a timing.
#[cfg(test)]
pub(crate) fn primitive_count(form: u8, cut: u8, density: Density) -> usize {
    let form_ops = match shape(form) {
        Shape::PerforatedSquare | Shape::Semicircle => 2,
        Shape::Circle | Shape::Triangle | Shape::Diamond => 1,
    };
    let cut_ops = match cut_of(cut) {
        Cut::Solid => 0,
        Cut::Horizontal => 1,
        Cut::Vertical => 2,
        Cut::Eye => 2,
    };
    match density {
        Density::Expanded => 1 + 1 + 1 + 2 + 1 + feet(cut) + form_ops + cut_ops + 1 + 1,
        Density::Tab => 1 + feet(cut) + form_ops + cut_ops,
    }
}

/// `F`'s clamped index: past the sheet's five forms the first is read.
pub(crate) fn clamped_form(form: u8) -> u8 {
    if form < 5 { form } else { 0 }
}

/// `C`'s clamped index: past the sheet's four cuts the solid form is read.
pub(crate) fn clamped_cut(cut: u8) -> u8 {
    if cut < 4 { cut } else { 0 }
}

/// Whether `F` shifts the form to the right-hand centre: an odd form sits at
/// x = 78, an even one at 35 (PRD §41).
pub(crate) fn is_odd(form: u8) -> bool {
    clamped_form(form) % 2 == 1
}

/// Where the form's centre stands across the plate: 78 for an odd form, 35
/// for an even one.
pub(crate) fn figure_x(form: u8) -> f32 {
    if is_odd(form) {
        FIGURE_X_ODD
    } else {
        FIGURE_X_EVEN
    }
}

/// Which of the five forms `F` draws (PRD §41: "F selects circle, triangle,
/// perforated square, semicircle or diamond").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Shape {
    /// `F` = 0: the solid circle.
    Circle,
    /// `F` = 1: the triangle, point up.
    Triangle,
    /// `F` = 2: the square with its paper opening at `.62` of the radius.
    PerforatedSquare,
    /// `F` = 3: the disc cut flat along its lower half.
    Semicircle,
    /// `F` = 4: the square turned `π/4`.
    Diamond,
}

/// The form `F` selects.
pub(crate) fn shape(form: u8) -> Shape {
    match clamped_form(form) {
        1 => Shape::Triangle,
        2 => Shape::PerforatedSquare,
        3 => Shape::Semicircle,
        4 => Shape::Diamond,
        _ => Shape::Circle,
    }
}

/// `C`'s cut of the form (PRD §41: "C leaves it solid, cuts a horizontal
/// channel, cuts two vertical channels or punches a circular eye").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Cut {
    /// `C` = 0: the solid form, no cut and no foot mark.
    Solid,
    /// `C` = 1: one horizontal channel across the form.
    Horizontal,
    /// `C` = 2: two vertical channels through it.
    Vertical,
    /// `C` = 3: a circular eye, filled in the ink and rimmed.
    Eye,
}

/// The cut `C` makes.
pub(crate) fn cut_of(cut: u8) -> Cut {
    match clamped_cut(cut) {
        1 => Cut::Horizontal,
        2 => Cut::Vertical,
        3 => Cut::Eye,
        _ => Cut::Solid,
    }
}

/// How many foot marks `C` sets on the baseline edge: one per cut above solid
/// (Atlas `for (let q = 0; q < cut; q++)`).
pub(crate) fn feet(cut: u8) -> usize {
    usize::from(clamped_cut(cut))
}

/// The `q` — th foot mark's rectangle on the expanded plate.
pub(crate) fn foot(q: usize) -> (f32, f32, f32, f32) {
    (FOOT_X + q as f32 * FOOT_STEP, FOOT_Y, FOOT.0, FOOT.1)
}

/// The companion quadrant's top-left corner: `(F odd ? 10 : 56, 10)`.
pub(crate) fn companion_quadrant(form: u8) -> (f32, f32) {
    (if is_odd(form) { 10. } else { 56. }, QUADRANT_TOP)
}

/// The `q` — th square bite in the folded tab's baseline (Atlas `box(3 + 9q,
/// 20, 5, 6, P)` for `q < cut`).
pub(crate) fn tab_bite(q: usize) -> (f32, f32, f32, f32) {
    (
        TAB_BITE_X + q as f32 * TAB_BITE_STEP,
        TAB_BITE_Y,
        TAB_BITE.0,
        TAB_BITE.1,
    )
}

/// When this process first drew a Primary plate: one clock across every window
/// and every repaint.
fn epoch() -> Instant {
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    *EPOCH.get_or_init(crate::motion::now)
}

/// The little rule's angle in radians now: zero where the plate may not
/// animate (ID-05, MT-02) and the folded tab, and `0.84·t` otherwise.
pub(crate) fn rule_angle(animates: bool, density: Density) -> f32 {
    if !animates || density != Density::Expanded {
        return 0.;
    }
    let elapsed = crate::motion::now()
        .saturating_duration_since(epoch())
        .as_secs_f64();
    (elapsed * RULE_RATE).rem_euclid(std::f64::consts::TAU) as f32
}

/// The art canvas in the expanded plate: the whole plate inside its 1 px
/// border (PRD §41).
pub(crate) fn art_box(rect: Rect) -> Rect {
    Rect::new(
        rect.left + BORDER,
        rect.top + BORDER,
        rect.width() - 2. * BORDER,
        rect.height() - 2. * BORDER,
    )
}

/// The art box in the folded tab: the 26 px study box at the tab's leading
/// inset, on the physical left in every locale (PRD §41).
pub(crate) fn tab_box(rect: Rect, metrics: Metrics) -> Rect {
    Rect::new(
        rect.left + metrics.inset,
        rect.top + (rect.height() - metrics.mark) / 2.,
        metrics.mark,
        metrics.mark,
    )
}

/// The plate's stock for a session's wash: the Atlas's `#f5ecd7` study paper
/// with 18% of the session's dye, nudged 6.2% toward black on a dark theme;
/// the stock field is the plate itself (the frame carries no separate stock).
pub(crate) fn stock(wash: Wash, mode: ColorMode, field: Field, dark: bool) -> Wash {
    let ground = match (field, mode) {
        (Field::Pale, ColorMode::Full) => paper(wash.mark, dark),
        (Field::Pale, ColorMode::Monochrome | ColorMode::Tinted) => {
            palette::blend(wash.mark, 0xffffff, 0.86)
        }
        (Field::Deep, _) => wash.ground,
    };
    Wash {
        ground,
        stock: ground,
        ..wash
    }
}

/// The study's paper for `dye`: `mix(#f5ecd7, dye, .18)`, nudged 6.2% toward
/// black on a dark theme (Atlas `volumeInk` for `k = 15`).
pub(crate) fn paper(dye: u32, dark_theme: bool) -> u32 {
    let mixed = palette::blend(STUDY_PAPER, dye, PAPER_DYE_SHARE);
    if dark_theme {
        palette::blend(mixed, 0x000000, DARK_THEME_NUDGE)
    } else {
        mixed
    }
}

/// The study's ink for `dye`: `mix(#141419, dye, .11)`.
pub(crate) fn ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    palette::blend(mode_stop(STUDY_INK, mode, hue), reading.mark, INK_DYE_SHARE)
}

/// The pigment `colour` mapped into `mode`'s ramp: unchanged in Full colour,
/// the neutral value in Monochrome and `hue`'s ramp in Tinted (VS-06).
pub(crate) fn mode_stop(colour: u32, mode: ColorMode, hue: u32) -> u32 {
    match mode {
        ColorMode::Full => colour,
        ColorMode::Monochrome => palette::neutral(colour),
        ColorMode::Tinted => palette::tinted(colour, hue),
    }
}

/// The hue a tint names: the custom colour, or the theme's accent for
/// [`Tint::Theme`], as [`palette::Wash::of`] reads it.
pub(crate) fn hue(tint: spaceport_settings::Tint, theme: &spaceport_settings::Theme) -> u32 {
    match tint {
        spaceport_settings::Tint::Custom(colour) => colour,
        spaceport_settings::Tint::Theme => theme.primary(),
    }
}

/// The soft ink: the dye mixed 52% toward white, the Atlas `p.b`.
pub(crate) fn soft(reading: Reading) -> u32 {
    palette::blend(reading.mark, 0xffffff, SOFT_SHARE)
}

/// The dyed quadrant: `mix(dye, #e33826, .14)` (Atlas `a`), with the study's
/// stop mapped into the colour mode first.
pub(crate) fn dye_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    palette::blend(reading.mark, mode_stop(STUDY_DYE, mode, hue), DYE_DYE_SHARE)
}

/// The companion quadrant: `mix(soft, #163e97, .22)` (Atlas `b`), with the
/// study's stop mapped into the colour mode first.
pub(crate) fn companion_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    palette::blend(
        soft(reading),
        mode_stop(STUDY_COMPANION, mode, hue),
        COMPANION_SHARE,
    )
}

/// The accent: `mix(third ink, #ffb900, .45)` (Atlas `y`), with the study's
/// stop mapped into the colour mode first.
pub(crate) fn accent_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    palette::blend(
        reading.contour,
        mode_stop(STUDY_ACCENT, mode, hue),
        ACCENT_SHARE,
    )
}
