// ABOUTME: Flyback's art (PRD §47): the 370 × 116 mechanical chronograph plate, its bezel, ticks, subdials and hands.
// ABOUTME: Data and plain geometry: the Atlas volume-art study, the hand angles, the inks and the folded rim.

//! Treatment 22, Flyback (PRD §47): a 370 × 116 px plate with square corners
//! (Atlas `.folio.t22{border-radius:0}` and `.folio.mini:is(…t22…)`), one of
//! the volume studies the Atlas draws in its own canvas at the plate's own
//! size (`volumeArt`, `ix = k − 15 = 6`, so the canvas is 370 × 116 with no
//! stretch).
//!
//! The expanded plate, in the Atlas's painting order: a 55-unit bezel centred
//! at (60, 58) filled with the vertical gradient `light → accent → deep →
//! accent → light`, a 52-unit paper face, a 0.9-unit inner ring at radius 48,
//! 60 ticks from radius 46 inward (`i % 5` wider and heavier: 3 × 9 in the ink
//! for the five-minute indices, 0.8 × 4 in the accent for the rest), `1 + F`
//! subdials spaced equally on radius 25 from noon (a 10-unit paper disc ringed
//! in the ink, a 7-unit dyed disc and a 1.5-unit paper stub), a 12-unit centre
//! ring in the accent, the 3-unit centre accent stub to (x + 11, y + 5) in the
//! light ink, the project name at (128, 54), the 0.7-unit rule from (129, 63)
//! to (338, 63) and the host line at (129, 88).
//!
//! `F` picks the subdial count `1 + F` and the sweep hand's rest angle
//! `-1.05 + F·1.3`; `C` sets the fixed hand's angle `0.67 + C·π/2` with `F`'s
//! 4-unit stroke. The sweep hand is the plate's only motion: a 1.5-unit hand
//! from 11 units behind the centre to 41 units ahead of it, turning 0.77 rad/s
//! about the centre, with its 4-unit accent hub and 2-unit deep pin. It is
//! drawn after the fixed hand with a narrower stroke than the fixed hand's 4
//! units, so the fixed hand stays visible where the two cross (PRD §47:
//! "Ensure the fixed hand remains visible when they cross"). The bezel, ticks, subdials and fixed
//! hand never move, so the plate reads the same at any phase, and a plate that
//! may not animate (ID-05, MT-02) stands at phase zero, `-1.05 + F·1.3`.
//!
//! The folded tab is the Atlas's 28 × 28 mini canvas scaled into the 26 px art
//! box: a 12-unit rim in the accent, `1 + F` 3.3-unit ink dots on radius 7 from
//! noon and the 2.7-unit ink fixed hand; the sweep hand is dropped entirely
//! (PRD §47: "Drop the sweep hand entirely").
//!
//! Inks follow the Atlas `volumeInk`: the plate stands on the study's own dark
//! stock `#101d29` with 28% of the session's dye blended in in Full colour (the
//! `luminance(#101d29) < .32` dark branch; `k = 21` is not in the Atlas's
//! theme-nudge list, so no theme nudge applies); the ink `F` is `#fff4d8` with
//! 11% of the dye; the dyed accent `A` is the soft ink (`mix(dye, white, .52)`)
//! mixed 14% into `#ffb462`; the gold accent `Y` mixes the reading's second ink
//! 45% into `#d6af72`; and on a dark stock the light ink is `F` and the deep
//! ink is the paper. The Atlas `volumeInk` also derives a companion `b`
//! (`mix(dye, #80e0ee, .22)`); this treatment's drawing reads no `b` stop.
//! In Mono and Tinted the study's fixed stops are mapped through the shared
//! palette's own ramps (`palette::neutral` and `palette::tinted`) before the
//! blends, so Mono stays neutral and Tinted stays on one ramp while the
//! reading's dye, second ink and stock come from [`palette::Reading`]. The
//! plate is always dark in both themes, so [`Field::Deep`] is its field, and
//! the host line takes the shared text path's muted ink rather than the
//! Atlas's `lum(A) < .32` detail colour, as every other treatment does.

