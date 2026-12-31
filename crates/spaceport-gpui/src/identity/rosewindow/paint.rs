// ABOUTME: Rose Window's painter: the stained-glass disc, its facets and lead lines, the spoke star, the boss and the folded silhouette.
// ABOUTME: Holds GPUI types and decides no colour, size, form or motion: its caller brings all four.

//! Treatment 14's painted plate (PRD §39), inside [`super`]'s constants: the
//! expanded stained-glass rosette about (57, 54) — the deep disc and its
//! highlight rim, `F`'s sectors split into two halves of main and outer facets
//! separated by opaque lead lines in the plate's ground, the highlight spoke
//! star edged in the dark ink, the boss `C` chooses with its hollow opening or
//! its outer ring — and the folded tab's 26 px rosette with the petal
//! silhouette above the glass and the hub redrawn above it.
//!
//! Every colour comes from [`palette`](super::super::palette) through the
//! [`Reading`](super::super::palette::Reading), every polygon from [`super`]'s
//! constants and functions, and every size from the supermodule's geometry:
//! this module chooses none of them. The companion facets' brightness is the
//! only thing that reads a clock, through [`super::turn`], which freezes at
//! phase zero where the plate may not animate and in the folded tab.

use gpui::{
    AnyElement, Bounds, FontWeight, PathBuilder, Pixels, Window, canvas, div, point, prelude::*,
    px, rgb,
};
use spaceport_widgets::fonts::StyledFont;

use super::super::display::{Density, Metrics, Style};
use super::super::measure::{Placement, Rect};
use super::super::paint::Ink;
use super::super::palette::Reading;
use super::{
    BAND_RADIUS, BAND_STROKE, BORDER, DISC_RADIUS, DISC_STROKE, FACET_STROKE, Frame, HOLLOW_RADIUS,
    OUTER_STROKE, SILHOUETTE_STROKE, SPOKES_STROKE, TEXT_LEAD, TEXT_TRAIL, TabHub, boss_radius,
    circle, companion, deep, has_opening, has_ring, hot, lead, light, main_facet, outer_facet,
    petal_silhouette, sector_angle, sectors, silhouette_filled, spoke_star, tab_hub,
    tab_spoke_star, turn,
};

/// Everything one plate's canvas paints, as plain data.
#[derive(Clone, Copy, Debug)]
struct Scene {
    /// `C`: the boss, its opening or its ring, and the folded silhouette's
    /// polarity and hub.
    cut: u8,
    /// The colour mode: determines whether the hot facet takes the reading's
    /// second ink or the Atlas's dye-and-companion mix.
    color_mode: spaceport_settings::ColorMode,
    /// The plate's density: the expanded rosette or the folded tab's 26 px one.
    density: Density,
    /// `F`: the sector count and the rosette's turn.
    form: u8,
    /// The companion facets' brightness phase, at zero where the plate may not
    /// animate and never read in the folded tab.
    turn: f64,
}

/// The scene one plate draws from `ink`, or `None` where the workspace holds
/// every slot and there is no rosette to draw (H-06).
fn scene(placement: &Placement, ink: &Ink<'_>) -> Option<Scene> {
    let display = &placement.display;
    let inputs = display.commit.art.inputs?;
    let density = display.density;
    Some(Scene {
        cut: inputs.cut,
        color_mode: ink.color_mode,
        density,
        form: inputs.form,
        turn: match density {
            Density::Expanded => turn(ink.animates),
            Density::Tab => 0.,
        },
    })
}

/// The Rose Window body inside `paint::badge`'s plate: the rosette's canvas
/// (or the tab's 26 px rosette box) and the words the lead leaves.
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

/// The rosette's canvas inside the mask box, under the density's own selector:
/// `identity-rosewindow` on the expanded plate and `identity-rosewindow-tab` on
/// the folded tab, so a proof reads one canvas and never the other.
fn art(scene: Scene, metrics: Metrics, reading: Reading) -> AnyElement {
    let selector = match scene.density {
        Density::Expanded => "identity-rosewindow",
        Density::Tab => "identity-rosewindow-tab",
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
/// does — or the folded tab's line, in the column the rosette box leaves.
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
/// [`Style::RoseWindow`]'s scale, at the semibold weight the measure step
/// shapes it in, on the single line the Atlas `.t13 .project` sets `/1` so a
/// grown plate keeps its words inside (AX-02).
fn project_line(project: &str, reading: Reading, ink: &Ink<'_>) -> AnyElement {
    let size = Style::RoseWindow.project_size(ink.text_size);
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

/// Paints the plate: the expanded rosette or the folded tab's (PRD §39).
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
            paint_rosette(
                window,
                Frame::expanded(plate),
                scene,
                reading,
                scene.density,
            );
        }
        Density::Tab => paint_tab(window, Frame::tab(metrics).at(ox, oy), scene, reading),
    }
}

