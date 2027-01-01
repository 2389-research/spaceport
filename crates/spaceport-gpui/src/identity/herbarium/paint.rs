// ABOUTME: Herbarium's painter: the dust, the fan of fronds, the swaying sprig and the folded tab's stems.
// ABOUTME: Holds GPUI types and decides no colour, size, form or motion: its caller brings all four.

//! Treatment 26's painted plate (PRD §51), inside [`super`]'s constants: the
//! 1150 dust flecks from `D`, the open fan of `F`'s stems with their paired
//! leaves, the second stem's leaves in the opaque ink and the rest in the dyed
//! accent, the foreground sprig swaying about (285, 114), the project name and
//! the host line — and the folded tab's mini stems and leaf strokes with no
//! sprig.
//!
//! Every colour comes from [`palette`](super::super::palette) through the
//! [`Reading`](super::super::palette::Reading) and [`super`]'s volume-ink
//! functions, every size from the supermodule's constants, and every form from
//! [`super`]'s geometry: this module chooses none of them. Only the sprig
//! reads a clock, through [`super::sprig`], which stands at its rest angle
//! where the plate may not animate and on the folded tab.

use gpui::{
    AnyElement, Bounds, FontWeight, PathBuilder, Pixels, Window, canvas, div, fill, point,
    prelude::*, px, rgb, rgba, size,
};
use spaceport_widgets::fonts::StyledFont;

use super::super::display::{Density, Metrics, Style};
use super::super::measure::{Placement, Rect};
use super::super::paint::Ink;
use super::super::palette::Reading;
use super::{
    BORDER, HIGHLIGHT_STEM, HOST_LEAD, LEAF_ALPHA, Particle, SPECKLE_ALPHA, SPRIG_LEAVES,
    SPRIG_STROKE, STEM_STROKE, TAB_STEM_STROKE, TEXT_LEAD, TEXT_TRAIL, dust, leaf_polygon, nodes,
    sprig_leaf, sprig_stem, stem_count, stem_line, tab_leaf, tab_leaf_pairs, tab_leaf_width,
    tab_stem,
};

/// Everything one plate's canvas paints, as plain data.
#[derive(Clone, Debug)]
struct Scene {
    /// `C`: the tilt, the leaf thinning and the folded tab's lean.
    cut: u8,
    /// The plate's density: the expanded fan or the folded tab's stems.
    density: Density,
    /// The 1150 fixed dust flecks `D` places.
    dust: Vec<Particle>,
    /// `F`: the stem count and the frond width.
    form: u8,
    /// The foreground sprig's angle in radians: the expanded plate's clock, at
    /// its rest angle where it may not animate and never read in the folded
    /// tab.
    sprig_angle: f32,
}

/// The inks one plate paints with, decided once from the reading and the
/// colour mode.
#[derive(Clone, Copy, Debug)]
struct Strokes {
    /// The study's ink `F` (the light ink `L` on the dark stock): the dust,
    /// the second stem's leaves, the sprig and the folded tab's marks.
    ink: u32,
    /// The dyed accent `A`: the stem lines and every leaf but the second
    /// stem's.
    dye: u32,
}

impl Strokes {
    /// The strokes `reading` paints in `pen`'s colour mode.
    fn of(reading: Reading, pen: &Ink<'_>) -> Self {
        let mode = pen.color_mode;
        let hue = super::hue(pen.tint, pen.theme);
        Self {
            ink: super::light(reading, mode, hue),
            dye: super::dye_ink(reading, mode, hue),
        }
    }
}

/// The scene one plate draws from `pen`, or `None` where the workspace holds
/// every slot and there is no fan to draw (H-06).
fn scene(placement: &Placement, pen: &Ink<'_>) -> Option<Scene> {
    let display = &placement.display;
    let inputs = display.commit.art.inputs?;
    let density = display.density;
    Some(Scene {
        cut: inputs.cut,
        density,
        dust: if density == Density::Expanded {
            dust(inputs.detail)
        } else {
            Vec::new()
        },
        form: inputs.form,
        sprig_angle: super::sprig(pen.animates, density),
    })
}

/// The Herbarium body inside `paint::badge`'s plate: the fan's canvas (or the
/// tab's 26 px art box) and the words the text lead leaves.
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
        Some(scene) => box_.child(art(scene, metrics, strokes)),
        None => box_,
    };
    div()
        .child(box_)
        .child(words(placement, metrics, reading, ink, plate))
        .into_any_element()
}

