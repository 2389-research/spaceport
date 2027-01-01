// ABOUTME: Photon's painter: the gradient console plate, recessed host field, Workplace map, controls, meter bars, words and folded grid.
// ABOUTME: Holds GPUI types and decides no colour, size, form or motion: its caller brings all four.

//! Treatment 43's painted plate (PRD §68, Atlas `vintageArt` `i = 7`), inside
//! [`super`]'s constants and in the Atlas branch's painting order: the rounded
//! three-stop header gradient and pale field, the three round title controls
//! and shade bar, the recessed host field, the World View panel with its nine
//! wired cells, the eight activity bars, the project, host and ordinal words,
//! and the World View heading; and the folded tab's rounded gradient plate,
//! trailing control, shade bar, 20 px Workplace grid and shared line.
//!
//! Every colour comes from [`palette`](super::super::palette) through the
//! [`Reading`](super::super::palette::Reading) and [`super::inks`]'s branch
//! mapping, every shape from [`super`]'s geometry and every size from the
//! supermodule's constants: this module chooses none of them. Only the meter
//! bars read a clock, through [`super::clock`], which stands at the rest frame
//! where the plate may not animate and which the folded tab never reads.
//! GPUI 0.3 paints a two-stop linear gradient, so the plate's three-stop
//! header is laid as a bottom stop with two gradient bands and the controls
//! take their two-stop gradient over their own bounds.

use gpui::{
    AnyElement, Bounds, ContentMask, FontWeight, PathBuilder, Pixels, Window, canvas, div, fill,
    linear_color_stop, linear_gradient, point, prelude::*, px, rgb, size,
};
use spaceport_settings::ColorMode;
use spaceport_widgets::fonts::StyledFont;

use super::super::display::{Density, Metrics, Role};
use super::super::measure::{Placement, Rect};
use super::super::paint::{Ink, role_colour, selector};
use super::super::palette::Reading;
use super::{
    CORNER_RADIUS, HEADER_BAND, HOST_FIELD_TOP, HOST_LEAD, HOST_MAX_WIDTH, LINE_GAP, PANEL_LEFT,
    PANEL_TOP, PROJECT_MAX_WIDTH, Shape, TEXT_LEAD, V_PAD, WORLD_VIEW_HEIGHT, WORLD_VIEW_LEFT,
    WORLD_VIEW_SIZE, WORLD_VIEW_TOP, WORLD_VIEW_WIDTH, clock, expanded_plate_shapes,
    expanded_shapes, header_height, header_text_ink, host_size, project_size, tab_grid_shapes,
    tab_shapes, world_view_text_ink,
};

/// Everything one plate's canvases paint, as plain data.
#[derive(Clone, Copy, Debug)]
struct Scene {
    /// `C`: the Workplace wiring cut.
    cut: u8,
    /// The meter clock in seconds: the expanded plate's motion, zero where it
    /// may not animate and never read in the folded tab.
    elapsed: f64,
    /// `F`: the Workplace form, the tag bar and the bars' phase.
    form: u8,
}

/// The inks one plate paints with, decided once from the reading and the
/// colour mode.
#[derive(Clone, Copy, Debug)]
struct Strokes {
    /// The tint hue a tinted plate's ramp means.
    hue: u32,
    /// The plate's colour mode.
    mode: ColorMode,
    /// The reading the branch's held marks and mapped stops read.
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

    /// One branch raw stop's final painted colour.
    fn paint(&self, raw: u32) -> u32 {
        super::paint_ink(raw, self.reading, self.mode, self.hue)
    }
}

/// The scene one plate draws from `ink`, or `None` where the workspace holds
/// every slot and there is no map or meter to draw (H-06).
fn scene(placement: &Placement, ink: &Ink<'_>) -> Option<Scene> {
    let display = &placement.display;
    let inputs = display.commit.art.inputs?;
    Some(Scene {
        cut: inputs.cut,
        elapsed: clock(ink.animates, display.density),
        form: inputs.form,
    })
}

/// The Photon body inside `paint::badge`'s plate: the plate layer, art layer
/// and words on the expanded plate, or the plate, strip, grid and line on the
/// folded tab.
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

