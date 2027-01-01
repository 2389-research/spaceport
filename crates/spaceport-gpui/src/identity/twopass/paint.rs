// ABOUTME: Two Pass's painter: the dyed disc, the graduated halftone, the moving knockout stripes and the folded ink discs.
// ABOUTME: Holds GPUI types and decides no colour, size, form or motion: its caller brings all four.

//! Treatment 34's painted plate (PRD §59, Atlas `volumeArt` `ix = 18`), inside
//! [`super`]'s constants: the solid dyed disc at `(70, 53)`, the 517-dot
//! graduated halftone rotated by `0.27 + 0.34F`, the paper-coloured knockout
//! stripes whose 46-unit circle swings ±6 units at `0.84` rad/s, and the folded
//! tab's two offset discs and paper lines inside the mini canvas's rotation.
//!
//! Every colour comes from [`palette`](super::super::palette) through the
//! [`Reading`](super::super::palette::Reading) and [`super`]'s held volume-ink
//! helpers, every position and radius from [`super`]'s geometry, and every size
//! from the supermodule's constants: this module chooses none of them. Only the
//! knockout stripes read a clock, through [`super::phase`], which stands at
//! phase zero where the plate may not animate and on the folded tab.

use gpui::{
    AnyElement, Bounds, FontWeight, PathBuilder, Pixels, Window, canvas, div, point, prelude::*,
    px, rgb,
};
use spaceport_widgets::fonts::StyledFont;

use super::super::display::{Density, Metrics, Style};
use super::super::measure::{Placement, Rect};
use super::super::paint::{Ink, part_of};
use super::super::palette::Reading;
use super::{
    BORDER, DISC_CENTRE, DISC_RADIUS, MONO_INDENT, STRIPE_WIDTH, TAB_DISC_RADIUS, TAB_LINE_WIDTH,
    TEXT_LEAD, TEXT_TRAIL, circle_points, disc_ink, hue, phase, screen_dots, screen_ink,
    stripe_segments, tab_disc_centres, tab_lines,
};

/// Everything one plate's canvas paints, as plain data.
#[derive(Clone, Copy, Debug)]
struct Scene {
    /// `C`: the stripe pitch and the folded tab's line count and pitch.
    cut: u8,
    /// The plate's density: the expanded two-ink plate or the folded tab.
    density: Density,
    /// `F`: the screen angle, the stripe angle and the folded tab's rotation.
    form: u8,
    /// The knockout stripes' swing phase in radians: the expanded plate's
    /// clock, zero where it may not animate and never read in the folded tab.
    phase: f32,
}

/// The inks one plate paints with, decided once from the reading and the
/// colour mode.
#[derive(Clone, Copy, Debug)]
struct Strokes {
    /// The held accent `A`: the solid dyed disc and the folded tab's first disc.
    disc: u32,
    /// The paper `P`: the reading's ground, painted as the knockout stripes and
    /// the folded tab's lines.
    paper: u32,
    /// The held companion `B`: the graduated halftone and the folded tab's
    /// second disc.
    screen: u32,
}

impl Strokes {
    /// The inks for `reading` in `ink`'s colour mode and tint.
    fn of(reading: Reading, ink: &Ink<'_>) -> Self {
        let mode = ink.color_mode;
        let hue = hue(ink.tint, ink.theme);
        Self {
            disc: disc_ink(reading, mode, hue),
            paper: reading.ground,
            screen: screen_ink(reading, mode, hue),
        }
    }
}

/// The scene one plate draws from `ink`, or `None` where the workspace holds
/// every slot and there is no study to draw (H-06).
fn scene(placement: &Placement, ink: &Ink<'_>) -> Option<Scene> {
    let display = &placement.display;
    let inputs = display.commit.art.inputs?;
    let density = display.density;
    Some(Scene {
        cut: inputs.cut,
        density,
        form: inputs.form,
        phase: phase(ink.animates, density),
    })
}

/// The Two Pass body inside `paint::badge`'s plate: the two-ink canvas (or the
/// tab's 26 px art box) and the words the text column leaves.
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
        Some(scene) => box_.child(art(scene, metrics, reading, ink)),
        None => box_,
    };
    div()
        .child(box_)
        .child(words(placement, metrics, reading, ink, plate))
        .into_any_element()
}

/// The two-ink canvas inside the mask box, under the density's own selector:
/// `identity-twopass` on the expanded plate and `identity-twopass-tab` on the
/// folded tab, so a proof reads one canvas and never the other.
fn art(scene: Scene, metrics: Metrics, reading: Reading, ink: &Ink<'_>) -> AnyElement {
    let selector = match scene.density {
        Density::Expanded => "identity-twopass",
        Density::Tab => "identity-twopass-tab",
    };
    let strokes = Strokes::of(reading, ink);
    div()
        .debug_selector(move || selector.into())
        .absolute()
        .size_full()
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| paint(bounds, window, &scene, metrics, strokes),
            )
            .absolute()
            .size_full(),
        )
        .into_any_element()
}

