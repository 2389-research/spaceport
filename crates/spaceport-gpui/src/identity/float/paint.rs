// ABOUTME: Float's painter: the glass plate gradient, label plane, lens, specular ellipse, dimples, rising bubbles and folded lens.
// ABOUTME: Holds GPUI types and decides no colour, size, form or motion: its caller brings all four.

//! Treatment 31's painted plate (PRD §56, Atlas `volumeArt` `ix = 15`), inside
//! [`super`]'s constants: the 346 × 92 glass plate's vertical field gradient,
//! the translucent label plane, the 40-unit lens with its stacked gradients,
//! `C`'s rim, the 21-unit centre disc and the specular ellipse, `F`'s dimples
//! and the five rising bubbles — and, on the folded tab, the 28 × 28 mini lens
//! with its rim, glint and dimples.
//!
//! Every colour comes from [`palette`](super::super::palette) through the
//! [`Reading`](super::super::palette::Reading) and [`super`]'s held volume-ink
//! helpers, every polygon from [`super`]'s geometry and every size from the
//! supermodule: this module chooses none of them. The vertical gradients are
//! painted one feature segment at a time so GPUI's two-stop linear gradient
//! interpolates the Atlas stops exactly over each band; a circle's band is that
//! circle clipped to the segment's sheet y. Only the bubbles read the clock,
//! through [`super::rise`], which stands at the rest frame where the plate may
//! not animate and on the folded tab, which draws no bubbles.

use gpui::{
    AnyElement, Bounds, FontWeight, PathBuilder, Pixels, Window, canvas, div, fill,
    linear_color_stop, linear_gradient, point, prelude::*, px, rgb, rgba, size,
};
use spaceport_widgets::fonts::StyledFont;

use super::super::display::{Density, Metrics, Style};
use super::super::measure::{Placement, Rect};
use super::super::paint::{Ink, part_of};
use super::super::palette::Reading;
use super::{
    BORDER, BUBBLE_ALPHA, DIMPLE_BOTTOM, DIMPLE_TOP, GLINT_BOTTOM, GLINT_TOP, HOST_LEAD,
    LABEL_ALPHA, LABEL_BOX, LABEL_RADIUS, LENS_CENTRE, LENS_CENTRE_RADIUS, LENS_INNER_BOTTOM,
    LENS_INNER_RADIUS, LENS_INNER_TOP, LENS_OUTER_ALPHA, LENS_OUTER_BOTTOM, LENS_OUTER_RADIUS,
    LENS_OUTER_STROKE, LENS_OUTER_TOP, LENS_RIM_RADIUS, PLATE_HEIGHT, PLATE_STOPS, PLATE_WIDTH,
    RimStyle, TAB_CENTRE, TAB_DISC_RADIUS, TAB_GLINT_RADIUS, TAB_GRADIENT_BOTTOM, TAB_GRADIENT_TOP,
    TAB_LENS_RADIUS, TAB_RIM_RADIUS, TAB_RIM_STROKE, TabRim, accent_fill, bubbles_at, centre_ink,
    circle_bands, circle_points, companion_fill, deep_ink, dimple_stops, expanded_dimples,
    glint_intersection, glint_outline, glint_stops, gradient_at, hue, inner_stops, outer_stops,
    plate_stops, rim_is_light, rim_style, rise, tab_dimple_fill_light, tab_dimples,
    tab_glint_centre, tab_rim, tab_stops, with_alpha,
};

/// Everything one plate's canvas paints, as plain data.
#[derive(Clone, Copy, Debug)]
struct Scene {
    /// `C`: the rim, the glint's quarter turn and the tab's dimple polarity.
    cut: u8,
    /// The plate's density: the expanded glass lens or the folded tab.
    density: Density,
    /// `F`: the dimple arrangement.
    form: u8,
    /// The bubbles' clock in seconds: zero at rest and never read in the tab.
    rise: f64,
}

/// The inks one plate paints with, decided once from the reading and the
/// colour mode.
#[derive(Clone, Copy, Debug)]
struct Inks {
    /// The painted accent `A`: the lens and tab gradients' warm stop.
    accent: u32,
    /// The 21-unit centre disc's colour and alpha.
    centre: (u32, u32),
    /// The painted companion `B`: the plate and dimple gradients' blue stop.
    companion: u32,
    /// The painted deep ink `D`/`F`: the strokes and dark rims.
    deep: u32,
    /// The plate's ground `L`/`P`: the field, the light rims and the glint.
    ground: u32,
}