use std::sync::OnceLock;
use std::time::Instant;

use spaceport_settings::contrast::luminance;
use spaceport_settings::{ColorMode, Theme, Tint};

#[cfg(test)]
use super::display::Density;
use super::display::Metrics;
use super::measure::Rect;
use super::palette::{self, Field, Reading, Wash};

/// The painted plate — the bezel, ticks, subdials, hands and folded rim —
/// lives beside this file in `paint.rs`, so the model here holds no GPUI type.
mod paint;

pub(crate) use paint::body;

/// The treatment ID Flyback draws (PRD §47).
pub(crate) const TREATMENT: u8 = 22;

/// The size the project line is shaped at, against the body's `text_size`:
/// the Atlas draws the project name at 32 px and the host line at 17 px on the
/// 370 px plate (Atlas `type(name, 128, 54, 32, 'Bod', F, 205)` and
/// `mono(detail, 129, 88, 17)`), 1.8824 times the body.
pub(crate) const PROJECT_SCALE: f32 = 1.8824;

/// The room the text column takes from the plate's leading edge: the Atlas
/// sets the project name at x = 128 and the rule one unit further in.
pub(crate) const TEXT_LEAD: f32 = 128.;

/// The room the expanded plate keeps clear at its trailing edge: the Atlas
/// rule ends at x = 338 on the 370 px plate.
pub(crate) const TEXT_TRAIL: f32 = PLATE_WIDTH - 338.;

/// The padding the expanded plate keeps above and below its two lines when it
/// grows, so a plate grown for larger text never clips them (AX-02).
pub(crate) const V_PAD: f32 = 12.;

/// The plate's 1 px border, which insets the art canvas.
pub(crate) const BORDER: f32 = 1.;

/// Flyback's expanded plate: 370 × 116, square corners, a 10 px line gap and
/// no mark beside the text, because the watch is the plate's own canvas (PRD
/// §47). The width is fixed, so the narrowest and widest plates are one.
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

/// Flyback's folded tab: 32 px tall, square corners, with the Atlas's 28 × 28
/// mini canvas drawn in the 26 px art box that leads the initials, host,
/// ordinal and code (PRD §47).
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
/// (Atlas `W = mini ? 28 : info[4]`, `info = [.., 370, 116]`), so one unit is
/// one logical pixel and there is nothing to stretch.
pub(crate) const PLATE_WIDTH: f32 = 370.;
pub(crate) const PLATE_HEIGHT: f32 = 116.;
pub(crate) const CANVAS_WIDTH: f32 = PLATE_WIDTH;
pub(crate) const CANVAS_HEIGHT: f32 = PLATE_HEIGHT;

/// The Atlas's mini canvas for the volume studies (Atlas `W = mini ? 28 : …`).
pub(crate) const MINI_BOX: f32 = 28.;

/// The watch's centre and the radii of its stacked discs (Atlas
/// `disk(60,58,55,…); disk(60,58,52,P); disk(60,58,48,null,Y,.9)`).
pub(crate) const CENTRE: (f32, f32) = (60., 58.);
pub(crate) const BEZEL_RADIUS: f32 = 55.;
pub(crate) const FACE_RADIUS: f32 = 52.;
pub(crate) const INNER_RING_RADIUS: f32 = 48.;
pub(crate) const INNER_RING_STROKE: f32 = 0.9;

/// The bezel's vertical gradient over the plate's own height: `gradient(0,1,
/// 0,116,L,Y,D,Y,L)`, laid out in [`BEZEL_SEGMENTS`] annular strips so the
/// disc follows the stops without a multi-stop gradient.
pub(crate) const GRADIENT_TOP: f32 = 1.;
pub(crate) const GRADIENT_BOTTOM: f32 = 116.;
pub(crate) const BEZEL_SEGMENTS: usize = 64;

