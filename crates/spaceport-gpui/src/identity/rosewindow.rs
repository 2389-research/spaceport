// ABOUTME: Rose Window's art (PRD §39): the stained-glass rosette, its sectors, facets, spokes, bosses and folded silhouette.
// ABOUTME: Data and plain geometry: the disc, facets, lead lines, spokes, bosses, folded hub and the Atlas inks.

//! Treatment 14, Rose Window (PRD §39): a 370 × 111 px plate whose leading end
//! is a 56 px pill and whose trailing corners are 5 px (Atlas `.t13:not(.mini)
//! { width: 370px; height: 111px; border-radius: 56px 5px 5px 56px }`), the
//! project and host column starting 33% in from the plate's leading edge (Atlas
//! `.t13:not(.mini) .main { left: 33% }`) with a 10 px line gap (the
//! `.more:not(.mini) .main { gap: 10px }` rule it inherits), and the stained
//! glass drawn in the sheet's 380 × 108 canvas stretched over the plate (Atlas
//! `device()`: `k === 13`, `w = 380`, `h = 108`).
//!
//! The sheet's construction, in the Atlas's painting order: a 50-unit disc
//! about (57, 54) filled `mix(dye, black, .68)` and rimmed `mix(dye, white,
//! .77)` at 1.2 units; then, for each of `F`'s sectors (`[5, 8, 4, 13, 6]`),
//! two halves at the sector angle `z = j·τ/n + F·0.2` and the mid angles
//! `z ± π/n`, each half carrying a main facet `(r 8 at z, r 29 at the mid, r 47
//! at z, r 24 at z)` and an outer facet `(r 29 at the mid, r 47 at z, r 47 at
//! the mid)`, separated by opaque lead lines in the plate's ground (`1.45`
//! units round the main facet, `1.1` round the outer); a `2n`-point spoke star
//! between radii 10 and 21 filled in the highlight and edged in the dark ink at
//! 1.4 units; the boss `C` chooses from `[4, 14, 17, 6]` filled in the dark
//! ink, `C = 2`'s 9-unit highlight opening and `C = 3`'s highlight ring of
//! radius 41 stroked 6 units (PRD §39: "Separate dye, companion ink and
//! highlights with opaque lead lines").
//!
//! The folded tab draws the same glass in the sheet's 26 × 26 mini canvas
//! through `scale(.24, .24)` and `translate(-5, 0)`, so the disc about (57, 54)
//! lands at (12.48, 12.96) with radius 12 inside the tab's 26 px box and its
//! spoke star reaches radius 28. Above the glass the tab reinforces the petal
//! silhouette: a `2n`-point star between radii 14 and 38 at −1.57 radians whose
//! fill and stroke alternate by `C`'s parity (`C = 0` deep fill and highlight
//! stroke, `C = 1` the reverse), and then redraws the hub above it: `C = 1`'s
//! 15-unit dark boss rimmed in the highlight, `C = 2`'s 19-unit highlight boss
//! rimmed in the dark ink around a 9-unit dark centre that reverses the
//! expanded hollow boss, and `C = 3`'s 44-unit highlight ring stroked 8 units
//! (PRD §39: "Redraw the hub above the petals, reversing the hollow centre in
//! the tab").
//!
//! `F` chooses the sector count `[5, 8, 4, 13, 6]` and turns the whole rosette
//! by `F·0.2` radians; `C` chooses the hub from `[4, 14, 17, 6]`. `D` is not
//! read: the sheet draws this treatment from `F` and `C` alone.
//!
//! The plate is always deep. The Atlas `newInk` sets `dark = [7,8,9,13]
//! .includes(k) || theme === 1 && ![6,11,14].includes(k)`; for `k = 13` the
//! first list holds it, so `dark` is true in both themes and the plate stands
//! on [`Field::Deep`](super::palette::Field::Deep) whichever theme the window
//! is in. Every ink is derived from the reading's contrasted dye: the dark ink
//! `deep = mix(dye, black, .68)` fills the disc, edges the spoke star and fills
//! the boss; the highlight `light = mix(dye, white, .77)` rims the disc, fills
//! the spoke star and the outer highlight facets, and draws the opening, the
//! ring and the folded hub; the companion ink `soft = mix(dye, white, .52)` is
//! the Atlas `p.b` the resting facet blends toward; the hot main facet takes
//! the reading's second ink (the Atlas `p.c`) in Full colour, re-inked against
//! the ground at AX-02's graphic floor so the lead lines always read, and the
//! Atlas's `mix(a, b, .42)` in Mono and Tinted; and the lead lines are the
//! reading's ground at full opacity (the Atlas `bg`).
//!
//! The sheet's `newInk` mixes the mapped dye 85% to black on the deep ground in
//! Mono and Tinted where the shared model's deep ground is 74%; the shared
//! ground stands, as it does for Relief, Departures and Waterfall. The heading
//! and the host row keep the shared text inks, as Relief, Departures and
//! Waterfall do, so the Atlas `.t13 .host { color: var(--bright) }` never takes
//! the host below AX-02's text floor.
//!
//! Only the companion facets read a clock: their fill blends the dye toward the
//! companion ink at `0.55 + 0.42·sin(0.7·t + z)`, so brightness moves gently
//! while the leadwork, the sectors, the spokes, the disc and the boss stay
//! fixed (PRD §39: "Vary facet brightness gently while the leadwork stays
//! fixed"). A plate that may not animate (ID-05, MT-02) and the folded tab
//! stand at phase zero. Nothing here reads a clock, a title or a list position
//! to decide a form: every constant is PRD §39's or the Atlas's, and the pure
//! functions that read them are pinned by `tests/rosewindow*.rs` without a
//! window. The painter is `rosewindow/paint.rs`.

