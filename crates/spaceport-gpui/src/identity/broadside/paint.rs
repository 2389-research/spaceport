// ABOUTME: Broadside's painter: the clipped plate, disc, ink slab, dye band, tilted host box, shards, caption and moving wedge.
// ABOUTME: Holds GPUI types and decides no colour, size, form or motion: its caller brings all four.

//! Treatment 18's painted plate (PRD §43), inside [`super`]'s constants, in the
//! Atlas `volumeArt` `ix = 2` branch's painting order: the clipped `.folio.t17`
//! plate in its pale ground with a 1 px edge, the radius-52 disc at (35, 47) in
//! the dye, the ink slab, the dye band, the `-0.172` radian ink title box with
//! the host in the plate's paper, `1 + F` shards at (362, 46) in the ink, the
//! project caption at (243, 100) with the code beside it, the two-digit ordinal
//! fitted inside the disc, and the paper wedge travelling the title box's head;
//! and the folded tab's 28 × 28 mini canvas with `shard(14, 14, 10, A)` alone.
//!
//! Every colour comes from [`palette`](super::super::palette) through the
//! [`Reading`](super::super::palette::Reading) and [`super`]'s Atlas mixes, every
//! polygon from [`super`]'s geometry and every size from the supermodule: this
//! module chooses none of them. The host, the caption and the ordinal take the
//! held text inks [`super::host_ink`], [`super::caption_ink`] and
//! [`super::ordinal_ink`], so every word clears AX-02's text floor over the
//! surface it stands on, and an exhausted workspace draws the plate and the
//! words alone. Only the wedge reads a clock, through [`super::phase`], which
//! stands at phase zero where the plate may not animate; the folded tab reads
//! no clock. GPUI 0.3 cannot rotate shaped glyphs, so the title's `-0.172`
//! radian tilt is carried by the glyphs' baseline anchors, as Gridline carries
//! its shear.

use gpui::{
    AnyElement, Bounds, Font, FontWeight, PathBuilder, Pixels, ShapedLine, SharedString, TextRun,
    Window, canvas, div, point, prelude::*, px, rgb,
};
use spaceport_widgets::fonts::StyledFont;

use super::super::display::{Density, Metrics, Role};
use super::super::measure::{Placement, Rect};
use super::super::paint::Ink;
use super::super::palette::Reading;
use super::{
    BAND, BORDER, Frame, SLAB, TAB_BOX, TEXT_LEAD, TEXT_TRAIL, caption_top, clip_convex, disc, dye,
    host_fit, host_ink, host_point, host_size, ink, ordinal_ink, ordinal_scale, ordinal_size,
    phase, plate_outline, shards, tab_shards, title_box, upper, wedge,
};

/// Everything one plate's art paints, as plain data.
#[derive(Clone, Copy, Debug)]
struct Scene {
    /// `C`: the shard group's `0.73·C` rotation.
    cut: u8,
    /// `F`: the shard count `1 + F` and the base rotation.
    form: u8,
    /// The wedge's phase in radians: the expanded plate's clock, zero at rest
    /// and never read in the folded tab.
    phase: f32,
}

/// The scene one plate draws from `ink`, or `None` where the workspace holds
/// every slot and the plate keeps its ground and words with no art (H-06).
fn scene(placement: &Placement, ink: &Ink<'_>) -> Option<Scene> {
    let display = &placement.display;
    let inputs = display.commit.art.inputs?;
    Some(Scene {
        cut: inputs.cut,
        form: inputs.form,
        phase: match display.density {
            Density::Expanded => phase(ink.animates),
            Density::Tab => 0.,
        },
    })
}

/// The inks one plate paints with, decided once from the reading.
#[derive(Clone, Copy, Debug)]
struct Inks {
    /// The caption's text ink: the Atlas ink over the plate, held to the text
    /// floor.
    caption: u32,
    /// The code beside the caption.
    code: u32,
    /// The Atlas dye `A`: the disc, the dye band and the folded tab's shards.
    dye: u32,
    /// The plate's 1 px edge.
    edge: u32,
    /// The host title: the plate's paper over the ink title box, or the
    /// reading's text where no box is drawn.
    host: u32,
    /// The ordinal inside the disc: `safe(A)` held over the disc, or the
    /// reading's text where no disc is drawn.
    ordinal: u32,
    /// The plate's ground and the Atlas paper `P`: the host's ink, the wedge
    /// and the plate fill.
    paper: u32,
    /// The Atlas ink `F`: the slab, the title box and the shards.
    slab: u32,
}