/// The 60 ticks on the face: their near rim at radius 46, the five-minute
/// indices every fifth tick, and the two sizes (Atlas `box(i%5 ? -.4 : -1.5,
/// -46, i%5 ? .8 : 3, i%5 ? 4 : 9, i%5 ? Y : F)`).
pub(crate) const TICKS: usize = 60;
pub(crate) const TICK_MAJOR_EVERY: usize = 5;
pub(crate) const TICK_REACH: f32 = 46.;
pub(crate) const TICK_MINOR: (f32, f32) = (0.8, 4.);
pub(crate) const TICK_MAJOR: (f32, f32) = (3., 9.);

/// The subdials: `1 + F` of them on radius 25 from noon, a 10-unit paper disc
/// ringed in the ink, a 7-unit dyed disc and a paper stub from the centre to
/// `(4, −4)` in the subdial's own frame (Atlas `disk(0,-25,10,P,F,1);
/// disk(0,-25,7,A); ln(0,-25,4,-29,P,1.5)`).
pub(crate) const SUBDIAL_RADIUS: f32 = 25.;
pub(crate) const SUBDIAL_DISC: f32 = 10.;
pub(crate) const SUBDIAL_DYE: f32 = 7.;
pub(crate) const SUBDIAL_RING: f32 = 1.;
pub(crate) const SUBDIAL_STUB: (f32, f32) = (4., -4.);
pub(crate) const SUBDIAL_STUB_STROKE: f32 = 1.5;

/// The centre: a 12-unit accent ring, the accent stub to `(x + 11, y + 5)` in
/// the light ink at 3 units, and the fixed hand of `C` (Atlas `disk(x,y,12,
/// null,Y,.5); ln(x,y,x+11,y+5,L,3); at(x,y,.67+cut*PI/2, () =>
/// ln(0,0,42,0,F,4))`).
pub(crate) const CENTRE_RING: f32 = 12.;
pub(crate) const CENTRE_RING_STROKE: f32 = 0.5;
pub(crate) const CENTRE_STUB: (f32, f32) = (11., 5.);
pub(crate) const CENTRE_STUB_STROKE: f32 = 3.;
pub(crate) const FIXED_HAND_START: f32 = 0.67;
pub(crate) const FIXED_HAND_TURN: f32 = std::f32::consts::FRAC_PI_2;
pub(crate) const FIXED_HAND_LENGTH: f32 = 42.;
pub(crate) const FIXED_HAND_STROKE: f32 = 4.;

/// The sweep hand: `ln(0,11,0,-41,…)` turned `-1.05 + F·1.3 + t·0.77`, its
/// 4-unit accent hub and 2-unit deep pin drawn over its root, and the
/// luminance below which the Atlas draws it in the ink instead of the dye
/// (Atlas `lum(A) < .24 ? F : A`).
pub(crate) const SWEEP_START: f32 = -1.05;
pub(crate) const SWEEP_FORM_STEP: f32 = 1.3;
pub(crate) const SWEEP_RATE: f64 = 0.77;
pub(crate) const SWEEP_TAIL: f32 = 11.;
pub(crate) const SWEEP_TIP: f32 = -41.;
pub(crate) const SWEEP_STROKE: f32 = 1.5;
pub(crate) const SWEEP_HUB: f32 = 4.;
pub(crate) const SWEEP_PIN: f32 = 2.;
pub(crate) const SWEEP_DARK: f32 = 0.24;

/// The rule under the project name: `ln(129, 63, 338, 63, Y, .7)`, set one
/// unit in from the text lead and 2 px under the project box, which is the
/// Atlas's 9-unit drop from the 32-unit baseline.
pub(crate) const RULE_LEAD: f32 = 1.;
pub(crate) const RULE_WIDTH: f32 = 338. - 129.;
pub(crate) const RULE_STROKE: f32 = 0.7;
pub(crate) const RULE_GAP: f32 = 2.;