use std::sync::OnceLock;
use std::time::Instant;

use spaceport_settings::ColorMode;
use spaceport_settings::contrast::ink_on_chrome;

use super::display::Metrics;
use super::measure::Rect;
use super::palette::{self, GRAPHIC_CONTRAST, Reading};

/// The painted plate — the disc, the facets, the spoke star, the boss and the
/// folded silhouette and hub — lives beside this file in `paint.rs`, so the
/// model here holds no GPUI type.
mod paint;

pub(crate) use paint::body;

/// The treatment ID Rose Window draws (PRD §39).
pub(crate) const TREATMENT: u8 = 14;

/// The size the project line is shaped at, against the body's `text_size`: the
/// Atlas draws it `8.4cqw` on the 370 px plate (31.08 px) against the sheet's
/// `4.3cqw` host (15.91 px), 1.9535 times the body (Atlas `.t13 .project` and
/// `.more .host`).
pub(crate) const PROJECT_SCALE: f32 = 1.9535;

/// The room the text column takes from the plate's leading edge: the Atlas
/// `.t13:not(.mini) .main { left: 33% }` rule on the 370 px plate.
const LEAD_SHARE: f32 = 0.33;
pub(crate) const TEXT_LEAD: f32 = PLATE_WIDTH * LEAD_SHARE;

/// The room the expanded plate keeps clear at its trailing edge: the anchor's
/// own 12 px, so the fitted project and host line never run into the 5 px
/// corner.
pub(crate) const TEXT_TRAIL: f32 = 12.;

/// The padding the expanded plate keeps above and below its two lines when it
/// grows, so a plate grown for larger text never clips them (AX-02).
pub(crate) const V_PAD: f32 = 12.;

/// The plate's 1 px border, which insets the art canvas.
pub(crate) const BORDER: f32 = 1.;

/// Rose Window's expanded plate: 370 × 111, a 56 px leading pill and 5 px
/// trailing corners, a 10 px line gap and no mark beside the text, because the
/// stained-glass rosette is the plate's own canvas (PRD §39). The width is
/// fixed, so the narrowest and widest plates are one.
pub(crate) const EXPANDED: Metrics = Metrics {
    corners_bottom_right: 5.,
    corners_left: 56.,
    corners_right: 5.,
    gap: 10.,
    height: PLATE_HEIGHT,
    inset: TEXT_LEAD,
    mark: 0.,
    mark_gap: 0.,
    narrowest: PLATE_WIDTH,
    width: PLATE_WIDTH,
    widest: PLATE_WIDTH,
};

