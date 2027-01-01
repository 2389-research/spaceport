// ABOUTME: Float's plain geometry and gradients: constants, stop tables, lens rings, dimples, glint and Frame.
// ABOUTME: No GPUI type and no colour choice: the palette inks live in `float.rs` and the painter in `float/paint.rs`.

use spaceport_settings::contrast::luminance;

#[cfg(test)]
use super::super::display::Density;
use super::super::display::Metrics;
use super::super::measure::Rect;
use super::super::palette;

/// The size the project line is shaped at, against the body's `text_size`: the
/// Atlas draws `type(name, 103, 43, 28, 'UI', F, 202)` against the 16 px detail
/// line, `28 / 16`.
pub(crate) const PROJECT_SCALE: f32 = PROJECT_SIZE / DETAIL_SIZE;

/// The Atlas's two text sizes: the project's 28 px and the detail's 16 px, the
/// body size.
pub(crate) const PROJECT_SIZE: f32 = 28.;
pub(crate) const DETAIL_SIZE: f32 = 16.;

/// The Atlas baselines on the plate, 43 and 69, are [`BASELINE_SPAN`] apart, so
/// the gap between the two line boxes is that span less the detail's own size:
/// 10 px.
pub(crate) const BASELINE_SPAN: f32 = 26.;
pub(crate) const LINE_GAP: f32 = BASELINE_SPAN - DETAIL_SIZE;

/// The room the text column takes from the plate's leading edge: the Atlas sets
/// the project name at x = 103 (`type(name, 103, 43, 28, 'UI', F, 202)`).
pub(crate) const TEXT_LEAD: f32 = 103.;

/// The Atlas project maximum width (`type(name, 103, 43, 28, 'UI', F, 202)`):
/// 202 units from the lead, so the plate keeps 41 px clear at its trailing
/// edge.
pub(crate) const NAME_MAX: f32 = 202.;
pub(crate) const TEXT_TRAIL: f32 = PLATE_WIDTH - TEXT_LEAD - NAME_MAX;

/// The unit the Atlas steps the host line in from the text lead:
/// `mono(detail, 105, 69, 16)` against the project's x = 103.
pub(crate) const HOST_LEAD: f32 = 2.;

/// The padding the expanded plate keeps above and below its two lines when it
/// grows, so a plate grown for larger text never clips them (AX-02).
pub(crate) const V_PAD: f32 = 12.;

/// The plate's 1 px border, which insets the art canvas.
pub(crate) const BORDER: f32 = 1.;

/// The Atlas `.folio.t30 { border-radius: 60px }` expanded pill radius.
pub(crate) const CORNER_RADIUS: f32 = 60.;

/// The Atlas `.folio.mini:is(.t21,.t19,.30)` folded tab: 26 px pill corners and
/// `padding-left: 5px`, which our one-inset tab applies at both ends.
pub(crate) const TAB_CORNER: f32 = 26.;
pub(crate) const TAB_INSET: f32 = 5.;

/// Float's expanded plate: 346 × 92, the `.folio.t30` 60 px pill corners, a
/// 10 px line gap and no mark beside the text, because the lens is the plate's
/// own canvas (PRD §56). The width is fixed, so the narrowest and widest plates
/// are one.
pub(crate) const EXPANDED: Metrics = Metrics {
    corners_bottom_right: CORNER_RADIUS,
    corners_left: CORNER_RADIUS,
    corners_right: CORNER_RADIUS,
    gap: LINE_GAP,
    height: PLATE_HEIGHT,
    inset: TEXT_LEAD,
    mark: 0.,
    mark_gap: 0.,
    narrowest: PLATE_WIDTH,
    width: PLATE_WIDTH,
    widest: PLATE_WIDTH,
};

/// Float's folded tab: 32 px tall, the 26 px `.folio.mini.t30` pill and its
/// 5 px leading inset, with the 28 × 28 mini canvas in the 26 px art box that
/// leads the initials, host, ordinal and code (PRD §56).
pub(crate) const TAB: Metrics = Metrics {
    corners_bottom_right: TAB_CORNER,
    corners_left: TAB_CORNER,
    corners_right: TAB_CORNER,
    gap: 7.,
    height: 32.,
    inset: TAB_INSET,
    mark: 26.,
    mark_gap: 7.,
    narrowest: 112.,
    width: 148.,
    widest: 240.,
};