impl Inks {
    /// The inks for `reading` in `mode` and `hue`, with `drawn` false where an
    /// exhausted workspace draws no art (H-06).
    fn of(reading: Reading, mode: spaceport_settings::ColorMode, hue: u32, drawn: bool) -> Self {
        Self {
            caption: super::caption_ink(reading, mode, hue),
            code: reading.muted,
            dye: dye(reading, mode, hue),
            edge: reading.edge,
            host: host_ink(drawn, reading, mode, hue),
            ordinal: ordinal_ink(drawn, reading, mode, hue),
            paper: reading.ground,
            slab: ink(reading, mode, hue),
        }
    }
}

/// The Broadside body inside `paint::badge`'s plate: the clipped plate and its
/// art (or the tab's 26 px shard box) and the words.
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

/// The expanded plate: its own clipped plate and edge, the art layer, the host
/// title, the caption with its code and the ordinal over the disc.
fn expanded(
    placement: &Placement,
    metrics: Metrics,
    reading: Reading,
    ink: &Ink<'_>,
    plate: Rect,
) -> AnyElement {
    let area = plate_area(placement, plate);
    let scene = scene(placement, ink);
    let hue = super::hue(ink.tint, ink.theme);
    let inks = Inks::of(reading, ink.color_mode, hue, scene.is_some());
    let mut layers: Vec<AnyElement> = Vec::with_capacity(5);
    layers.push(plate_layer(area, inks));
    if let Some(scene) = scene {
        layers.push(art_layer(area, scene, inks));
    }
    if let Some(host) = placement
        .display
        .line
        .iter()
        .find(|part| part.role == Role::Host)
    {
        layers.push(host_layer(area, &upper(&host.shaped()), inks, ink));
    }
    layers.push(caption(placement, metrics, inks, ink, area));
    if let Some(ordinal) = placement
        .display
        .line
        .iter()
        .find(|part| part.role == Role::Ordinal)
    {
        layers.push(ordinal_layer(area, &ordinal.shaped(), inks, ink));
    }
    div().children(layers).into_any_element()
}

/// The plate itself: its clipped `.folio.t17` outline filled with the stock and
/// stroked once in its edge.
fn plate_layer(area: Rect, inks: Inks) -> AnyElement {
    div()
        .debug_selector(|| "identity-broadside-plate".into())
        .absolute()
        .left(px(area.left))
        .top(px(area.top))
        .w(px(area.width()))
        .h(px(area.height()))
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| paint_plate(bounds, window, inks),
            )
            .absolute()
            .size_full(),
        )
        .into_any_element()
}

/// The expanded plate's art: the disc, the ink slab, the dye band, the title
/// box, the shards and the wedge, in the Atlas's painting order.
fn art_layer(area: Rect, scene: Scene, inks: Inks) -> AnyElement {
    div()
        .debug_selector(|| "identity-broadside".into())
        .absolute()
        .left(px(area.left))
        .top(px(area.top))
        .w(px(area.width()))
        .h(px(area.height()))
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| paint_art(bounds, window, &scene, inks),
            )
            .absolute()
            .size_full(),
        )
        .into_any_element()
}

/// The oversized host along its tilted baseline, under the `identity-host`
/// selector: a canvas over the plate, whose geometry is pinned headless.
fn host_layer(area: Rect, text: &str, inks: Inks, ink: &Ink<'_>) -> AnyElement {
    let content = text.to_owned();
    let natural = host_size(ink.text_size);
    let mut font = crate::config::font_for(ink.project);
    font.weight = FontWeight::SEMIBOLD;
    div()
        .debug_selector(|| "identity-host".into())
        .absolute()
        .left(px(area.left))
        .top(px(area.top))
        .w(px(area.width()))
        .h(px(area.height()))
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| {
                    paint_host(bounds, window, &content, natural, inks.host, &font)
                },
            )
            .absolute()
            .size_full(),
        )
        .into_any_element()
}

/// The ordinal inside the disc, under the `identity-ordinal` selector: its
/// canvas is the disc's own box, so the number is painted in the circle and
/// never in the text column.
fn ordinal_layer(area: Rect, text: &str, inks: Inks, ink: &Ink<'_>) -> AnyElement {
    let content = text.to_owned();
    let natural = ordinal_size(ink.text_size);
    let font = crate::config::font_for(ink.mono);
    let box_ = super::disc_box(area);
    div()
        .debug_selector(|| "identity-ordinal".into())
        .absolute()
        .left(px(box_.left))
        .top(px(box_.top))
        .w(px(box_.width()))
        .h(px(box_.height()))
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| {
                    paint_ordinal(bounds, window, &content, natural, inks.ordinal, &font)
                },
            )
            .absolute()
            .size_full(),
        )
        .into_any_element()
}

