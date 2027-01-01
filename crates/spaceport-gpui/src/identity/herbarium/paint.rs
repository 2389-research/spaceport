// ABOUTME: Herbarium's painter: the speckles, the fan of fronds, the swaying sprig and the folded tab's stems.
// ABOUTME: Holds GPUI types and decides no colour, size, form or motion: its caller brings all four.

//! Treatment 26's painted plate (PRD §51), inside [`super`]'s constants: the
//! 1150 fixed speckles of the light ink at 41/255, the fan of `plant` stems in
//! the dyed accent with their leaf pairs, the fine foreground sprig in the ink,
//! the project line and the host line — and the folded tab's converged stems
//! with their leaf strokes and no sprig.
//!
//! Every colour comes from [`palette`](super::super::palette) through the
//! [`Reading`](super::super::palette::Reading) and [`super`]'s volume-ink
//! functions, every size from the supermodule's constants, and every form from
//! [`super`]'s geometry: this module chooses none of them. Only the sprig
//! reads a clock, through [`super::sway`], which stands at the rest frame
//! where the plate may not animate and on the folded tab, which draws no sprig.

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
    BORDER, HOST_LEAD, LEAF_ALPHA, SPECKLE_ALPHA, SPECKLE_FLOOR, TAB_LEAF_STROKE, TAB_ROOT,
    TAB_STEM_LENGTH, TAB_STEM_STROKE, TEXT_LEAD, TEXT_TRAIL, at, dye_ink, frond, hue, leaf_outline,
    leaves, light, on_plate, speckles, sprig_leaves, sprig_stem, stems, sway, tab_stems,
};

/// Everything one plate's canvas paints, as plain data.
#[derive(Clone, Copy, Debug)]
struct Scene {
    /// `C`: the tilt and the folded tab's pair count.
    cut: u8,
    /// The plate's density: the expanded fan and sprig or the folded tab.
    density: Density,
    /// `D`: the seed the 1150 speckles are placed by.
    detail: u32,
    /// `F`: the stem count and the frond width.
    form: u8,
    /// The sprig's angle in radians: the expanded plate's clock, at the rest
    /// frame where it may not animate and never read in the folded tab.
    sway: f32,
}

/// The inks one plate paints with, decided once from the reading and the
/// colour mode.
#[derive(Clone, Copy, Debug)]
struct Strokes {
    /// The dyed accent `A`: the stem lines and every stem's leaves but the
    /// second one's.
    dye: u32,
    /// The study's ink `F` (the Atlas `light` ink on the dark stock): the
    /// speckles, the second stem's leaves and the whole sprig.
    ink: u32,
}

impl Strokes {
    /// The strokes `reading` paints in `ink`'s colour mode.
    fn of(reading: Reading, ink: &Ink<'_>) -> Self {
        let mode = ink.color_mode;
        let hue = hue(ink.tint, ink.theme);
        Self {
            dye: dye_ink(reading, mode, hue),
            ink: light(reading, mode, hue),
        }
    }
}

/// The scene one plate draws from `ink`, or `None` where the workspace holds
/// every slot and there is no plate to draw (H-06).
fn scene(placement: &Placement, ink: &Ink<'_>) -> Option<Scene> {
    let display = &placement.display;
    let inputs = display.commit.art.inputs?;
    let density = display.density;
    Some(Scene {
        cut: inputs.cut,
        density,
        detail: inputs.detail,
        form: inputs.form,
        sway: sway(ink.animates, density),
    })
}

/// The Herbarium body inside `paint::badge`'s plate: the plate's canvas (or
/// the tab's 26 px art box) and the words the text lead leaves.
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

/// The plate's canvas inside the mask box, under the density's own selector:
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
/// folded tab's line, in the column the fronds leave.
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
    // (`mono(detail, 22, 84, 16, F)` beside the project's 18); the folded tab's
    // line starts at its own inset.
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
/// `type(name, 18, 56, 34, 'Bod', L, 193)` column states so a grown plate keeps
/// its words inside (AX-02).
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

/// Strokes the open line `points` — already in the window's pixels — in
/// `colour` at `alpha` out of 255, `width` wide.
fn stroke_line(window: &mut Window, points: &[(f32, f32)], colour: u32, alpha: u32, width: f32) {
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
        window.paint_path(path, rgba(with_alpha(colour, alpha)));
    }
}

