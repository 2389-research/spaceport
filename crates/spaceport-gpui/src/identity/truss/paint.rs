// ABOUTME: Truss's painter: four isometric plates with their back rims, vertical hatching and top surfaces, and the folded diamonds.
// ABOUTME: Holds GPUI types and decides no colour, size, form or motion: its caller brings all four.

//! Treatment 13's painted plate (PRD §38), inside [`super`]'s constants: the
//! expanded assembly of four isometric plates drawn bottom to top around x =
//! 68 — each back rim, its seventeen vertical hatch straps, its top surface and
//! its five reverse hatch lines, with `C`'s plate filled in the accent — and
//! the folded tab's four stacked diamonds with the selected one filled and
//! barred.
//!
//! Every colour comes from [`palette`](super::super::palette) through the
//! [`Reading`](super::super::palette::Reading), every polygon from [`super`]'s
//! constants and functions, and every size from the supermodule's geometry:
//! this module chooses none of them. The expanded plate's pitch is the only
//! thing that reads a clock, through [`super::pitch`], which freezes at phase
//! zero where the plate may not animate.

use gpui::{
    AnyElement, Bounds, FontWeight, PathBuilder, Pixels, Window, canvas, div, fill, point,
    prelude::*, px, rgb, rgba, size,
};
use spaceport_widgets::fonts::StyledFont;

use super::super::display::{Density, Metrics, Style};
use super::super::measure::{Placement, Rect};
use super::super::paint::Ink;
use super::super::palette::{Field, Reading};
use super::{
    BORDER, Frame, PITCH_BASE, PLATES, RIM_STROKE, TAB_OUTLINE, TEXT_LEAD, TEXT_TRAIL,
    TOP_HATCH_STROKE, TOP_STROKE, back_rim, contrast, hatch_ink, ink, pitch, selected, tab_bar,
    tab_diamond, tab_fill, top_fill, top_hatch, top_surface, wall_hatch,
};

/// Everything one plate's canvas paints, as plain data.
#[derive(Clone, Copy, Debug)]
struct Scene {
    /// `C`: the filled plate or folded layer, bottom zero to top three.
    cut: u8,
    /// The plate's density: the expanded isometric stack or the folded tab's
    /// stacked diamonds.
    density: Density,
    /// Which field the plate stands on: the theme's polarity (Atlas `newInk`
    /// `k = 12`).
    field: Field,
    /// `F`: the four plate radii.
    form: u8,
    /// The expanded stack's pitch, at phase zero where the plate may not
    /// animate and never read in the folded tab.
    pitch: f32,
}

/// The scene one plate draws from `ink`, or `None` where the workspace holds
/// every slot and there is no assembly to draw (H-06).
fn scene(placement: &Placement, ink: &Ink<'_>) -> Option<Scene> {
    let display = &placement.display;
    let inputs = display.commit.art.inputs?;
    let density = display.density;
    Some(Scene {
        cut: inputs.cut,
        density,
        // Truss follows the interface's polarity: the deep ground in a dark
        // theme and the `#f9fbfc` stock in a light one (Atlas `newInk` `k = 12`,
        // where `dark` is `theme === 1`).
        field: Field::of(crate::caption::dark(ink.theme)),
        form: inputs.form,
        pitch: match density {
            Density::Expanded => pitch(ink.animates),
            Density::Tab => PITCH_BASE,
        },
    })
}

/// The Truss body inside `paint::badge`'s plate: the assembly's canvas (or the
/// tab's 26 px diamond box) and the words the lead leaves.
pub(crate) fn body(
    placement: &Placement,
    metrics: Metrics,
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
    let box_ = match scene(placement, ink) {
        Some(scene) => box_.child(art(scene, metrics, reading)),
        None => box_,
    };
    div()
        .child(box_)
        .child(words(placement, metrics, reading, ink, plate))
        .into_any_element()
}

/// The assembly's canvas inside the mask box, under the density's own
/// selector: `identity-truss` on the expanded plate and `identity-truss-tab`
/// on the folded tab, so a proof reads one canvas and never the other.
fn art(scene: Scene, metrics: Metrics, reading: Reading) -> AnyElement {
    let selector = match scene.density {
        Density::Expanded => "identity-truss",
        Density::Tab => "identity-truss-tab",
    };
    div()
        .debug_selector(move || selector.into())
        .absolute()
        .size_full()
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| paint(bounds, window, &scene, metrics, reading),
            )
            .absolute()
            .size_full(),
        )
        .into_any_element()
}

/// The expanded plate's words — the project above the host line, vertically
/// centered in the plate as the Atlas `.more:not(.mini) .main { top: 50% }`
/// does — or the folded tab's line, in the column the diamond box leaves.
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
    let (lead, trail) = match display.density {
        Density::Expanded => (TEXT_LEAD, TEXT_TRAIL),
        Density::Tab => (
            metrics.inset + metrics.mark + metrics.mark_gap,
            metrics.inset,
        ),
    };
    div()
        .absolute()
        .left(px(rect.left - plate.left))
        .top(px(rect.top - plate.top))
        .w(px(rect.width()))
        .h(px(rect.height()))
        .flex()
        .items_center()
        .pl(px(lead))
        .pr(px(trail))
        .child(column)
        .into_any_element()
}

