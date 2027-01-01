// ABOUTME: Pinstripe's painter: the pinstriped sheet, the title ramp, the three lamps, the glass button, the session beads and the moving barber pole.
// ABOUTME: Holds GPUI types and decides no colour, size, form or motion: its caller brings all four.

//! Treatment 40's painted plate (PRD §65, Atlas `vintageArt` `i = 4`), inside
//! [`super`]'s constants and in the Atlas branch's painting order: the
//! pinstriped sheet and its rules, the title ramp and its white rules, the
//! three conventional lamps, the glass tab button, the separator, the session
//! beads in `C`'s housing and `F`'s arrangement, the ordinal's glass capsule,
//! the barber pole's housing, and the pole's moving bars under their gloss in a
//! layer clipped to the pole's rounded box; and the folded tab's strip with its
//! little bead canvas and the shared word line.
//!
//! Every colour comes from [`palette`](super::super::palette) through the
//! [`Reading`](super::super::palette::Reading) and [`super::inks`]'s branch
//! mapping, every shape from [`super`]'s geometry and every size from the
//! supermodule's constants: this module chooses none of them. Only the barber
//! pole reads a clock, through [`super::clock`], which stands at zero where the
//! plate may not animate and which the folded tab never reads. GPUI 0.3 paints a
//! two-stop linear gradient, so each of the Atlas's longer ramps is painted as
//! consecutive two-stop bands, one per share between its stops; on a rounded
//! shape each band is cut to the rounded outline so no stop paints its corners.

use gpui::{
    AnyElement, Background, Bounds, FontWeight, PathBuilder, Pixels, Window, canvas, div, fill,
    linear_color_stop, linear_gradient, point, prelude::*, px, rgb, rgba, size, transparent_black,
};
use spaceport_settings::ColorMode;
use spaceport_widgets::fonts::StyledFont;

use super::super::display::{Density, Metrics, Role};
use super::super::measure::{Placement, Rect};
use super::super::paint::{Ink, part_of, role_colour, selector};
use super::super::palette::Reading;
use super::{
    BORDER, Fill, Frame, HOST_LEAD, HOST_MAX_WIDTH, ORDINAL_LEAD, ORDINAL_WIDTH, POLE_INNER_HEIGHT,
    POLE_INNER_RADIUS, POLE_INNER_WIDTH, POLE_LEAD, PROJECT_MAX_WIDTH, Shape, TITLE_TOP, clock,
    expanded_shapes, host_size, host_top, ordinal_top, pole_phase, pole_shapes, pole_top,
    project_size, tab_beads, tab_shapes, tab_title_box, title_height,
};

/// Everything one plate's canvases paint, as plain data.
#[derive(Clone, Copy, Debug)]
struct Scene {
    /// `C`: the bead housing.
    cut: u8,
    /// `F`: the bead arrangement and its colour.
    form: u8,
    /// The barber pole's phase in sheet units: the expanded plate's motion, zero
    /// where it may not animate and never read in the folded tab.
    phase: f32,
}

/// The inks one plate paints with, decided once from the reading and the
/// colour mode.
#[derive(Clone, Copy, Debug)]
struct Strokes {
    /// The tint hue a tinted plate's ramp means.
    hue: u32,
    /// The plate's colour mode.
    mode: ColorMode,
    /// The reading the branch's held outlines and mapped stops read.
    reading: Reading,
}

impl Strokes {
    /// The branch inks for `reading` in `ink`'s colour mode and tint.
    fn of(reading: Reading, ink: &Ink<'_>) -> Self {
        Self {
            hue: super::hue(ink.tint, ink.theme),
            mode: ink.color_mode,
            reading,
        }
    }

    /// One branch raw stop's final painted colour, as the `rrggbbaa` value
    /// GPUI's `rgba()` paints.
    fn paint(&self, raw: u32) -> u32 {
        super::paint_ink(raw, self.reading, self.mode, self.hue)
    }
}

/// The scene one plate draws from `ink`, or `None` where the workspace holds
/// every slot and there is no study to draw (H-06).
fn scene(placement: &Placement, ink: &Ink<'_>) -> Option<Scene> {
    let display = &placement.display;
    let inputs = display.commit.art.inputs?;
    Some(Scene {
        cut: inputs.cut,
        form: inputs.form,
        phase: pole_phase(clock(ink.animates, display.density)),
    })
}