/// The destination plate's box in the badge's content coordinates, anchored
/// to `placement.rect` rather than the moving handoff clip.
fn plate_area(placement: &Placement, plate: Rect) -> Rect {
    let rect = placement.rect;
    Rect::new(
        rect.left - plate.left,
        rect.top - plate.top,
        rect.width(),
        rect.height(),
    )
}

/// The expanded plate: its own rounded gradient plate and field, the art
/// canvas and the words.
fn expanded(placement: &Placement, reading: Reading, ink: &Ink<'_>, plate: Rect) -> AnyElement {
    let area = plate_area(placement, plate);
    let scene = scene(placement, ink);
    let strokes = Strokes::of(reading, ink);
    let rect = placement.rect;
    let mut layers: Vec<AnyElement> = Vec::with_capacity(3);
    layers.push(plate_layer(
        area,
        rect.width(),
        rect.height(),
        ink.text_size,
        Density::Expanded,
        strokes,
    ));
    if let Some(scene) = scene {
        let shapes = expanded_shapes(
            scene.form,
            scene.cut,
            ink.text_size,
            rect.width(),
            rect.height(),
            scene.elapsed,
        );
        layers.push(art_layer(area, shapes, strokes, "identity-photon"));
    }
    layers.push(expanded_words(
        placement,
        reading,
        ink,
        plate,
        scene.is_some(),
    ));
    div().children(layers).into_any_element()
}

/// One canvas layer over `area` painting the Photon plate under
/// `identity-photon-plate`: the rounded gradient plate, its 1 px outline and,
/// on the expanded plate, the pale field and its rail.
fn plate_layer(
    area: Rect,
    width: f32,
    height: f32,
    text_size: f32,
    density: Density,
    strokes: Strokes,
) -> AnyElement {
    div()
        .debug_selector(|| "identity-photon-plate".into())
        .absolute()
        .left(px(area.left))
        .top(px(area.top))
        .w(px(area.width()))
        .h(px(area.height()))
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| {
                    paint_plate(window, bounds, width, height, text_size, density, strokes);
                },
            )
            .absolute()
            .size_full(),
        )
        .into_any_element()
}

/// One art canvas layer over `area` painting `shapes` under `name`.
fn art_layer(area: Rect, shapes: Vec<Shape>, strokes: Strokes, name: &'static str) -> AnyElement {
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
                move |bounds, _, window, _| {
                    let frame = frame_of(bounds);
                    paint_shapes(window, &frame, &shapes, strokes);
                },
            )
            .absolute()
            .size_full(),
        )
        .into_any_element()
}

/// The frame for a full-plate canvas whose bounds start at the destination
/// plate's origin.
fn frame_of(bounds: Bounds<Pixels>) -> super::Frame {
    super::Frame::expanded(Rect::new(
        f32::from(bounds.origin.x),
        f32::from(bounds.origin.y),
        f32::from(bounds.size.width),
        f32::from(bounds.size.height),
    ))
}