/// The plate the volume art draws in: the canvas is the plate's own size
/// (Atlas `W = mini ? 28 : info[4]`, `info = [.., 346, 92]`), so one unit is
/// one logical pixel and there is nothing to stretch.
pub(crate) const PLATE_WIDTH: f32 = 346.;
pub(crate) const PLATE_HEIGHT: f32 = 92.;
pub(crate) const CANVAS_WIDTH: f32 = PLATE_WIDTH;
pub(crate) const CANVAS_HEIGHT: f32 = PLATE_HEIGHT;

/// The Atlas's mini canvas for the volume studies (Atlas `W = mini ? 28 : …`).
pub(crate) const MINI_BOX: f32 = 28.;

/// How many points a disc and an ellipse are sampled into.
pub(crate) const CIRCLE_SAMPLES: usize = 64;
pub(crate) const ELLIPSE_SAMPLES: usize = 48;

/// The clear label plane `bevel(13, 4, 318, 28, L+'a6')`: its rectangle, its
/// 14-unit radius and the light ink's 166/255 alpha.
pub(crate) const LABEL_BOX: (f32, f32, f32, f32) = (13., 4., 318., 28.);
pub(crate) const LABEL_RADIUS: f32 = 14.;
pub(crate) const LABEL_ALPHA: u32 = 0xa6;

/// The glass lens: 40 units at (48, 46), the outer gradient run and the 1-unit
/// `F` stroke at 108/255 alpha.
pub(crate) const LENS_CENTRE: (f32, f32) = (48., 46.);
pub(crate) const LENS_OUTER_RADIUS: f32 = 40.;
pub(crate) const LENS_OUTER_TOP: f32 = 2.;
pub(crate) const LENS_OUTER_BOTTOM: f32 = 87.;
pub(crate) const LENS_OUTER_STROKE: f32 = 1.;
pub(crate) const LENS_OUTER_ALPHA: u32 = 0x6c;
pub(crate) const LENS_OUTER_STOPS: usize = 4;

/// The inner 36-unit disc and its `D → A → A → L` gradient over y = 10..82.
pub(crate) const LENS_INNER_RADIUS: f32 = 36.;
pub(crate) const LENS_INNER_TOP: f32 = 10.;
pub(crate) const LENS_INNER_BOTTOM: f32 = 82.;
pub(crate) const LENS_INNER_STOPS: usize = 4;

/// The `C` rim at radius 33: no rim at `C = 0`, a 6-unit dark `D` rim at
/// `C = 1`, a 6-unit light `L` rim at `C = 2` and a 15-unit heavy dark `D` rim
/// at `C = 3`.
pub(crate) const LENS_RIM_RADIUS: f32 = 33.;
pub(crate) const RIM_STROKE: f32 = 6.;
pub(crate) const RIM_HEAVY: f32 = 15.;

/// The 21-unit centre disc and its two translucent fills: `D` at 113/255 when
/// the Atlas accent is dark (`lum(A) <= .32`) and `L` at 142/255 otherwise.
pub(crate) const LENS_CENTRE_RADIUS: f32 = 21.;
pub(crate) const CENTRE_ALPHA_DEEP: u32 = 0x71;
pub(crate) const CENTRE_ALPHA_LIGHT: u32 = 0x8e;
pub(crate) const SAFE_DARK: f32 = 0.32;

/// The specular ellipse: orbit 18 about the lens centre at `1.57C`, radii
/// 21 × 12, turned −0.15 radians, and the `L → transparent` gradient over
/// y = 11..38.
pub(crate) const GLINT_ORBIT: f32 = 18.;
pub(crate) const GLINT_QUARTER: f32 = 1.57;
pub(crate) const GLINT_RX: f32 = 21.;
pub(crate) const GLINT_RY: f32 = 12.;
pub(crate) const GLINT_ROTATION: f32 = -0.15;
pub(crate) const GLINT_TOP: f32 = 11.;
pub(crate) const GLINT_BOTTOM: f32 = 38.;

