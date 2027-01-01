// ABOUTME: Cut & Paste's geometry (Atlas volumeArt ix = 16): the Park-Miller layout, the torn outline, the clip, the bursts and the underline.
//! The sheet geometry of treatment 32 (PRD §57): the grain and slip layout the
//! Atlas Park-Miller stream seeds from `D`, the `.folio.t31` clip-path and its
//! ear-clipped triangles, the tilted band and halftone dots, the project strip,
//! the expanded and folded bursts, and the flexing underline. All coordinates
//! are the Atlas canvas's own 390 × 108 sheet units; the painter maps them with
//! [`Frame`](super::Frame).

use std::f32::consts::PI;
use std::sync::OnceLock;
use std::time::Instant;

use unicode_segmentation::UnicodeSegmentation;

use super::super::display::Density;
use super::{
    BAND_ANGLE, BAND_BOX, BAND_ORIGIN, BURST_CENTRE, BURST_FLARE, BURST_INNER, BURST_OUTER,
    BURST_ROTATION, CLIP_PATH, DOT_COLUMNS, DOT_ORIGIN_X, DOT_ORIGIN_Y, DOT_ROWS, DOT_STEP, DOTS,
    GENERATOR_MODULUS, GENERATOR_MULTIPLIER, GENERATOR_SPAN, GRAIN_MAX_HEIGHT, GRAIN_MAX_WIDTH,
    GRAINS, Grain, HOST_MAX_WIDTH, HOST_ROTATION_SPAN, HOST_ROTATION_SWING, HOST_Y_BASE,
    HOST_Y_SPAN, PLATE_HEIGHT, PLATE_WIDTH, SLIP_MAX_WIDTH, STRIP_ANGLE, STRIP_BOX, STRIP_ORIGIN,
    Slip, TAB_ANGLE_BASE, TAB_BURST_OUTER, TAB_CENTRE, TAB_INNER, TAB_SQUARE, TEXT_LEAD,
    UNDERLINE_FROM, UNDERLINE_RATE, UNDERLINE_REST, UNDERLINE_SWING, UNDERLINE_Y, clamped_cut,
    clamped_form,
};

/// One Park-Miller sample from the running state, as the Atlas `seed()` draws
/// it: `n = n × 16807 mod 2^31 − 1`, `(n − 1) / (2^31 − 2)`. The clamp keeps a
/// seed that lands the stream on zero inside the unit interval.
fn sample(state: &mut u64) -> f64 {
    *state = (*state * GENERATOR_MULTIPLIER) % GENERATOR_MODULUS;
    ((*state as f64 - 1.) / GENERATOR_SPAN).clamp(0., 1.)
}

/// The 2400 grain boxes `D` places across the plate: each box draws its x, y,
/// width and height in that order (Atlas `box(rand()*W, rand()*H, rand()*1.6,
/// rand()*2.3, …)`).
pub(crate) fn grain(detail: u32) -> Vec<Grain> {
    let mut state = u64::from(detail);
    let mut found = Vec::with_capacity(GRAINS);
    for _ in 0..GRAINS {
        let x = sample(&mut state) as f32 * PLATE_WIDTH;
        let y = sample(&mut state) as f32 * PLATE_HEIGHT;
        let w = sample(&mut state) as f32 * GRAIN_MAX_WIDTH;
        let h = sample(&mut state) as f32 * GRAIN_MAX_HEIGHT;
        found.push(Grain { h, w, x, y });
    }
    found
}

/// The slip width for `count` host clusters: `min(49, 306 / count)`.
pub(crate) fn slip_width(count: usize) -> f32 {
    if count == 0 {
        return 0.;
    }
    (HOST_MAX_WIDTH / count as f32).min(SLIP_MAX_WIDTH)
}

/// The `count` host slips `D` places, after the 2400 grain boxes' 9600 draws:
/// for each slip its turn `rand()·.24 − .12`, then its centre `y = 39 +
/// rand()·6`, in that order (Atlas `let offset = rand()*.24-.12;
/// at(25+width*(i+.5), 39+rand()*6, offset, …)`). A slip's `x` is
/// `25 + width·(i + .5)` with [`slip_width`].
pub(crate) fn slips(detail: u32, count: usize) -> Vec<Slip> {
    let mut state = u64::from(detail);
    for _ in 0..GRAINS * 4 {
        let _ = sample(&mut state);
    }
    let width = slip_width(count);
    let mut found = Vec::with_capacity(count);
    for index in 0..count {
        let offset = (sample(&mut state) * f64::from(HOST_ROTATION_SPAN)
            - f64::from(HOST_ROTATION_SWING)) as f32;
        let y = (f64::from(HOST_Y_BASE) + sample(&mut state) * f64::from(HOST_Y_SPAN)) as f32;
        let x = TEXT_LEAD + width * (index as f32 + 0.5);
        found.push(Slip { offset, x, y });
    }
    found
}