/// The folded tab's mini rim in its own 28-unit space: `disk(14,14,12,null,Y,2)`
/// with `1 + F` 3.3-unit ink dots on radius 7 from noon and the 12-unit ink
/// fixed hand at 2.7 units (Atlas mini `case 6`).
pub(crate) const TAB_CENTRE: (f32, f32) = (14., 14.);
pub(crate) const TAB_RIM_RADIUS: f32 = 12.;
pub(crate) const TAB_RIM_STROKE: f32 = 2.;
pub(crate) const TAB_DOT_ORBIT: f32 = 7.;
pub(crate) const TAB_DOT_RADIUS: f32 = 3.3;
pub(crate) const TAB_HAND_LENGTH: f32 = 12.;
pub(crate) const TAB_HAND_STROKE: f32 = 2.7;

/// The Atlas's volume study palette for `k = 21`, in the table's order: paper,
/// ink, a, b and y (`'101d29 fff4d8 ffb462 80e0ee d6af72'`).
pub(crate) const STUDY_PAPER: u32 = 0x0010_1D29;
pub(crate) const STUDY_INK: u32 = 0x00FF_F4D8;
pub(crate) const STUDY_A: u32 = 0x00FF_B462;
/// The companion stop the Atlas volume model derives; Flyback's drawing reads
/// no `b` stop (`volumeArt` `ix === 6`), so only the model proof reads it.
#[cfg(test)]
pub(crate) const STUDY_B: u32 = 0x0080_E0EE;
pub(crate) const STUDY_Y: u32 = 0x00D6_AF72;

/// How far the session's dye mixes into the study's stock and ink (Atlas
/// `volumeInk`: paper `mix(paper, dye, .28)` on the dark stock, ink
/// `mix(ink, dye, .11)`).
pub(crate) const PAPER_DYE_SHARE: f32 = 0.28;
pub(crate) const INK_DYE_SHARE: f32 = 0.11;
/// How far the soft ink mixes the dye toward white (Atlas `p.b`).
pub(crate) const SOFT_SHARE: f32 = 0.52;
/// How far the session's inks mix into the study's stops (Atlas `volumeInk` on
/// the dark stock: `a = mix(soft, a, .14)`, `b = mix(dye, b, .22)`,
/// `y = mix(other, y, .45)`).
pub(crate) const A_SHARE: f32 = 0.14;
/// How far the companion `b` mixes the dye into [`STUDY_B`]; read only by the
/// model proof, as the drawing paints no `b` stop.
#[cfg(test)]
pub(crate) const B_SHARE: f32 = 0.22;
pub(crate) const Y_SHARE: f32 = 0.45;

/// The drawing operations one expanded plate paints, at most, over every form
/// and cut: the bezel strips, the face and inner ring, 60 ticks, five
/// subdials of four operations each, the centre ring and stub, the fixed and
/// sweep hands with their two centre discs. An explicit bounded proxy, not a
/// frame time — the native frame and GPU cost stays owed on #1384.
#[cfg(test)]
pub(crate) const MAX_PRIMITIVES: usize =
    BEZEL_SEGMENTS + 1 + 1 + TICKS + 5 * (2 + 1 + 1) + 1 + 1 + 1 + 1 + 1 + 1;

/// How many draw operations one plate paints for `form` and `density`: the
/// bezel, the face and inner ring, the 60 ticks, `1 + F` subdials, the centre
/// ring and stub, and the hands with their centre discs (or the tab's rim,
/// dots and fixed hand). A bounded proxy, never a timing.
#[cfg(test)]
pub(crate) fn primitive_count(form: u8, density: Density) -> usize {
    let subdials = subdials(form);
    match density {
        Density::Expanded => {
            BEZEL_SEGMENTS + 1 + 1 + TICKS + subdials * (2 + 1 + 1) + 1 + 1 + 1 + 1 + 1 + 1
        }
        Density::Tab => 1 + subdials + 1,
    }
}