/// The `F` dimples: one 13-unit dimple at the centre for `F = 0`; `1 + F`
/// 9-unit dimples on radius 15 otherwise, each filled `L → B → D` over
/// y = 27..68 and stroked `D` 1.2 units wide.
pub(crate) const DIMPLE_ORBIT: f32 = 15.;
pub(crate) const DIMPLE_CENTRE_RADIUS: f32 = 13.;
pub(crate) const DIMPLE_RADIUS: f32 = 9.;
pub(crate) const DIMPLE_STROKE: f32 = 1.2;
pub(crate) const DIMPLE_TOP: f32 = 27.;
pub(crate) const DIMPLE_BOTTOM: f32 = 68.;
pub(crate) const DIMPLE_STOPS: usize = 3;

/// The plate field's five stops: `L, L+'33', B+'3a', F+'32', L+'66'` over the
/// full canvas height. [`PLATE_STOPS`] names the count.
pub(crate) const PLATE_STOPS: usize = 5;

/// The five rising bubbles: `y = 71 − ((8t + 13i) mod 52)`, `x = 69 +
/// 3·sin(3i + t)`, radius `1.2 + 0.35i` in `L` at 132/255 alpha.
pub(crate) const BUBBLES: usize = 5;
pub(crate) const BUBBLE_TOP: f64 = 71.;
pub(crate) const BUBBLE_DROP: f64 = 52.;
pub(crate) const BUBBLE_RISE: f64 = 8.;
pub(crate) const BUBBLE_STAGGER: f64 = 13.;
pub(crate) const BUBBLE_X: f32 = 69.;
pub(crate) const BUBBLE_SWAY: f32 = 3.;
pub(crate) const BUBBLE_RADIUS: f32 = 1.2;
pub(crate) const BUBBLE_GROWTH: f32 = 0.35;
pub(crate) const BUBBLE_ALPHA: u32 = 0x84;

/// The folded tab's mini lens at (14, 14): radius 13, gradient `L → A → B` over
/// y = 1..28; `C`'s 12-unit rim rings 3 units wide or the 9-unit `C = 3` dark
/// disc; and the 3-unit `L` glint on radius 9 at `1.57C`.
pub(crate) const TAB_CENTRE: (f32, f32) = (14., 14.);
pub(crate) const TAB_LENS_RADIUS: f32 = 13.;
pub(crate) const TAB_GRADIENT_TOP: f32 = 1.;
pub(crate) const TAB_GRADIENT_BOTTOM: f32 = 28.;
pub(crate) const TAB_LENS_STOPS: usize = 3;
pub(crate) const TAB_RIM_RADIUS: f32 = 12.;
pub(crate) const TAB_RIM_STROKE: f32 = 3.;
pub(crate) const TAB_DISC_RADIUS: f32 = 9.;
pub(crate) const TAB_GLINT_ORBIT: f32 = 9.;
pub(crate) const TAB_GLINT_RADIUS: f32 = 3.;

/// The folded tab's dimples: one 5.5-unit centred dimple for `F = 0`; `1 + F`
/// 3.55-unit dimples on radius 6 otherwise, stroked 1.2 and 0.95 units.
pub(crate) const TAB_DIMPLE_ORBIT: f32 = 6.;
pub(crate) const TAB_DIMPLE_CENTRE_RADIUS: f32 = 5.5;
pub(crate) const TAB_DIMPLE_RADIUS: f32 = 3.55;
pub(crate) const TAB_DIMPLE_STROKE: f32 = 0.95;
pub(crate) const TAB_CENTRE_STROKE: f32 = 1.2;

/// The Atlas `volumeInk` row for `k = 30`: paper, ink, a, b and y
/// (`'e6f4ff 102c46 ff5b23 2763f4 65dcfc'`).
pub(crate) const STUDY_PAPER: u32 = 0x00E6_F4FF;
pub(crate) const STUDY_INK: u32 = 0x0010_2C46;
pub(crate) const STUDY_A: u32 = 0x00FF_5B23;
pub(crate) const STUDY_B: u32 = 0x0027_63F4;
#[cfg(test)]
pub(crate) const STUDY_Y: u32 = 0x0065_DCFC;