/// The grapheme clusters of `text`, the unit one host slip carries (Atlas
/// `h[i]` counts UTF-16 code units; the app keeps combining marks and
/// surrogate pairs together).
pub(crate) fn clusters(text: &str) -> Vec<&str> {
    text.graphemes(true).collect()
}

/// A local point in the tilted band's frame in the sheet's coordinates:
/// `at(40, 40, -.13, …)`.
pub(crate) fn band_point(local: (f32, f32)) -> (f32, f32) {
    let (sin, cos) = BAND_ANGLE.sin_cos();
    (
        BAND_ORIGIN.0 + local.0 * cos - local.1 * sin,
        BAND_ORIGIN.1 + local.0 * sin + local.1 * cos,
    )
}

/// The band box `box(-50, -17, W + 10, 45)` rotated about [`BAND_ORIGIN`]:
/// corners clockwise from its local upper left.
pub(crate) fn band_quad() -> [(f32, f32); 4] {
    let (x, y, width, height) = BAND_BOX;
    [
        band_point((x, y)),
        band_point((x + width, y)),
        band_point((x + width, y + height)),
        band_point((x, y + height)),
    ]
}

/// The 1820 halftone dot centres in the sheet's coordinates:
/// `dots(-20, -17, W, 42, 3, .65, D+'4c')`, fourteen rows of 130 at a 3-unit
/// pitch, odd rows shifted half a step.
pub(crate) fn dots() -> Vec<(f32, f32)> {
    let mut found = Vec::with_capacity(DOTS);
    for row in 0..DOT_ROWS {
        let shift = if row % 2 == 1 { DOT_STEP / 2. } else { 0. };
        let y = DOT_ORIGIN_Y + row as f32 * DOT_STEP;
        for column in 0..DOT_COLUMNS {
            let x = DOT_ORIGIN_X + column as f32 * DOT_STEP + shift;
            found.push(band_point((x, y)));
        }
    }
    found
}

/// The project strip's rotated box corners in the sheet's coordinates:
/// `at(108, 86, -.016, box(-91, -13, 188, 26))`.
pub(crate) fn project_strip_quad() -> [(f32, f32); 4] {
    let (sin, cos) = STRIP_ANGLE.sin_cos();
    let point = |x: f32, y: f32| {
        (
            STRIP_ORIGIN.0 + x * cos - y * sin,
            STRIP_ORIGIN.1 + x * sin + y * cos,
        )
    };
    let (x, y, width, height) = STRIP_BOX;
    [
        point(x, y),
        point(x + width, y),
        point(x + width, y + height),
        point(x, y + height),
    ]
}

/// One `burst(x, y, n, inner, outer, f, r)`'s vertices: `n·2` of them around
/// `centre`, even vertices at `outer` and odd at `inner`, at angles
/// `i·π/n + rotation` (Atlas `burst`).
fn burst_points(
    centre: (f32, f32),
    count: usize,
    inner: f32,
    outer: f32,
    rotation: f32,
) -> Vec<(f32, f32)> {
    (0..count * 2)
        .map(|index| {
            let radius = if index % 2 == 0 { outer } else { inner };
            let angle = index as f32 * PI / count as f32 + rotation;
            (
                centre.0 + radius * angle.cos(),
                centre.1 + radius * angle.sin(),
            )
        })
        .collect()
}

/// The expanded burst's vertices: `(343, 75)`, `[3, 5, 8, 4, 11][F]` points,
/// inner radius `[18, 22, 11, 15][C]`, outer 34 and `.37·C` radians.
pub(crate) fn expanding_burst(form: u8, cut: u8) -> Vec<(f32, f32)> {
    let form = usize::from(clamped_form(form));
    let cut = usize::from(clamped_cut(cut));
    burst_points(
        BURST_CENTRE,
        BURST_FLARE[form],
        BURST_INNER[cut],
        BURST_OUTER,
        BURST_ROTATION * cut as f32,
    )
}

/// The folded tab's square turn for `cut`: `.37·C − .2` radians.
pub(crate) fn tab_angle(cut: u8) -> f32 {
    BURST_ROTATION * f32::from(clamped_cut(cut)) + TAB_ANGLE_BASE
}