impl Inks {
    /// The inks for `reading` in `ink`'s colour mode and tint.
    fn of(reading: Reading, ink: &Ink<'_>) -> Self {
        let mode = ink.color_mode;
        let hue = hue(ink.tint, ink.theme);
        Self {
            accent: accent_fill(reading, mode, hue),
            centre: centre_ink(reading, mode, hue),
            companion: companion_fill(reading, mode, hue),
            deep: deep_ink(reading, mode, hue),
            ground: reading.ground,
        }
    }
}

/// The scene one plate draws from `ink`, or `None` where the workspace holds
/// every slot and there is no glass to draw (H-06).
fn scene(placement: &Placement, ink: &Ink<'_>) -> Option<Scene> {
    let display = &placement.display;
    let inputs = display.commit.art.inputs?;
    let density = display.density;
    Some(Scene {
        cut: inputs.cut,
        density,
        form: inputs.form,
        rise: rise(ink.animates, density),
    })
}

/// The Float body inside `paint::badge`'s plate: the lens canvas (or the tab's
/// 26 px art box) and the words the text column leaves.
pub(crate) fn body(
    placement: &Placement,
    metrics: Metrics,
    reading: Reading,
    ink: &Ink<'_>,
    plate: Rect,
) -> AnyElement {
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
    let box_ = match scene(placement, ink) {
        Some(scene) => box_.child(art(scene, metrics, reading, ink)),
        None => box_,
    };
    div()
        .child(box_)
        .child(words(placement, metrics, reading, ink, plate))
        .into_any_element()
}

/// The glass canvas inside the mask box, under the density's own selector:
/// `identity-float` on the expanded plate and `identity-float-tab` on the
/// folded tab, so a proof reads one canvas and never the other.
fn art(scene: Scene, metrics: Metrics, reading: Reading, ink: &Ink<'_>) -> AnyElement {
    let selector = match scene.density {
        Density::Expanded => "identity-float",
        Density::Tab => "identity-float-tab",
    };
    let inks = Inks::of(reading, ink);
    div()
        .debug_selector(move || selector.into())
        .absolute()
        .size_full()
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| paint(bounds, window, &scene, metrics, inks),
            )
            .absolute()
            .size_full(),
        )
        .into_any_element()
}

/// The expanded plate's words — the project above the host line — or the
/// folded tab's line, in the column the lens leaves.
fn words(
    placement: &Placement,
    metrics: Metrics,
    reading: Reading,
    ink: &Ink<'_>,
    plate: Rect,
) -> AnyElement {
    let display = &placement.display;
    let rect = placement.rect;
    let mut line = div().flex().items_center().gap(px(metrics.gap)).children(
        display
            .line
            .iter()
            .map(|part| part_of(part.role, &part.shaped(), reading, ink)),
    );
    if display.density == Density::Expanded {
        // The Atlas sets the host line two units in from the project's origin
        // (`mono(detail, 105, 69, 16)` beside `type(name, 103, …)`).
        line = line.ml(px(HOST_LEAD));
    }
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
        Density::Expanded => (super::TEXT_LEAD, super::TEXT_TRAIL),
        Density::Tab => (
            metrics.inset + metrics.mark + metrics.mark_gap,
            metrics.inset,
        ),
    };
    div()
        .absolute()
        .left(px(rect.left - plate.left - BORDER))
        .top(px(rect.top - plate.top - BORDER))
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
/// [`Style::Float`]'s `28 / 16` scale, semibold, one line high so the fitted
/// room and the painted words agree (AX-02).
fn project_line(project: &str, reading: Reading, ink: &Ink<'_>) -> AnyElement {
    let size = Style::Float.project_size(ink.text_size);
    div()
        .debug_selector(|| "identity-project".into())
        .flex_none()
        .text_size(px(size))
        .line_height(px(size))
        .text_font(ink.project)
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(reading.text))
        .whitespace_nowrap()
        .child(crate::sidebar::label_text(project))
        .into_any_element()
}