/// The `volumeInk` blends for `k = 30` on its pale stock: paper 18%, ink 11%,
/// soft 52%, a 14% over the dye, b 22% over the soft ink and y 45% over the
/// reading's second ink.
pub(crate) const PAPER_DYE_SHARE: f32 = 0.18;
pub(crate) const INK_DYE_SHARE: f32 = 0.11;
pub(crate) const SOFT_SHARE: f32 = 0.52;
pub(crate) const A_SHARE: f32 = 0.14;
pub(crate) const B_SHARE: f32 = 0.22;
#[cfg(test)]
pub(crate) const Y_SHARE: f32 = 0.45;

/// How far a dark theme nudges the pale stock toward black (`volumeInk`:
/// `theme && [15, 16, 20, 24, 30].includes(k)` → `mix(paper, black, .062)`).
#[cfg(test)]
pub(crate) const THEME_NUDGE_LIST: [u8; 5] = [15, 16, 20, 24, 30];
pub(crate) const THEME_NUDGE: f32 = 0.062;

/// How far the mapped dye mixes toward white for Mono and Tinted, as Primary's
/// pale stock does.
pub(crate) const MODE_STOCK_SHARE: f32 = 0.86;

/// The drawing operations one expanded plate paints, at most: the four plate
/// gradient bands, the label plane, the outer lens' three bands and stroke, the
/// inner lens' three bands, a rim, the centre disc, the glint, five dimples at
/// two bands and a stroke each, and the five bubbles. An explicit bounded
/// proxy, not a frame time: the native frame and GPU cost stays owed on #1384.
#[cfg(test)]
pub(crate) const MAX_PRIMITIVES: usize = 4
    + 1
    + (LENS_OUTER_STOPS - 1)
    + 1
    + (LENS_INNER_STOPS - 1)
    + 1
    + 1
    + 1
    + (DIMPLE_MAX * (DIMPLE_STOPS - 1) + DIMPLE_MAX)
    + BUBBLES;

/// The most dimples any form draws: `1 + 4`.
#[cfg(test)]
pub(crate) const DIMPLE_MAX: usize = 5;

/// How many drawing operations one plate paints for `form`, `cut` and
/// `density`: the expanded plate's plate bands, label plane, lens bands, rims,
/// centre, glint, dimples and bubbles, or the folded tab's mini lens bands,
/// rim, glint and dimples. A bounded proxy, never a timing.
#[cfg(test)]
pub(crate) fn primitive_count(form: u8, cut: u8, density: Density) -> usize {
    match density {
        Density::Expanded => {
            let mut ops = 4 + 1;
            ops += circle_bands(
                LENS_CENTRE.1,
                LENS_OUTER_RADIUS,
                LENS_OUTER_TOP,
                LENS_OUTER_BOTTOM,
                LENS_OUTER_STOPS,
            )
            .len();
            ops += 1;
            ops += circle_bands(
                LENS_CENTRE.1,
                LENS_INNER_RADIUS,
                LENS_INNER_TOP,
                LENS_INNER_BOTTOM,
                LENS_INNER_STOPS,
            )
            .len();
            if rim_style(cut) != RimStyle::Clear {
                ops += 1;
            }
            ops += 1;
            if glint_intersection(cut).is_some() {
                ops += 1;
            }
            for dimple in expanded_dimples(form) {
                ops += circle_bands(
                    dimple.centre.1,
                    dimple.radius,
                    DIMPLE_TOP,
                    DIMPLE_BOTTOM,
                    DIMPLE_STOPS,
                )
                .len();
                ops += 1;
            }
            ops + BUBBLES
        }
        Density::Tab => {
            let mut ops = circle_bands(
                TAB_CENTRE.1,
                TAB_LENS_RADIUS,
                TAB_GRADIENT_TOP,
                TAB_GRADIENT_BOTTOM,
                TAB_LENS_STOPS,
            )
            .len();
            if tab_rim(cut) != TabRim::Clear {
                ops += 1;
            }
            ops += 1;
            ops + tab_dimples(form).len() * 2
        }
    }
}

