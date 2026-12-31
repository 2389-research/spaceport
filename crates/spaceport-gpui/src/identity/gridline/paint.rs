// ABOUTME: Gridline's painter: the cut leading edge, slanted number panel, livery, racing stripe and folded grid.
// ABOUTME: Holds GPUI types and decides no colour, size, form or motion: its caller brings all four.

//! Treatment 12's painted plate (PRD §37), inside [`super`]'s constants: the
//! expanded plate's own outline with its leading edge cut 7% of the width, the
//! slanted dark number panel, the livery strokes, the vertical bars, the
//! sheared ordinal's upright numeral fitted inside the panel, the `1 + C`
//! racing-stripe tracks along the lower edge and the five ticks; and the folded
//! tab's racing panel with its `bars × (1 + C)` open grid, both sheared by
//! `-0.19`.
//!
//! Every colour comes from [`palette`](super::super::palette) through the
//! [`Reading`](super::super::palette::Reading), every polygon from [`super`]'s
//! constants and functions, and every size from the supermodule's geometry:
//! this module chooses none of them. The livery is fixed, so this module reads
//! no clock and asks for no frame of its own.

use gpui::{
    AnyElement, Bounds, Font, FontWeight, PathBuilder, Pixels, ShapedLine, SharedString, TextRun,
    Window, canvas, div, fill, point, prelude::*, px, rgb, rgba, size,
};
use spaceport_widgets::fonts::StyledFont;

use super::super::display::{Density, Metrics, Style};
use super::super::measure::{Placement, Rect};
use super::super::paint::Ink;
use super::super::palette::Reading;
use super::{
    BORDER, Frame, MIN_NUMERAL_SIZE, TEXT_LEAD, TEXT_TRAIL, TICKS, bar_rects, deep, light, livery,
    livery_ink, livery_stroke, number_panel, numeral, numeral_fit, numeral_size, ordinal_anchor,
    plate_outline, stripe_tracks, tab_grid, tab_panel, tick, tick_rect, title_height,
};

/// Everything one plate's canvas paints, as plain data.
#[derive(Clone, Copy, Debug)]
struct Scene {
    /// `C`: the racing stripe's track count is `1 + C` and the folded grid has
    /// `1 + C` rows.
    cut: u8,
    /// `F`: the bar count, the livery bits and the lit tick.
    form: u8,
    /// The tab number the expanded number panel prints as a two-digit numeral;
    /// `None` in the folded tab, whose number is printed in the label, and
    /// where the label has no tab.
    tab: Option<usize>,
}

/// The scene one plate draws from `placement`, or `None` where the workspace
/// holds every slot and there is no panel, livery or grid to draw (H-06).
fn scene(placement: &Placement) -> Option<Scene> {
    let display = &placement.display;
    let inputs = display.commit.art.inputs?;
    Some(Scene {
        cut: inputs.cut,
        form: inputs.form,
        tab: match display.density {
            Density::Expanded => display.commit.label.tab,
            Density::Tab => None,
        },
    })
}

/// The Gridline body inside `paint::badge`'s plate: the plate's own outline,
/// the number panel and its art (or the folded tab's grid box) and the words
/// the lead leaves.
pub(crate) fn body(
    placement: &Placement,
    metrics: Metrics,
    reading: Reading,
    ink: &Ink<'_>,
    plate: Rect,
) -> AnyElement {
    let scene = scene(placement);
    match placement.display.density {
        Density::Expanded => expanded(placement, metrics, scene, reading, ink, plate),
        Density::Tab => tab(placement, metrics, scene, reading, ink, plate),
    }
}

/// The expanded plate's area in the plate's own pixels.
fn plate_area(placement: &Placement, plate: Rect) -> Rect {
    let rect = placement.rect;
    Rect::new(
        rect.left - plate.left,
        rect.top - plate.top,
        rect.width(),
        rect.height(),
    )
}

/// The expanded plate: its own cut-corner outline, the number panel, livery,
/// bars, numeral, racing stripe and ticks, and the words above the stripe.
fn expanded(
    placement: &Placement,
    metrics: Metrics,
    scene: Option<Scene>,
    reading: Reading,
    ink: &Ink<'_>,
    plate: Rect,
) -> AnyElement {
    let area = plate_area(placement, plate);
    let mut layers: Vec<AnyElement> = Vec::with_capacity(3);
    layers.push(plate_layer(area, reading));
    if let Some(scene) = scene {
        let font = crate::config::font_for(ink.mono);
        layers.push(art_layer(area, scene, reading, font));
    }
    layers.push(words(placement, metrics, reading, ink, plate));
    div().children(layers).into_any_element()
}