/// Paints the plate: the expanded glass lens or the folded tab's mini lens
/// (PRD §56).
fn paint(bounds: Bounds<Pixels>, window: &mut Window, scene: &Scene, metrics: Metrics, inks: Inks) {
    let (ox, oy) = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
    let (width, height) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
    match scene.density {
        Density::Expanded => {
            let plate = Rect::new(
                ox - BORDER,
                oy - BORDER,
                width + 2. * BORDER,
                height + 2. * BORDER,
            );
            paint_expanded(window, super::Frame::expanded(plate), scene, inks);
        }
        Density::Tab => paint_tab(window, super::Frame::tab(metrics).at(ox, oy), scene, inks),
    }
}

/// One rounded rectangle `rect` in sheet units, filled `colour` at `alpha`.
fn rounded_quad(
    window: &mut Window,
    frame: &super::Frame,
    rect: (f32, f32, f32, f32),
    radius: f32,
    colour: u32,
    alpha: u32,
) {
    let (x, y, width, height) = frame.rect(rect.0, rect.1, rect.2, rect.3);
    if width <= 0. || height <= 0. {
        return;
    }
    window.paint_quad(
        fill(
            Bounds::new(point(px(x), px(y)), size(px(width), px(height))),
            rgba(with_alpha(colour, alpha)),
        )
        .corner_radii(px(radius * frame.u)),
    );
}

/// One vertical two-stop gradient quad over `scroll` — `(x, y, width, height)`
/// in the window's pixels — from `top` to `bottom`.
fn gradient_quad(
    window: &mut Window,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    top: super::Stop,
    bottom: super::Stop,
) {
    if width <= 0. || height <= 0. {
        return;
    }
    window.paint_quad(fill(
        Bounds::new(point(px(x), px(y)), size(px(width), px(height))),
        linear_gradient(
            180.,
            linear_color_stop(rgba(with_alpha(top.colour, top.alpha)), 0.),
            linear_color_stop(rgba(with_alpha(bottom.colour, bottom.alpha)), 1.),
        ),
    ));
}

/// Fills `points` — already in the window's pixels — in `colour` at `alpha`.
fn fill_points(window: &mut Window, points: &[(f32, f32)], colour: u32, alpha: u32) {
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
        window.paint_path(path, rgba(with_alpha(colour, alpha)));
    }
}

/// Fills `points` — already in the window's pixels — with a vertical gradient
/// from `top` at the shape's upper edge to `bottom` at its lower edge.
fn fill_points_gradient(
    window: &mut Window,
    points: &[(f32, f32)],
    top: super::Stop,
    bottom: super::Stop,
) {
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
        window.paint_path(
            path,
            linear_gradient(
                180.,
                linear_color_stop(rgba(with_alpha(top.colour, top.alpha)), 0.),
                linear_color_stop(rgba(with_alpha(bottom.colour, bottom.alpha)), 1.),
            ),
        );
    }
}

/// Strokes the closed polygon `points` — already in the window's pixels — in
/// `colour` at `alpha`, `width` wide.
fn stroke_points(window: &mut Window, points: &[(f32, f32)], colour: u32, alpha: u32, width: f32) {
    if points.len() < 2 || width <= 0. {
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
        window.paint_path(path, rgba(with_alpha(colour, alpha)));
    }
}

/// `points` kept on the `keep_greater` side of the horizontal line at `bound`
/// with the edge crossings interpolated.
fn clip_horizontal(points: &[(f32, f32)], bound: f32, keep_greater: bool) -> Vec<(f32, f32)> {
    if points.is_empty() {
        return Vec::new();
    }
    let inside = |p: (f32, f32)| {
        if keep_greater {
            p.1 >= bound
        } else {
            p.1 <= bound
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
            let span = q.1 - p.1;
            let t = if span.abs() < f32::EPSILON {
                0.
            } else {
                (bound - p.1) / span
            };
            out.push((p.0 + (q.0 - p.0) * t, bound));
        }
    }
    out
}

/// `points` kept between the horizontal lines `low` and `high`.
fn clip_slab(points: &[(f32, f32)], low: f32, high: f32) -> Vec<(f32, f32)> {
    let kept = clip_horizontal(points, low, true);
    clip_horizontal(&kept, high, false)
}