/// The Pinstripe body inside `paint::badge`'s plate: the sheet and its pole and
/// words on the expanded plate, the strip, the bead box and the centred title
/// on the folded tab.
pub(crate) fn body(
    placement: &Placement,
    metrics: Metrics,
    reading: Reading,
    ink: &Ink<'_>,
    plate: Rect,
) -> AnyElement {
    match placement.display.density {
        Density::Expanded => expanded(placement, reading, ink, plate),
        Density::Tab => tab(placement, metrics, reading, ink, plate),
    }
}

/// The inner plate's box in the badge's content coordinates: the badge's 1 px
/// border shifts absolute children inward, so every absolute layer subtracts it
/// to sit on the box the measure step returned.
fn inner_mask(placement: &Placement, plate: Rect) -> Rect {
    let mask = placement.mask;
    Rect::new(
        mask.left - plate.left - BORDER,
        mask.top - plate.top - BORDER,
        mask.width(),
        mask.height(),
    )
}

/// The expanded plate: the sheet canvas and its clipped pole layer when the
/// workspace holds a slot, then the project, host and ordinal words.
fn expanded(placement: &Placement, reading: Reading, ink: &Ink<'_>, plate: Rect) -> AnyElement {
    let rect = placement.rect;
    let area = inner_mask(placement, plate);
    let scene = scene(placement, ink);
    let strokes = Strokes::of(reading, ink);
    let mut layers: Vec<AnyElement> = Vec::with_capacity(3);
    if let Some(scene) = scene {
        let shapes = expanded_shapes(
            scene.form,
            scene.cut,
            ink.text_size,
            rect.width(),
            rect.height(),
        );
        layers.push(
            div()
                .debug_selector(|| "identity-mark".into())
                .absolute()
                .left(px(area.left))
                .top(px(area.top))
                .w(px(area.width()))
                .h(px(area.height()))
                .child(art_layer(
                    Rect::new(0., 0., area.width(), area.height()),
                    rect,
                    shapes,
                    strokes,
                    "identity-pinstripe",
                ))
                .into_any_element(),
        );
        layers.push(pole_layer(placement, plate, ink, scene, strokes));
    }
    layers.push(expanded_words(placement, reading, ink, plate));
    div().children(layers).into_any_element()
}

/// The barber pole's moving layer: the bars and their gloss, drawn in a child
/// layer clipped to the pole's inner rounded box `(87, 81, 264, 13)` at radius
/// 7, so no bar spills onto the housing's edge.
fn pole_layer(
    placement: &Placement,
    plate: Rect,
    ink: &Ink<'_>,
    scene: Scene,
    strokes: Strokes,
) -> AnyElement {
    let rect = placement.rect;
    let ox = rect.left - plate.left;
    let oy = rect.top - plate.top;
    let shapes = pole_shapes(ink.text_size, rect.width(), scene.phase);
    let frame = Frame::expanded(rect);
    let layer = div()
        .debug_selector(|| "identity-pinstripe-pole".into())
        .absolute()
        .left(px(POLE_LEAD + super::POLE_INNER_INSET - BORDER + ox))
        .top(px(pole_top(ink.text_size) + super::POLE_INNER_INSET
            - BORDER
            + oy))
        .w(px(POLE_INNER_WIDTH))
        .h(px(POLE_INNER_HEIGHT))
        .rounded(px(POLE_INNER_RADIUS))
        .overflow_hidden()
        .child(
            canvas(
                |_, _, _| (),
                move |_, _, window, _| paint_shapes(window, &frame, &shapes, strokes),
            )
            .absolute()
            .size_full(),
        );
    layer.into_any_element()
}