/// The caption row: the fitted project uppercased, and the pane's code beside
/// it, right-anchored in the caption's room so an elided project and its code
/// never cross the plate's trailing edge (AX-02).
fn caption(
    placement: &Placement,
    metrics: Metrics,
    inks: Inks,
    ink: &Ink<'_>,
    area: Rect,
) -> AnyElement {
    let display = &placement.display;
    let room = (area.width() - TEXT_LEAD - TEXT_TRAIL).max(0.);
    let top = caption_top(area.height(), ink.text_size);
    let mut row = div()
        .absolute()
        .left(px(area.left + TEXT_LEAD))
        .top(px(area.top + top))
        .w(px(room))
        .h(px(ink.text_size))
        .flex()
        .flex_row()
        .items_center()
        .justify_end()
        .gap(px(metrics.gap));
    if let Some(project) = &display.project {
        row = row.child(caption_part(
            "identity-project",
            &upper(project),
            inks.caption,
            ink,
        ));
    }
    if let Some(code) = display.line.iter().find(|part| part.role == Role::Code) {
        row = row.child(caption_part(
            "identity-code",
            &code.shaped(),
            inks.code,
            ink,
        ));
    }
    row.into_any_element()
}

/// One part of the caption row: the monospaced face at the body size, on the
/// one-em line box the Atlas's 14 px baseline draws, in `colour`.
fn caption_part(selector: &'static str, content: &str, colour: u32, ink: &Ink<'_>) -> AnyElement {
    div()
        .debug_selector(move || selector.into())
        .flex_none()
        .text_size(px(ink.text_size))
        .line_height(px(ink.text_size))
        .text_font(ink.mono)
        .font_weight(crate::config::font_for(ink.mono).weight)
        .text_color(rgb(colour))
        .whitespace_nowrap()
        .child(crate::sidebar::label_text(content))
        .into_any_element()
}

