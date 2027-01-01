// ABOUTME: Inspector's painter: the black panel, application tile, desktop icon, close box, right recess, white host plate, status light and folded strip.
// ABOUTME: Holds GPUI types and decides no colour, size, form or motion: its caller brings all four.

//! Treatment 44's painted plate (Atlas `vintageArt` `i = 8`), inside
//! [`super`]'s constants and in the Atlas branch's painting order: the black
//! inspector panel with its rail, the application tile and its inner rail, the
//! desktop icon with `C`'s class and `F`'s object, the close box and cross, the
//! right recess, the white host plate, the yellow status light, and the folded
//! tab's panel with its tile bevel and close box.
//!
//! Every colour comes from [`palette`](super::super::palette) through the
//! [`Reading`](super::super::palette::Reading) and [`super::inks`]'s branch
//! mapping, every shape from [`super`]'s geometry and every size from the
//! supermodule's constants: this module chooses none of them. Only the status
//! light reads a clock, through [`super::clock`], which stands at zero where
//! the plate may not animate and which the folded tab never reads. The ordinal
//! is a shaped glyph run scaled into its 43-unit box and left-aligned on the
//! shared baseline, as Broadside and Cut & Paste fit their fixed boxes.

use gpui::{
    AnyElement, Bounds, Font, FontWeight, PathBuilder, Pixels, ShapedLine, SharedString, TextRun,
    Window, canvas, div, fill, point, prelude::*, px, rgb, size,
};
use spaceport_settings::ColorMode;
use spaceport_widgets::fonts::StyledFont;

use super::super::display::{Density, Metrics, Part, Role};
use super::super::measure::{Placement, Rect};
use super::super::paint::{Ink, selector};
use super::super::palette::Reading;
use super::{
    BORDER, Frame, HOST_LEAD, HOST_MAX_WIDTH, HOST_PAD, ORDINAL_LEAD, ORDINAL_ROOM,
    PROJECT_MAX_WIDTH, Shape, TEXT_LEAD, clock, expanded_shapes, host_plate_top, host_size,
    light_step, ordinal_baseline, ordinal_scale, ordinal_size, project_size, project_top,
    tab_icon_shapes, tab_shapes, tab_title_box,
};