/// Fills the circle at `centre` of `radius` with the vertical `stops` over
/// `top..bottom`, one feature segment at a time, each clipped to its band.
fn fill_circle_gradient(
    window: &mut Window,
    frame: &super::Frame,
    centre: (f32, f32),
    radius: f32,
    top: f32,
    bottom: f32,
    stops: &[super::Stop],
) {
    let placed: Vec<(f32, f32)> = circle_points(centre, radius)
        .into_iter()
        .map(|(x, y)| frame.point(x, y))
        .collect();
    for (from, to) in circle_bands(centre.1, radius, top, bottom, stops.len()) {
        let band = clip_slab(&placed, frame.y + from * frame.u, frame.y + to * frame.u);
        fill_points_gradient(
            window,
            &band,
            gradient_at(stops, top, bottom, from),
            gradient_at(stops, top, bottom, to),
        );
    }
}

/// Fills the disc at sheet `centre` of `radius` opaque in `colour`.
fn fill_disc(
    window: &mut Window,
    frame: &super::Frame,
    centre: (f32, f32),
    radius: f32,
    colour: u32,
    alpha: u32,
) {
    let points: Vec<(f32, f32)> = circle_points(centre, radius)
        .into_iter()
        .map(|(x, y)| frame.point(x, y))
        .collect();
    fill_points(window, &points, colour, alpha);
}

/// Strokes the circle at sheet `centre` of `radius` in `colour` at `alpha`.
fn stroke_disc(
    window: &mut Window,
    frame: &super::Frame,
    centre: (f32, f32),
    radius: f32,
    colour: u32,
    alpha: u32,
    width: f32,
) {
    let points: Vec<(f32, f32)> = circle_points(centre, radius)
        .into_iter()
        .map(|(x, y)| frame.point(x, y))
        .collect();
    stroke_points(window, &points, colour, alpha, width);
}

/// Paints the expanded plate's five-stop vertical field (Atlas
/// `gradient(0,0,0,H,L,L+'33',B+'3a',F+'32',L+'66')`).
fn paint_field(window: &mut Window, frame: super::Frame, inks: Inks) {
    let light = inks.ground;
    let (x, _, width, _) = frame.rect(0., 0., PLATE_WIDTH, PLATE_HEIGHT);
    let plate = plate_stops(light, inks.companion, inks.deep);
    for (index, pair) in plate.windows(2).enumerate() {
        let from = PLATE_HEIGHT * index as f32 / (PLATE_STOPS - 1) as f32;
        let to = PLATE_HEIGHT * (index + 1) as f32 / (PLATE_STOPS - 1) as f32;
        gradient_quad(
            window,
            x,
            frame.y + from * frame.u,
            width,
            (to - from) * frame.u,
            pair[0],
            pair[1],
        );
    }
}

/// Paints the label plane, outer and inner glass lenses, `C`'s rim and the
/// centre disc.
fn paint_lens(window: &mut Window, frame: super::Frame, scene: &Scene, inks: Inks) {
    let light = inks.ground;
    rounded_quad(window, &frame, LABEL_BOX, LABEL_RADIUS, light, LABEL_ALPHA);
    let outer = outer_stops(light, inks.accent, inks.deep);
    fill_circle_gradient(
        window,
        &frame,
        LENS_CENTRE,
        LENS_OUTER_RADIUS,
        LENS_OUTER_TOP,
        LENS_OUTER_BOTTOM,
        &outer,
    );
    stroke_disc(
        window,
        &frame,
        LENS_CENTRE,
        LENS_OUTER_RADIUS,
        inks.deep,
        LENS_OUTER_ALPHA,
        LENS_OUTER_STROKE * frame.u,
    );
    let inner = inner_stops(light, inks.accent, inks.deep);
    fill_circle_gradient(
        window,
        &frame,
        LENS_CENTRE,
        LENS_INNER_RADIUS,
        LENS_INNER_TOP,
        LENS_INNER_BOTTOM,
        &inner,
    );
    if rim_style(scene.cut) != RimStyle::Clear {
        let colour = if rim_is_light(scene.cut) == Some(true) {
            light
        } else {
            inks.deep
        };
        if let Some(width) = super::rim_width(scene.cut) {
            stroke_disc(
                window,
                &frame,
                LENS_CENTRE,
                LENS_RIM_RADIUS,
                colour,
                0xff,
                width * frame.u,
            );
        }
    }
    fill_disc(
        window,
        &frame,
        LENS_CENTRE,
        LENS_CENTRE_RADIUS,
        inks.centre.0,
        inks.centre.1,
    );
}