/// The stained-glass rosette both sizes share (Atlas `device()` block, `k ===
/// 13`): the deep disc with its highlight rim, `F`'s sectors of main and outer
/// facets separated by opaque lead lines in the ground, the highlight spoke
/// star and `C`'s boss. The folded tab draws the same glass through the
/// Atlas's 0.24 scale and −5 shift, with the wider 28-unit spoke star.
fn paint_rosette(
    window: &mut Window,
    frame: Frame,
    scene: &Scene,
    reading: Reading,
    density: Density,
) {
    let dark = deep(reading);
    let bright = light(reading);
    // The opaque lead lines: the plate's own ground, the Atlas `bg` strokes.
    let lines = lead(reading);
    // The disc: the deep glass about (57, 54), rimmed in the highlight.
    let disc = circle(DISC_RADIUS);
    fill_sheet(window, &frame, &disc, dark);
    stroke_sheet(window, &frame, &disc, bright, DISC_STROKE * frame.ux);
    // The sectors: F's count, each split into its two halves at z ± π/n, each
    // half a main facet and an outer facet separated by the lead lines.
    let form = scene.form;
    let hot = hot(reading, scene.color_mode);
    for index in 0..sectors(form) {
        let angle = sector_angle(form, index);
        for half in 0..2 {
            let fill = if half == 1 {
                companion(reading, scene.turn, angle)
            } else {
                hot
            };
            let main = main_facet(form, index, half);
            fill_sheet(window, &frame, &main, fill);
            stroke_sheet(window, &frame, &main, lines, FACET_STROKE * frame.ux);
            let outer = outer_facet(form, index, half);
            let layer = if half == 1 { bright } else { reading.mark };
            fill_sheet(window, &frame, &outer, layer);
            stroke_sheet(window, &frame, &outer, lines, OUTER_STROKE * frame.ux);
        }
    }
    // The spoke star: the highlight fill edged in the dark ink.
    let star = match density {
        Density::Expanded => spoke_star(form),
        Density::Tab => tab_spoke_star(form),
    };
    fill_sheet(window, &frame, &star, bright);
    stroke_sheet(window, &frame, &star, dark, SPOKES_STROKE * frame.ux);
    // The boss: C's radius from [4, 14, 17, 6] in the dark ink, C = 2's 9-unit
    // highlight opening and C = 3's 41-unit highlight ring.
    let boss = circle(boss_radius(scene.cut));
    fill_sheet(window, &frame, &boss, dark);
    if has_opening(scene.cut) {
        let opening = circle(HOLLOW_RADIUS);
        fill_sheet(window, &frame, &opening, bright);
    }
    if has_ring(scene.cut) {
        let ring = circle(BAND_RADIUS);
        stroke_sheet(window, &frame, &ring, bright, BAND_STROKE * frame.ux);
    }
}

/// The folded tab's rosette: the shared glass, then the petal silhouette whose
/// polarity follows `C`'s parity, then the hub redrawn above the petals with
/// `C = 2`'s hollow centre reversed (Atlas mini `device()` block, `k === 13`).
fn paint_tab(window: &mut Window, frame: Frame, scene: &Scene, reading: Reading) {
    paint_rosette(window, frame, scene, reading, Density::Tab);
    let dark = deep(reading);
    let bright = light(reading);
    // The petal silhouette: odd C fills the highlight and strokes the dark ink,
    // even C the reverse.
    let silhouette = petal_silhouette(scene.form);
    let (fill, stroke) = if silhouette_filled(scene.cut) {
        (bright, dark)
    } else {
        (dark, bright)
    };
    fill_sheet(window, &frame, &silhouette, fill);
    stroke_sheet(
        window,
        &frame,
        &silhouette,
        stroke,
        SILHOUETTE_STROKE * frame.ux,
    );
    // The hub redrawn above the petals.
    match tab_hub(scene.cut) {
        TabHub::None => {}
        TabHub::Small { radius, stroke } => {
            let boss = circle(radius);
            fill_sheet(window, &frame, &boss, dark);
            stroke_sheet(window, &frame, &boss, bright, stroke * frame.ux);
        }
        TabHub::Broad {
            radius,
            stroke,
            opening,
        } => {
            let boss = circle(radius);
            fill_sheet(window, &frame, &boss, bright);
            stroke_sheet(window, &frame, &boss, dark, stroke * frame.ux);
            let hole = circle(opening);
            fill_sheet(window, &frame, &hole, dark);
        }
        TabHub::Band { radius, stroke } => {
            let ring = circle(radius);
            stroke_sheet(window, &frame, &ring, bright, stroke * frame.ux);
        }
    }
}