/// Everything one plate's canvases paint, as plain data.
#[derive(Clone, Copy, Debug)]
struct Scene {
    /// `C`: the desktop icon class.
    cut: u8,
    /// The status light's clock in seconds: the expanded plate's motion, zero
    /// where it may not animate and never read in the folded tab.
    elapsed: f64,
    /// `F`: the desktop icon object.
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
    /// The reading the branch's held inks and mapped stops read.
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
/// every slot and there is no study to draw (H-06).
fn scene(placement: &Placement, ink: &Ink<'_>) -> Option<Scene> {
    let display = &placement.display;
    let inputs = display.commit.art.inputs?;
    Some(Scene {
        cut: inputs.cut,
        elapsed: clock(ink.animates, display.density),
        form: inputs.form,
    })
}

/// The Inspector body inside `paint::badge`'s plate: the panel canvas and words
/// on the expanded plate, the strip, tile box and centred title on the folded
/// tab.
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
/// border shifts absolute children inward, so every absolute layer subtracts
/// it to sit on the box the measure step returned.
fn inner_mask(placement: &Placement, plate: Rect) -> Rect {
    let mask = placement.mask;
    Rect::new(
        mask.left - plate.left - BORDER,
        mask.top - plate.top - BORDER,
        mask.width(),
        mask.height(),
    )
}

/// The expanded plate: the panel canvas when the workspace holds a slot, then
/// the project, host and ordinal words.
fn expanded(placement: &Placement, reading: Reading, ink: &Ink<'_>, plate: Rect) -> AnyElement {
    let rect = placement.rect;
    let area = inner_mask(placement, plate);
    let scene = scene(placement, ink);
    let drawn = scene.is_some();
    let strokes = Strokes::of(reading, ink);
    let mut layers: Vec<AnyElement> = Vec::with_capacity(2);
    if let Some(scene) = scene {
        let shapes = expanded_shapes(
            scene.form,
            scene.cut,
            ink.text_size,
            rect.width(),
            rect.height(),
            light_step(scene.elapsed),
        );
        let canvas = art_layer(
            Rect::new(0., 0., area.width(), area.height()),
            shapes,
            strokes,
            "identity-inspector",
        );
        layers.push(
            div()
                .debug_selector(|| "identity-mark".into())
                .absolute()
                .left(px(area.left))
                .top(px(area.top))
                .w(px(area.width()))
                .h(px(area.height()))
                .child(canvas)
                .into_any_element(),
        );
    }
    layers.push(expanded_words(placement, reading, ink, plate, drawn));
    div().children(layers).into_any_element()
}

/// The expanded plate's words: the project centred in its 180-unit column, the
/// oversized host inside the white plate and the ordinal in its 43-unit box on
/// the recess, with the grown plate's vertical column (AX-02).
fn expanded_words(
    placement: &Placement,
    reading: Reading,
    ink: &Ink<'_>,
    plate: Rect,
    drawn: bool,
) -> AnyElement {
    let rect = placement.rect;
    let ox = rect.left - plate.left;
    let oy = rect.top - plate.top;
    let display = &placement.display;
    let hue = super::hue(ink.tint, ink.theme);
    let mode = ink.color_mode;
    let mut nodes: Vec<AnyElement> = Vec::with_capacity(3);
    if let Some(project) = &display.project {
        let size = project_size(ink.text_size);
        let colour = super::title_ink(reading, mode, hue);
        nodes.push(
            div()
                .absolute()
                .left(px(TEXT_LEAD - BORDER + ox))
                .top(px(project_top(ink.text_size) - BORDER + oy))
                .w(px(PROJECT_MAX_WIDTH))
                .h(px(size))
                .flex()
                .items_center()
                .justify_center()
                .child(project_line(project, size, colour, ink))
                .into_any_element(),
        );
    }
    if let Some(host) = display.line.iter().find(|part| part.role == Role::Host) {
        let size = host_size(ink.text_size);
        let colour = super::host_ink(drawn, reading, mode, hue);
        nodes.push(
            div()
                .absolute()
                .left(px(HOST_LEAD - BORDER + ox))
                .top(px(host_plate_top(ink.text_size) + HOST_PAD - BORDER + oy))
                .w(px(HOST_MAX_WIDTH))
                .h(px(size))
                .flex()
                .child(host_line(host, size, colour, ink))
                .into_any_element(),
        );
    }
    if let Some(ordinal) = display.line.iter().find(|part| part.role == Role::Ordinal) {
        let size = ordinal_size(ink.text_size);
        let box_top = ordinal_baseline(ink.text_size) - size;
        let colour = super::ordinal_ink(drawn, reading, mode, hue);
        nodes.push(ordinal_layer(ordinal, box_top, size, colour, ink, ox, oy));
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

/// The expanded plate's oversized host in the configured mono face at
/// [`super::HOST_SCALE`], in its held ink on the white plate.
fn host_line(part: &Part, size: f32, colour: u32, ink: &Ink<'_>) -> AnyElement {
    let role = part.role;
    let content = part.shaped();
    div()
        .debug_selector(move || selector(role).into())
        .flex_none()
        .text_size(px(size))
        .line_height(px(size))
        .text_font(ink.mono)
        .font_weight(crate::config::font_for(ink.mono).weight)
        .text_color(rgb(colour))
        .whitespace_nowrap()
        .child(crate::sidebar::label_text(&content))
        .into_any_element()
}

/// The expanded plate's ordinal in its fixed Atlas box at (300, baseline −
/// size): the display's literal `#n`, shaped in the mono face and scaled into
/// the 43-unit room (AX-02).
fn ordinal_layer(
    part: &Part,
    box_top: f32,
    size: f32,
    colour: u32,
    ink: &Ink<'_>,
    ox: f32,
    oy: f32,
) -> AnyElement {
    let content = part.shaped();
    let font = crate::config::font_for(ink.mono);
    div()
        .debug_selector(|| selector(Role::Ordinal).into())
        .absolute()
        .left(px(ORDINAL_LEAD - BORDER + ox))
        .top(px(box_top - BORDER + oy))
        .w(px(ORDINAL_ROOM))
        .h(px(size))
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| {
                    paint_ordinal(bounds, window, &content, size, colour, &font);
                },
            )
            .absolute()
            .size_full(),
        )
        .into_any_element()
}

/// Shapes `text` in `font` at `size`.
fn shape(window: &Window, font: &Font, text: &str, size: f32) -> ShapedLine {
    window.text_system().shape_line(
        SharedString::from(text.to_owned()),
        px(size),
        &[TextRun {
            len: text.len(),
            font: font.clone(),
            color: rgb(0xffffff).into(),
            background_color: None,
            underline: None,
            strikethrough: None,
        }],
        None,
    )
}

/// Paints the ordinal left-aligned on its box's lower edge — the shared Atlas
/// baseline — at [`super::ordinal_size`], scaled by [`super::ordinal_scale`] so
/// the digits stay whole and inside the plate (AX-02).
fn paint_ordinal(
    bounds: Bounds<Pixels>,
    window: &mut Window,
    text: &str,
    natural: f32,
    colour: u32,
    font: &Font,
) {
    if text.is_empty() || natural <= 0. {
        return;
    }
    let line = shape(&*window, font, text, natural);
    let run_width = line.width().as_f32();
    let line_height = line.ascent.as_f32() + line.descent.as_f32();
    let (box_width, box_height) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
    let scale = ordinal_scale(run_width, line_height, box_width, box_height);
    let fitted = natural * scale;
    if fitted <= 0. {
        return;
    }
    let ink: gpui::Hsla = rgb(colour).into();
    let start = f32::from(bounds.origin.x);
    let baseline = f32::from(bounds.origin.y) + box_height;
    for run in &line.runs {
        for glyph in &run.glyphs {
            let x = start + glyph.position.x.as_f32() * scale;
            let origin = point(px(x), px(baseline));
            if glyph.is_emoji {
                let _ = window.paint_emoji(origin, run.font_id, glyph.id, px(fitted));
            } else {
                let _ = window.paint_glyph(origin, run.font_id, glyph.id, px(fitted), ink);
            }
        }
    }
}

/// The folded tab: the black strip across the tab, the 25 × 26 tile box at the
/// leading inset and the shared line centred in the title column between the
/// tile and the reserved close box.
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
    let area = Rect::new(
        ox,
        oy,
        rect.width() - 2. * BORDER,
        rect.height() - 2. * BORDER,
    );
    let mut layers: Vec<AnyElement> = Vec::with_capacity(3);
    if scene.is_some() {
        let shapes = tab_shapes(rect.width(), rect.height());
        layers.push(art_layer(area, shapes, strokes, "identity-inspector-tab"));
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
        Some(scene) => box_.child(icon_layer(
            tab_icon_shapes(scene.form, scene.cut),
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
            .map(|part| line_part(part, reading, ink)),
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

/// One part of the folded tab's line, in the face its fact is drawn in and its
/// held ink over the black panel.
fn line_part(part: &Part, reading: Reading, ink: &Ink<'_>) -> AnyElement {
    let role = part.role;
    let content = part.shaped();
    let colour = super::line_ink(role, reading);
    div()
        .debug_selector(move || selector(role).into())
        .flex_none()
        .text_size(px(ink.text_size))
        .text_font(ink.mono)
        .font_weight(crate::config::font_for(ink.mono).weight)
        .text_color(rgb(colour))
        .whitespace_nowrap()
        .child(crate::sidebar::label_text(&content))
        .into_any_element()
}

/// One canvas layer over `area` (the badge's content coordinates) painting
/// `shapes` under `name`: its frame expands by the badge's 1 px border back to
/// the plate the shapes are stated in.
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
                    let (ox, oy) = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
                    let frame = Frame::expanded(Rect::new(
                        ox - BORDER,
                        oy - BORDER,
                        f32::from(bounds.size.width) + 2. * BORDER,
                        f32::from(bounds.size.height) + 2. * BORDER,
                    ));
                    paint_shapes(window, &frame, &shapes, strokes);
                },
            )
            .absolute()
            .size_full(),
        )
        .into_any_element()
}