/// Rose Window's folded tab: 32 px tall, the app's 6 px control radius, with
/// the sheet's 26 × 26 rosette box leading the initials, host, ordinal and code
/// (PRD §39: "Center the rosette at 26 px").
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
/// §39): 380 × 108, stretched over the 370 × 111 plate.
pub(crate) const CANVAS_WIDTH: f32 = 380.;
pub(crate) const CANVAS_HEIGHT: f32 = 108.;
/// The plate the sheet canvas lands on (PRD §39).
pub(crate) const PLATE_WIDTH: f32 = 370.;
pub(crate) const PLATE_HEIGHT: f32 = 111.;

/// The folded tab's 26 × 26 art box: the sheet's mini `device()` canvas drawn
/// at one unit per logical pixel (the Atlas `.more.mini .device` CSS box is
/// 23 × 22), matching Departures', Waterfall's, Ex Libris's, Gridline's and
/// Truss's boxes.
pub(crate) const TAB_BOX: f32 = 26.;

/// The rosette's centre in the sheet's canvas (PRD §39: "Center a 50-unit
/// stained-glass disc at (57,54)").
pub(crate) const CENTRE: (f32, f32) = (57., 54.);
/// The disc's radius and the highlight rim it carries (Atlas `disk(57, 54, 50,
/// deep, light, 1.2)`).
pub(crate) const DISC_RADIUS: f32 = 50.;
pub(crate) const DISC_STROKE: f32 = 1.2;

/// How many points a disc or ring is sampled into.
pub(crate) const CIRCLE_SAMPLES: usize = 64;

/// `F`'s five sector counts (PRD §39: "F sets [5,8,4,13,6] sectors").
pub(crate) const SECTORS: [usize; 5] = [5, 8, 4, 13, 6];
/// The whole rosette turns `F·0.2` radians (Atlas `z = j*TAU/n + id*.2`).
pub(crate) const SECTOR_TURN: f32 = 0.2;

/// The main facet's inner and outer radii, its mid-angle radius and the
/// collinear radial point the Atlas lists (Atlas `point(57,54,8,z)`,
/// `point(57,54,29,i)`, `point(57,54,47,z)`, `point(57,54,24,z)`).
pub(crate) const INNER_RADIUS: f32 = 8.;
pub(crate) const MID_RADIUS: f32 = 29.;
pub(crate) const OUTER_RADIUS: f32 = 47.;
pub(crate) const RADIAL_RADIUS: f32 = 24.;

/// The lead-line weights in sheet units: the main facet's `1.45` and the outer
/// facet's `1.1` (Atlas `path(pts, …, bg, 1.45)` and `path(…, bg, 1.1)`).
pub(crate) const FACET_STROKE: f32 = 1.45;
pub(crate) const OUTER_STROKE: f32 = 1.1;

/// The companion facet's brightness: `0.55 + 0.42·sin(0.7·t + z)`, so it
/// breathes gently between 0.13 and 0.97 of the way from the dye to the
/// companion ink at 0.7 radians a second (PRD §39: "Vary facet brightness
/// gently while the leadwork stays fixed"; Atlas `mix(a, b, .55 + .42*sin(t*.7
/// + z))`).
pub(crate) const FACET_BASE: f32 = 0.55;
pub(crate) const FACET_SWING: f32 = 0.42;
pub(crate) const FACET_RATE: f64 = 0.7;

/// The spoke star's inner and outer radii in the expanded canvas, the folded
/// tab's outer radius and its 1.4-unit edge (Atlas `spokes(57, 54, n, 10, mini
/// ? 28 : 21)` and `path(…, light, deep, 1.4)`).
pub(crate) const SPOKES_INNER: f32 = 10.;
pub(crate) const SPOKES_OUTER: f32 = 21.;
pub(crate) const SPOKES_OUTER_TAB: f32 = 28.;
pub(crate) const SPOKES_STROKE: f32 = 1.4;