/// `F`'s clamped index: past the study's five forms the first is read.
pub(crate) fn clamped_form(form: u8) -> u8 {
    if form < 5 { form } else { 0 }
}

/// `C`'s clamped index: past the study's four cuts the first is read.
pub(crate) fn clamped_cut(cut: u8) -> u8 {
    if cut < 4 { cut } else { 0 }
}

/// Whether the Atlas `volumeInk` stock is dark: `lum(#e6f4ff) < .32` is false,
/// so Float is a pale study in both themes.
pub(crate) fn study_is_dark() -> bool {
    luminance(STUDY_PAPER) < SAFE_DARK
}

/// One gradient stop: a 24-bit colour and its 0..255 alpha, as the Atlas
/// writes `L+'33'` and `L`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Stop {
    /// The stop's `0xRRGGBB` colour.
    pub(crate) colour: u32,
    /// The stop's alpha out of 255.
    pub(crate) alpha: u32,
}

/// One stop at `colour` and `alpha`.
pub(crate) const fn stop(colour: u32, alpha: u32) -> Stop {
    Stop { colour, alpha }
}

/// The plate field's stops: `L, L+'33', B+'3a', F+'32', L+'66'`.
pub(crate) fn plate_stops(light: u32, companion: u32, deep: u32) -> [Stop; PLATE_STOPS] {
    [
        stop(light, 0xff),
        stop(light, 0x33),
        stop(companion, 0x3a),
        stop(deep, 0x32),
        stop(light, 0x66),
    ]
}

/// The outer lens gradient: `L, A, D, A` over y = 2..87.
pub(crate) fn outer_stops(light: u32, accent: u32, deep: u32) -> [Stop; LENS_OUTER_STOPS] {
    [
        stop(light, 0xff),
        stop(accent, 0xff),
        stop(deep, 0xff),
        stop(accent, 0xff),
    ]
}

/// The inner lens gradient: `D, A, A, L` over y = 10..82.
pub(crate) fn inner_stops(light: u32, accent: u32, deep: u32) -> [Stop; LENS_INNER_STOPS] {
    [
        stop(deep, 0xff),
        stop(accent, 0xff),
        stop(accent, 0xff),
        stop(light, 0xff),
    ]
}

/// The dimple gradient: `L, B, D` over y = 27..68.
pub(crate) fn dimple_stops(light: u32, companion: u32, deep: u32) -> [Stop; DIMPLE_STOPS] {
    [stop(light, 0xff), stop(companion, 0xff), stop(deep, 0xff)]
}

/// The glint gradient: `L` opaque to `L` transparent over y = 11..38.
pub(crate) fn glint_stops(light: u32) -> [Stop; 2] {
    [stop(light, 0xff), stop(light, 0x00)]
}

/// The folded tab's lens gradient: `L, A, B` over y = 1..28.
pub(crate) fn tab_stops(light: u32, accent: u32, companion: u32) -> [Stop; TAB_LENS_STOPS] {
    [stop(light, 0xff), stop(accent, 0xff), stop(companion, 0xff)]
}

/// `colour` with its alpha byte as `0xRRGGBBAA`, the form GPUI's `rgba` reads.
pub(crate) fn with_alpha(colour: u32, alpha: u32) -> u32 {
    ((colour & 0x00ff_ffff) << 8) | (alpha & 0xff)
}

/// The evenly spaced stop pair boundaries over `top..bottom` for `count`
/// stops, each `(from, to)`.
pub(crate) fn stop_segments(top: f32, bottom: f32, count: usize) -> Vec<(f32, f32)> {
    if count < 2 || bottom <= top {
        return Vec::new();
    }
    let spans = count - 1;
    (0..spans)
        .map(|index| {
            let from = top + (bottom - top) * index as f32 / spans as f32;
            let to = top + (bottom - top) * (index + 1) as f32 / spans as f32;
            (from, to)
        })
        .collect()
}