/// The fan's canvas inside the mask box, under the density's own selector:
/// `identity-herbarium` on the expanded plate and `identity-herbarium-tab` on
/// the folded tab, so a proof reads one canvas and never the other.
fn art(scene: Scene, metrics: Metrics, strokes: Strokes) -> AnyElement {
    let selector = match scene.density {
        Density::Expanded => "identity-herbarium",
        Density::Tab => "identity-herbarium-tab",
    };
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
/// folded tab's line, in the column the art leaves.
fn words(
    placement: &Placement,
    metrics: Metrics,
    reading: Reading,
    ink: &Ink<'_>,
    plate: Rect,
) -> AnyElement {
    let display = &placement.display;
    let rect = placement.rect;
    // The Atlas places the host line four units in from the text lead
    // (`mono(detail, 22, 84, 16, F)` beside the project's 18); the folded
    // tab's line starts at its own inset.
    let host_lead = match display.density {
        Density::Expanded => HOST_LEAD,
        Density::Tab => 0.,
    };
    let line = div()
        .flex()
        .items_center()
        .gap(px(metrics.gap))
        .ml(px(host_lead))
        .children(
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
/// [`Style::Herbarium`]'s scale, at the semibold weight the measure step
/// shapes it in, on the single line the Atlas
/// `type(name, 18, 56, 34, 'Bod', L, 193)` column states so a grown plate
/// keeps its words inside (AX-02).
fn project_line(project: &str, reading: Reading, ink: &Ink<'_>) -> AnyElement {
    let size = Style::Herbarium.project_size(ink.text_size);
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

/// `colour` as the `rrggbbaa` value [`rgba`] paints at `alpha` out of 255, so
/// an Atlas alpha suffix (`L+'29'`, `A+'bf'`) is built deliberately rather
/// than mistaken for an opaque palette colour.
pub(crate) fn with_alpha(colour: u32, alpha: u32) -> u32 {
    (colour << 8) | (alpha & 0xff)
}

/// One rectangle at `(x, y)` in the window's pixels, `width` by `height`, in
/// `colour` at `alpha` out of 255, painted as one quad.
fn quad_alpha(
    window: &mut Window,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    colour: u32,
    alpha: u32,
) {
    if width <= 0. || height <= 0. {
        return;
    }
    window.paint_quad(fill(
        Bounds::new(point(px(x), px(y)), size(px(width), px(height))),
        rgba(with_alpha(colour, alpha)),
    ));
}

/// Fills `points` — already in the window's pixels — in `colour` at `alpha`
/// out of 255.
fn fill_path_alpha(window: &mut Window, points: &[(f32, f32)], colour: u32, alpha: u32) {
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

/// Strokes `points` — already in the window's pixels — closed back to the
/// start, in `colour` at `width`, opaque.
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

/// A sheet polygon through `frame`, filled in `colour` at `alpha` out of 255.
fn fill_sheet_alpha(
    window: &mut Window,
    frame: &super::Frame,
    points: &[(f32, f32)],
    colour: u32,
    alpha: u32,
) {
    let placed: Vec<(f32, f32)> = points.iter().map(|&(x, y)| frame.point(x, y)).collect();
    fill_path_alpha(window, &placed, colour, alpha);
}

/// A sheet polygon through `frame`, filled opaque in `colour`.
fn fill_sheet(window: &mut Window, frame: &super::Frame, points: &[(f32, f32)], colour: u32) {
    fill_sheet_alpha(window, frame, points, colour, 0xff);
}

/// A sheet line or polygon through `frame`, stroked closed opaque in `colour`
/// at `width`.
fn stroke_sheet(
    window: &mut Window,
    frame: &super::Frame,
    points: &[(f32, f32)],
    colour: u32,
    width: f32,
) {
    let placed: Vec<(f32, f32)> = points.iter().map(|&(x, y)| frame.point(x, y)).collect();
    stroke_path(window, &placed, colour, width);
}

/// Paints the plate: the expanded fan or the folded tab's stems (PRD §51).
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

/// Paints the expanded plate: the 1150 dust flecks, the stem fan with its
/// paired leaves, and the swaying foreground sprig (Atlas `volumeArt`, `ix ===
/// 10`).
fn paint_expanded(window: &mut Window, frame: super::Frame, scene: &Scene, strokes: Strokes) {
    // The dust: `for (i < 1150) disk(rand()*W, rand()*H, rand()*.8, L+'29')`,
    // each fleck painted as its 2r bounding square.
    for particle in &scene.dust {
        let (x, y, width, height) = frame.rect(
            particle.x - particle.radius,
            particle.y - particle.radius,
            particle.radius * 2.,
            particle.radius * 2.,
        );
        quad_alpha(window, x, y, width, height, strokes.ink, SPECKLE_ALPHA);
    }
    // The fan: each stem's dyed line and its paired leaves at every node, the
    // second stem's leaves in the opaque ink and the rest at alpha 0xbf.
    for stem in 0..stem_count(scene.form) {
        let line = stem_line(scene.form, scene.cut, stem);
        stroke_sheet(window, &frame, &line, strokes.dye, STEM_STROKE * frame.u);
        for node in nodes(scene.form, scene.cut) {
            for side in [-1_i8, 1] {
                let polygon = leaf_polygon(scene.form, scene.cut, stem, node, side);
                if stem == HIGHLIGHT_STEM {
                    fill_sheet(window, &frame, &polygon, strokes.ink);
                } else {
                    fill_sheet_alpha(window, &frame, &polygon, strokes.dye, LEAF_ALPHA);
                }
            }
        }
    }
    // The sprig: one ink stem and seven ink leaves at the swaying angle.
    let stem = sprig_stem(scene.sprig_angle);
    stroke_sheet(window, &frame, &stem, strokes.ink, SPRIG_STROKE * frame.u);
    for index in 0..SPRIG_LEAVES {
        let polygon = sprig_leaf(scene.sprig_angle, index);
        fill_sheet(window, &frame, &polygon, strokes.ink);
    }
}

/// The folded tab's mini fan: `F`'s stems converging at (14, 27), each an ink
/// stroke 1.8 wide with `(C = 3 ? 1 : 4)` pairs of ink leaf strokes (Atlas
/// mini `case 10`).
fn paint_tab(window: &mut Window, frame: super::Frame, scene: &Scene, strokes: Strokes) {
    let width = tab_leaf_width(scene.form) * frame.u;
    for stem in 0..stem_count(scene.form) {
        let line = tab_stem(scene.form, scene.cut, stem);
        stroke_sheet(
            window,
            &frame,
            &line,
            strokes.ink,
            TAB_STEM_STROKE * frame.u,
        );
        for index in 0..tab_leaf_pairs(scene.cut) {
            for side in [-1_i8, 1] {
                let leaf = tab_leaf(scene.form, scene.cut, stem, index, side);
                stroke_sheet(window, &frame, &leaf, strokes.ink, width);
            }
        }
    }
}