/// `F`'s clamped index: past the volume sheet's five forms the first is read.
pub(crate) fn clamped_form(form: u8) -> u8 {
    if form < 5 { form } else { 0 }
}

/// `C`'s clamped index: past the sheet's four cuts the solid hand is read.
pub(crate) fn clamped_cut(cut: u8) -> u8 {
    if cut < 4 { cut } else { 0 }
}

/// How many subdials `F` draws: `1 + F` (PRD §47).
pub(crate) fn subdials(form: u8) -> usize {
    1 + usize::from(clamped_form(form))
}

/// The turn the `j` — th subdial sits at, clockwise from noon: `TAU·j/(F+1)`.
pub(crate) fn subdial_turn(form: u8, j: usize) -> f32 {
    std::f32::consts::TAU * j as f32 / subdials(form) as f32
}

/// The `j` — th subdial's centre: `SUBDIAL_RADIUS` from the watch centre,
/// clockwise from noon (Atlas `at(x,y,TAU*j/(id+1), () => disk(0,-25,…))`).
pub(crate) fn subdial_centre(form: u8, j: usize) -> (f32, f32) {
    let turn = subdial_turn(form, j);
    (
        CENTRE.0 + SUBDIAL_RADIUS * turn.sin(),
        CENTRE.1 - SUBDIAL_RADIUS * turn.cos(),
    )
}

/// The `j` — th subdial's paper stub, from its centre to its own `(4, −4)`
/// turned with the subdial (Atlas `ln(0,-25,4,-29,P,1.5)`).
pub(crate) fn subdial_stub(form: u8, j: usize) -> [(f32, f32); 2] {
    let turn = subdial_turn(form, j);
    let centre = subdial_centre(form, j);
    let (sin, cos) = turn.sin_cos();
    let offset = (
        SUBDIAL_STUB.0 * cos - SUBDIAL_STUB.1 * sin,
        SUBDIAL_STUB.0 * sin + SUBDIAL_STUB.1 * cos,
    );
    [centre, (centre.0 + offset.0, centre.1 + offset.1)]
}

/// One tick on the face: whether it is a heavier five-minute index and its
/// four corners in the plate's own pixels (Atlas `box(i%5 ? -.4 : -1.5, -46,
/// i%5 ? .8 : 3, i%5 ? 4 : 9, i%5 ? Y : F)` turned `TAU·i/60` about the
/// centre).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Tick {
    /// Whether this is one of the twelve heavier indices (`i % 5 == 0`).
    pub(crate) major: bool,
    /// The four corners, clockwise from the near-rim upper corner.
    pub(crate) corners: [(f32, f32); 4],
}

/// The `i` — th of the 60 ticks, clockwise from noon.
pub(crate) fn tick(i: usize) -> Tick {
    let major = i.is_multiple_of(TICK_MAJOR_EVERY);
    let (width, height) = if major { TICK_MAJOR } else { TICK_MINOR };
    let left = -width / 2.;
    let corners = [
        (left, -TICK_REACH),
        (left + width, -TICK_REACH),
        (left + width, -TICK_REACH + height),
        (left, -TICK_REACH + height),
    ];
    let (sin, cos) = (std::f32::consts::TAU * i as f32 / TICKS as f32).sin_cos();
    Tick {
        major,
        corners: corners.map(|(x, y)| (CENTRE.0 + x * cos - y * sin, CENTRE.1 + x * sin + y * cos)),
    }
}

/// The fixed hand's angle for `C`: `0.67 + C·π/2` radians, clockwise from +x
/// (PRD §47).
pub(crate) fn fixed_hand_angle(cut: u8) -> f32 {
    FIXED_HAND_START + f32::from(clamped_cut(cut)) * FIXED_HAND_TURN
}