/// `C`'s four boss radii (PRD §39: "Boss radii are [4,14,17,6]").
pub(crate) const BOSS_RADII: [f32; 4] = [4., 14., 17., 6.];
/// `C = 2`'s highlight opening (PRD §39: "the third has a 9-unit opening").
pub(crate) const HOLLOW_RADIUS: f32 = 9.;
/// `C = 3`'s highlight ring and its 6-unit stroke (PRD §39: "the fourth a ring
/// of radius 41").
pub(crate) const BAND_RADIUS: f32 = 41.;
pub(crate) const BAND_STROKE: f32 = 6.;

/// The folded tab's petal silhouette in sheet units: a `2n`-point star between
/// radii 14 and 38 at −1.57 radians, stroked 3 units, whose fill and stroke
/// alternate by `C`'s parity (Atlas `spokes(57, 54, n, 14, 38, -1.57)` and
/// `path(…, cut%2 ? light : deep, cut%2 ? deep : light, 3)`).
pub(crate) const SILHOUETTE_INNER: f32 = 14.;
pub(crate) const SILHOUETTE_OUTER: f32 = 38.;
pub(crate) const SILHOUETTE_PHASE: f32 = -1.57;
pub(crate) const SILHOUETTE_STROKE: f32 = 3.;

/// The folded tab's redrawn hub above the petals (Atlas mini `if(cut===1)
/// disk(57, 54, 15, deep, light, 2); if(cut===2) { disk(57, 54, 19, light,
/// deep, 3); disk(57, 54, 9, deep) } if(cut===3) disk(57, 54, 44, null, light,
/// 8)`).
pub(crate) const TAB_SMALL_RADIUS: f32 = 15.;
pub(crate) const TAB_SMALL_STROKE: f32 = 2.;
pub(crate) const TAB_BROAD_RADIUS: f32 = 19.;
pub(crate) const TAB_BROAD_STROKE: f32 = 3.;
pub(crate) const TAB_BROAD_OPENING: f32 = 9.;
pub(crate) const TAB_BAND_RADIUS: f32 = 44.;
pub(crate) const TAB_BAND_STROKE: f32 = 8.;

/// The folded tab's mini mapping: the Atlas `g.scale(.24, .24);
/// g.translate(-5, 0)`, so one sheet unit lands at `0.24` logical pixels and a
/// sheet point at `(x − 5)·0.24` across and `y·0.24` down.
pub(crate) const MINI_UNIT: f32 = 0.24;
pub(crate) const MINI_SHIFT: (f32, f32) = (-5., 0.);

/// How far the companion ink mixes the dye toward white: the Atlas `p.b`
/// (`mix(a, white, .52)`).
pub(crate) const SOFT_SHARE: f32 = 0.52;
/// How far the dark ink mixes the dye toward black: the Atlas `deep`
/// (`mix(a, black, .68)`).
pub(crate) const DEEP_SHARE: f32 = 0.68;
/// How far the highlight mixes the dye toward white: the Atlas `light`
/// (`mix(a, white, .77)`).
pub(crate) const LIGHT_SHARE: f32 = 0.77;
/// How far the hot facet mixes the dye toward the companion ink in Mono and
/// Tinted: the Atlas `mode ? mix(a, b, .42) : p.c`.
pub(crate) const HOT_MIX: f32 = 0.42;

/// The folded tab's redrawn hub above the petals: which disc or ring `C`
/// draws over the silhouette, if any.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum TabHub {
    /// `C = 0` redraws nothing: the base 4-unit boss stays under the
    /// silhouette's deep fill.
    None,
    /// `C = 1`'s 15-unit dark boss rimmed in the highlight.
    Small { radius: f32, stroke: f32 },
    /// `C = 2`'s 19-unit highlight boss rimmed in the dark ink around a 9-unit
    /// dark opening, reversing the expanded hollow boss.
    Broad {
        radius: f32,
        stroke: f32,
        opening: f32,
    },
    /// `C = 3`'s 44-unit highlight ring.
    Band { radius: f32, stroke: f32 },
}

/// The form index `F` draws: zero outside the sheet's five forms.
pub(crate) fn clamped_form(form: u8) -> u8 {
    if form < 5 { form } else { 0 }
}

/// The cut index `C` draws: zero outside the sheet's four cuts.
pub(crate) fn clamped_cut(cut: u8) -> u8 {
    if cut < 4 { cut } else { 0 }
}

