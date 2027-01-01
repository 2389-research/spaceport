// ABOUTME: Tracker's painter: the dyed tab, its depth squares, the recessed document, the desktop icon, the three-bar meter and the words.
// ABOUTME: Holds GPUI types and decides no colour, size, form or motion: its caller brings all four.

//! Treatment 39's painted plate (PRD §64, Atlas `vintageArt` `i = 3`), inside
//! [`super`]'s constants and in the Atlas branch's painting order: the dyed tab
//! with its rail, beveled depth square and stepped gadget, the tab's trailing
//! edge and the document's top edge, the document's inner rail and raised
//! sheet, the desktop icon with `C`'s class and `F`'s object, the three corner
//! rules and the three-bar activity meter; and the folded tab's dyed strip with
//! its object well, mini icon and trailing depth gadget.
//!
//! Every colour comes from [`palette`](super::super::palette) through the
//! [`Reading`](super::super::palette::Reading) and [`super::inks`]'s branch
//! mapping, every shape from [`super`]'s geometry and every size from the
//! supermodule's constants: this module chooses none of them. Only the activity
//! meter reads a clock, through [`super::clock`], which stands at zero where
//! the plate may not animate and which the folded tab never reads. GPUI 0.3
//! paints a two-stop linear gradient on a quad's bounds, so the tab's
//! `#ffec7b → #ffcb04` gradient is 180° and the depth square's
//! `#fff69f → #dc9d05` one 135°.

use gpui::{
    AnyElement, Bounds, Font, FontWeight, PathBuilder, Pixels, ShapedLine, SharedString, TextRun,
    Window, canvas, div, fill, linear_color_stop, linear_gradient, point, prelude::*, px, rgb,
    size,
};
use spaceport_settings::ColorMode;
use spaceport_widgets::fonts::StyledFont;

use super::super::display::{Density, Metrics, Role};
use super::super::measure::{Placement, Rect};
use super::super::paint::{Ink, part_of, role_colour, selector};
use super::super::palette::Reading;
use super::{
    BORDER, Frame, HOST_LEAD, HOST_MAX_WIDTH, PROJECT_MAX_WIDTH, Shape, TAG_LEAD, TAG_MAX_WIDTH,
    TEXT_LEAD, clock, expanded_shapes, host_size, lit_bar, ordinal_size, project_size, row_height,
    row_top, tab_height, tab_icon_shapes, tab_shapes, tab_stop, tab_title_box,
};

/// Everything one plate's canvases paint, as plain data.
#[derive(Clone, Copy, Debug)]
struct Scene {
    /// `C`: the desktop icon class.
    cut: u8,
    /// The activity meter's clock in seconds: the expanded plate's motion,
    /// zero where it may not animate and never read in the folded tab.
    elapsed: f64,
    /// `F`: the desktop icon object.
    form: u8,
    /// The expanded tab's width: the Atlas `stop` for the host the display
    /// list prints.
    stop: f32,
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
    let host = display
        .line
        .iter()
        .find(|part| part.role == Role::Host)
        .map_or("", |part| part.text.as_str());
    Some(Scene {
        cut: inputs.cut,
        elapsed: clock(ink.animates, display.density),
        form: inputs.form,
        stop: tab_stop(host, ink.text_size),
    })
}

/// The Tracker body inside `paint::badge`'s plate: the tab, document, icon and
/// bars on the expanded plate, the strip, object well, icon and centred title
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