/// The expanded plate's words: the project centred in the title bar, the
/// oversized host under it and the ordinal centred in its own column at the
/// Atlas x = 316, with the grown plate's vertical column (AX-02).
fn expanded_words(
    placement: &Placement,
    reading: Reading,
    ink: &Ink<'_>,
    plate: Rect,
) -> AnyElement {
    let rect = placement.rect;
    let ox = rect.left - plate.left;
    let oy = rect.top - plate.top;
    let display = &placement.display;
    let title = title_height(ink.text_size);
    let mut nodes: Vec<AnyElement> = Vec::with_capacity(3);
    if let Some(project) = &display.project {
        let size = project_size(ink.text_size);
        nodes.push(
            div()
                .absolute()
                .left(px(super::TEXT_LEAD - BORDER + ox))
                .top(px(TITLE_TOP - BORDER + oy))
                .w(px(PROJECT_MAX_WIDTH))
                .h(px((title - 2. * TITLE_TOP).max(size)))
                .flex()
                .items_center()
                .justify_center()
                .child(project_line(project, size, reading, ink))
                .into_any_element(),
        );
    }
    let host_size = host_size(ink.text_size);
    if let Some(host) = display.line.iter().find(|part| part.role == Role::Host) {
        nodes.push(
            div()
                .absolute()
                .left(px(HOST_LEAD - BORDER + ox))
                .top(px(host_top(ink.text_size) - BORDER + oy))
                .w(px(HOST_MAX_WIDTH))
                .h(px(host_size))
                .flex()
                .child(host_line(host, host_size, reading, ink))
                .into_any_element(),
        );
    }
    if let Some(ordinal) = display.line.iter().find(|part| part.role == Role::Ordinal) {
        nodes.push(
            div()
                .absolute()
                .left(px(ORDINAL_LEAD - BORDER + ox))
                .top(px(ordinal_top(ink.text_size) - BORDER + oy))
                .w(px(ORDINAL_WIDTH))
                .h(px(ink.text_size))
                .flex()
                .items_center()
                .justify_center()
                .child(ordinal_line(ordinal, ink.text_size, reading, ink))
                .into_any_element(),
        );
    }
    div().children(nodes).into_any_element()
}