/// The plate itself: its cut leading edge filled with the stock and stroked
/// once in its edge (PRD §37: "Cut a slanted number panel into the leading
/// edge").
fn plate_layer(area: Rect, reading: Reading) -> AnyElement {
    div()
        .debug_selector(|| "identity-gridline-plate".into())
        .absolute()
        .left(px(area.left))
        .top(px(area.top))
        .w(px(area.width()))
        .h(px(area.height()))
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| paint_plate(bounds, window, reading),
            )
            .absolute()
            .size_full(),
        )
        .into_any_element()
}

/// The expanded plate's art: the slanted number panel, the livery, the bars,
/// the numeral inside the panel, the racing stripe's tracks and the five
/// ticks (Atlas `device()` block, `k === 11`).
fn art_layer(area: Rect, scene: Scene, reading: Reading, font: Font) -> AnyElement {
    div()
        .debug_selector(|| "identity-gridline".into())
        .absolute()
        .left(px(area.left))
        .top(px(area.top))
        .w(px(area.width()))
        .h(px(area.height()))
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| paint_art(bounds, window, &scene, reading, &font),
            )
            .absolute()
            .size_full(),
        )
        .into_any_element()
}

/// The folded tab: the 26 px grid box at the tab's leading inset, holding the
/// racing panel and its open grid when the workspace holds a slot, and the
/// words in the column the box leaves.
fn tab(
    placement: &Placement,
    metrics: Metrics,
    scene: Option<Scene>,
    reading: Reading,
    ink: &Ink<'_>,
    plate: Rect,
) -> AnyElement {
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
    let box_ = match scene {
        Some(scene) => box_.child(
            div()
                .debug_selector(|| "identity-gridline-grid".into())
                .absolute()
                .size_full()
                .child(
                    canvas(
                        |_, _, _| (),
                        move |bounds, _, window, _| {
                            paint_tab(bounds, window, &scene, reading, metrics)
                        },
                    )
                    .absolute()
                    .size_full(),
                ),
        ),
        None => box_,
    };
    div()
        .child(box_)
        .child(words(placement, metrics, reading, ink, plate))
        .into_any_element()
}

/// The expanded plate's words — the project above the host line, in the area
/// the racing stripe leaves — or the folded tab's line, in the column the grid
/// box leaves.
fn words(
    placement: &Placement,
    metrics: Metrics,
    reading: Reading,
    ink: &Ink<'_>,
    plate: Rect,
) -> AnyElement {
    let display = &placement.display;
    let rect = placement.rect;
    let line = div().flex().items_center().gap(px(metrics.gap)).children(
        display
            .line
            .iter()
            .map(|part| super::super::paint::part_of(part.role, &part.shaped(), reading, ink)),
    );
    let column = match &display.project {
        Some(project) => div()
            .flex()
            .flex_col()
            .gap(px(metrics.gap))
            .child(project_line(project, reading, ink))
            .child(line),
        None => div().flex().child(line),
    };
    let (lead, trail, height) = match display.density {
        Density::Expanded => (TEXT_LEAD, TEXT_TRAIL, title_height(rect.height())),
        Density::Tab => (
            metrics.inset + metrics.mark + metrics.mark_gap,
            metrics.inset,
            rect.height(),
        ),
    };
    div()
        .absolute()
        .left(px(rect.left - plate.left))
        .top(px(rect.top - plate.top))
        .w(px(rect.width()))
        .h(px(height))
        .flex()
        .items_center()
        .pl(px(lead))
        .pr(px(trail))
        .child(column)
        .into_any_element()
}

