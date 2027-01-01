// ABOUTME: Fair Isle's painter: the 62 × 18 stitch field, the bright travelling stitch and the folded star.
// ABOUTME: Holds GPUI types and decides no colour, size, form or motion: its caller brings all four.

//! Treatment 30's painted plate (D3.30, Atlas `volumeArt` `ix = 14`), inside
//! [`super`]'s constants: the 62-column × 18-row stitch field with its border
//! bands and trailing motif, the bright stitch walking the field one column
//! every eighth of a second, and the folded tab's mini star.
//!
//! Every colour comes from [`palette`](super::super::palette) through the
//! [`Reading`](super::super::palette::Reading) and [`super`]'s held volume-ink
//! helpers, every stitch position and arm from [`super`]'s geometry, and every
//! size from the supermodule's constants: this module chooses none of them.
//! Only the bright stitch reads a clock, through [`super::column`], which
//! stands at column zero where the plate may not animate and on the folded tab.

use gpui::{
    AnyElement, Bounds, FontWeight, PathBuilder, Pixels, Window, canvas, div, point, prelude::*,
    px, rgb, rgba,
};
use spaceport_widgets::fonts::StyledFont;

use super::super::display::{Density, Metrics, Style};
use super::super::measure::{Placement, Rect};
use super::super::paint::{Ink, part_of};
use super::super::palette::Reading;
use super::{
    BORDER, MINI_CENTRE, MINI_CORE_RADIUS, MONO_INDENT, STITCH_COLUMNS, STITCH_ROWS, STITCH_STROKE,
    Stitch, TEXT_LEAD, TEXT_TRAIL, bright_centre, circle_points, deep, ghost_ink, hue, light_ink,
    mini_burst, mini_disk_radius, mini_has_core, paint_with_alpha, star_ink, stitch_centre,
    stitch_kind, stitch_strokes,
};

/// Everything one plate's canvas paints, as plain data.
#[derive(Clone, Copy, Debug)]
struct Scene {
    /// The bright stitch's column: the expanded plate's clock, zero where it
    /// may not animate and never read in the folded tab.
    column: u8,
    /// `C`: the motif's radius and cosine phase, the border alternation parity
    /// of the folded star's inner radius and disc.
    cut: u8,
    /// The plate's density: the expanded field or the folded star.
    density: Density,
    /// `F`: the flare, the border alternation parity and the folded star's
    /// point count.
    form: u8,
}

/// The inks one plate paints with, as `rrggbbaa` values ready for
/// [`rgba`], decided once from the reading and the colour mode.
#[derive(Clone, Copy, Debug)]
struct Strokes {
    /// The accent `A`: the two outer border rows and the folded star's disc.
    accent: u32,
    /// The light ink `F` at the Atlas's `0x12` alpha: the field's ghosts.
    ghost: u32,
    /// The light ink `F` at full opacity: the motif, the alternating border
    /// row, the bright stitch and the folded star.
    light: u32,
    /// The paper `P`: the reading's ground, the border's knitted holes.
    paper: u32,
}

impl Strokes {
    /// The inks for `reading` in `ink`'s colour mode and tint.
    fn of(reading: Reading, ink: &Ink<'_>) -> Self {
        let mode = ink.color_mode;
        let hue = hue(ink.tint, ink.theme);
        let light = light_ink(reading, mode, hue);
        Self {
            accent: opaque(star_ink(reading, mode, hue)),
            ghost: ghost_ink(light),
            light: opaque(light),
            paper: opaque(deep(reading)),
        }
    }

    /// The colour of one stitch `kind`.
    fn colour(&self, kind: Stitch) -> u32 {
        match kind {
            Stitch::Accent => self.accent,
            Stitch::Ghost => self.ghost,
            Stitch::Light => self.light,
            Stitch::Paper => self.paper,
        }
    }
}

/// `colour` at full opacity in the `rrggbbaa` form [`rgba`] paints.
fn opaque(colour: u32) -> u32 {
    paint_with_alpha(colour, 0xff)
}

