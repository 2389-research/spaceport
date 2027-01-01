// ABOUTME: Workplace's painter: the OS/2 Warp 3 notebook page, its violet title bar, index tabs, binding, desktop icon and bobbing pointer.
// ABOUTME: Holds GPUI types and decides no colour, size, form or motion: its caller brings all four.

//! Treatment 42's painted plate (D4.42, Atlas `vintageArt` `i = 6`), inside
//! [`super`]'s constants and in the Atlas branch's painting order: the chassis
//! bevel, the violet title bar, the raised system button and its glyph bar, the
//! two title buttons, the sunken notebook and paper, the three index tabs, the
//! binding rows, the desktop icon with `C`'s class and `F`'s object, and the
//! violet motion pointer; and the folded tab's field, title bar, raised system
//! button with its mini icon and right title button.
//!
//! Every colour comes from [`palette`](super::super::palette) through the
//! [`Reading`](super::super::palette::Reading) and [`super::inks`]'s branch
//! mapping, every shape from [`super`]'s geometry and every size from the
//! supermodule's constants: this module chooses none of them. Only the pointer
//! reads a clock, through [`super::clock`], which stands at zero where the
//! plate may not animate and which the folded tab never reads.

use gpui::{
    AnyElement, Bounds, FontWeight, PathBuilder, Window, canvas, div, fill, point, prelude::*, px,
    rgb, size,
};
use spaceport_settings::ColorMode;
use spaceport_widgets::fonts::StyledFont;

use super::super::display::{Density, Metrics, Role};
use super::super::measure::{Placement, Rect};
use super::super::paint::{Ink, selector};
use super::super::palette::Reading;
use super::{
    BAR_INSET, BORDER, Frame, HOST_LEAD, HOST_MAX_WIDTH, INDEX_HEIGHT, INDEX_LABELS, INDEX_PITCH,
    INDEX_TOP_GAP, INDEX_WIDTH, INDEX_X, LINE_GAP, ORDINAL_LEAD, PROJECT_MAX_WIDTH, Shape,
    TITLE_LEAD, V_PAD, clock, expanded_shapes, host_size, index_label_size, page_top, project_size,
    tab_icon_shapes, tab_shapes, tab_title_box, title_height, triangle_y,
};