/// The expanded plate's words: the project centred in the gradient header,
/// the oversized host inside the recessed host field, the ordinal below it,
/// and the World View heading over its blue bar when the map is drawn.
fn expanded_words(
    placement: &Placement,
    reading: Reading,
    ink: &Ink<'_>,
    plate: Rect,
    has_map: bool,
) -> AnyElement {
    let rect = placement.rect;
    let (ox, oy) = (rect.left - plate.left, rect.top - plate.top);
    let display = &placement.display;
    let header = header_height(ink.text_size);
    let strokes = Strokes::of(reading, ink);
    let mut nodes: Vec<AnyElement> = Vec::with_capacity(4);
    if let Some(project) = &display.project {
        let size = project_size(ink.text_size);
        let colour = header_text_ink(reading, strokes.mode, strokes.hue);
        nodes.push(
            div()
                .absolute()
                .left(px(TEXT_LEAD + ox))
                .top(px(oy))
                .w(px(PROJECT_MAX_WIDTH))
                .h(px(header))
                .flex()
                .items_center()
                .child(project_line(project, size, colour, ink))
                .into_any_element(),
        );
    }
    let host_top = header + HOST_FIELD_TOP + V_PAD;
    let host_size = host_size(ink.text_size);
    if let Some(host) = display.line.iter().find(|part| part.role == Role::Host) {
        let colour = super::host_text_ink(
            role_colour(Role::Host, reading),
            reading,
            strokes.mode,
            strokes.hue,
        );
        nodes.push(
            div()
                .absolute()
                .left(px(HOST_LEAD + ox))
                .top(px(host_top + oy))
                .w(px(HOST_MAX_WIDTH))
                .h(px(host_size))
                .flex()
                .child(word_line(
                    Role::Host,
                    &host.shaped(),
                    host_size,
                    colour,
                    ink,
                ))
                .into_any_element(),
        );
    }
    if let Some(ordinal) = display.line.iter().find(|part| part.role == Role::Ordinal) {
        let colour = super::host_text_ink(
            role_colour(Role::Ordinal, reading),
            reading,
            strokes.mode,
            strokes.hue,
        );
        nodes.push(
            div()
                .absolute()
                .left(px(HOST_LEAD + super::MONO_INDENT + ox))
                .top(px(host_top + host_size + LINE_GAP + oy))
                .w(px(HOST_MAX_WIDTH))
                .h(px(ink.text_size))
                .flex()
                .child(word_line(
                    Role::Ordinal,
                    &ordinal.shaped(),
                    ink.text_size,
                    colour,
                    ink,
                ))
                .into_any_element(),
        );
    }
    if has_map {
        let colour = world_view_text_ink(reading, strokes.mode, strokes.hue);
        nodes.push(
            div()
                .absolute()
                .left(px(PANEL_LEFT + WORLD_VIEW_LEFT + ox))
                .top(px(header + PANEL_TOP + WORLD_VIEW_TOP + oy))
                .w(px(WORLD_VIEW_WIDTH))
                .h(px(WORLD_VIEW_HEIGHT))
                .flex()
                .items_center()
                .justify_center()
                .child(heading_line(colour, ink))
                .into_any_element(),
        );
    }
    div().children(nodes).into_any_element()
}

/// The expanded plate's project line in the configured project face at
/// [`super::PROJECT_SCALE`], semibold on its single line box.
fn project_line(project: &str, size: f32, colour: u32, ink: &Ink<'_>) -> AnyElement {
    div()
        .debug_selector(|| "identity-project".into())
        .flex_none()
        .text_size(px(size))
        .line_height(px(size))
        .text_font(ink.project)
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(colour))
        .whitespace_nowrap()
        .child(crate::sidebar::label_text(project))
        .into_any_element()
}

/// One expanded host or ordinal word in the configured mono face, held over
/// the recessed host field.
fn word_line(role: Role, content: &str, size: f32, colour: u32, ink: &Ink<'_>) -> AnyElement {
    div()
        .debug_selector(move || selector(role).into())
        .flex_none()
        .text_size(px(size))
        .line_height(px(size))
        .text_font(ink.mono)
        .font_weight(crate::config::font_for(ink.mono).weight)
        .text_color(rgb(colour))
        .whitespace_nowrap()
        .child(crate::sidebar::label_text(content))
        .into_any_element()
}

/// The fixed Atlas `World View` heading: the configured project face at the
/// Atlas 10 px, semibold, held over its blue bar.
fn heading_line(colour: u32, ink: &Ink<'_>) -> AnyElement {
    div()
        .debug_selector(|| "identity-photon-heading".into())
        .flex_none()
        .text_size(px(WORLD_VIEW_SIZE))
        .line_height(px(WORLD_VIEW_SIZE))
        .text_font(ink.project)
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(colour))
        .whitespace_nowrap()
        .child(crate::sidebar::label_text("World View"))
        .into_any_element()
}

