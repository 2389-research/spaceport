// ABOUTME: Gold Seam's painter: the clipped plate, the 63 glaze speckles, the repair network, the diagonal glint and the folded tab's cracks.
// ABOUTME: Holds GPUI types and decides no colour, size, form or motion: its caller brings all four.

//! Treatment 29's painted plate (PRD §54, Atlas `volumeArt` `ix = 13`), inside
//! [`super`]'s constants and in the Atlas branch's painting order: the clipped
//! `.folio.t28` plate in the reading's ground with its 1 px edge, the 63 glaze
//! speckles of the study ink at `0x04`, the `F + 2` main repairs and the three
//! boundary repairs in the held repair ink, the glint of concentric discs on
//! the long diagonal, the brush-scale host above the project and ordinal line —
//! and the folded tab's 28-unit mini canvas with its `F + 2` cracks alone.
//!
//! Every colour comes from [`palette`](super::super::palette) through the
//! [`Reading`](super::super::palette::Reading) and [`super`]'s held volume-ink
//! helpers, every segment from [`super::fractures`] and every size from the
//! supermodule's constants: this module chooses none of them. Every shape the
//! expanded plate paints is clipped to the `.folio.t28:not(.mini)` outline as
//! the CSS clip-path clips the canvas — filled shapes by [`super::clip_convex`]
//! and repair leaves by [`super::clip_segment`]. Only the glint reads a clock,
//! through [`super::clock`], which stands at `t = 0` where the plate may not
//! animate and never runs on the folded tab.

use gpui::{
    AnyElement, Bounds, FontWeight, PathBuilder, Pixels, Window, canvas, div, point, prelude::*,
    px, rgb, rgba,
};
use spaceport_widgets::fonts::StyledFont;

use super::super::display::{Density, Metrics, Role, Style};
use super::super::measure::{Placement, Rect};
use super::super::paint::{Ink, part_of, role_colour, selector};
use super::super::palette::Reading;
use super::{
    BORDER, GLAZE_ALPHA, GLINT_RINGS, HOST_MAX_WIDTH, LINE_LEAD, SEPARATOR, Segment, TEXT_LEAD,
    circle_points, clip_convex, clip_segment, clock, fractures, glint_alpha, glint_centre,
    glint_radius, host_size, hue, light_ink, plate_outline, repair_ink, tab_cracks,
};

/// Everything one plate's canvas paints, as plain data.
#[derive(Clone, Copy, Debug)]
struct Scene {
    /// `C`: the branch angle step, the repair width and the crack width.
    cut: u8,
    /// `D`: the seed the whole fracture network is drawn from.
    detail: u32,
    /// `F`: the branch count, the angle step and the folded crack count.
    form: u8,
    /// The glint's elapsed seconds: the expanded plate's clock, zero where it
    /// may not animate and never read in the folded tab.
    elapsed: f64,
}

/// The inks one plate paints with, decided once from the reading and the colour
/// mode.
#[derive(Clone, Copy, Debug)]
struct Strokes {
    /// The plate's 1 px edge, stroked inside the clipped outline.
    edge: u32,
    /// The study's ink `F` held to the graphic floor: the glaze speckles and the
    /// glint's discs.
    light: u32,
    /// The plate's own fill: the reading's own ground.
    paper: u32,
    /// The dyed repair accent `A` held to the graphic floor: the seams and the
    /// folded tab's cracks.
    repair: u32,
}

impl Strokes {
    /// The strokes for `reading` in `ink`'s colour mode and tint.
    fn of(reading: Reading, ink: &Ink<'_>) -> Self {
        let mode = ink.color_mode;
        let hue = hue(ink.tint, ink.theme);
        Self {
            edge: reading.edge,
            light: light_ink(reading, mode, hue),
            paper: reading.ground,
            repair: repair_ink(reading, mode, hue),
        }
    }
}

/// The scene one plate draws from `ink`, or `None` where the workspace holds
/// every slot and there is no dye to draw the ceramic field from (H-06).
fn scene(placement: &Placement, ink: &Ink<'_>) -> Option<Scene> {
    let display = &placement.display;
    let inputs = display.commit.art.inputs?;
    let density = display.density;
    Some(Scene {
        cut: inputs.cut,
        detail: inputs.detail,
        form: inputs.form,
        elapsed: clock(ink.animates, density),
    })
}