/// Everything one plate's canvases paint, as plain data.
#[derive(Clone, Copy, Debug)]
struct Scene {
    /// `C`: the desktop icon class.
    cut: u8,
    /// The pointer's clock in seconds: the expanded plate's motion, zero where
    /// it may not animate and never read in the folded tab.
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

/// The Workplace body inside `paint::badge`'s plate: the notebook canvas and
/// words on the expanded plate, the strip, button box and centred title on the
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

/// The expanded plate: the notebook canvas when the workspace holds a slot,
/// then the project, host and ordinal words and the three index-tab labels.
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
            triangle_y(scene.elapsed),
        );
        let canvas = art_layer(
            Rect::new(0., 0., area.width(), area.height()),
            shapes,
            strokes,
            "identity-workplace",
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

/// The expanded plate's words: the project left in the title bar, the
/// oversized host on the paper with the ordinal below it, and the three index
/// labels centred in their tabs, with the grown plate's vertical column
/// (AX-02).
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
    let mode = ink.color_mode;
    let hue = super::hue(ink.tint, ink.theme);
    let title = title_height(ink.text_size);
    let page = page_top(ink.text_size);
    let mut nodes: Vec<AnyElement> = Vec::with_capacity(6);
    if let Some(project) = &display.project {
        let size = project_size(ink.text_size);
        let top = BAR_INSET + (title - size) / 2.;
        nodes.push(
            div()
                .absolute()
                .left(px(TITLE_LEAD - BORDER + ox))
                .top(px(top - BORDER + oy))
                .w(px(PROJECT_MAX_WIDTH))
                .h(px(size))
                .flex()
                .child(project_line(
                    project,
                    size,
                    super::title_ink(drawn, reading, mode, hue),
                    ink,
                ))
                .into_any_element(),
        );
    }
    let host = host_size(ink.text_size);
    if let Some(part) = display.line.iter().find(|part| part.role == Role::Host) {
        nodes.push(
            div()
                .absolute()
                .left(px(HOST_LEAD - BORDER + ox))
                .top(px(page + V_PAD - BORDER + oy))
                .w(px(HOST_MAX_WIDTH))
                .h(px(host))
                .flex()
                .child(host_line(
                    part,
                    host,
                    super::paper_ink(drawn, reading, mode, hue),
                    ink,
                ))
                .into_any_element(),
        );
    }
    if let Some(part) = display.line.iter().find(|part| part.role == Role::Ordinal) {
        nodes.push(
            div()
                .absolute()
                .left(px(ORDINAL_LEAD - BORDER + ox))
                .top(px(page + V_PAD + host + LINE_GAP - BORDER + oy))
                .w(px(HOST_MAX_WIDTH))
                .h(px(ink.text_size))
                .flex()
                .child(ordinal_line(
                    part,
                    ink.text_size,
                    super::ordinal_ink(drawn, reading, mode, hue),
                    ink,
                ))
                .into_any_element(),
        );
    }
    for index in 0..INDEX_LABELS.len() {
        let q = page + INDEX_TOP_GAP + INDEX_PITCH * index as f32;
        let colour = super::index_ink(drawn, index, reading, mode, hue);
        nodes.push(
            div()
                .absolute()
                .left(px(INDEX_X - BORDER + ox))
                .top(px(q - BORDER + oy))
                .w(px(INDEX_WIDTH))
                .h(px(INDEX_HEIGHT))
                .flex()
                .items_center()
                .justify_center()
                .child(index_label(index, colour, ink))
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

/// The expanded plate's oversized host in the configured mono face at
/// [`super::HOST_SCALE`], held over the paper.
fn host_line(
    part: &super::super::display::Part,
    size: f32,
    colour: u32,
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
        .text_color(rgb(colour))
        .whitespace_nowrap()
        .child(crate::sidebar::label_text(&content))
        .into_any_element()
}

/// The expanded plate's ordinal on the line below the host: the display's
/// literal `#n`, never elided.
fn ordinal_line(
    part: &super::super::display::Part,
    size: f32,
    colour: u32,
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
        .text_color(rgb(colour))
        .whitespace_nowrap()
        .child(crate::sidebar::label_text(&content))
        .into_any_element()
}

/// One of the three static Atlas index-tab labels (`Host`, `Tab`, `ID`) in the
/// configured mono face at [`super::INDEX_LABEL_SCALE`], held over its own tab
/// stock.
fn index_label(index: usize, colour: u32, ink: &Ink<'_>) -> AnyElement {
    let size = index_label_size(ink.text_size);
    div()
        .debug_selector(|| "identity-index-label".into())
        .flex_none()
        .text_size(px(size))
        .line_height(px(size))
        .text_font(ink.mono)
        .font_weight(crate::config::font_for(ink.mono).weight)
        .text_color(rgb(colour))
        .whitespace_nowrap()
        .child(crate::sidebar::label_text(INDEX_LABELS[index]))
        .into_any_element()
}

/// The folded tab: the strip across the tab, the raised system button's 22 ×
/// 24 px art box at the leading inset holding the mini icon, and the shared
/// line centred in the title column between the two controls.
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
    let drawn = scene.is_some();
    let strokes = Strokes::of(reading, ink);
    let area = Rect::new(
        ox,
        oy,
        rect.width() - 2. * BORDER,
        rect.height() - 2. * BORDER,
    );
    let mut layers: Vec<AnyElement> = Vec::with_capacity(3);
    if scene.is_some() {
        let shapes = tab_shapes(ink.text_size, rect.width(), rect.height());
        layers.push(art_layer(area, shapes, strokes, "identity-workplace-tab"));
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
            .map(|part| line_part(part.role, &part.shaped(), reading, ink, drawn)),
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

/// One part of the folded tab's line in the configured mono face at the body
/// size, its colour held over the violet title bar, or over the reading's
/// ground where no art is drawn (H-06).
fn line_part(
    role: Role,
    content: &str,
    reading: Reading,
    ink: &Ink<'_>,
    drawn: bool,
) -> AnyElement {
    let colour = super::line_ink(
        drawn,
        role,
        reading,
        ink.color_mode,
        super::hue(ink.tint, ink.theme),
    );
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

/// The folded tab's mini icon canvas inside the `identity-mark` box: the Atlas
/// mini system button mapped into the `mark`-wide button box.
fn icon_layer(shapes: Vec<Shape>, strokes: Strokes, metrics: Metrics) -> AnyElement {
    div()
        .debug_selector(|| "identity-workplace-icon".into())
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
            Shape::Polygon { points, ink } => {
                let placed: Vec<(f32, f32)> =
                    points.iter().map(|&(x, y)| frame.point(x, y)).collect();
                fill_points(window, &placed, strokes.paint(*ink));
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