/// The fixed hand on the expanded plate: from the centre to `length` units
/// along `C`'s angle (Atlas `at(x,y,angle, () => ln(0,0,42,0,F,4))`).
pub(crate) fn fixed_hand(cut: u8) -> [(f32, f32); 2] {
    let angle = fixed_hand_angle(cut);
    [
        CENTRE,
        (
            CENTRE.0 + FIXED_HAND_LENGTH * angle.cos(),
            CENTRE.1 + FIXED_HAND_LENGTH * angle.sin(),
        ),
    ]
}

/// The sweep hand's angle for `form` at `elapsed` seconds: `-1.05 + F·1.3 +
/// t·0.77`, with the elapsed turn reduced to one turn in `f64` before the cast
/// (PRD §47).
pub(crate) fn sweep_angle(form: u8, elapsed: f64) -> f32 {
    let base = SWEEP_START + f32::from(clamped_form(form)) * SWEEP_FORM_STEP;
    let turn = (elapsed * SWEEP_RATE) % std::f64::consts::TAU;
    base + turn as f32
}

/// When this process first drew a Flyback plate: one clock across every window
/// and every repaint.
fn epoch() -> Instant {
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    *EPOCH.get_or_init(crate::motion::now)
}

/// The sweep hand's angle now: the rest angle `-1.05 + F·1.3` where the plate
/// may not animate (ID-05, MT-02), and the turning angle otherwise.
pub(crate) fn phase(animates: bool, form: u8) -> f32 {
    if !animates {
        return SWEEP_START + f32::from(clamped_form(form)) * SWEEP_FORM_STEP;
    }
    let elapsed = crate::motion::now()
        .saturating_duration_since(epoch())
        .as_secs_f64();
    sweep_angle(form, elapsed)
}

/// The sweep hand at `angle`: its tail `SWEEP_TAIL` units behind the centre
/// and its tip `SWEEP_TIP` ahead, on the noon axis turned clockwise (Atlas
/// `at(x,y,angle, () => ln(0,11,0,-41,…))`).
pub(crate) fn sweep_hand(angle: f32) -> [(f32, f32); 2] {
    let (sin, cos) = angle.sin_cos();
    let at = |y: f32| (CENTRE.0 - y * sin, CENTRE.1 + y * cos);
    [at(SWEEP_TAIL), at(SWEEP_TIP)]
}

/// The folded tab's `q` — th dot: on `TAB_DOT_ORBIT` from noon about
/// `TAB_CENTRE` (Atlas mini `disk(14 + 7*sin(q*TAU/(id+1)), 14 −
/// 7*cos(q*TAU/(id+1)), 3.3, F)`).
pub(crate) fn tab_dot_centre(form: u8, q: usize) -> (f32, f32) {
    let turn = subdial_turn(form, q);
    (
        TAB_CENTRE.0 + TAB_DOT_ORBIT * turn.sin(),
        TAB_CENTRE.1 - TAB_DOT_ORBIT * turn.cos(),
    )
}

/// The folded tab's fixed hand: from `TAB_CENTRE` to `TAB_HAND_LENGTH` units
/// along `C`'s angle (Atlas mini `ln(14, 14, 14 + 12*cos(angle), 14 +
/// 12*sin(angle), F, 2.7)`).
pub(crate) fn tab_hand(cut: u8) -> [(f32, f32); 2] {
    let angle = fixed_hand_angle(cut);
    [
        TAB_CENTRE,
        (
            TAB_CENTRE.0 + TAB_HAND_LENGTH * angle.cos(),
            TAB_CENTRE.1 + TAB_HAND_LENGTH * angle.sin(),
        ),
    ]
}

/// The `index` — th of the [`BEZEL_SEGMENTS`] annular strips the bezel is laid
/// in, in the plate's own pixels: the outer radius 55 and inner radius 52 at
/// the strip's two angles.
pub(crate) fn bezel_segment(index: usize) -> [(f32, f32); 4] {
    let step = std::f32::consts::TAU / BEZEL_SEGMENTS as f32;
    let (a0, a1) = (step * index as f32, step * (index + 1) as f32);
    let at = |radius: f32, angle: f32| {
        (
            CENTRE.0 + radius * angle.cos(),
            CENTRE.1 + radius * angle.sin(),
        )
    };
    [
        at(BEZEL_RADIUS, a0),
        at(BEZEL_RADIUS, a1),
        at(FACE_RADIUS, a1),
        at(FACE_RADIUS, a0),
    ]
}