/// How many sectors `F` sets: `[5, 8, 4, 13, 6]`.
pub(crate) fn sectors(form: u8) -> usize {
    SECTORS[usize::from(clamped_form(form))]
}

/// The boss radius `C` chooses from `[4, 14, 17, 6]`.
pub(crate) fn boss_radius(cut: u8) -> f32 {
    BOSS_RADII[usize::from(clamped_cut(cut))]
}

/// Whether `C` opens the hollow boss: `C = 2`'s 9-unit highlight opening.
pub(crate) fn has_opening(cut: u8) -> bool {
    clamped_cut(cut) == 2
}

/// Whether `C` draws the outer band: `C = 3`'s 41-unit highlight ring.
pub(crate) fn has_ring(cut: u8) -> bool {
    clamped_cut(cut) == 3
}

/// Whether the folded tab's petal silhouette fills in the highlight: odd `C`
/// fills light and strokes deep, even `C` the reverse (Atlas `cut%2 ? light :
/// deep`).
pub(crate) fn silhouette_filled(cut: u8) -> bool {
    clamped_cut(cut) % 2 == 1
}

/// The hub `C` redraws above the folded tab's petals.
pub(crate) fn tab_hub(cut: u8) -> TabHub {
    match clamped_cut(cut) {
        0 => TabHub::None,
        1 => TabHub::Small {
            radius: TAB_SMALL_RADIUS,
            stroke: TAB_SMALL_STROKE,
        },
        2 => TabHub::Broad {
            radius: TAB_BROAD_RADIUS,
            stroke: TAB_BROAD_STROKE,
            opening: TAB_BROAD_OPENING,
        },
        _ => TabHub::Band {
            radius: TAB_BAND_RADIUS,
            stroke: TAB_BAND_STROKE,
        },
    }
}

/// A point `radius` from the rosette's centre at `angle` radians (Atlas
/// `point(57, 54, r, z)`).
pub(crate) fn point(radius: f32, angle: f32) -> (f32, f32) {
    (
        CENTRE.0 + angle.cos() * radius,
        CENTRE.1 + angle.sin() * radius,
    )
}

/// A closed polygon sampling the circle of `radius` about the rosette's centre.
pub(crate) fn circle(radius: f32) -> Vec<(f32, f32)> {
    (0..CIRCLE_SAMPLES)
        .map(|step| {
            let turn = std::f32::consts::TAU * step as f32 / CIRCLE_SAMPLES as f32;
            point(radius, turn)
        })
        .collect()
}

/// The angle of sector `index`: the Atlas `z = j·τ/n + F·0.2`.
pub(crate) fn sector_angle(form: u8, index: usize) -> f32 {
    let n = sectors(form) as f32;
    index as f32 * std::f32::consts::TAU / n + f32::from(clamped_form(form)) * SECTOR_TURN
}

/// The mid angle of `half` (`0` or `1`) in sector `index`: the Atlas
/// `i = z + (q ? 1 : −1)·π/n`.
pub(crate) fn mid_angle(form: u8, index: usize, half: usize) -> f32 {
    let n = sectors(form) as f32;
    let step = if half == 0 { -1. } else { 1. };
    sector_angle(form, index) + step * std::f32::consts::PI / n
}

/// The main facet of `half` in sector `index`, in the Atlas's order: the inner
/// tip at radius 8 on `z`, the mid peak at radius 29 on the mid angle, the
/// outer tip at radius 47 on `z` and the radial point at radius 24 on `z`,
/// which lies on the facet's radial edge.
pub(crate) fn main_facet(form: u8, index: usize, half: usize) -> [(f32, f32); 4] {
    let angle = sector_angle(form, index);
    let mid = mid_angle(form, index, half);
    [
        point(INNER_RADIUS, angle),
        point(MID_RADIUS, mid),
        point(OUTER_RADIUS, angle),
        point(RADIAL_RADIUS, angle),
    ]
}