/// The expanded plate's project line in the configured project face at
/// [`super::PROJECT_SCALE`], semibold on its single line box.
fn project_line(project: &str, size: f32, reading: Reading, ink: &Ink<'_>) -> AnyElement {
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

/// The expanded plate's oversized host in the configured mono face at
/// [`super::HOST_SCALE`], quiet on the sheet.
fn host_line(
    part: &super::super::display::Part,
    size: f32,
    reading: Reading,
    ink: &Ink<'_>,
) -> AnyElement {
    let content = part.shaped();
    div()
        .debug_selector(|| selector(Role::Host).into())
        .flex_none()
        .text_size(px(size))
        .line_height(px(size))
        .text_font(ink.mono)
        .font_weight(crate::config::font_for(ink.mono).weight)
        .text_color(rgb(role_colour(Role::Host, reading)))
        .whitespace_nowrap()
        .child(crate::sidebar::label_text(&content))
        .into_any_element()
}

/// The expanded plate's ordinal beside the host: the display's literal `#n`,
/// never elided.
fn ordinal_line(
    part: &super::super::display::Part,
    size: f32,
    reading: Reading,
    ink: &Ink<'_>,
) -> AnyElement {
    let role = part.role;
    let content = part.shaped();
    div()
        .debug_selector(move || selector(role).into())
        .flex_none()
        .text_size(px(size))
        .line_height(px(size))
        .text_font(ink.mono)
        .font_weight(crate::config::font_for(ink.mono).weight)
        .text_color(rgb(role_colour(Role::Ordinal, reading)))
        .whitespace_nowrap()
        .child(crate::sidebar::label_text(&content))
        .into_any_element()
}

/// The folded tab: the strip across the tab, the 30 px bead box at the leading
/// inset and the shared line centred in the title column between the beads and
/// the reserved right margin.
fn tab(
    placement: &Placement,
    metrics: Metrics,
    reading: Reading,
    ink: &Ink<'_>,
    plate: Rect,
) -> AnyElement {
    let display = &placement.display;
    let rect = placement.rect;
    let ox = rect.left - plate.left;
    let oy = rect.top - plate.top;
    let scene = scene(placement, ink);
    let strokes = Strokes::of(reading, ink);
    let mut layers: Vec<AnyElement> = Vec::with_capacity(3);
    if scene.is_some() {
        layers.push(art_layer(
            Rect::new(
                ox,
                oy,
                rect.width() - 2. * BORDER,
                rect.height() - 2. * BORDER,
            ),
            rect,
            tab_shapes(rect.width(), rect.height()),
            strokes,
            "identity-pinstripe-tab",
        ));
    }
    let mask = inner_mask(placement, plate);
    let box_ = div()
        .debug_selector(|| "identity-mark".into())
        .absolute()
        .left(px(mask.left))
        .top(px(mask.top))
        .w(px(mask.width()))
        .h(px(mask.height()))
        .overflow_hidden();
    let box_ = match scene {
        Some(scene) => box_.child(bead_layer(
            placement.mask,
            tab_beads(scene.form, scene.cut),
            strokes,
            metrics,
        )),
        None => box_,
    };
    let (title_x, title_w) = tab_title_box(rect.width());
    let line = div().flex().items_center().gap(px(metrics.gap)).children(
        display
            .line
            .iter()
            .map(|part| part_of(part.role, &part.shaped(), reading, ink)),
    );
    let words = div()
        .absolute()
        .left(px(title_x - BORDER + ox))
        .top(px(oy - BORDER))
        .w(px(title_w))
        .h(px(rect.height()))
        .flex()
        .items_center()
        .justify_center()
        .child(line);
    layers.push(box_.into_any_element());
    layers.push(words.into_any_element());
    div().children(layers).into_any_element()
}

/// One canvas layer in the badge's content box `area`, painting `shapes` at the
/// plate `rect`'s own window position: the frame is the plate's rect, so the art
/// stays anchored to the plate rather than sliding with the handoff clip.
fn art_layer(
    area: Rect,
    rect: Rect,
    shapes: Vec<Shape>,
    strokes: Strokes,
    name: &'static str,
) -> AnyElement {
    let frame = Frame::expanded(rect);
    div()
        .debug_selector(move || name.into())
        .absolute()
        .left(px(area.left))
        .top(px(area.top))
        .w(px(area.width()))
        .h(px(area.height()))
        .child(
            canvas(
                |_, _, _| (),
                move |_, _, window, _| paint_shapes(window, &frame, &shapes, strokes),
            )
            .absolute()
            .size_full(),
        )
        .into_any_element()
}

/// The folded tab's little bead canvas inside the `identity-mark` box: the
/// 24-unit housing and its arrangement scaled into the 30 px art box and
/// centred on it.
fn bead_layer(mask: Rect, shapes: Vec<Shape>, strokes: Strokes, metrics: Metrics) -> AnyElement {
    let frame = Frame::tab(metrics).at(mask.left + metrics.mark / 2., mask.top + metrics.mark / 2.);
    div()
        .debug_selector(|| "identity-pinstripe-beads".into())
        .absolute()
        .size_full()
        .child(
            canvas(
                |_, _, _| (),
                move |_, _, window, _| paint_shapes(window, &frame, &shapes, strokes),
            )
            .absolute()
            .size_full(),
        )
        .into_any_element()
}

/// The bounds of one shape in the window's own pixels of `frame`.
fn bounds_of(frame: &Frame, x: f32, y: f32, width: f32, height: f32) -> Option<Bounds<Pixels>> {
    let (left, top) = frame.point(x, y);
    let (w, h) = (width * frame.ux, height * frame.uy);
    if w <= 0. || h <= 0. {
        return None;
    }
    Some(Bounds::new(point(px(left), px(top)), size(px(w), px(h))))
}

/// One fill painted into `bounds`: a flat colour, or a vertical two-stop
/// gradient from its top edge to its bottom edge. A longer ramp
/// ([`Fill::Bands`]) is painted one rounded slab at a time by its caller.
fn fill_of(fill: &Fill, strokes: Strokes) -> Background {
    match fill {
        Fill::Flat(ink) => rgba(strokes.paint(*ink)).into(),
        Fill::Vertical(top, bottom) => linear_gradient(
            180.,
            linear_color_stop(rgba(strokes.paint(*top)), 0.),
            linear_color_stop(rgba(strokes.paint(*bottom)), 1.),
        ),
        // A disc's fill is one gradient, so its caller paints only the ends;
        // the rounded-rectangle ramp is painted by [`rounded_bands`].
        Fill::Bands(stops) => {
            let first = stops.first().copied().unwrap_or(0);
            rgba(strokes.paint(first)).into()
        }
    }
}

/// One disc at `centre` of `radius` in sheet units, filled `face` and stroked
/// `stroke`: the lamps, the beads and the housings.
fn paint_disc(
    window: &mut Window,
    frame: &Frame,
    centre: (f32, f32),
    radius: f32,
    face: &Option<Fill>,
    stroke: Option<(u32, f32)>,
    strokes: Strokes,
) {
    let (cx, cy) = frame.point(centre.0, centre.1);
    let points = circle_points((cx, cy), radius * frame.ux);
    if let Some(face) = face {
        fill_points(window, &points, fill_of(face, strokes));
    }
    if let Some((ink, line)) = stroke {
        stroke_points(window, &points, strokes.paint(ink), line * frame.ux, true);
    }
}

/// One rounded rectangle `bounds`, `radius` rounded, filled `face` and stroked
/// `stroke`: a flat or two-stop fill is one rounded quad, an n-stop ramp is
/// painted one two-stop slab per share between its stops, each clipped to the
/// rounded outline; the stroke is one rounded outline over the fill.
fn paint_round(
    window: &mut Window,
    bounds: Bounds<Pixels>,
    radius: f32,
    face: &Fill,
    stroke: Option<(u32, f32)>,
    strokes: Strokes,
) {
    let r = px(radius);
    match face {
        Fill::Bands(stops) if stops.len() > 1 => rounded_bands(window, bounds, r, stops, strokes),
        _ => window.paint_quad(fill(bounds, fill_of(face, strokes)).corner_radii(r)),
    }
    if let Some((ink, line)) = stroke {
        window.paint_quad(
            fill(bounds, transparent_black())
                .corner_radii(r)
                .border_widths(px(line))
                .border_color(rgba(strokes.paint(ink))),
        );
    }
}

/// A rounded rectangle filled with the n-stop vertical ramp `stops`: one
/// two-stop slab per share between the stops, each cut from the rounded
/// outline so no stop paints outside the pill's arcs. GPUI 0.3 clips overflow
/// to a rectangle and a band quad's corner radii clamp to the band's own
/// height, so the silhouette is geometry here rather than a clip or a band.
fn rounded_bands(
    window: &mut Window,
    bounds: Bounds<Pixels>,
    radius: Pixels,
    stops: &[u32],
    strokes: Strokes,
) {
    let spans = stops.len().saturating_sub(1);
    if spans == 0 {
        return;
    }
    let outline = round_rect_points(bounds, radius);
    let top = f32::from(bounds.origin.y);
    let band = f32::from(bounds.size.height) / spans as f32;
    for (index, pair) in stops.windows(2).enumerate() {
        let low = top + band * index as f32;
        let high = top + band * (index + 1) as f32;
        fill_points(
            window,
            &clip_slab(&outline, low, high),
            linear_gradient(
                180.,
                linear_color_stop(rgba(strokes.paint(pair[0])), 0.),
                linear_color_stop(rgba(strokes.paint(pair[1])), 1.),
            ),
        );
    }
}

/// The outline of a rounded rectangle `bounds` with corner `radius` clamped to
/// half its shorter side, in the window's own pixels: each corner sampled into
/// [`CORNER_SAMPLES`] segments and joined by the straight edges, so the pill
/// silhouette can be clipped to horizontal gradient slabs.
fn round_rect_points(bounds: Bounds<Pixels>, radius: Pixels) -> Vec<(f32, f32)> {
    let left = f32::from(bounds.origin.x);
    let top = f32::from(bounds.origin.y);
    let width = f32::from(bounds.size.width);
    let height = f32::from(bounds.size.height);
    let r = f32::from(radius).min(width / 2.).min(height / 2.);
    if r <= 0. {
        return vec![
            (left, top),
            (left + width, top),
            (left + width, top + height),
            (left, top + height),
        ];
    }
    let quarter = std::f32::consts::FRAC_PI_2;
    let corners = [
        (left + r, top + r, std::f32::consts::PI),
        (left + width - r, top + r, 1.5 * std::f32::consts::PI),
        (left + width - r, top + height - r, 0.),
        (left + r, top + height - r, 0.5 * std::f32::consts::PI),
    ];
    let mut points = Vec::with_capacity(4 * (CORNER_SAMPLES + 1));
    for (cx, cy, start) in corners {
        for sample in 0..=CORNER_SAMPLES {
            let turn = start + quarter * sample as f32 / CORNER_SAMPLES as f32;
            points.push((cx + r * turn.cos(), cy + r * turn.sin()));
        }
    }
    points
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

/// How many segments each rounded corner is sampled into.
const CORNER_SAMPLES: usize = 8;

/// Paints `shapes` through `frame` in the window's own coordinates.
fn paint_shapes(window: &mut Window, frame: &Frame, shapes: &[Shape], strokes: Strokes) {
    for shape in shapes {
        match shape {
            Shape::Rect {
                x,
                y,
                width,
                height,
                ink,
            } => {
                if let Some(bounds) = bounds_of(frame, *x, *y, *width, *height) {
                    window.paint_quad(fill(bounds, rgba(strokes.paint(*ink))));
                }
            }
            Shape::Bands {
                x,
                y,
                width,
                height,
                stops,
            } => {
                let Some(bounds) = bounds_of(frame, *x, *y, *width, *height) else {
                    continue;
                };
                let spans = stops.len().saturating_sub(1);
                if spans == 0 {
                    continue;
                }
                let band = height * frame.uy / spans as f32;
                for (index, pair) in stops.windows(2).enumerate() {
                    let top = f32::from(bounds.origin.y) + band * index as f32;
                    let quad = Bounds::new(
                        point(bounds.origin.x, px(top)),
                        size(bounds.size.width, px(band)),
                    );
                    window.paint_quad(fill(
                        quad,
                        linear_gradient(
                            180.,
                            linear_color_stop(rgba(strokes.paint(pair[0])), 0.),
                            linear_color_stop(rgba(strokes.paint(pair[1])), 1.),
                        ),
                    ));
                }
            }
            Shape::Round {
                x,
                y,
                width,
                height,
                radius,
                fill: face,
                stroke,
            } => {
                if let Some(bounds) = bounds_of(frame, *x, *y, *width, *height) {
                    paint_round(window, bounds, *radius * frame.ux, face, *stroke, strokes);
                }
            }
            Shape::Disc {
                centre,
                radius,
                fill: face,
                stroke,
            } => paint_disc(window, frame, *centre, *radius, face, *stroke, strokes),
            Shape::Ellipse {
                centre,
                rx,
                ry,
                ink,
            } => {
                let (cx, cy) = frame.point(centre.0, centre.1);
                let points = ellipse_points((cx, cy), rx * frame.ux, ry * frame.uy);
                fill_points(window, &points, rgba(strokes.paint(*ink)).into());
            }
            Shape::Polygon { points, ink } => {
                let placed: Vec<(f32, f32)> =
                    points.iter().map(|&(x, y)| frame.point(x, y)).collect();
                fill_points(window, &placed, rgba(strokes.paint(*ink)).into());
            }
        }
    }
}

/// How many points a circle is sampled into.
const CIRCLE_SAMPLES: usize = 64;

/// A full circle of `radius` about `centre`, sampled from angle zero.
fn circle_points(centre: (f32, f32), radius: f32) -> Vec<(f32, f32)> {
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

/// An ellipse with semi-axes `rx` and `ry` about `centre`, sampled from angle
/// zero: the bead's white upper glint.
fn ellipse_points(centre: (f32, f32), rx: f32, ry: f32) -> Vec<(f32, f32)> {
    (0..CIRCLE_SAMPLES)
        .map(|sample| {
            let turn = std::f32::consts::TAU * sample as f32 / CIRCLE_SAMPLES as f32;
            (centre.0 + rx * turn.cos(), centre.1 + ry * turn.sin())
        })
        .collect()
}

/// Fills the closed polygon `points` with `background`.
fn fill_points(window: &mut Window, points: &[(f32, f32)], background: Background) {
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
        window.paint_path(path, background);
    }
}

/// Strokes `points` with `colour`, `width` wide, closing the path when
/// `closed`.
fn stroke_points(
    window: &mut Window,
    points: &[(f32, f32)],
    colour: u32,
    width: f32,
    closed: bool,
) {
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
    if closed {
        builder.close();
    }
    if let Ok(path) = builder.build() {
        window.paint_path(path, rgba(colour));
    }
}