/// The expanded plate: the tab, document and icon canvas when the workspace
/// holds a slot, then the host in the tab, the project and the ordinal on the
/// document.
fn expanded(placement: &Placement, reading: Reading, ink: &Ink<'_>, plate: Rect) -> AnyElement {
    let rect = placement.rect;
    let area = inner_mask(placement, plate);
    let scene = scene(placement, ink);
    let strokes = Strokes::of(reading, ink);
    let mut layers: Vec<AnyElement> = Vec::with_capacity(2);
    if let Some(scene) = scene {
        let shapes = expanded_shapes(
            scene.form,
            scene.cut,
            ink.text_size,
            rect.width(),
            rect.height(),
            scene.stop,
            lit_bar(scene.elapsed),
        );
        let canvas = art_layer(
            Rect::new(0., 0., area.width(), area.height()),
            shapes,
            strokes,
            "identity-tracker",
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
    layers.push(expanded_words(placement, reading, ink, plate));
    div().children(layers).into_any_element()
}

/// The expanded plate's words: the host in the tab, the project on the
/// document and the ordinal beside it, with the grown plate's tab band and row
/// (AX-02).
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
    let tab = tab_height(ink.text_size);
    let row = row_top(ink.text_size);
    let mut nodes: Vec<AnyElement> = Vec::with_capacity(3);
    let host_size = host_size(ink.text_size);
    if let Some(host) = display.line.iter().find(|part| part.role == Role::Host) {
        nodes.push(
            div()
                .absolute()
                .left(px(HOST_LEAD - BORDER + ox))
                .top(px(host_top(tab, host_size) - BORDER + oy))
                .w(px(HOST_MAX_WIDTH))
                .h(px(host_size))
                .flex()
                .child(host_line(host, host_size, reading, ink))
                .into_any_element(),
        );
    }
    if let Some(project) = &display.project {
        let size = project_size(ink.text_size);
        nodes.push(
            div()
                .absolute()
                .left(px(TEXT_LEAD - BORDER + ox))
                .top(px(row - BORDER + oy))
                .w(px(PROJECT_MAX_WIDTH))
                .h(px(size))
                .flex()
                .child(project_line(project, size, reading, ink))
                .into_any_element(),
        );
    }
    let ordinal = ordinal_size(ink.text_size);
    if let Some(part) = display.line.iter().find(|part| part.role == Role::Ordinal) {
        let top = row + (row_height(ink.text_size) - ordinal);
        nodes.push(ordinal_layer(
            part,
            ordinal,
            top - BORDER + oy,
            TAG_LEAD - BORDER + ox,
            reading,
            ink,
        ));
    }
    div().children(nodes).into_any_element()
}

/// The host's box top inside the tab band: centred on the band's height, which
/// is the Atlas 5-unit pad at the body and the band's own surplus when it grew
/// (AX-02).
fn host_top(tab: f32, host_size: f32) -> f32 {
    (tab - host_size) / 2.
}

/// The expanded plate's project line in the configured project face at
/// [`super::PROJECT_SCALE`], semibold on its single line box (Atlas
/// `txt(project, 81, 71, 24, K, 'UI', 700, 165)`).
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
/// [`super::HOST_SCALE`], quiet in the tab.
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

/// The expanded plate's ordinal at `(258, 71)` in the Atlas 22 px, in its own
/// canvas layer so a wide glyph or a long ordinal scales to its room rather
/// than clipping (AX-02).
fn ordinal_layer(
    part: &super::super::display::Part,
    natural: f32,
    top: f32,
    left: f32,
    reading: Reading,
    ink: &Ink<'_>,
) -> AnyElement {
    let role = part.role;
    let text = part.shaped();
    let font = crate::config::font_for(ink.mono);
    let colour = role_colour(Role::Ordinal, reading);
    div()
        .debug_selector(move || selector(role).into())
        .absolute()
        .left(px(left))
        .top(px(top))
        .w(px(TAG_MAX_WIDTH))
        .h(px(natural))
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| {
                    paint_ordinal(window, bounds, &text, &font, natural, colour)
                },
            )
            .absolute()
            .size_full(),
        )
        .into_any_element()
}

/// The ordinal shaped in the app's own text system at `size`.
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

/// The largest scale in `0..=1` at which an ordinal shaped `width` wide fits
/// the room before the motion bars, as the canvas's `fillText` maximum width
/// fits it (AX-02).
pub(crate) fn ordinal_fit(width: f32) -> f32 {
    if width <= 0. || TAG_MAX_WIDTH <= 0. {
        return 0.;
    }
    (TAG_MAX_WIDTH / width).min(1.)
}

/// Paints the ordinal left-aligned in its box, scaled only as far as its
/// [`TAG_MAX_WIDTH`] room needs (AX-02).
fn paint_ordinal(
    window: &mut Window,
    bounds: Bounds<Pixels>,
    text: &str,
    font: &Font,
    natural: f32,
    colour: u32,
) {
    if text.is_empty() || natural <= 0. {
        return;
    }
    let line = shape(&*window, font, text, natural);
    let width = line.width().as_f32();
    let scale = ordinal_fit(width);
    let fitted = natural * scale;
    if fitted <= 0. || width <= 0. {
        return;
    }
    let left = f32::from(bounds.origin.x);
    let ascent = line.ascent.as_f32() * scale;
    let descent = line.descent.as_f32() * scale;
    let baseline = f32::from(bounds.origin.y) + (natural - ascent - descent) / 2. + ascent;
    let ink = rgb(colour).into();
    for run in &line.runs {
        for glyph in &run.glyphs {
            if glyph.is_emoji {
                continue;
            }
            let x = left + glyph.position.x.as_f32() * scale;
            let _ = window.paint_glyph(
                point(px(x), px(baseline)),
                run.font_id,
                glyph.id,
                px(fitted),
                ink,
            );
        }
    }
}

/// The folded tab: the dyed strip with its object well and trailing depth
/// gadget, the 26 px art box and its mini icon at the leading inset, and the
/// shared line centred in the title column between them.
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
        layers.push(art_layer(area, shapes, strokes, "identity-tracker-tab"));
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
/// 23 × 26 object well scaled into the 26 px art box.
fn icon_layer(shapes: Vec<Shape>, strokes: Strokes, metrics: Metrics) -> AnyElement {
    div()
        .debug_selector(|| "identity-tracker-icon".into())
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
            Shape::Gradient {
                x,
                y,
                width,
                height,
                from,
                to,
                angle,
            } => {
                let (left, top) = frame.point(*x, *y);
                let (w, h) = (width * frame.ux, height * frame.uy);
                if w <= 0. || h <= 0. {
                    continue;
                }
                window.paint_quad(fill(
                    Bounds::new(point(px(left), px(top)), size(px(w), px(h))),
                    linear_gradient(
                        *angle,
                        linear_color_stop(rgb(strokes.paint(*from)), 0.),
                        linear_color_stop(rgb(strokes.paint(*to)), 1.),
                    ),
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