/// The scene one plate draws from `ink`, or `None` where the workspace holds
/// every slot and there is no study to draw (H-06).
fn scene(placement: &Placement, ink: &Ink<'_>) -> Option<Scene> {
    let display = &placement.display;
    let inputs = display.commit.art.inputs?;
    let density = display.density;
    Some(Scene {
        column: super::column(ink.animates, density),
        cut: inputs.cut,
        density,
        form: inputs.form,
    })
}

/// The Fair Isle body inside `paint::badge`'s plate: the knitted canvas (or the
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

/// The knitted canvas inside the mask box, under the density's own selector:
/// `identity-fairisle` on the expanded plate and `identity-fairisle-tab` on the
/// folded tab, so a proof reads one canvas and never the other.
fn art(scene: Scene, metrics: Metrics, reading: Reading, ink: &Ink<'_>) -> AnyElement {
    let selector = match scene.density {
        Density::Expanded => "identity-fairisle",
        Density::Tab => "identity-fairisle-tab",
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
        // (`mono(detail, 18, 78, 15, F)` beside `type(name, 16, …)`).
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
/// [`Style::FairIsle`]'s scale, at the semibold weight the measure step shapes
/// it in, on the single line the Atlas `type(name, 16, 54, 29, 'Ecz', F, 188)`
/// column states so a grown plate keeps its words inside (AX-02).
fn project_line(project: &str, reading: Reading, ink: &Ink<'_>) -> AnyElement {
    let size = Style::FairIsle.project_size(ink.text_size);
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

/// Fills `points` — already in the window's pixels — with `colour` (opaque
/// `rrggbbaa`).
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
        window.paint_path(path, rgba(colour));
    }
}

/// Strokes the open polyline `points` — already in the window's pixels — in
/// `colour` (`rrggbbaa`) at `width`.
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
        window.paint_path(path, rgba(colour));
    }
}

/// A sheet disc about `centre` in the sheet's canvas, filled opaque in
/// `colour` (`rrggbbaa`).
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

/// One Atlas `stitch(x, y, v)`: its two open arms about `centre` in `colour` at
/// `width`.
fn paint_stitch(
    window: &mut Window,
    frame: &super::Frame,
    centre: (f32, f32),
    colour: u32,
    width: f32,
) {
    for (from, to) in stitch_strokes(centre) {
        let points = [frame.point(from.0, from.1), frame.point(to.0, to.1)];
        stroke_path(window, &points, colour, width);
    }
}

/// Paints the plate: the expanded stitch field and bright stitch or the folded
/// tab's star (D3.30).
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

/// Paints the expanded field in the Atlas's order: every stitch of the 62 × 18
/// field in its own colour, then the bright stitch on top (Atlas
/// `volumeArt`, `ix === 14`).
fn paint_expanded(window: &mut Window, frame: super::Frame, scene: &Scene, strokes: Strokes) {
    let width = STITCH_STROKE * frame.u;
    for row in 0..STITCH_ROWS {
        for column in 0..STITCH_COLUMNS {
            let kind = stitch_kind(scene.form, scene.cut, column, row);
            let centre = stitch_centre(column, row);
            paint_stitch(window, &frame, centre, strokes.colour(kind), width);
        }
    }
    paint_stitch(
        window,
        &frame,
        bright_centre(scene.column),
        strokes.light,
        width,
    );
}

/// Paints the folded tab's 28-unit mini canvas: the star polygon in the light
/// ink, the accent disc and, for `C = 3`, its light core (Atlas mini
/// `ix === 14`).
fn paint_tab(window: &mut Window, frame: super::Frame, scene: &Scene, strokes: Strokes) {
    let points: Vec<(f32, f32)> = mini_burst(scene.form, scene.cut)
        .into_iter()
        .map(|(x, y)| frame.point(x, y))
        .collect();
    fill_path(window, &points, strokes.light);
    fill_disc(
        window,
        &frame,
        (MINI_CENTRE, MINI_CENTRE),
        mini_disk_radius(scene.cut),
        strokes.accent,
    );
    if mini_has_core(scene.cut) {
        fill_disc(
            window,
            &frame,
            (MINI_CENTRE, MINI_CENTRE),
            MINI_CORE_RADIUS,
            strokes.light,
        );
    }
}