/// The expanded plate's project line: the configured project face at
/// [`Style::Truss`]'s scale, at the semibold weight the measure step shapes
/// it in, on the single line the Atlas `.t12 .project` inherits from `.project
/// { font: 700 30px/1 Space }` so a grown plate keeps its words inside (AX-02).
fn project_line(project: &str, reading: Reading, ink: &Ink<'_>) -> AnyElement {
    let size = Style::Truss.project_size(ink.text_size);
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

/// Strokes `points` — already in the window's pixels — in `colour` at `width`,
/// closed back to the start.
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

/// Strokes an open line — already in the window's pixels — in `colour` at
/// `width`: the Atlas's `path(points, null, ink, .6)` does not close the hatch
/// lines over a plate's top face.
fn stroke_line(window: &mut Window, points: &[(f32, f32)], colour: u32, width: f32) {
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
    if let Ok(path) = builder.build() {
        window.paint_path(path, rgb(colour));
    }
}

/// Fills a sheet-space polygon through `frame`.
fn fill_sheet(window: &mut Window, frame: &Frame, points: &[(f32, f32)], colour: u32) {
    let placed: Vec<(f32, f32)> = points.iter().map(|&(x, y)| frame.point(x, y)).collect();
    fill_path(window, &placed, colour);
}

/// Strokes a sheet-space polygon through `frame` at `width`, closed.
fn stroke_sheet(
    window: &mut Window,
    frame: &Frame,
    points: &[(f32, f32)],
    colour: u32,
    width: f32,
) {
    let placed: Vec<(f32, f32)> = points.iter().map(|&(x, y)| frame.point(x, y)).collect();
    stroke_path(window, &placed, colour, width);
}

/// Strokes a sheet-space open line through `frame` at `width`.
fn stroke_line_sheet(
    window: &mut Window,
    frame: &Frame,
    points: &[(f32, f32)],
    colour: u32,
    width: f32,
) {
    let placed: Vec<(f32, f32)> = points.iter().map(|&(x, y)| frame.point(x, y)).collect();
    stroke_line(window, &placed, colour, width);
}

/// Paints the plate: the expanded assembly or the folded tab's stacked
/// diamonds (PRD §38).
fn paint(
    bounds: Bounds<Pixels>,
    window: &mut Window,
    scene: &Scene,
    metrics: Metrics,
    reading: Reading,
) {
    let (ox, oy) = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
    let (width, height) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
    match scene.density {
        Density::Expanded => {
            let plate = Rect::new(
                ox - BORDER,
                oy - BORDER,
                width + 2. * BORDER,
                height + 2. * BORDER,
            );
            paint_expanded(window, Frame::expanded(plate), scene, reading);
        }
        Density::Tab => paint_tab(window, Frame::tab(metrics).at(ox, oy), scene, reading),
    }
}

/// The expanded assembly, bottom plate first around x = 68: each plate's back
/// rim, seventeen vertical hatch straps, top surface and five reverse hatch
/// lines (Atlas `device()` block, `k === 12`).
fn paint_expanded(window: &mut Window, frame: Frame, scene: &Scene, reading: Reading) {
    let accent = ink(reading, scene.field);
    for index in 0..PLATES {
        // The back rim: the plate's bottom face in the ground, stroked in the
        // accent.
        let rim = back_rim(index, scene.form, scene.pitch);
        fill_sheet(window, &frame, &rim, reading.ground);
        stroke_sheet(window, &frame, &rim, accent, RIM_STROKE * frame.ux);
        // The vertical hatching across the front wall, seventeen straps in the
        // accent.
        for (x, y, width, height) in wall_hatch(index, scene.form, scene.pitch) {
            let (left, top) = frame.point(x, y);
            quad(
                window,
                left,
                top,
                width * frame.ux,
                height * frame.uy,
                with_alpha(accent, 0xff),
            );
        }
        // The top surface: the accent over the selected dye plate and the
        // ground over an unselected one, stroked in the accent.
        let filled = selected(scene.cut, index);
        let top = top_surface(index, scene.form, scene.pitch);
        fill_sheet(window, &frame, &top, top_fill(reading, scene.field, filled));
        stroke_sheet(window, &frame, &top, accent, TOP_STROKE * frame.ux);
        // The reverse hatch over the top face: the ground over a selected dye
        // plate and the accent over an unselected one.
        let hatch = hatch_ink(reading, scene.field, filled);
        for line in top_hatch(index, scene.form, scene.pitch) {
            stroke_line_sheet(window, &frame, &line, hatch, TOP_HATCH_STROKE * frame.ux);
        }
    }
}

/// The folded tab's four stacked diamonds, bottom to top: the selected layer
/// filled with the contrasting ink and barred, every layer outlined in it
/// (Atlas mini `device()` block, `k === 12`).
fn paint_tab(window: &mut Window, frame: Frame, scene: &Scene, reading: Reading) {
    let accent = contrast(reading, scene.field);
    for index in 0..PLATES {
        let filled = selected(scene.cut, index);
        let diamond = tab_diamond(index, scene.form);
        fill_sheet(
            window,
            &frame,
            &diamond,
            tab_fill(reading, scene.field, filled),
        );
        stroke_sheet(window, &frame, &diamond, accent, TAB_OUTLINE * frame.ux);
        if filled {
            let (x, y, width, height) = tab_bar(index, scene.form);
            let (left, top) = frame.point(x, y);
            quad(
                window,
                left,
                top,
                width * frame.ux,
                height * frame.uy,
                with_alpha(accent, 0xff),
            );
        }
    }
}
