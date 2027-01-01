// ABOUTME: Workbench's painter: the blue drawer, white rail, gadgets, scroller, desktop object and eight-segment busy wheel.
// ABOUTME: Holds GPUI types and decides no colour, size, form or motion: its caller brings all four.

//! Treatment 38's painted plate (PRD §63, Atlas `vintageArt` `i = 2`), inside
//! [`super`]'s constants and in the Atlas branch's painting order: the dyed
//! drawer, the 2 px pale frame, the pale title rail, the left gadget well, the
//! two depth gadgets, the vertical scroller, the primary desktop object, the
//! busy wheel, and the folded tab's white strip, trailing gadget, icon box and
//! object.
//!
//! Every colour comes from [`palette`](super::super::palette) through the
//! [`Reading`](super::super::palette::Reading) and [`super::inks`]'s branch
//! tokens, every shape from [`super::shapes`] and every size from the
//! supermodule's constants: this module chooses none of them. Only the busy
//! wheel reads a clock, through [`super::clock`], which stands at zero where
//! the plate may not animate and which the folded tab never reads. The project,
//! host and UNIT words are nodes above the canvas, painted through the app's
//! own text path, so the wheel never overprints them.

use gpui::{
    AnyElement, Bounds, FontWeight, PathBuilder, Window, canvas, div, fill, point, prelude::*, px,
    rgb, size,
};
use spaceport_widgets::fonts::StyledFont;

use super::super::display::{Density, Metrics, Part, Role};
use super::super::measure::{Placement, Rect};
use super::super::paint::{Ink as PlateInk, part_of, role_colour, selector};
use super::super::palette::Reading;
use super::{
    BORDER, Frame, HOST_LEAD, HOST_MAX_WIDTH, HOST_TOP_PAD, Ink, PROJECT_MAX_WIDTH, Shape,
    TEXT_LEAD, UNIT_GAP, UNIT_LEAD, clock, expanded_shapes, host_ink, host_size, ordinal_ink,
    paint_ink, project_ink, project_size, project_top, tab_icon_shapes, tab_shapes, tab_title_box,
    title_height,
};

/// Everything one plate's canvas paints, as plain data.
#[derive(Clone, Copy, Debug)]
struct Scene {
    /// `C`: the desktop object class.
    cut: u8,
    /// The busy wheel's clock in seconds: the expanded plate's motion, zero
    /// where it may not animate and never read in the folded tab.
    elapsed: f64,
    /// `F`: the desktop object within its class.
    form: u8,
}

/// The inks one plate paints with, decided once from the reading and the
/// colour mode.
#[derive(Clone, Copy, Debug)]
struct Strokes {
    /// The tint hue a tinted plate's ramp means.
    hue: u32,
    /// The plate's colour mode.
    mode: spaceport_settings::ColorMode,
    /// The reading the branch's held inks read.
    reading: Reading,
}

impl Strokes {
    /// The branch inks for `reading` in `ink`'s colour mode and tint.
    fn of(reading: Reading, ink: &PlateInk<'_>) -> Self {
        Self {
            hue: super::hue(ink.tint, ink.theme),
            mode: ink.color_mode,
            reading,
        }
    }

    /// One branch ink token's final painted colour.
    fn paint(&self, ink: Ink) -> u32 {
        paint_ink(ink, self.reading, self.mode, self.hue)
    }
}

/// The scene one plate draws from `ink`, or `None` where the workspace holds
/// every slot and there is no study to draw (H-06).
fn scene(placement: &Placement, ink: &PlateInk<'_>) -> Option<Scene> {
    let display = &placement.display;
    let inputs = display.commit.art.inputs?;
    Some(Scene {
        cut: inputs.cut,
        elapsed: clock(ink.animates, display.density),
        form: inputs.form,
    })
}