/// The sheet y at which strip `index`'s gradient is sampled: the mid radius
/// 53.5 at the strip's mid angle.
pub(crate) fn bezel_mid_y(index: usize) -> f32 {
    let mid = std::f32::consts::TAU * (index as f32 + 0.5) / BEZEL_SEGMENTS as f32;
    CENTRE.1 + (BEZEL_RADIUS + FACE_RADIUS) / 2. * mid.sin()
}

/// The bezel gradient at sheet `y`: the five stops `light → accent → deep →
/// accent → light` evenly spaced over [`GRADIENT_TOP`]`..`[`GRADIENT_BOTTOM`]
/// (Atlas `gradient(0, 1, 0, 116, L, Y, D, Y, L)`).
pub(crate) fn bezel_colour(y: f32, light: u32, accent: u32, deep: u32) -> u32 {
    let t = ((y - GRADIENT_TOP) / (GRADIENT_BOTTOM - GRADIENT_TOP)).clamp(0., 1.);
    let quarter = t / 0.25;
    if quarter <= 1. {
        palette::blend(light, accent, quarter)
    } else if quarter <= 2. {
        palette::blend(accent, deep, quarter - 1.)
    } else if quarter <= 3. {
        palette::blend(deep, accent, quarter - 2.)
    } else {
        palette::blend(accent, light, quarter - 3.)
    }
}

/// The study's paper for `dye` in Full colour: `mix(#101d29, dye, .28)` (Atlas
/// `volumeInk` on the dark stock; no theme nudge applies to `k = 21`).
pub(crate) fn paper(dye: u32) -> u32 {
    palette::blend(STUDY_PAPER, dye, PAPER_DYE_SHARE)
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
pub(crate) fn hue(tint: Tint, theme: &Theme) -> u32 {
    match tint {
        Tint::Custom(colour) => colour,
        Tint::Theme => theme.primary(),
    }
}

/// The soft ink: the dye mixed 52% toward white, the Atlas `p.b`.
pub(crate) fn soft(reading: Reading) -> u32 {
    palette::blend(reading.mark, 0xffffff, SOFT_SHARE)
}

/// The study's ink `F` for `reading` in `mode`: `mix(#fff4d8, dye, .11)`,
/// with the study's ink stop mapped into the colour mode first.
pub(crate) fn ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    palette::blend(mode_stop(STUDY_INK, mode, hue), reading.mark, INK_DYE_SHARE)
}

/// The dyed accent `A` the subdials and a pale sweep hand take: `mix(soft,
/// #ffb462, .14)` on the dark stock, with the study's stop mapped into the
/// colour mode first.
pub(crate) fn dye_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    palette::blend(soft(reading), mode_stop(STUDY_A, mode, hue), A_SHARE)
}

/// The companion ink `B` the Atlas volume model derives despite Flyback
/// painting no `b` stop: `mix(dye, #80e0ee, .22)` on the dark stock.
#[cfg(test)]
pub(crate) fn companion_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    palette::blend(reading.mark, mode_stop(STUDY_B, mode, hue), B_SHARE)
}

/// The gold accent `Y` the bezel's shoulders, the rings, the minor ticks, the
/// rule and the sweep hub take: `mix(second ink, #d6af72, .45)`, with the
/// study's stop mapped into the colour mode first.
pub(crate) fn accent_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    palette::blend(reading.contour, mode_stop(STUDY_Y, mode, hue), Y_SHARE)
}

/// The light ink `L`: on the dark stock it is the study's ink `F`.
pub(crate) fn light(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    ink(reading, mode, hue)
}