/// The stop segments of a vertical gradient over `top..bottom` clipped to the
/// circle at `centre_y` of `radius`, each as the `(from, to)` sheet y where the
/// circle has area. Empty segments are dropped, so a dimple near the lens edge
/// paints only the stops it crosses.
pub(crate) fn circle_bands(
    centre_y: f32,
    radius: f32,
    top: f32,
    bottom: f32,
    count: usize,
) -> Vec<(f32, f32)> {
    let circle_top = centre_y - radius;
    let circle_bottom = centre_y + radius;
    stop_segments(top, bottom, count)
        .into_iter()
        .filter_map(|(from, to)| {
            let from = from.max(circle_top);
            let to = to.min(circle_bottom);
            (to > from).then_some((from, to))
        })
        .collect()
}

/// The gradient's value at sheet `y`: the evenly spaced `stops` interpolated
/// linearly in colour and alpha, clamped to the first and last stop outside
/// `top..bottom`, as a canvas gradient does.
pub(crate) fn gradient_at(stops: &[Stop], top: f32, bottom: f32, y: f32) -> Stop {
    let Some(first) = stops.first().copied() else {
        return stop(0, 0);
    };
    if stops.len() < 2 || (bottom - top).abs() < f32::EPSILON {
        return first;
    }
    let t = ((y - top) / (bottom - top)).clamp(0., 1.);
    let scaled = t * (stops.len() - 1) as f32;
    let index = (scaled.floor() as usize).min(stops.len() - 2);
    let local = scaled - index as f32;
    let from = stops[index];
    let to = stops[index + 1];
    Stop {
        colour: palette::blend(from.colour, to.colour, local),
        alpha: (from.alpha as f32 + (to.alpha as f32 - from.alpha as f32) * local)
            .round()
            .clamp(0., 255.) as u32,
    }
}

/// Which rim `C` draws on the expanded lens: clear, a dark rim, a light rim or
/// the heavy dark rim (PRD §56: "selects clear, dark rim, light rim or heavy
/// dark rim").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RimStyle {
    /// `C = 0`: no rim.
    Clear,
    /// `C = 1`: the 6-unit dark `D` rim.
    Dark,
    /// `C = 2`: the 6-unit light `L` rim.
    Light,
    /// `C = 3`: the 15-unit dark `D` rim.
    HeavyDark,
}

/// The expanded lens rim `C` selects.
pub(crate) fn rim_style(cut: u8) -> RimStyle {
    match clamped_cut(cut) {
        1 => RimStyle::Dark,
        2 => RimStyle::Light,
        3 => RimStyle::HeavyDark,
        _ => RimStyle::Clear,
    }
}

/// The stroke width of the expanded lens rim, or `None` at `C = 0`.
pub(crate) fn rim_width(cut: u8) -> Option<f32> {
    match rim_style(cut) {
        RimStyle::Clear => None,
        RimStyle::Dark | RimStyle::Light => Some(RIM_STROKE),
        RimStyle::HeavyDark => Some(RIM_HEAVY),
    }
}

/// Whether the expanded rim is the light `L` ink: `C = 2`; `None` at `C = 0`.
pub(crate) fn rim_is_light(cut: u8) -> Option<bool> {
    match rim_style(cut) {
        RimStyle::Clear => None,
        RimStyle::Dark | RimStyle::HeavyDark => Some(false),
        RimStyle::Light => Some(true),
    }
}

/// Which rim the folded tab draws: none, the dark or light 12-unit ring, or the
/// `C = 3` dark disc (PRD §56: "For C=3 invert the dimple fill on the dark
/// lens. Preserve the visible rim").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TabRim {
    /// `C = 0`: the lens edge alone.
    Clear,
    /// `C = 1`: the 3-unit dark `D` ring at radius 12.
    DarkRing,
    /// `C = 2`: the 3-unit light `L` ring at radius 12.
    LightRing,
    /// `C = 3`: the 9-unit dark `D` disc.
    DarkDisc,
}

/// The folded tab's rim `C` selects.
pub(crate) fn tab_rim(cut: u8) -> TabRim {
    match clamped_cut(cut) {
        1 => TabRim::DarkRing,
        2 => TabRim::LightRing,
        3 => TabRim::DarkDisc,
        _ => TabRim::Clear,
    }
}