/// The folded tab's 22-unit square `box(-11, -11, 22, 22)` turned about
/// (14, 14) by [`tab_angle`], clockwise from its unrotated upper left.
pub(crate) fn tab_square(cut: u8) -> [(f32, f32); 4] {
    let (sin, cos) = tab_angle(cut).sin_cos();
    let half = TAB_SQUARE / 2.;
    let point = |x: f32, y: f32| {
        (
            TAB_CENTRE.0 + x * cos - y * sin,
            TAB_CENTRE.1 + x * sin + y * cos,
        )
    };
    [
        point(-half, -half),
        point(half, -half),
        point(half, half),
        point(-half, half),
    ]
}

/// The folded tab's paper burst: `[3, 5, 8, 4, 11][F]` points about (14, 14),
/// inner radius `[4, 7, 3, 6][C]`, outer 11, turned [`tab_angle`] radians.
pub(crate) fn tab_burst(form: u8, cut: u8) -> Vec<(f32, f32)> {
    let form = usize::from(clamped_form(form));
    let cut = usize::from(clamped_cut(cut));
    burst_points(
        TAB_CENTRE,
        BURST_FLARE[form],
        TAB_INNER[cut],
        TAB_BURST_OUTER,
        tab_angle(cut as u8),
    )
}

/// The burst's vertex count for `form`: two for each of its `[3, 5, 8, 4,
/// 11][F]` points.
#[cfg(test)]
pub(crate) fn burst_vertices(form: u8) -> usize {
    BURST_FLARE[usize::from(clamped_form(form))] * 2
}

/// The underline's end x at `elapsed` seconds: `285 + 11·sin(2t)`, the angle
/// reduced to one turn in `f64` before the cast.
pub(crate) fn underline_x_at(elapsed: f64) -> f32 {
    let angle = (elapsed * UNDERLINE_RATE).rem_euclid(std::f64::consts::TAU) as f32;
    UNDERLINE_REST + UNDERLINE_SWING * angle.sin()
}

/// The underline's end x for `animates` at `elapsed` seconds: the rest frame
/// `x = 285` where the plate may not animate, and [`underline_x_at`] where it
/// may.
pub(crate) fn underline_x_elapsed(animates: bool, elapsed: f64) -> f32 {
    if animates {
        underline_x_at(elapsed)
    } else {
        UNDERLINE_REST
    }
}

/// When this process first drew a Cut & Paste plate: one clock across every
/// window and every repaint.
fn epoch() -> Instant {
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    *EPOCH.get_or_init(crate::motion::now)
}

/// The underline's end x now: the rest frame where the plate may not animate
/// (ID-05, MT-02), and the running sine otherwise.
pub(crate) fn underline_x(animates: bool) -> f32 {
    if !animates {
        return UNDERLINE_REST;
    }
    let elapsed = crate::motion::now()
        .saturating_duration_since(epoch())
        .as_secs_f64();
    underline_x_elapsed(true, elapsed)
}

/// The underline's end x for `density` and `animates`: the expanded plate's
/// clock and the folded tab's rest frame, which reads no clock.
pub(crate) fn scene_underline_x(density: Density, animates: bool) -> f32 {
    match density {
        Density::Expanded => underline_x(animates),
        Density::Tab => UNDERLINE_REST,
    }
}

/// The two endpoints of the underline for end x `end`. The start stands fixed
/// at `(216, 88)` and the end at `y = 76`.
pub(crate) fn underline_points(end: f32) -> [(f32, f32); 2] {
    [UNDERLINE_FROM, (end, UNDERLINE_Y)]
}

/// The plate's clipped outline in the plate's own pixels: the Atlas
/// `.folio.t31:not(.mini)` `polygon(…)` percentages mapped onto `width` by
/// `height`.
pub(crate) fn plate_outline(width: f32, height: f32) -> [(f32, f32); 16] {
    std::array::from_fn(|index| {
        let (x, y) = CLIP_PATH[index];
        (x * width, y * height)
    })
}

/// The signed area of a polygon: positive when its vertices run clockwise in
/// screen coordinates (y down).
fn signed_area(points: &[(f32, f32)]) -> f32 {
    let mut sum = 0.;
    for index in 0..points.len() {
        let (x1, y1) = points[index];
        let (x2, y2) = points[(index + 1) % points.len()];
        sum += x1 * y2 - x2 * y1;
    }
    sum * 0.5
}