/// The outer facet of `half` in sector `index`: the mid peak at radius 29, the
/// outer tip at radius 47 on `z` and the outer tip at radius 47 on the mid
/// angle (Atlas `[point(29, i), point(47, z), point(47, i)]`).
pub(crate) fn outer_facet(form: u8, index: usize, half: usize) -> [(f32, f32); 3] {
    let angle = sector_angle(form, index);
    let mid = mid_angle(form, index, half);
    [
        point(MID_RADIUS, mid),
        point(OUTER_RADIUS, angle),
        point(OUTER_RADIUS, mid),
    ]
}

/// The `2n`-point star the Atlas `spokes()` draws: `j` from 0 to `2n − 1`
/// alternating `outer` and `inner`, at `phase + j·π/n`.
pub(crate) fn spokes(form: u8, inner: f32, outer: f32, phase: f32) -> Vec<(f32, f32)> {
    let n = sectors(form);
    let step = std::f32::consts::PI / n as f32;
    (0..n * 2)
        .map(|j| {
            let radius = if j % 2 == 0 { outer } else { inner };
            point(radius, phase + j as f32 * step)
        })
        .collect()
}

/// The expanded canvas's spoke star: radii 10 and 21 at phase zero.
pub(crate) fn spoke_star(form: u8) -> Vec<(f32, f32)> {
    spokes(form, SPOKES_INNER, SPOKES_OUTER, 0.)
}

/// The folded tab's spoke star: radii 10 and 28 at phase zero.
pub(crate) fn tab_spoke_star(form: u8) -> Vec<(f32, f32)> {
    spokes(form, SPOKES_INNER, SPOKES_OUTER_TAB, 0.)
}

/// The folded tab's petal silhouette: radii 14 and 38 at −1.57 radians.
pub(crate) fn petal_silhouette(form: u8) -> Vec<(f32, f32)> {
    spokes(form, SILHOUETTE_INNER, SILHOUETTE_OUTER, SILHOUETTE_PHASE)
}

/// The companion facet's brightness phase `elapsed` seconds after the plate
/// was first drawn: `0.7·t` reduced to one turn in `f64`, so a window open for
/// weeks keeps the gentle variation (PRD §39).
pub(crate) fn turn_at(elapsed: f64) -> f64 {
    (FACET_RATE * elapsed).rem_euclid(std::f64::consts::TAU)
}

/// How far the companion facet blends the dye toward the companion ink at
/// `turn` (the reduced phase) and sector angle `angle`: the Atlas
/// `0.55 + 0.42·sin(t·.7 + z)`, between 0.13 and 0.97.
pub(crate) fn facet_blend(turn: f64, angle: f32) -> f32 {
    FACET_BASE + FACET_SWING * (turn + f64::from(angle)).sin() as f32
}

/// When this process first drew a Rose Window plate: one clock across every
/// window and every repaint.
fn epoch() -> Instant {
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    *EPOCH.get_or_init(crate::motion::now)
}

/// The brightness phase now: zero where the plate may not animate (ID-05,
/// MT-02), and advancing at the Atlas's rate otherwise.
pub(crate) fn turn(animates: bool) -> f64 {
    if !animates {
        return 0.;
    }
    let elapsed = crate::motion::now()
        .saturating_duration_since(epoch())
        .as_secs_f64();
    turn_at(elapsed)
}

/// The component ink the lead lines paint in: the plate's own ground, opaque,
/// the Atlas `bg` its facet strokes carry at full alpha.
pub(crate) fn lead(reading: Reading) -> u32 {
    reading.ground
}

/// The companion ink: the reading's dye mixed 52% toward white, the Atlas
/// `p.b` the folded facets blend toward.
pub(crate) fn soft(reading: Reading) -> u32 {
    palette::blend(reading.mark, 0xffffff, SOFT_SHARE)
}

/// The dark ink: the reading's dye mixed 68% toward black, the Atlas `deep`
/// that fills the disc, edges the spoke star and fills the boss.
pub(crate) fn deep(reading: Reading) -> u32 {
    palette::blend(reading.mark, 0x000000, DEEP_SHARE)
}

/// The highlight: the reading's dye mixed 77% toward white, the Atlas `light`
/// that rims the disc, fills the spoke star and the outer highlight facets and
/// draws the opening, the ring and the folded hub.
pub(crate) fn light(reading: Reading) -> u32 {
    palette::blend(reading.mark, 0xffffff, LIGHT_SHARE)
}