/// One stem of the fan, or the sprig: the line from its root along its own
/// axis, `length` units long.
fn paint_stem(window: &mut Window, frame: &super::Frame, stem: &super::Stem, colour: u32) {
    let root = frame.point(stem.origin.0, stem.origin.1);
    let tip = at(stem.origin, stem.angle, (stem.length, 0.));
    stroke_line(
        window,
        &[root, frame.point(tip.0, tip.1)],
        colour,
        0xff,
        stem.stroke * frame.u,
    );
}

/// One leaf, filled along its two bezier sides in `colour` at `alpha` out of
/// 255: the leaf's own turn in its stem's frame, then the stem's about its
/// root.
fn paint_leaf(
    window: &mut Window,
    frame: &super::Frame,
    stem: &super::Stem,
    leaf: &super::Leaf,
    colour: u32,
    alpha: u32,
) {
    let place = |local: (f32, f32)| {
        let (x, y) = on_plate(stem, leaf, local);
        frame.point(x, y)
    };
    let (x, y) = place((0., 0.));
    let mut builder = PathBuilder::fill();
    builder.move_to(point(px(x), px(y)));
    for curve in leaf_outline(leaf.length, leaf.width) {
        let (ex, ey) = place(curve.end);
        let (ax, ay) = place(curve.control_a);
        let (bx, by) = place(curve.control_b);
        builder.cubic_bezier_to(
            point(px(ex), px(ey)),
            point(px(ax), px(ay)),
            point(px(bx), px(by)),
        );
    }
    if let Ok(path) = builder.build() {
        window.paint_path(path, rgba(with_alpha(colour, alpha)));
    }
}

/// Paints the plate: the expanded fan and sprig or the folded tab's stems
/// (PRD §51).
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

/// Paints the expanded plate: the 1150 speckles, the fan of fronds and the
/// fine foreground sprig (Atlas `volumeArt`, `ix === 10`).
fn paint_expanded(window: &mut Window, frame: super::Frame, scene: &Scene, strokes: Strokes) {
    // The fixed speckles: `disk(rand()*W, rand()*H, rand()*.8, L+'29')`. A
    // speckle is at most 1.6 px across, so it is one quad of its own diameter
    // rather than a sampled circle, and never smaller than one unit across
    // (see [`super::SPECKLE_FLOOR`]).
    for speckle in speckles(scene.detail) {
        let side = (2. * speckle.r).max(SPECKLE_FLOOR);
        let (x, y, w, h) = frame.rect(speckle.x - side / 2., speckle.y - side / 2., side, side);
        quad_alpha(window, x, y, w, h, strokes.ink, SPECKLE_ALPHA);
    }
    // The fan: each stem in the dyed accent, its leaves in the ink on the
    // second stem and in the dyed accent at 191/255 on every other.
    for (index, stem) in stems(scene.form, scene.cut).iter().enumerate() {
        paint_stem(window, &frame, stem, strokes.dye);
        for leaf in leaves(scene.form, scene.cut, index) {
            let (colour, alpha) = if leaf.ink {
                (strokes.ink, 0xff)
            } else {
                (strokes.dye, LEAF_ALPHA)
            };
            paint_leaf(window, &frame, stem, &leaf, colour, alpha);
        }
    }
    // The foreground sprig, the plate's one moving part.
    let sprig = sprig_stem(scene.sway);
    paint_stem(window, &frame, &sprig, strokes.ink);
    for leaf in sprig_leaves() {
        paint_leaf(window, &frame, &sprig, &leaf, strokes.ink, 0xff);
    }
}

/// The folded tab's converged stems and their leaf strokes, all in the ink and
/// with no sprig (Atlas mini `case 10`).
fn paint_tab(window: &mut Window, frame: super::Frame, scene: &Scene, strokes: Strokes) {
    let leaf_width = frond(scene.form) * TAB_LEAF_STROKE * frame.u;
    for stem in tab_stems(scene.form, scene.cut) {
        let root = frame.point(TAB_ROOT.0, TAB_ROOT.1);
        let tip = at(TAB_ROOT, stem.angle, (0., -TAB_STEM_LENGTH));
        stroke_line(
            window,
            &[root, frame.point(tip.0, tip.1)],
            strokes.ink,
            0xff,
            TAB_STEM_STROKE * frame.u,
        );
        for leaf in stem.leaves {
            let from = at(TAB_ROOT, stem.angle, leaf.from);
            let to = at(TAB_ROOT, stem.angle, leaf.to);
            stroke_line(
                window,
                &[frame.point(from.0, from.1), frame.point(to.0, to.1)],
                strokes.ink,
                0xff,
                leaf_width,
            );
        }
    }
}