/// The expanded plate's project line: the configured project face at
/// [`Style::Gridline`]'s scale, at the semibold weight the measure step shapes
/// it in, on the single line the Atlas `.t11 .project { font: 700 10.65cqw/1
/// Ticket }` sets so the fitted column stays inside the area above the racing
/// stripe (PRD §37, AX-02).
fn project_line(project: &str, reading: Reading, ink: &Ink<'_>) -> AnyElement {
    let size = Style::Gridline.project_size(ink.text_size);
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

/// `colour` as the `rrggbbaa` value [`rgba`] paints at `alpha` out of 255.
fn with_alpha(colour: u32, alpha: u32) -> u32 {
    (colour << 8) | (alpha & 0xff)
}

/// One solid rectangle at `(x, y)` in the window's pixels, `width` by `height`,
/// in `colour` (`rrggbbaa`).
fn quad(window: &mut Window, x: f32, y: f32, width: f32, height: f32, colour: u32) {
    if width <= 0. || height <= 0. {
        return;
    }
    window.paint_quad(fill(
        Bounds::new(point(px(x), px(y)), size(px(width), px(height))),
        rgba(colour),
    ));
}

/// Fills `points` — already in the window's pixels — with `colour`.
fn fill_path(window: &mut Window, points: &[(f32, f32)], colour: u32) {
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

/// Strokes `points` — already in the window's pixels — in `colour` at `width`.
fn stroke_path(window: &mut Window, points: &[(f32, f32)], colour: u32, width: f32) {
    if points.len() < 2 {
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

/// Fills a sheet-space polygon through `frame`.
fn fill_sheet(window: &mut Window, frame: &Frame, points: &[(f32, f32)], colour: u32) {
    let placed: Vec<(f32, f32)> = points.iter().map(|&(x, y)| frame.point(x, y)).collect();
    fill_path(window, &placed, colour);
}

/// Paints the expanded plate: its cut-corner outline filled with the stock and
/// stroked once in its edge (Atlas `.t11` clip-path).
fn paint_plate(bounds: Bounds<Pixels>, window: &mut Window, reading: Reading) {
    let (ox, oy) = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
    let (width, height) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
    let outline: Vec<(f32, f32)> = plate_outline(width, height)
        .into_iter()
        .map(|(x, y)| (ox + x, oy + y))
        .collect();
    fill_path(window, &outline, reading.ground);
    stroke_path(window, &outline, reading.edge, BORDER);
}

/// The numeral shaped in the app's own text system at `size`.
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

/// Paints the expanded plate's art: the panel, livery, numeral, bars, racing
/// stripe and ticks, in the Atlas's drawing order.
fn paint_art(
    bounds: Bounds<Pixels>,
    window: &mut Window,
    scene: &Scene,
    reading: Reading,
    font: &Font,
) {
    let (ox, oy) = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
    let (width, height) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
    let area = Rect::new(ox, oy, width, height);
    let frame = Frame::expanded(area);
    let dark = deep(reading);
    let lit = light(reading);
    // The slanted number panel cut into the leading edge, in the dark ink.
    let panel: Vec<(f32, f32)> = number_panel(width, height)
        .into_iter()
        .map(|(x, y)| (ox + x, oy + y))
        .collect();
    fill_path(window, &panel, dark);
    // The livery strokes: the second stroke in the second ink and the rest in
    // the dye.
    for index in livery(scene.form) {
        let stroke = livery_stroke(index);
        fill_sheet(window, &frame, &stroke, livery_ink(index, reading));
    }
    // The sheared group's numeral and vertical bars, in the lit ink. The
    // numeral's upright box is fitted to the panel with the window's shaping;
    // GPUI 0.3 cannot skew shaped glyphs, so its baseline anchor carries the
    // shear (see the supermodule).
    if let Some(tab) = scene.tab {
        let text = numeral(tab);
        let natural = numeral_size(frame.uy);
        let line = shape(&*window, font, &text, natural);
        let scale = numeral_fit(
            line.width().as_f32(),
            line.ascent.as_f32(),
            line.descent.as_f32(),
            frame.ux,
            frame.uy,
        );
        let size = natural * scale;
        if size >= MIN_NUMERAL_SIZE {
            let (anchor_x, anchor_y) = ordinal_anchor();
            let (centre, baseline) = frame.point(anchor_x, anchor_y);
            let start = centre - line.width().as_f32() * scale / 2.;
            let colour = rgb(lit).into();
            for run in &line.runs {
                for glyph in &run.glyphs {
                    if glyph.is_emoji {
                        continue;
                    }
                    let x = start + glyph.position.x.as_f32() * scale;
                    let _ = window.paint_glyph(
                        point(px(x), px(baseline)),
                        run.font_id,
                        glyph.id,
                        px(size),
                        colour,
                    );
                }
            }
        }
    }
    for corners in bar_rects(scene.form) {
        fill_sheet(window, &frame, &corners, lit);
    }
    // The racing stripe along the lower edge, 1 + C tracks in the dye.
    for track in stripe_tracks(scene.cut) {
        fill_sheet(window, &frame, &track, reading.mark);
    }
    // The five position ticks, the F-th in the Atlas's white and the other four
    // in the dark ink.
    for index in 0..TICKS {
        let (x, y, tick_width, tick_height) = tick_rect(index);
        let (left, top) = frame.point(x, y);
        quad(
            window,
            left,
            top,
            tick_width * frame.ux,
            tick_height * frame.uy,
            with_alpha(tick(index, scene.form, reading), 0xff),
        );
    }
}

/// Paints the folded tab's racing panel and its open grid: bars × tracks in the
/// 26-unit mini canvas under the `-0.19` shear.
fn paint_tab(
    bounds: Bounds<Pixels>,
    window: &mut Window,
    scene: &Scene,
    reading: Reading,
    metrics: Metrics,
) {
    let (ox, oy) = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
    let frame = Frame::tab(metrics).at(ox, oy);
    let dark = deep(reading);
    let lit = light(reading);
    fill_sheet(window, &frame, &tab_panel(), dark);
    for cell in tab_grid(scene.form, scene.cut) {
        fill_sheet(window, &frame, &cell, lit);
    }
}