/// Paints `C`'s specular glint when it intersects the glass' visible band.
fn paint_glint(window: &mut Window, frame: super::Frame, cut: u8, light: u32) {
    let Some((from, to)) = glint_intersection(cut) else {
        return;
    };
    let outline: Vec<(f32, f32)> = glint_outline(cut)
        .into_iter()
        .map(|(x, y)| frame.point(x, y))
        .collect();
    let glint = clip_slab(&outline, frame.y + from * frame.u, frame.y + to * frame.u);
    let stops = glint_stops(light);
    fill_points_gradient(
        window,
        &glint,
        gradient_at(&stops, GLINT_TOP, GLINT_BOTTOM, from),
        gradient_at(&stops, GLINT_TOP, GLINT_BOTTOM, to),
    );
}

/// Paints `F`'s one to five dimples around the lens centre.
fn paint_dimples(window: &mut Window, frame: super::Frame, form: u8, inks: Inks) {
    let light = inks.ground;
    let stops = dimple_stops(light, inks.companion, inks.deep);
    for dimple in expanded_dimples(form) {
        fill_circle_gradient(
            window,
            &frame,
            dimple.centre,
            dimple.radius,
            DIMPLE_TOP,
            DIMPLE_BOTTOM,
            &stops,
        );
        stroke_disc(
            window,
            &frame,
            dimple.centre,
            dimple.radius,
            inks.deep,
            0xff,
            dimple.stroke * frame.u,
        );
    }
}

/// Paints the five rising bubbles at `rise`.
fn paint_bubbles(window: &mut Window, frame: super::Frame, rise: f64, light: u32) {
    for bubble in bubbles_at(rise) {
        fill_disc(
            window,
            &frame,
            (bubble.x, bubble.y),
            bubble.r,
            light,
            BUBBLE_ALPHA,
        );
    }
}

/// Paints the expanded glass plate in the Atlas's order: the field gradient,
/// the label plane, the lens, its rim, the centre disc, the glint, the dimples
/// and the rising bubbles (Atlas `volumeArt`, `ix === 15`).
fn paint_expanded(window: &mut Window, frame: super::Frame, scene: &Scene, inks: Inks) {
    paint_field(window, frame, inks);
    paint_lens(window, frame, scene, inks);
    paint_glint(window, frame, scene.cut, inks.ground);
    paint_dimples(window, frame, scene.form, inks);
    paint_bubbles(window, frame, scene.rise, inks.ground);
}

/// Paints the folded tab's 28-unit mini lens: the gradient lens, `C`'s rim, the
/// glint and `F`'s dimples (Atlas mini `case 15`).
fn paint_tab(window: &mut Window, frame: super::Frame, scene: &Scene, inks: Inks) {
    let light = inks.ground;
    let stops = tab_stops(light, inks.accent, inks.companion);
    fill_circle_gradient(
        window,
        &frame,
        TAB_CENTRE,
        TAB_LENS_RADIUS,
        TAB_GRADIENT_TOP,
        TAB_GRADIENT_BOTTOM,
        &stops,
    );
    match tab_rim(scene.cut) {
        TabRim::Clear => {}
        TabRim::DarkRing => stroke_disc(
            window,
            &frame,
            TAB_CENTRE,
            TAB_RIM_RADIUS,
            inks.deep,
            0xff,
            TAB_RIM_STROKE * frame.u,
        ),
        TabRim::LightRing => stroke_disc(
            window,
            &frame,
            TAB_CENTRE,
            TAB_RIM_RADIUS,
            light,
            0xff,
            TAB_RIM_STROKE * frame.u,
        ),
        TabRim::DarkDisc => fill_disc(window, &frame, TAB_CENTRE, TAB_DISC_RADIUS, inks.deep, 0xff),
    }
    let glint = tab_glint_centre(scene.cut);
    fill_disc(window, &frame, glint, TAB_GLINT_RADIUS, light, 0xff);
    let fill_light = tab_dimple_fill_light(scene.cut);
    let (fill, ring) = if fill_light {
        (light, inks.deep)
    } else {
        (inks.deep, light)
    };
    for dimple in tab_dimples(scene.form) {
        fill_disc(window, &frame, dimple.centre, dimple.radius, fill, 0xff);
        stroke_disc(
            window,
            &frame,
            dimple.centre,
            dimple.radius,
            ring,
            0xff,
            dimple.stroke * frame.u,
        );
    }
}