/// The folded tab: its own rounded gradient plate, the trailing control and
/// shade bar, the 20 px Workplace grid box at the leading inset and the shared
/// line held over the gradient between the grid and the control.
fn tab(
    placement: &Placement,
    metrics: Metrics,
    reading: Reading,
    ink: &Ink<'_>,
    plate: Rect,
) -> AnyElement {
    let rect = placement.rect;
    let (ox, oy) = (rect.left - plate.left, rect.top - plate.top);
    let scene = scene(placement, ink);
    let strokes = Strokes::of(reading, ink);
    let area = Rect::new(ox, oy, rect.width(), rect.height());
    let mut layers: Vec<AnyElement> = Vec::with_capacity(4);
    layers.push(plate_layer(
        area,
        rect.width(),
        rect.height(),
        ink.text_size,
        Density::Tab,
        strokes,
    ));
    if scene.is_some() {
        layers.push(art_layer(
            area,
            tab_shapes(rect.width(), rect.height()),
            strokes,
            "identity-photon-tab",
        ));
    }
    let mask = placement.mask;
    let box_ = div()
        .debug_selector(|| "identity-mark".into())
        .absolute()
        .left(px(mask.left - plate.left))
        .top(px(mask.top - plate.top))
        .w(px(mask.width()))
        .h(px(mask.height()))
        .overflow_hidden();
    let box_ = match scene {
        Some(scene) => box_.child(grid_layer(scene, metrics, strokes)),
        None => box_,
    };
    let (title_x, title_w) = super::tab_title_box(rect.width());
    let line = div()
        .flex()
        .items_center()
        .gap(px(metrics.gap))
        .children(display_parts(placement, reading, ink));
    let words = div()
        .absolute()
        .left(px(title_x + ox))
        .top(px(oy))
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

/// The folded tab's line parts, each held over the tab's gradient stops.
fn display_parts(placement: &Placement, reading: Reading, ink: &Ink<'_>) -> Vec<AnyElement> {
    let hue = super::hue(ink.tint, ink.theme);
    placement
        .display
        .line
        .iter()
        .map(|part| {
            let colour = super::tab_text_ink(
                role_colour(part.role, reading),
                reading,
                ink.color_mode,
                hue,
            );
            tab_part(part.role, &part.shaped(), colour, ink)
        })
        .collect()
}

/// One folded tab line part in `colour`, at the body size and mono face.
fn tab_part(role: Role, content: &str, colour: u32, ink: &Ink<'_>) -> AnyElement {
    div()
        .debug_selector(move || selector(role).into())
        .flex_none()
        .text_size(px(ink.text_size))
        .text_font(ink.mono)
        .font_weight(crate::config::font_for(ink.mono).weight)
        .text_color(rgb(colour))
        .whitespace_nowrap()
        .child(crate::sidebar::label_text(content))
        .into_any_element()
}

/// The folded tab's 20 × 20 Workplace grid canvas inside the `identity-mark`
/// box, scaled from the Atlas mini box at one unit per mark pixel.
fn grid_layer(scene: Scene, metrics: Metrics, strokes: Strokes) -> AnyElement {
    let shapes = tab_grid_shapes(scene.form, scene.cut);
    div()
        .debug_selector(|| "identity-photon-grid".into())
        .absolute()
        .size_full()
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| {
                    let frame = super::Frame::tab(metrics)
                        .at(f32::from(bounds.origin.x), f32::from(bounds.origin.y));
                    paint_shapes(window, &frame, &shapes, strokes);
                },
            )
            .absolute()
            .size_full(),
        )
        .into_any_element()
}

/// Paints the rounded gradient plate and, on the expanded plate, its pale
/// field: a solid bottom stop, two clipped gradient bands over the header, the
/// shared edge outline and the field's rail.
fn paint_plate(
    window: &mut Window,
    bounds: Bounds<Pixels>,
    width: f32,
    height: f32,
    text_size: f32,
    density: Density,
    strokes: Strokes,
) {
    let x = f32::from(bounds.origin.x);
    let y = f32::from(bounds.origin.y);
    let radius = CORNER_RADIUS;
    let [top, mid, bottom] = super::header_stops(strokes.reading, strokes.mode, strokes.hue);
    let header = match density {
        Density::Expanded => header_height(text_size),
        Density::Tab => HEADER_BAND,
    };
    let points = rounded_points(x, y, width, height, radius);
    paint_solid_path(window, &points, strokes.paint(bottom));
    let half = header / 2.;
    for (from, to, colour_top, colour_bottom) in [(0., half, top, mid), (half, header, mid, bottom)]
    {
        let mask = ContentMask {
            bounds: Bounds::new(point(px(x), px(y + from)), size(px(width), px(to - from))),
        };
        window.with_content_mask(Some(mask), |window| {
            paint_gradient_path(window, &points, colour_top, colour_bottom);
        });
    }
    stroke_closed_path(window, &points, strokes.reading.edge, 1.);
    if density == Density::Expanded {
        let frame = super::Frame::expanded(Rect::new(x, y, width, height));
        let shapes = expanded_plate_shapes(text_size, width, height);
        paint_shapes(window, &frame, &shapes, strokes);
    }
}