/// The Workbench body inside `paint::badge`'s plate: the art canvas and words
/// on the expanded plate, the strip, icon box and title on the folded tab.
pub(crate) fn body(
    placement: &Placement,
    metrics: Metrics,
    reading: Reading,
    ink: &PlateInk<'_>,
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

/// The expanded plate: the art canvas when the workspace holds a slot, then the
/// project, host and UNIT words.
fn expanded(
    placement: &Placement,
    reading: Reading,
    ink: &PlateInk<'_>,
    plate: Rect,
) -> AnyElement {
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
            "identity-workbench",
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
    layers.push(expanded_words(placement, scene, reading, ink, plate));
    div().children(layers).into_any_element()
}

/// The word inks for the expanded plate: the branch's held tokens when the
/// plate has a slot to draw, and the shared role map over the theme's fallback
/// surface when it has none (H-06).
fn word_ink(role: Role, scene: Option<Scene>, reading: Reading, ink: &PlateInk<'_>) -> u32 {
    let Some(_) = scene else {
        return role_colour(role, reading);
    };
    let strokes = Strokes::of(reading, ink);
    match role {
        Role::Project | Role::Initials => project_ink(reading, strokes.mode, strokes.hue),
        Role::Host => host_ink(reading, strokes.mode, strokes.hue),
        Role::Ordinal => ordinal_ink(reading, strokes.mode, strokes.hue),
        Role::Code => role_colour(role, reading),
    }
}

/// The expanded plate's words: the project on the pale title rail, the
/// double-height host in the drawer, and the small UNIT line below it, with the
/// grown plate's vertical column (AX-02).
fn expanded_words(
    placement: &Placement,
    scene: Option<Scene>,
    reading: Reading,
    ink: &PlateInk<'_>,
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
        let colour = word_ink(Role::Project, scene, reading, ink);
        nodes.push(
            div()
                .absolute()
                .left(px(TEXT_LEAD - BORDER + ox))
                .top(px(project_top(ink.text_size) - BORDER + oy))
                .w(px(PROJECT_MAX_WIDTH))
                .h(px(size))
                .flex()
                .items_center()
                .child(project_line(project, size, colour, ink))
                .into_any_element(),
        );
    }
    let host_px = host_size(ink.text_size);
    if let Some(host) = display.line.iter().find(|part| part.role == Role::Host) {
        let colour = word_ink(Role::Host, scene, reading, ink);
        nodes.push(
            div()
                .absolute()
                .left(px(HOST_LEAD - BORDER + ox))
                .top(px(title + HOST_TOP_PAD - BORDER + oy))
                .w(px(HOST_MAX_WIDTH))
                .h(px(host_px))
                .flex()
                .items_center()
                .child(host_line(host, host_px, colour, ink))
                .into_any_element(),
        );
    }
    if let Some(ordinal) = display.line.iter().find(|part| part.role == Role::Ordinal) {
        let colour = word_ink(Role::Ordinal, scene, reading, ink);
        let unit_top = title + HOST_TOP_PAD + host_px + UNIT_GAP;
        nodes.push(unit_line(
            ordinal,
            ink.text_size,
            colour,
            ink,
            UNIT_LEAD - BORDER + ox,
            unit_top - BORDER + oy,
        ));
    }
    div().children(nodes).into_any_element()
}

/// The expanded plate's project line in the configured project face at
/// [`super::PROJECT_SCALE`], semibold on its single line box.
fn project_line(project: &str, size: f32, colour: u32, ink: &PlateInk<'_>) -> AnyElement {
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

/// The expanded plate's double-height host in the configured mono face at
/// [`super::HOST_SCALE`].
fn host_line(part: &Part, size: f32, colour: u32, ink: &PlateInk<'_>) -> AnyElement {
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

/// The small UNIT line: the static `UNIT ` label and the display's literal
/// `#n` ordinal in the configured mono face at the body size.
fn unit_line(
    part: &Part,
    size: f32,
    colour: u32,
    ink: &PlateInk<'_>,
    left: f32,
    top: f32,
) -> AnyElement {
    let role = part.role;
    let content = part.shaped();
    let label = div()
        .flex_none()
        .text_size(px(size))
        .line_height(px(size))
        .text_font(ink.mono)
        .font_weight(crate::config::font_for(ink.mono).weight)
        .text_color(rgb(colour))
        .whitespace_nowrap()
        .child(crate::sidebar::label_text("UNIT "));
    let ordinal = div()
        .flex_none()
        .text_size(px(size))
        .line_height(px(size))
        .text_font(ink.mono)
        .font_weight(crate::config::font_for(ink.mono).weight)
        .text_color(rgb(colour))
        .whitespace_nowrap()
        .child(crate::sidebar::label_text(&content));
    div()
        .debug_selector(move || selector(role).into())
        .absolute()
        .left(px(left))
        .top(px(top))
        .h(px(size))
        .flex()
        .items_center()
        .child(label)
        .child(ordinal)
        .into_any_element()
}

/// The folded tab: the white strip with its trailing gadget, the icon box at
/// the leading inset and the shared line in the title column between them.
fn tab(
    placement: &Placement,
    metrics: Metrics,
    reading: Reading,
    ink: &PlateInk<'_>,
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
        layers.push(art_layer(area, shapes, strokes, "identity-workbench-tab"));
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
    let word_reading = match scene {
        Some(_) => {
            let colour = project_ink(reading, strokes.mode, strokes.hue);
            Reading {
                muted: colour,
                text: colour,
                ..reading
            }
        }
        None => reading,
    };
    let line = div().flex().items_center().gap(px(metrics.gap)).children(
        display
            .line
            .iter()
            .map(|part| part_of(part.role, &part.shaped(), word_reading, ink)),
    );
    let words = div()
        .absolute()
        .left(px(title_x - BORDER + ox))
        .top(px(oy - BORDER))
        .w(px(title_w))
        .h(px(rect.height()))
        .flex()
        .items_center()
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

/// The folded tab's object canvas inside the `identity-mark` box: the 26 px
/// icon box at one unit per pixel.
fn icon_layer(shapes: Vec<Shape>, strokes: Strokes, metrics: Metrics) -> AnyElement {
    div()
        .debug_selector(|| "identity-workbench-icon".into())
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
                stroke_points(
                    window,
                    &[(ax, ay), (bx, by)],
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