/// The hot main facet's ink: the reading's second ink (the Atlas `p.c`,
/// `hot = mode ? mix(a, b, .42) : p.c`) in Full colour, re-inked against the
/// plate's ground at AX-02's graphic floor so the opaque lead lines always
/// read, and the Atlas's `mix(a, b, .42)` in Mono and Tinted.
pub(crate) fn hot(reading: Reading, mode: ColorMode) -> u32 {
    match mode {
        ColorMode::Full => ink_on_chrome(reading.contour, [reading.ground; 3], GRAPHIC_CONTRAST),
        ColorMode::Monochrome | ColorMode::Tinted => {
            palette::blend(reading.mark, soft(reading), HOT_MIX)
        }
    }
}

/// The companion facet's fill at `turn` and sector angle `angle`: the dye
/// blended toward [`soft`] by [`facet_blend`] (Atlas `mix(a, b, .55 + .42*sin(t
/// ·.7 + z))`).
pub(crate) fn companion(reading: Reading, turn: f64, angle: f32) -> u32 {
    palette::blend(reading.mark, soft(reading), facet_blend(turn, angle))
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
    /// the 370 × 111 plate, as the Atlas canvas fills the badge. A plate grown
    /// for larger text stretches the canvas with it, so the rosette keeps its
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
    /// 26 px art box through the Atlas `scale(.24, .24); translate(-5, 0)`, so
    /// one sheet unit is 0.24 logical pixels and the −5 shift lands scaled.
    pub(crate) fn tab(metrics: Metrics) -> Self {
        let unit = metrics.mark / TAB_BOX;
        let scale = MINI_UNIT * unit;
        Self {
            x: MINI_SHIFT.0 * scale,
            y: MINI_SHIFT.1 * scale,
            ux: scale,
            uy: scale,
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
/// border (PRD §39).
pub(crate) fn art_box(rect: Rect) -> Rect {
    Rect::new(
        rect.left + BORDER,
        rect.top + BORDER,
        rect.width() - 2. * BORDER,
        rect.height() - 2. * BORDER,
    )
}

/// The art box in the folded tab: the 26 px rosette box at the tab's leading
/// inset, on the physical left in every locale (PRD §39).
pub(crate) fn tab_box(rect: Rect, metrics: Metrics) -> Rect {
    Rect::new(
        rect.left + metrics.inset,
        rect.top + (rect.height() - metrics.mark) / 2.,
        metrics.mark,
        metrics.mark,
    )
}

/// The largest sector count, the bound the primitive proxy reads (PRD §39:
/// `[5, 8, 4, 13, 6]`).
#[cfg(test)]
pub(crate) const MAX_SECTORS: usize = 13;

/// The drawing operations one plate paints, at most: the disc's fill and rim
/// (2), each of `F`'s sectors with its two halves of filled and ledged main
/// and outer facets (8 per sector), the spoke star's fill and edge (2), the
/// boss fill (1), `C = 2`'s opening or `C = 3`'s ring (1), and in the folded
/// tab the petal silhouette's fill and stroke (2) and `C`'s redrawn hub (at
/// most 3). An explicit bounded proxy, not a frame time: the native frame and
/// GPU cost stays owed on #1384.
#[cfg(test)]
pub(crate) const MAX_PRIMITIVES: usize = 2 + 8 * MAX_SECTORS + 2 + 1 + 1 + 2 + 3;

/// How many drawing operations one plate paints for `form` and `cut` at
/// `density`: a bounded proxy (at most [`MAX_PRIMITIVES`]), never a timing.
#[cfg(test)]
pub(crate) fn primitive_count(form: u8, cut: u8, density: super::display::Density) -> usize {
    let base = 2 + 8 * sectors(form) + 2 + 1 + usize::from(has_opening(cut) || has_ring(cut));
    match density {
        super::display::Density::Expanded => base,
        super::display::Density::Tab => {
            let hub = match tab_hub(cut) {
                TabHub::None => 0,
                TabHub::Small { .. } => 2,
                TabHub::Broad { .. } => 3,
                TabHub::Band { .. } => 1,
            };
            base + 2 + hub
        }
    }
}