/// Paints `shapes` through `frame` in the window's own coordinates.
fn paint_shapes(window: &mut Window, frame: &super::Frame, shapes: &[Shape], strokes: Strokes) {
    for shape in shapes {
        match shape {
            Shape::Rect {
                x,
                y,
                width,
                height,
                ink,
            } => {
                let (left, top) = frame.point(*x, *y);
                let (w, h) = (width * frame.ux, height * frame.uy);
                if w <= 0. || h <= 0. {
                    continue;
                }
                window.paint_quad(fill(
                    Bounds::new(point(px(left), px(top)), size(px(w), px(h))),
                    rgb(strokes.paint(*ink)),
                ));
            }
            Shape::RoundRect {
                x,
                y,
                width,
                height,
                radius,
                top,
                bottom,
                stroke,
            } => {
                let (left, top_px) = frame.point(*x, *y);
                let (w, h) = (width * frame.ux, height * frame.uy);
                if w <= 0. || h <= 0. {
                    continue;
                }
                let points = rounded_points(left, top_px, w, h, radius * frame.ux);
                paint_gradient_path(window, &points, strokes.paint(*top), strokes.paint(*bottom));
                stroke_closed_path(window, &points, strokes.paint(*stroke), frame.ux);
            }
        }
    }
}

/// How many segments a rounded rectangle's quarter-circle corner is sampled
/// into; eight per corner keeps the 4–5 px radii smooth at 1× and scaled tabs.
const CORNER_SAMPLES: usize = 8;

/// The closed polygon of a rounded rectangle at `(x, y)` of `width × height`
/// with corner `radius`, sampled clockwise from the top edge.
fn rounded_points(x: f32, y: f32, width: f32, height: f32, radius: f32) -> Vec<(f32, f32)> {
    let r = radius.max(0.).min(width / 2.).min(height / 2.);
    let mut points = Vec::with_capacity(4 * (CORNER_SAMPLES + 1));
    let corners = [
        (x + width - r, y + r, -std::f32::consts::FRAC_PI_2),
        (x + width - r, y + height - r, 0.),
        (x + r, y + height - r, std::f32::consts::FRAC_PI_2),
        (x + r, y + r, std::f32::consts::PI),
    ];
    for (centre_x, centre_y, start) in corners {
        for sample in 0..=CORNER_SAMPLES {
            let turn = start + std::f32::consts::FRAC_PI_2 * sample as f32 / CORNER_SAMPLES as f32;
            points.push((centre_x + r * turn.cos(), centre_y + r * turn.sin()));
        }
    }
    points
}

/// Builds a closed fill path from `points`.
fn fill_path_builder(points: &[(f32, f32)]) -> PathBuilder {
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
    builder
}

/// Fills the closed polygon `points` in `colour`.
fn paint_solid_path(window: &mut Window, points: &[(f32, f32)], colour: u32) {
    if points.len() < 3 {
        return;
    }
    if let Ok(path) = fill_path_builder(points).build() {
        window.paint_path(path, rgb(colour));
    }
}

/// Fills the closed polygon `points` with a top-to-bottom two-stop gradient.
fn paint_gradient_path(window: &mut Window, points: &[(f32, f32)], top: u32, bottom: u32) {
    if points.len() < 3 {
        return;
    }
    if let Ok(path) = fill_path_builder(points).build() {
        window.paint_path(
            path,
            linear_gradient(
                180.,
                linear_color_stop(rgb(top), 0.),
                linear_color_stop(rgb(bottom), 1.),
            ),
        );
    }
}

/// Strokes the closed polygon `points` 1 px wide (scaled by `unit`).
fn stroke_closed_path(window: &mut Window, points: &[(f32, f32)], colour: u32, unit: f32) {
    if points.len() < 2 || unit <= 0. {
        return;
    }
    let mut builder = PathBuilder::stroke(px(unit));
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
