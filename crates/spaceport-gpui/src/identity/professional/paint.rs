// ABOUTME: Professional's painter: the warm gray chassis, graduated title rail, icon well, window controls, white document, machines, signal bars and status rail.
// ABOUTME: Holds GPUI types and decides no colour, size, form or motion: its caller brings all four.

//! Treatment 41's painted plate (PRD §66, Atlas `vintageArt` `i = 5`), inside
//! [`super`]'s constants and in the Atlas branch's painting order: the chassis
//! bevel, the graduated title rail carrying the icon well, the primary machine
//! and the three window controls, the white document with its nav strip, the
//! separator rules, the two machines and the eight signal bars, the three-part
//! status rail and the grip; and the folded tab's 172 × 32 mini strip with its
//! icon well, primary machine, white line and single control bevel.
//!
//! Every colour comes from [`palette`](super::super::palette) through the
//! [`Reading`](super::super::palette::Reading) and [`super::inks`]'s branch
//! mapping, every shape from [`super`]'s geometry and every size from the
//! supermodule's constants: this module chooses none of them. Only the signal
//! bars read a clock, through [`super::clock`], which stands at zero where the
//! plate may not animate and which the folded tab never reads. GPUI 0.3 paints
//! a two-stop linear gradient, so the title rail's `#0a246a → #a6caf0` is a 90°
//! two-stop quad across the rail's own bounds.

use gpui::{
    AnyElement, Bounds, FontWeight, PathBuilder, Window, canvas, div, fill, linear_color_stop,
    linear_gradient, point, prelude::*, px, rgb, size,
};
use spaceport_settings::ColorMode;
use spaceport_widgets::fonts::StyledFont;

use super::super::display::{Density, Display, Metrics, Part, Role};
use super::super::measure::{Placement, Rect};
use super::super::paint::{Ink, role_colour, selector};
use super::super::palette::Reading;
use super::{
    BORDER, Frame, HOST_LEAD, HOST_MAX_WIDTH, RAIL_PAD, SEPARATOR, STATUS_LEADS, Shape, TITLE_LEAD,
    TITLE_MAX_WIDTH, TITLE_PAD, TITLE_TOP, Title, V_PAD, clock, document_top, expanded_shapes,
    host_size, project_size, rail_top, status_room, tab_icon_shapes, tab_shapes, tab_title_box,
};

/// Everything one plate's canvases paint, as plain data.
#[derive(Clone, Copy, Debug)]
struct Scene {
    /// `C`: the icon class.
    cut: u8,
    /// The signal bars' clock in seconds: the expanded plate's motion, zero
    /// where it may not animate and never read in the folded tab.
    elapsed: f64,
    /// `F`: the primary machine or object, and the well's icon.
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