/// Where the segment `p`–`q` crosses the infinite edge `a`–`b`.
fn crossing(p: (f32, f32), q: (f32, f32), a: (f32, f32), b: (f32, f32)) -> (f32, f32) {
    let d = (q.0 - p.0, q.1 - p.1);
    let e = (b.0 - a.0, b.1 - a.1);
    let denominator = d.0 * e.1 - d.1 * e.0;
    if denominator.abs() <= f32::EPSILON {
        return q;
    }
    let t = ((a.0 - p.0) * e.1 - (a.1 - p.1) * e.0) / denominator;
    (p.0 + d.0 * t, p.1 + d.1 * t)
}

/// The part of `subject` inside the convex `clip` polygon (Sutherland–Hodgman),
/// in the polygon's own coordinates. The clip is oriented clockwise in screen
/// coordinates before clipping, whatever order its vertices arrive in.
pub(crate) fn clip_convex(subject: &[(f32, f32)], clip: &[(f32, f32)]) -> Vec<(f32, f32)> {
    if subject.len() < 3 || clip.len() < 3 {
        return Vec::new();
    }
    let mut clip = clip.to_vec();
    if signed_area(&clip) < 0. {
        clip.reverse();
    }
    let mut output = subject.to_vec();
    for index in 0..clip.len() {
        if output.is_empty() {
            break;
        }
        let a = clip[index];
        let b = clip[(index + 1) % clip.len()];
        let inside = |point: (f32, f32)| {
            (b.0 - a.0) * (point.1 - a.1) - (b.1 - a.1) * (point.0 - a.0) >= -1e-4
        };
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

/// Whether `point` lies inside the simple polygon `outline` by the even-odd
/// ray cast.
pub(crate) fn inside_outline(point: (f32, f32), outline: &[(f32, f32)]) -> bool {
    let mut inside = false;
    for index in 0..outline.len() {
        let a = outline[index];
        let b = outline[(index + 1) % outline.len()];
        if (a.1 > point.1) != (b.1 > point.1)
            && point.0 < (b.0 - a.0) * (point.1 - a.1) / (b.1 - a.1) + a.0
        {
            inside = !inside;
        }
    }
    inside
}

/// Whether `point` lies inside the triangle `a`, `b`, `c`, edges included.
fn inside_triangle(point: (f32, f32), a: (f32, f32), b: (f32, f32), c: (f32, f32)) -> bool {
    let cross = |p: (f32, f32), q: (f32, f32), r: (f32, f32)| {
        (q.0 - p.0) * (r.1 - p.1) - (q.1 - p.1) * (r.0 - p.0)
    };
    let (ab, bc, ca) = (cross(a, b, point), cross(b, c, point), cross(c, a, point));
    (ab >= -1e-4 && bc >= -1e-4 && ca >= -1e-4) || (ab <= 1e-4 && bc <= 1e-4 && ca <= 1e-4)
}

/// The torn plate's outline split into ear-clipped triangles in the plate's
/// own pixels, so a non-convex art shape can be clipped to it by Sutherland–
/// Hodgman against each convex piece.
pub(crate) fn plate_triangles(width: f32, height: f32) -> Vec<[(f32, f32); 3]> {
    let mut polygon: Vec<(f32, f32)> = plate_outline(width, height).to_vec();
    if signed_area(&polygon) < 0. {
        polygon.reverse();
    }
    let mut triangles = Vec::with_capacity(polygon.len().saturating_sub(2));
    while polygon.len() > 3 {
        let count = polygon.len();
        let mut ear = None;
        for index in 0..count {
            let previous = polygon[(index + count - 1) % count];
            let current = polygon[index];
            let next = polygon[(index + 1) % count];
            let cross = (current.0 - previous.0) * (next.1 - current.1)
                - (current.1 - previous.1) * (next.0 - current.0);
            if cross <= 1e-4 {
                continue;
            }
            let mut contains = false;
            for (other, &point) in polygon.iter().enumerate() {
                if other == index || other == (index + count - 1) % count {
                    continue;
                }
                if other == (index + 1) % count {
                    continue;
                }
                if inside_triangle(point, previous, current, next) {
                    contains = true;
                    break;
                }
            }
            if !contains {
                ear = Some(index);
                break;
            }
        }
        let Some(index) = ear else {
            break;
        };
        let previous = polygon[(index + count - 1) % count];
        let next = polygon[(index + 1) % count];
        triangles.push([previous, polygon[index], next]);
        polygon.remove(index);
    }
    if polygon.len() == 3 {
        triangles.push([polygon[0], polygon[1], polygon[2]]);
    }
    triangles
}