/// The Gold Seam body inside `paint::badge`'s plate: the clipped plate and its
/// art, and the words the text column leaves.
pub(crate) fn body(
    placement: &Placement,
    metrics: Metrics,
    reading: Reading,
    ink: &Ink<'_>,
    plate: Rect,
) -> AnyElement {
    match placement.display.density {
        Density::Expanded => expanded(placement, metrics, reading, ink, plate),
        Density::Tab => tab(placement, metrics, reading, ink, plate),
    }
}

/// The measured rect's area in the plate's own pixels, as the handoff clips the
/// plate around the anchor.
fn plate_area(placement: &Placement, plate: Rect) -> Rect {
    let rect = placement.rect;
    Rect::new(
        rect.left - plate.left,
        rect.top - plate.top,
        rect.width(),
        rect.height(),
    )
}

/// The expanded plate: its own clipped plate and edge, the art layer and the
/// words, in that stacking order so no repair or glint overprints the title.
fn expanded(
    placement: &Placement,
    metrics: Metrics,
    reading: Reading,
    ink: &Ink<'_>,
    plate: Rect,
) -> AnyElement {
    let area = plate_area(placement, plate);
    let scene = scene(placement, ink);
    let strokes = Strokes::of(reading, ink);
    let mut layers: Vec<AnyElement> = Vec::with_capacity(3);
    layers.push(plate_layer(area, strokes));
    if let Some(scene) = scene {
        layers.push(art_layer(area, scene, strokes));
    }
    layers.push(words(placement, metrics, reading, ink, area));
    div().children(layers).into_any_element()
}

/// The plate itself: its clipped `.folio.t28` outline filled with the ground
/// and stroked once in its edge.
fn plate_layer(area: Rect, strokes: Strokes) -> AnyElement {
    div()
        .debug_selector(|| "identity-goldseam-plate".into())
        .absolute()
        .left(px(area.left))
        .top(px(area.top))
        .w(px(area.width()))
        .h(px(area.height()))
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| paint_plate(bounds, window, strokes),
            )
            .absolute()
            .size_full(),
        )
        .into_any_element()
}

/// The expanded plate's art — the speckles, the repairs and the glint — under
/// the `identity-goldseam` selector, so a proof reads it apart from the plate.
fn art_layer(area: Rect, scene: Scene, strokes: Strokes) -> AnyElement {
    div()
        .debug_selector(|| "identity-goldseam".into())
        .absolute()
        .left(px(area.left))
        .top(px(area.top))
        .w(px(area.width()))
        .h(px(area.height()))
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| paint_art(bounds, window, &scene, strokes),
            )
            .absolute()
            .size_full(),
        )
        .into_any_element()
}

/// The expanded plate's words — the brush-scale host above the project and
/// ordinal line, in the column the Atlas's 21-unit lead and 165-unit trailing
/// margin leave.
fn words(
    placement: &Placement,
    metrics: Metrics,
    reading: Reading,
    ink: &Ink<'_>,
    area: Rect,
) -> AnyElement {
    let display = &placement.display;
    let mut lines: Vec<AnyElement> = Vec::with_capacity(2);
    if let Some(host) = display.line.iter().find(|part| part.role == Role::Host) {
        lines.push(host_line(host, reading, ink));
    }
    let ordinal = display.line.iter().find(|part| part.role == Role::Ordinal);
    let mut lower: Vec<AnyElement> = Vec::with_capacity(3);
    if let Some(project) = &display.project {
        lower.push(project_line(project, reading, ink));
    }
    if display.project.is_some() && ordinal.is_some() {
        lower.push(separator_line(reading, ink));
    }
    if let Some(ordinal) = ordinal {
        lower.push(ordinal_line(ordinal, reading, ink));
    }
    if !lower.is_empty() {
        lines.push(
            div()
                .flex()
                .items_center()
                .ml(px(LINE_LEAD))
                .children(lower)
                .into_any_element(),
        );
    }
    div()
        .absolute()
        .left(px(area.left + TEXT_LEAD))
        .top(px(area.top))
        .w(px(HOST_MAX_WIDTH))
        .h(px(area.height()))
        .flex()
        .flex_col()
        .items_start()
        .justify_center()
        .gap(px(metrics.gap))
        .children(lines)
        .into_any_element()
}