/// The expanded plate's words — the project above the host line — or the
/// folded tab's line, in the column the art box leaves.
fn words(
    placement: &Placement,
    metrics: Metrics,
    reading: Reading,
    ink: &Ink<'_>,
    plate: Rect,
) -> AnyElement {
    let display = &placement.display;
    let rect = placement.rect;
    let mut line = div().flex().items_center().gap(px(metrics.gap)).children(
        display
            .line
            .iter()
            .map(|part| part_of(part.role, &part.shaped(), reading, ink)),
    );
    if display.density == Density::Expanded {
        // The Atlas sets the host line two units in from the project's origin
        // (`mono(detail, 153, 81, 16, F)` beside `type(name, 151, …)`).
        line = line.ml(px(MONO_INDENT));
    }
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
    // The badge's 1 px border shifts absolute children inward; the Atlas
    // measures the lead and the art box from the plate's outer edge, so the
    // column subtracts that pixel as the art canvas does.
    div()
        .absolute()
        .left(px(rect.left - plate.left - BORDER))
        .top(px(rect.top - plate.top - BORDER))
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
/// [`Style::TwoPass`]'s scale, at the semibold weight the measure step shapes
/// it in, on the single line the Atlas `type(name, 151, 53, 32, 'Space', F,
/// 190)` column states so a grown plate keeps its words inside (AX-02).
fn project_line(project: &str, reading: Reading, ink: &Ink<'_>) -> AnyElement {
    let size = Style::TwoPass.project_size(ink.text_size);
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

/// Fills `points` — already in the window's pixels — with `colour` opaque.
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

/// Strokes the open polyline `points` — already in the window's pixels — in
/// `colour` at `width`.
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
    if let Ok(path) = builder.build() {
        window.paint_path(path, rgb(colour));
    }
}

/// A sheet disc about `centre` in the sheet's canvas, filled opaque in
/// `colour`.
fn fill_disc(
    window: &mut Window,
    frame: &super::Frame,
    centre: (f32, f32),
    radius: f32,
    colour: u32,
) {
    let points: Vec<(f32, f32)> = circle_points(centre, radius)
        .into_iter()
        .map(|(x, y)| frame.point(x, y))
        .collect();
    fill_path(window, &points, colour);
}

/// One sheet line from `from` to `to`, stroked in `colour` at `width`.
fn stroke_segment(
    window: &mut Window,
    frame: &super::Frame,
    from: (f32, f32),
    to: (f32, f32),
    colour: u32,
    width: f32,
) {
    let points = [frame.point(from.0, from.1), frame.point(to.0, to.1)];
    stroke_path(window, &points, colour, width);
}

/// Paints the plate: the expanded two-ink plate or the folded tab's mini canvas
/// (PRD §59).
fn paint(
    bounds: Bounds<Pixels>,
    window: &mut Window,
    scene: &Scene,
    metrics: Metrics,
    strokes: Strokes,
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
            paint_expanded(window, super::Frame::expanded(plate), scene, strokes);
        }
        Density::Tab => paint_tab(
            window,
            super::Frame::tab(metrics).at(ox, oy),
            scene,
            strokes,
        ),
    }
}

/// Paints the expanded plate in the Atlas's order: the dyed disc, the
/// graduated halftone, then the moving knockout stripes (Atlas `volumeArt`,
/// `ix === 18`).
fn paint_expanded(window: &mut Window, frame: super::Frame, scene: &Scene, strokes: Strokes) {
    fill_disc(window, &frame, DISC_CENTRE, DISC_RADIUS, strokes.disc);
    for dot in screen_dots(scene.form) {
        fill_disc(window, &frame, dot.centre, dot.radius, strokes.screen);
    }
    let width = STRIPE_WIDTH * frame.u;
    for (from, to) in stripe_segments(scene.form, scene.cut, scene.phase) {
        stroke_segment(window, &frame, from, to, strokes.paper, width);
    }
}

/// Paints the folded tab's 28-unit mini canvas: the two offset discs rotated by
/// `0.65F`, then the paper lines (Atlas mini `ix === 18`).
fn paint_tab(window: &mut Window, frame: super::Frame, scene: &Scene, strokes: Strokes) {
    let (first, second) = tab_disc_centres(scene.form);
    fill_disc(window, &frame, first, TAB_DISC_RADIUS, strokes.disc);
    fill_disc(window, &frame, second, TAB_DISC_RADIUS, strokes.screen);
    let width = TAB_LINE_WIDTH * frame.u;
    for (from, to) in tab_lines(scene.form, scene.cut) {
        stroke_segment(window, &frame, from, to, strokes.paper, width);
    }
}