/// Whether the folded tab's dimple fill takes the light `L` ink (`C = 3`) and
/// its ring the dark `D` ink; otherwise the fill is `D` and the ring `L`.
pub(crate) fn tab_dimple_fill_light(cut: u8) -> bool {
    clamped_cut(cut) == 3
}

/// One dimple: its centre, radius and stroke width in the plate's canvas.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Dimple {
    /// The centre in the sheet's coordinates.
    pub(crate) centre: (f32, f32),
    /// The filled radius.
    pub(crate) radius: f32,
    /// The stroke width.
    pub(crate) stroke: f32,
}

/// The expanded lens's dimples for `F`: one 13-unit dimple at the centre for
/// `F = 0`, and `1 + F` 9-unit dimples on radius 15 otherwise (PRD §56).
pub(crate) fn expanded_dimples(form: u8) -> Vec<Dimple> {
    let form = clamped_form(form);
    if form == 0 {
        return vec![Dimple {
            centre: LENS_CENTRE,
            radius: DIMPLE_CENTRE_RADIUS,
            stroke: DIMPLE_STROKE,
        }];
    }
    let count = usize::from(form) + 1;
    (0..count)
        .map(|index| {
            let angle = std::f32::consts::TAU * index as f32 / count as f32;
            Dimple {
                centre: (
                    LENS_CENTRE.0 + DIMPLE_ORBIT * angle.cos(),
                    LENS_CENTRE.1 + DIMPLE_ORBIT * angle.sin(),
                ),
                radius: DIMPLE_RADIUS,
                stroke: DIMPLE_STROKE,
            }
        })
        .collect()
}

/// The folded tab's dimples for `F`: one 5.5-unit centred dimple for `F = 0`,
/// and `1 + F` 3.55-unit dimples on radius 6 otherwise (PRD §56).
pub(crate) fn tab_dimples(form: u8) -> Vec<Dimple> {
    let form = clamped_form(form);
    if form == 0 {
        return vec![Dimple {
            centre: TAB_CENTRE,
            radius: TAB_DIMPLE_CENTRE_RADIUS,
            stroke: TAB_CENTRE_STROKE,
        }];
    }
    let count = usize::from(form) + 1;
    (0..count)
        .map(|index| {
            let angle = std::f32::consts::TAU * index as f32 / count as f32;
            Dimple {
                centre: (
                    TAB_CENTRE.0 + TAB_DIMPLE_ORBIT * angle.cos(),
                    TAB_CENTRE.1 + TAB_DIMPLE_ORBIT * angle.sin(),
                ),
                radius: TAB_DIMPLE_RADIUS,
                stroke: TAB_DIMPLE_STROKE,
            }
        })
        .collect()
}

/// The expanded glint's centre for `C`: `(48 + 18·cos(1.57C), 46 + 18·sin(1.57C))`,
/// turned a quarter turn per cut by the Atlas's 1.57 radians.
pub(crate) fn glint_centre(cut: u8) -> (f32, f32) {
    let angle = f32::from(clamped_cut(cut)) * GLINT_QUARTER;
    let (sin, cos) = angle.sin_cos();
    (
        LENS_CENTRE.0 + GLINT_ORBIT * cos,
        LENS_CENTRE.1 + GLINT_ORBIT * sin,
    )
}

/// The folded tab's glint centre for `C`: radius 9 about (14, 14) at `1.57C`.
pub(crate) fn tab_glint_centre(cut: u8) -> (f32, f32) {
    let angle = f32::from(clamped_cut(cut)) * GLINT_QUARTER;
    let (sin, cos) = angle.sin_cos();
    (
        TAB_CENTRE.0 + TAB_GLINT_ORBIT * cos,
        TAB_CENTRE.1 + TAB_GLINT_ORBIT * sin,
    )
}