/// The expanded plate's brush-scale host: the configured mono face at
/// [`super::host_size`], fitted to [`HOST_MAX_WIDTH`] by the measure step, in
/// the quieter role ink (AX-02).
fn host_line(part: &super::super::display::Part, reading: Reading, ink: &Ink<'_>) -> AnyElement {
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

/// The expanded plate's project on the lower line, in the configured project
/// face at the body's own size and semibold weight, one line high so the
/// fitted room and the painted words agree (AX-02).
fn project_line(project: &str, reading: Reading, ink: &Ink<'_>) -> AnyElement {
    let size = Style::GoldSeam.project_size(ink.text_size);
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

/// The Atlas's three spaces between the project and the ordinal, shaped in the
/// monospaced face the measure step reserves room for.
fn separator_line(reading: Reading, ink: &Ink<'_>) -> AnyElement {
    let size = Style::GoldSeam.project_size(ink.text_size);
    div()
        .flex_none()
        .text_size(px(size))
        .line_height(px(size))
        .text_font(ink.mono)
        .font_weight(crate::config::font_for(ink.mono).weight)
        .text_color(rgb(role_colour(Role::Ordinal, reading)))
        .whitespace_nowrap()
        .child(crate::sidebar::label_text(SEPARATOR))
        .into_any_element()
}

/// The ordinal on the lower line: the display's literal `#n` at the project
/// size in the monospaced face, never elided.
fn ordinal_line(part: &super::super::display::Part, reading: Reading, ink: &Ink<'_>) -> AnyElement {
    let role = part.role;
    let size = Style::GoldSeam.project_size(ink.text_size);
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

/// The folded tab: the 26 px mini canvas at the tab's leading inset, holding the
/// Atlas cracks when the workspace holds a slot, and the words in the column
/// the art box leaves.
fn tab(
    placement: &Placement,
    metrics: Metrics,
    reading: Reading,
    ink: &Ink<'_>,
    plate: Rect,
) -> AnyElement {
    // The mask is the art box in the window's coordinates; the badge's 1 px
    // border shifts every child inward by that pixel, so the element subtracts
    // it to sit exactly on the box the measure step returned. The mask's
    // overflow clip is the mini canvas's own edge, as the Atlas canvas clips its
    // cracks at 28 units.
    let mask = Rect::new(
        placement.mask.left - plate.left - BORDER,
        placement.mask.top - plate.top - BORDER,
        placement.mask.width(),
        placement.mask.height(),
    );
    let strokes = Strokes::of(reading, ink);
    let box_ = div()
        .debug_selector(|| "identity-mark".into())
        .absolute()
        .left(px(mask.left))
        .top(px(mask.top))
        .w(px(mask.width()))
        .h(px(mask.height()))
        .overflow_hidden();
    let box_ = match scene(placement, ink) {
        Some(scene) => box_.child(
            div()
                .debug_selector(|| "identity-goldseam-tab".into())
                .absolute()
                .size_full()
                .child(
                    canvas(
                        |_, _, _| (),
                        move |bounds, _, window, _| {
                            paint_tab(bounds, window, &scene, strokes, metrics)
                        },
                    )
                    .absolute()
                    .size_full(),
                ),
        ),
        None => box_,
    };
    let rect = placement.rect;
    let line = div().flex().items_center().gap(px(metrics.gap)).children(
        placement
            .display
            .line
            .iter()
            .map(|part| part_of(part.role, &part.shaped(), reading, ink)),
    );
    let lead = metrics.inset + metrics.mark + metrics.mark_gap;
    div()
        .child(box_)
        .child(
            div()
                .absolute()
                .left(px(rect.left - plate.left - BORDER))
                .top(px(rect.top - plate.top - BORDER))
                .w(px(rect.width()))
                .h(px(rect.height()))
                .flex()
                .items_center()
                .pl(px(lead))
                .pr(px(metrics.inset))
                .child(line),
        )
        .into_any_element()
}

/// `colour` as the `rrggbbaa` value [`rgba`] paints at `alpha` out of 255, so
/// the Atlas's `0x04` glaze and `0x85` glint stops are built deliberately.
fn with_alpha(colour: u32, alpha: u32) -> u32 {
    (colour << 8) | (alpha & 0xff)
}

/// Fills `points` — already in the window's pixels — with `colour` at `alpha`.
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

/// Strokes the closed polygon `points` in `colour` at `width`.
fn stroke_points(window: &mut Window, points: &[(f32, f32)], colour: u32, width: f32) {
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
        window.paint_path(path, rgb(colour));
    }
}

/// Strokes the open segments `segments` — each two points already in the
/// window's pixels — in `colour` at `width`, as one path.
fn stroke_segments(window: &mut Window, segments: &[Segment], colour: u32, width: f32) {
    if segments.is_empty() || width <= 0. {
        return;
    }
    let mut builder = PathBuilder::stroke(px(width));
    for &(from, to) in segments {
        builder.move_to(point(px(from.0), px(from.1)));
        builder.line_to(point(px(to.0), px(to.1)));
    }
    if let Ok(path) = builder.build() {
        window.paint_path(path, rgb(colour));
    }
}

/// The plate's clipped outline in the window's own pixels.
fn outline_of(bounds: Bounds<Pixels>, inset: f32) -> Vec<(f32, f32)> {
    let (ox, oy) = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
    let (width, height) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
    plate_outline(width - 2. * inset, height - 2. * inset)
        .into_iter()
        .map(|(x, y)| (ox + inset + x, oy + inset + y))
        .collect()
}

/// Paints the plate: its clipped `.folio.t28` outline filled with the ground
/// and stroked once in its edge, inset half a pixel so the 1 px edge lies inside
/// the plate.
fn paint_plate(bounds: Bounds<Pixels>, window: &mut Window, strokes: Strokes) {
    let outline = outline_of(bounds, 0.);
    fill_points(window, &outline, strokes.paper, 0xff);
    let edge = outline_of(bounds, BORDER / 2.);
    stroke_points(window, &edge, strokes.edge, BORDER);
}

/// Paints the expanded plate's art in the Atlas's order: the 63 glaze speckles,
/// the `F + 2` main repairs and the three boundary repairs, then the glint,
/// every shape clipped to the plate's `.folio.t28` outline.
fn paint_art(bounds: Bounds<Pixels>, window: &mut Window, scene: &Scene, strokes: Strokes) {
    let (ox, oy) = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
    let (width, height) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
    let frame = super::Frame::expanded(Rect::new(ox, oy, width, height));
    let outline = outline_of(bounds, 0.);
    let network = fractures(scene.form, scene.cut, scene.detail);
    for speckle in &network.speckles {
        let disc: Vec<(f32, f32)> = circle_points((speckle.x, speckle.y), speckle.r)
            .into_iter()
            .map(|(x, y)| frame.point(x, y))
            .collect();
        let kept = clip_convex(&disc, &outline);
        fill_points(window, &kept, strokes.light, GLAZE_ALPHA);
    }
    for repair in &network.repairs {
        let mut segments: Vec<Segment> = Vec::with_capacity(repair.leaves.len());
        for leaf in &repair.leaves {
            let from = frame.point(leaf.from.0, leaf.from.1);
            let to = frame.point(leaf.to.0, leaf.to.1);
            if let Some(kept) = clip_segment(from, to, &outline) {
                segments.push(kept);
            }
        }
        stroke_segments(window, &segments, strokes.repair, repair.width * frame.u);
    }
    let centre = glint_centre(scene.elapsed);
    for index in 0..GLINT_RINGS {
        let disc: Vec<(f32, f32)> = circle_points(centre, glint_radius(index))
            .into_iter()
            .map(|(x, y)| frame.point(x, y))
            .collect();
        let kept = clip_convex(&disc, &outline);
        fill_points(window, &kept, strokes.light, glint_alpha(index));
    }
}

/// Paints the folded tab's 28-unit mini canvas: the `F + 2` cracks from
/// `(14, 14)` in the repair ink, and no speckles, boundary repairs or glint
/// (Atlas mini `ix === 13`).
fn paint_tab(
    bounds: Bounds<Pixels>,
    window: &mut Window,
    scene: &Scene,
    strokes: Strokes,
    metrics: Metrics,
) {
    let (ox, oy) = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
    let frame = super::Frame::tab(metrics).at(ox, oy);
    for crack in tab_cracks(scene.form, scene.cut) {
        let segments: Vec<Segment> = crack
            .points
            .windows(2)
            .map(|pair| {
                (
                    frame.point(pair[0].0, pair[0].1),
                    frame.point(pair[1].0, pair[1].1),
                )
            })
            .collect();
        stroke_segments(window, &segments, strokes.repair, crack.width * frame.u);
    }
}