/// The folded tab: the 26 px shard box at the tab's leading inset, holding the
/// mini canvas's shards when the workspace holds a slot, and the words in the
/// column the box leaves.
fn tab(
    placement: &Placement,
    metrics: Metrics,
    reading: Reading,
    ink: &Ink<'_>,
    plate: Rect,
) -> AnyElement {
    let rect = placement.rect;
    // The mask is the art box in the window's coordinates; the badge's 1 px
    // border shifts every child inward by that pixel, so the element subtracts
    // it to sit exactly on the box the measure step returned.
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
    let hue = super::hue(ink.tint, ink.theme);
    let shard = dye(reading, ink.color_mode, hue);
    let box_ = match scene(placement, ink) {
        Some(scene) => box_.child(
            div()
                .debug_selector(|| "identity-broadside-tab".into())
                .absolute()
                .size_full()
                .child(
                    canvas(
                        |_, _, _| (),
                        move |bounds, _, window, _| {
                            paint_tab(bounds, window, &scene, shard, metrics)
                        },
                    )
                    .absolute()
                    .size_full(),
                ),
        ),
        None => box_,
    };
    let line = div().flex().items_center().gap(px(metrics.gap)).children(
        placement
            .display
            .line
            .iter()
            .map(|part| super::super::paint::part_of(part.role, &part.shaped(), reading, ink)),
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

/// Fills `points` — already in the window's pixels — with `colour`.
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

/// Paints the plate: its clipped `.folio.t17` outline filled with the stock and
/// stroked once in its edge, inset half a pixel so the 1 px edge lies inside the
/// plate.
fn paint_plate(bounds: Bounds<Pixels>, window: &mut Window, inks: Inks) {
    let (ox, oy) = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
    let (width, height) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
    let outline: Vec<(f32, f32)> = plate_outline(width, height)
        .into_iter()
        .map(|(x, y)| (ox + x, oy + y))
        .collect();
    fill_points(window, &outline, inks.paper);
    let inset = BORDER / 2.;
    let edge = plate_outline(width - 2. * inset, height - 2. * inset)
        .into_iter()
        .map(|(x, y)| (ox + inset + x, oy + inset + y))
        .collect::<Vec<_>>();
    stroke_points(window, &edge, inks.edge, BORDER);
}

/// The sheet points mapped through `frame` and clipped to `outline`: the plate's
/// clip-path clips every shape the art paints, as the CSS does.
fn clipped(
    frame: &Frame,
    outline: &[(f32, f32)],
    points: &[(f32, f32)],
    colour: u32,
    window: &mut Window,
) {
    let placed: Vec<(f32, f32)> = points.iter().map(|&(x, y)| frame.point(x, y)).collect();
    let kept = clip_convex(&placed, outline);
    fill_points(window, &kept, colour);
}

/// Paints the expanded plate's art in the Atlas's painting order: the disc, the
/// ink slab, the dye band, the title box, the shards and the paper wedge, every
/// shape clipped to the plate's `.folio.t17` outline.
fn paint_art(bounds: Bounds<Pixels>, window: &mut Window, scene: &Scene, inks: Inks) {
    let (ox, oy) = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
    let (width, height) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
    let frame = Frame::expanded(Rect::new(ox, oy, width, height));
    let outline: Vec<(f32, f32)> = plate_outline(width, height)
        .into_iter()
        .map(|(x, y)| (ox + x, oy + y))
        .collect();
    clipped(&frame, &outline, &disc(), inks.dye, window);
    clipped(&frame, &outline, &SLAB, inks.slab, window);
    clipped(&frame, &outline, &BAND, inks.dye, window);
    clipped(&frame, &outline, &title_box(), inks.slab, window);
    for quad in shards(scene.form, scene.cut) {
        clipped(&frame, &outline, &quad, inks.slab, window);
    }
    clipped(&frame, &outline, &wedge(scene.phase), inks.paper, window);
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

/// Paints the host along its `-0.172` radian baseline at the Atlas's
/// [`host_size`], fitted to the Atlas's 219-unit maximum width ([`host_fit`]).
/// GPUI 0.3 cannot rotate shaped glyphs, so each glyph stands at its advance's
/// point on the tilted baseline, as Gridline stands its numeral on the sheared
/// panel; emoji runs paint through the window's emoji path so no shaped glyph of
/// the heading is dropped.
fn paint_host(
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
    let width = line.width().as_f32();
    let scale = host_fit(width);
    let fitted = natural * scale;
    if fitted <= 0. {
        return;
    }
    let (ox, oy) = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
    let (width, height) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
    let frame = Frame::expanded(Rect::new(ox, oy, width, height));
    let ink: gpui::Hsla = rgb(colour).into();
    for run in &line.runs {
        for glyph in &run.glyphs {
            let (cx, cy) = host_point(glyph.position.x.as_f32() * scale);
            let (x, y) = frame.point(cx, cy);
            let origin = point(px(x), px(y));
            if glyph.is_emoji {
                let _ = window.paint_emoji(origin, run.font_id, glyph.id, px(fitted));
            } else {
                let _ = window.paint_glyph(origin, run.font_id, glyph.id, px(fitted), ink);
            }
        }
    }
}

/// Paints the ordinal centred in the disc's box at the Atlas's [`ordinal_size`],
/// scaled by [`ordinal_scale`] so the reversed number never leaves the circle or
/// the Atlas's 70-unit maximum width (AX-02).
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
    let ink: gpui::Hsla = rgb(colour).into();
    let line = shape(&*window, font, text, natural);
    let (box_width, box_height) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
    let run_width = line.width().as_f32();
    let line_height = line.ascent.as_f32() + line.descent.as_f32();
    let scale = ordinal_scale(run_width, line_height, box_width, box_height);
    let fitted = natural * scale;
    let start = f32::from(bounds.origin.x) + (box_width - run_width * scale) / 2.;
    let baseline = f32::from(bounds.origin.y)
        + (box_height - line_height * scale) / 2.
        + line.ascent.as_f32() * scale;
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

/// Paints the folded tab's shards: `shard(14, 14, 10, A)` on the Atlas's 28 × 28
/// mini canvas, clipped to that canvas and scaled into the tab's 26 px art box.
fn paint_tab(
    bounds: Bounds<Pixels>,
    window: &mut Window,
    scene: &Scene,
    colour: u32,
    metrics: Metrics,
) {
    let (ox, oy) = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
    let frame = Frame::tab(metrics).at(ox, oy);
    let mini = [(0., 0.), (TAB_BOX, 0.), (TAB_BOX, TAB_BOX), (0., TAB_BOX)];
    for quad in tab_shards(scene.form, scene.cut) {
        let kept = clip_convex(&quad, &mini);
        let placed: Vec<(f32, f32)> = kept.iter().map(|&(x, y)| frame.point(x, y)).collect();
        fill_points(window, &placed, colour);
    }
}