/// The points of a circle about `centre` of `radius`, sampled
/// [`CIRCLE_SAMPLES`] times.
pub(crate) fn circle_points(centre: (f32, f32), radius: f32) -> Vec<(f32, f32)> {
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

/// The points of an ellipse about `centre`, radii `rx × ry`, turned `rotation`
/// radians, sampled [`ELLIPSE_SAMPLES`] times.
pub(crate) fn ellipse_points(
    centre: (f32, f32),
    rx: f32,
    ry: f32,
    rotation: f32,
) -> Vec<(f32, f32)> {
    let (sin, cos) = rotation.sin_cos();
    (0..ELLIPSE_SAMPLES)
        .map(|sample| {
            let turn = std::f32::consts::TAU * sample as f32 / ELLIPSE_SAMPLES as f32;
            let (tx, ty) = (rx * turn.cos(), ry * turn.sin());
            (
                centre.0 + tx * cos - ty * sin,
                centre.1 + tx * sin + ty * cos,
            )
        })
        .collect()
}

/// The specular ellipse's outline for `C`: radii [`GLINT_RX`] × [`GLINT_RY`],
/// turned [`GLINT_ROTATION`], at [`glint_centre`].
pub(crate) fn glint_outline(cut: u8) -> Vec<(f32, f32)> {
    ellipse_points(glint_centre(cut), GLINT_RX, GLINT_RY, GLINT_ROTATION)
}

/// The part of the specular ellipse's sheet y that its `L → transparent`
/// gradient lights: the outline's vertical extent intersected with
/// `GLINT_TOP..GLINT_BOTTOM`, or `None` where the ellipse lies below the
/// gradient's transparent foot (`C = 1`).
pub(crate) fn glint_intersection(cut: u8) -> Option<(f32, f32)> {
    let outline = glint_outline(cut);
    let (min, max) = outline
        .iter()
        .fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), p| {
            (lo.min(p.1), hi.max(p.1))
        });
    let from = min.max(GLINT_TOP);
    let to = max.min(GLINT_BOTTOM);
    (to > from).then_some((from, to))
}

/// One rising bubble on the expanded plate.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Bubble {
    /// The radius.
    pub(crate) r: f32,
    /// The centre across the plate.
    pub(crate) x: f32,
    /// The centre down the plate.
    pub(crate) y: f32,
}

/// The five bubbles at `elapsed` seconds: `y = 71 − ((8t + 13i) mod 52)`,
/// `x = 69 + 3·sin(3i + t)`, radius `1.2 + 0.35i`.
pub(crate) fn bubbles_at(elapsed: f64) -> Vec<Bubble> {
    (0..BUBBLES)
        .map(|index| {
            let i = index as f64;
            let drop = (elapsed * BUBBLE_RISE + BUBBLE_STAGGER * i).rem_euclid(BUBBLE_DROP);
            let sway = (3. * i + elapsed).sin() as f32;
            Bubble {
                r: BUBBLE_RADIUS + BUBBLE_GROWTH * index as f32,
                x: BUBBLE_X + BUBBLE_SWAY * sway,
                y: (BUBBLE_TOP - drop) as f32,
            }
        })
        .collect()
}

/// The art canvas in the expanded plate: the whole plate inside its 1 px
/// border (PRD §56).
pub(crate) fn art_box(rect: Rect) -> Rect {
    Rect::new(
        rect.left + BORDER,
        rect.top + BORDER,
        rect.width() - 2. * BORDER,
        rect.height() - 2. * BORDER,
    )
}

/// The art box in the folded tab: the 26 px lens box at the tab's leading
/// inset, on the physical left in every locale (PRD §56).
pub(crate) fn tab_box(rect: Rect, metrics: Metrics) -> Rect {
    Rect::new(
        rect.left + metrics.inset,
        rect.top + (rect.height() - metrics.mark) / 2.,
        metrics.mark,
        metrics.mark,
    )
}

/// Where one plate's sheet stands, in the plate's own pixels: the canvas origin
/// and one sheet unit across and down.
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
    /// The expanded plate's frame: the plate's own 346 × 92 canvas at one unit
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

    /// The sheet rectangle `(x, y, w, h)` in the window's pixels.
    pub(crate) fn rect(&self, x: f32, y: f32, w: f32, h: f32) -> (f32, f32, f32, f32) {
        (
            self.x + x * self.u,
            self.y + y * self.u,
            w * self.u,
            h * self.u,
        )
    }

    /// A sheet point in the window's pixels.
    pub(crate) fn point(&self, x: f32, y: f32) -> (f32, f32) {
        (self.x + x * self.u, self.y + y * self.u)
    }
}