    /// The graduated title rail's stops and the ink the words on it take.
    fn title(&self) -> Title {
        super::title(self.reading, self.mode, self.hue)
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

/// The Professional body inside `paint::badge`'s plate: the window canvas and
/// words on the expanded plate, the strip, icon box and centred title on the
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

/// The expanded plate: the window canvas when the workspace holds a slot, then
/// the title rail's, the document's and the status rail's words.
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
            scene.elapsed,
        );
        let canvas = art_layer(
            Rect::new(0., 0., area.width(), area.height()),
            shapes,
            strokes,
            "identity-professional",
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

/// An absolutely placed flex box holding one word of the plate, at `left` and
/// `top` in the badge's content coordinates.
fn word_box(left: f32, top: f32, width: f32, height: f32, word: AnyElement) -> AnyElement {
    div()
        .absolute()
        .left(px(left))
        .top(px(top))
        .w(px(width))
        .h(px(height))
        .flex()
        .items_center()
        .child(word)
        .into_any_element()
}

/// The expanded plate's words: the title rail's project, separator and ordinal
/// in white, the oversized host on the white document and the status rail's
/// project and ordinal over the chassis.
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
    let title = Strokes::of(reading, ink).title();
    let mut nodes: Vec<AnyElement> = Vec::with_capacity(4);
    nodes.push(word_box(
        TITLE_LEAD - BORDER + ox,
        TITLE_TOP + TITLE_PAD - BORDER + oy,
        TITLE_MAX_WIDTH,
        project_size(ink.text_size),
        title_line(display, title, ink),
    ));
    if let Some(host) = display.line.iter().find(|part| part.role == Role::Host) {
        nodes.push(word_box(
            HOST_LEAD - BORDER + ox,
            document_top(ink.text_size) + V_PAD - BORDER + oy,
            HOST_MAX_WIDTH,
            host_size(ink.text_size),
            host_line(host, reading, ink),
        ));
    }
    nodes.extend(status_words(display, reading, ink, ox, oy));
    div().children(nodes).into_any_element()
}

/// The title rail's words: the fitted project, the Atlas separator and the
/// display's literal `#n`, in the white ink the rail is held for.
fn title_line(display: &Display, title: Title, ink: &Ink<'_>) -> AnyElement {
    let size = project_size(ink.text_size);
    let ordinal = display.line.iter().find(|part| part.role == Role::Ordinal);
    let mut parts: Vec<AnyElement> = Vec::with_capacity(3);
    match (&display.project, ordinal) {
        (Some(project), Some(part)) => {
            parts.push(title_project(project, size, title.ink, ink));
            parts.push(title_mono(None, SEPARATOR, size, title.ink, ink));
            parts.push(title_mono(
                Some(selector(Role::Ordinal)),
                &part.shaped(),
                size,
                title.ink,
                ink,
            ));
        }
        (Some(project), None) => parts.push(title_project(project, size, title.ink, ink)),
        (None, Some(part)) => parts.push(title_mono(
            Some(selector(Role::Ordinal)),
            &part.shaped(),
            size,
            title.ink,
            ink,
        )),
        (None, None) => {}
    }
    div()
        .flex()
        .items_center()
        .children(parts)
        .into_any_element()
}

/// The title rail's project word in the configured project face at
/// [`project_size`], semibold on its single line box.
fn title_project(project: &str, size: f32, colour: u32, ink: &Ink<'_>) -> AnyElement {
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

/// One word of the title rail's mono run — the separator or the ordinal the
/// measure step reserves room for — at `size` on a 1.0 line box.
fn title_mono(
    name: Option<&'static str>,
    content: &str,
    size: f32,
    colour: u32,
    ink: &Ink<'_>,
) -> AnyElement {
    let word = div()
        .flex_none()
        .text_size(px(size))
        .line_height(px(size))
        .text_font(ink.mono)
        .font_weight(crate::config::font_for(ink.mono).weight)
        .text_color(rgb(colour))
        .whitespace_nowrap()
        .child(crate::sidebar::label_text(content));
    let word = match name {
        Some(name) => word.debug_selector(move || name.into()),
        None => word,
    };
    word.into_any_element()
}

/// The expanded plate's oversized host on the white document, in the configured
/// mono face at [`host_size`], quiet on the document as every treatment's host.
fn host_line(part: &Part, reading: Reading, ink: &Ink<'_>) -> AnyElement {
    let size = host_size(ink.text_size);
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

/// The status rail's words: the fitted project in the middle box and the
/// display's literal `#n` in the trailing one. The leading box carries no word:
/// the Atlas prints the static `Connected` there, and no identity module owns a
/// word.
fn status_words(
    display: &Display,
    reading: Reading,
    ink: &Ink<'_>,
    ox: f32,
    oy: f32,
) -> Vec<AnyElement> {
    let size = ink.text_size;
    let top = rail_top(size) + RAIL_PAD - BORDER + oy;
    let mut nodes: Vec<AnyElement> = Vec::with_capacity(2);
    if let Some(project) = &display.project {
        nodes.push(word_box(
            STATUS_LEADS[1] - BORDER + ox,
            top,
            status_room(1),
            size,
            div()
                .debug_selector(|| "identity-status-project".into())
                .flex_none()
                .text_size(px(size))
                .line_height(px(size))
                .text_font(ink.project)
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(reading.text))
                .whitespace_nowrap()
                .child(crate::sidebar::label_text(project))
                .into_any_element(),
        ));
    }
    if let Some(ordinal) = display.line.iter().find(|part| part.role == Role::Ordinal) {
        let content = ordinal.shaped();
        nodes.push(word_box(
            STATUS_LEADS[2] - BORDER + ox,
            top,
            status_room(2),
            size,
            div()
                .debug_selector(|| "identity-status-ordinal".into())
                .flex_none()
                .text_size(px(size))
                .line_height(px(size))
                .text_font(ink.mono)
                .font_weight(crate::config::font_for(ink.mono).weight)
                .text_color(rgb(role_colour(Role::Ordinal, reading)))
                .whitespace_nowrap()
                .child(crate::sidebar::label_text(&content))
                .into_any_element(),
        ));
    }
    nodes
}

/// The folded tab: the mini strip across the tab, the 26 px icon box at the
/// leading inset holding the primary machine, and the shared line centred in
/// the title column between the icon and the reserved control bevel.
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
    let title = strokes.title();
    let area = Rect::new(
        ox,
        oy,
        rect.width() - 2. * BORDER,
        rect.height() - 2. * BORDER,
    );
    let mut layers: Vec<AnyElement> = Vec::with_capacity(3);
    if scene.is_some() {
        let shapes = tab_shapes(rect.width(), rect.height());
        layers.push(art_layer(
            area,
            shapes,
            strokes,
            "identity-professional-tab",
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
            .map(|part| tab_part(part, title.ink, ink)),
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

/// One part of the folded tab's shared line: the mono face at the body size in
/// the title rail's white ink, which the rail's light stop is held for.
fn tab_part(part: &Part, colour: u32, ink: &Ink<'_>) -> AnyElement {
    let role = part.role;
    let content = part.shaped();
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

/// The folded tab's mini icon canvas inside the `identity-mark` box: the 22-unit
/// icon well scaled into the 26 px art box.
fn icon_layer(shapes: Vec<Shape>, strokes: Strokes, metrics: Metrics) -> AnyElement {
    div()
        .debug_selector(|| "identity-professional-icon".into())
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
            Shape::TitleRail {
                x,
                y,
                width,
                height,
            } => {
                let (left, top) = frame.point(*x, *y);
                let (w, h) = (width * frame.ux, height * frame.uy);
                if w <= 0. || h <= 0. {
                    continue;
                }
                let title = strokes.title();
                window.paint_quad(fill(
                    Bounds::new(point(px(left), px(top)), size(px(w), px(h))),
                    linear_gradient(
                        90.,
                        linear_color_stop(rgb(title.dark), 0.),
                        linear_color_stop(rgb(title.light), 1.),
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