/// The folded tab's mini icon canvas inside the `identity-mark` box: the mini
/// canvas mapped onto the 25 × 26 tile box at the tab's leading inset.
fn icon_layer(shapes: Vec<Shape>, strokes: Strokes, metrics: Metrics) -> AnyElement {
    div()
        .debug_selector(|| "identity-inspector-icon".into())
        .absolute()
        .size_full()
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| {
                    let frame = Frame::tab(metrics)
                        .at(f32::from(bounds.origin.x), f32::from(bounds.origin.y));
                    paint_shapes(window, &frame, &shapes, strokes);
                },
            )
            .absolute()
            .size_full(),
        )
        .into_any_element()
}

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
            Shape::Line {
                from,
                to,
                ink,
                width,
            } => {
                let (ax, ay) = frame.point(from.0, from.1);
                let (bx, by) = frame.point(to.0, to.1);
                let points = [(ax, ay), (bx, by)];
                stroke_points(
                    window,
                    &points,
                    strokes.paint(*ink),
                    width * frame.ux,
                    false,
                );
            }
            Shape::Polyline { points, ink, width } => {
                let placed: Vec<(f32, f32)> =
                    points.iter().map(|&(x, y)| frame.point(x, y)).collect();
                stroke_points(
                    window,
                    &placed,
                    strokes.paint(*ink),
                    width * frame.ux,
                    false,
                );
            }
            Shape::Disc {
                centre,
                radius,
                fill,
                stroke,
            } => {
                let (cx, cy) = frame.point(centre.0, centre.1);
                let r = radius * frame.ux;
                let points = circle_points((cx, cy), r);
                if let Some(raw) = fill {
                    fill_points(window, &points, strokes.paint(*raw));
                }
                if let Some((raw, line)) = stroke {
                    stroke_points(window, &points, strokes.paint(*raw), line * frame.ux, true);
                }
            }
        }
    }
}

/// How many points a disc is sampled into.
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

/// Fills the closed polygon `points` with `colour`.
fn fill_points(window: &mut Window, points: &[(f32, f32)], colour: u32) {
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
        window.paint_path(path, rgb(colour));
    }
}