/// The deep ink `D`: on the dark stock it is the study's paper, the reading's
/// stock.
pub(crate) fn deep(reading: Reading) -> u32 {
    reading.ground
}

/// The sweep hand's ink: the dyed accent where it is light enough to read, and
/// the study's ink where the Atlas's `lum(A) < .24` rule sends it (PRD §47:
/// "Ensure the fixed hand remains visible when they cross").
pub(crate) fn sweep_ink(reading: Reading, mode: ColorMode, hue: u32) -> u32 {
    let dye = dye_ink(reading, mode, hue);
    if luminance(dye) < SWEEP_DARK {
        ink(reading, mode, hue)
    } else {
        dye
    }
}

/// The plate's stock for a session's wash, before AX-02's contrast pass: the
/// Atlas `volumeInk` for `k = 21` stands on its own dark paper in Full colour
/// (`mix(#101d29, dye, .28)`), and keeps the shared model's mapped deep ground
/// in Mono and Tinted. The stock field is the plate itself: the watch leaves
/// the stock showing around it.
pub(crate) fn stock(wash: Wash, mode: ColorMode, field: Field) -> Wash {
    let ground = match (field, mode) {
        (Field::Deep, ColorMode::Full) => paper(wash.mark),
        (Field::Deep, ColorMode::Monochrome | ColorMode::Tinted) => wash.ground,
        (Field::Pale, _) => wash.ground,
    };
    Wash {
        ground,
        stock: ground,
        ..wash
    }
}

/// The art canvas in the expanded plate: the whole plate inside its 1 px
/// border (PRD §47).
pub(crate) fn art_box(rect: Rect) -> Rect {
    Rect::new(
        rect.left + BORDER,
        rect.top + BORDER,
        rect.width() - 2. * BORDER,
        rect.height() - 2. * BORDER,
    )
}

/// The art box in the folded tab: the 26 px watch box at the tab's leading
/// inset, on the physical left in every locale (PRD §47).
pub(crate) fn tab_box(rect: Rect, metrics: Metrics) -> Rect {
    Rect::new(
        rect.left + metrics.inset,
        rect.top + (rect.height() - metrics.mark) / 2.,
        metrics.mark,
        metrics.mark,
    )
}

/// Where one plate's watch stands, in the plate's own pixels: the canvas
/// origin and one sheet unit across and down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Frame {
    /// The canvas origin across the plate.
    pub(crate) x: f32,
    /// The canvas origin down the plate.
    pub(crate) y: f32,
    /// One sheet unit across and down, in logical pixels.
    pub(crate) u: f32,
}

impl Frame {
    /// The expanded plate's frame: the plate's own 370 × 116 canvas at one unit
    /// per plate pixel, centred vertically when a plate has grown for larger
    /// text (AX-02).
    pub(crate) fn expanded(area: Rect) -> Self {
        let u = area.width() / CANVAS_WIDTH;
        let sheet = CANVAS_HEIGHT * u;
        Self {
            x: area.left,
            y: area.top + (area.height() - sheet) / 2.,
            u,
        }
    }

    /// The folded tab's frame: the Atlas's 28 × 28 mini canvas drawn into the
    /// 26 px art box at one scale, one unit being `mark / MINI_BOX` logical
    /// pixels.
    pub(crate) fn tab(metrics: Metrics) -> Self {
        Self {
            x: 0.,
            y: 0.,
            u: metrics.mark / MINI_BOX,
        }
    }

    /// This frame moved to the canvas origin `(ox, oy)`.
    pub(crate) fn at(self, ox: f32, oy: f32) -> Self {
        Self {
            x: self.x + ox,
            y: self.y + oy,
            ..self
        }
    }

    /// A sheet point in the window's pixels.
    pub(crate) fn point(&self, x: f32, y: f32) -> (f32, f32) {
        (self.x + x * self.u, self.y + y * self.u)
    }
}
