// ABOUTME: Flyback's painter: the bezel, ticks, subdials, hands and the folded rim.
// ABOUTME: Holds GPUI types and decides no colour, size, form or motion: its caller brings all four.

//! Treatment 22's painted plate (PRD §47), inside [`super`]'s constants: the
//! 55-unit bezel gradient at (60, 58), the paper face, the ticks, `F`'s
//! subdials, the centre rings and stub, the project name with its rule and the
//! host line, `C`'s fixed hand and the sweep hand that turns on the expanded
//! plate — and the folded tab's 12-unit rim with its dots and fixed hand.
//!
//! Every colour comes from [`palette`](super::super::palette) through the
//! [`Reading`](super::super::palette::Reading) and [`super`]'s volume-ink
//! functions, every size from the supermodule's constants, and every form from
//! [`super`]'s geometry: this module chooses none of them. Only the sweep hand
//! reads a clock, through [`super::phase`], which stands at the rest angle
//! where the plate may not animate; the folded tab draws no sweep hand at all.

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
    BEZEL_SEGMENTS, BORDER, CENTRE, CENTRE_RING, CENTRE_RING_STROKE, CENTRE_STUB,
    CENTRE_STUB_STROKE, FACE_RADIUS, FIXED_HAND_STROKE, INNER_RING_RADIUS, INNER_RING_STROKE,
    RULE_GAP, RULE_LEAD, RULE_STROKE, RULE_WIDTH, SUBDIAL_DISC, SUBDIAL_DYE, SUBDIAL_RING,
    SUBDIAL_STUB_STROKE, SWEEP_HUB, SWEEP_PIN, SWEEP_STROKE, TAB_CENTRE, TAB_DOT_RADIUS,
    TAB_HAND_STROKE, TAB_RIM_RADIUS, TAB_RIM_STROKE, TEXT_LEAD, TEXT_TRAIL, TICKS, accent_ink,
    bezel_colour, bezel_mid_y, bezel_segment, deep, dye_ink, fixed_hand, hue, sweep_hand,
    sweep_ink, tab_dot_centre, tab_hand, tick,
};
use super::{light, subdial_centre, subdial_stub, subdials};

/// How many points a disc is sampled into, as Cassette and Rose Window sample
/// theirs.
const CIRCLE_SAMPLES: usize = 64;

/// Everything one plate's canvas paints, as plain data.
#[derive(Clone, Copy, Debug)]
struct Scene {
    /// `C`: the fixed hand's angle.
    cut: u8,
    /// The plate's density: the expanded watch or the folded tab's rim.
    density: Density,
    /// `F`: the subdial count and the sweep hand's rest angle.
    form: u8,
    /// The sweep hand's angle in radians: the expanded plate's clock, at its
    /// rest angle where it may not animate and never read in the folded tab.
    phase: f32,
}

/// The inks one plate paints with, decided once from the reading and the
/// colour mode.
#[derive(Clone, Copy, Debug)]
struct Strokes {
    /// The study's ink `F` (the Atlas `light` ink on the dark stock): the major
    /// ticks, the subdial rings, the centre stub, the fixed hand and the folded
    /// dots and hand.
    node: u32,
    /// The study's paper `P` (the Atlas `deep` ink on the dark stock): the face,
    /// the subdial faces and stubs, the sweep pin and the bezel gradient's ends.
    paper: u32,
    /// The dyed accent `A`: the subdials' faces.
    dye: u32,
    /// The gold accent `Y`: the bezel's shoulders, the two rings, the minor
    /// ticks, the rule, the sweep hub and the folded rim.
    accent: u32,
    /// The sweep hand: the dyed accent where it reads, the study's ink where
    /// the Atlas's luminance rule sends it.
    sweep: u32,
}

impl Strokes {
    /// The strokes `reading` paints in `ink`'s colour mode.
    fn of(reading: Reading, ink: &Ink<'_>) -> Self {
        let mode = ink.color_mode;
        let hue = hue(ink.tint, ink.theme);
        Self {
            node: light(reading, mode, hue),
            paper: deep(reading),
            dye: dye_ink(reading, mode, hue),
            accent: accent_ink(reading, mode, hue),
            sweep: sweep_ink(reading, mode, hue),
        }
    }
}

/// The scene one plate draws from `ink`, or `None` where the workspace holds
/// every slot and there is no chronograph to draw (H-06).
fn scene(placement: &Placement, ink: &Ink<'_>) -> Option<Scene> {
    let display = &placement.display;
    let inputs = display.commit.art.inputs?;
    let density = display.density;
    Some(Scene {
        cut: inputs.cut,
        density,
        form: inputs.form,
        phase: match density {
            Density::Expanded => super::phase(ink.animates, inputs.form),
            Density::Tab => 0.,
        },
    })
}

/// The Flyback body inside `paint::badge`'s plate: the watch's canvas (or the
/// tab's 26 px watch box) and the words the text lead leaves.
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
        .child(words(placement, metrics, reading, ink, strokes, plate))
        .into_any_element()
}

/// The watch's canvas inside the mask box, under the density's own selector:
/// `identity-flyback` on the expanded plate and `identity-flyback-tab` on the
/// folded tab, so a proof reads one canvas and never the other.
fn art(scene: Scene, metrics: Metrics, strokes: Strokes) -> AnyElement {
    let selector = match scene.density {
        Density::Expanded => "identity-flyback",
        Density::Tab => "identity-flyback-tab",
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

/// The expanded plate's words — the project above its rule and the host line —
/// or the folded tab's line, in the column the watch box leaves.
fn words(
    placement: &Placement,
    metrics: Metrics,
    reading: Reading,
    ink: &Ink<'_>,
    strokes: Strokes,
    plate: Rect,
) -> AnyElement {
    let display = &placement.display;
    let rect = placement.rect;
    // The Atlas places the host line one unit in from the text lead
    // (`mono(detail, 129, 88, 17)` beside the rule's 129), the same offset the
    // rule keeps; the folded tab's line starts at its own inset.
    let host_lead = match display.density {
        Density::Expanded => RULE_LEAD,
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
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(RULE_GAP))
                    .child(project_line(project, reading, ink))
                    .child(rule(strokes.accent)),
            )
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
/// [`Style::Flyback`]'s scale, at the semibold weight the measure step shapes
/// it in, on the single line the Atlas `type(name, 128, 54, 32, 'Bod', F, 205)`
/// states so a grown plate keeps its words inside (AX-02).
fn project_line(project: &str, reading: Reading, ink: &Ink<'_>) -> AnyElement {
    let size = Style::Flyback.project_size(ink.text_size);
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

/// The rule under the project name: the Atlas `ln(129, 63, 338, 63, Y, .7)`,
/// one unit in from the text lead and the field's full 209-unit run to the
/// trailing margin.
fn rule(accent: u32) -> AnyElement {
    div()
        .debug_selector(|| "identity-flyback-rule".into())
        .flex_none()
        .ml(px(RULE_LEAD))
        .w(px(RULE_WIDTH))
        .h(px(RULE_STROKE))
        .bg(rgb(accent))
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

/// Strokes `points` — already in the window's pixels — in `colour` at `width`,
/// closed back to the start.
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

/// A sheet polygon through `frame`, filled in `colour`.
fn fill_sheet(window: &mut Window, frame: &super::Frame, points: &[(f32, f32)], colour: u32) {
    let placed: Vec<(f32, f32)> = points.iter().map(|&(x, y)| frame.point(x, y)).collect();
    fill_points(window, &placed, colour);
}

/// A sheet polygon through `frame`, stroked closed in `colour` at `width`.
fn stroke_sheet(
    window: &mut Window,
    frame: &super::Frame,
    points: &[(f32, f32)],
    colour: u32,
    width: f32,
) {
    let placed: Vec<(f32, f32)> = points.iter().map(|&(x, y)| frame.point(x, y)).collect();
    stroke_points(window, &placed, colour, width);
}

/// A circle about `centre` in the sheet's canvas, sampled [`CIRCLE_SAMPLES`]
/// times from angle zero.
fn circle(centre: (f32, f32), radius: f32) -> Vec<(f32, f32)> {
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

/// Fills a disc of `radius` about `centre` in the sheet's canvas, in `colour`.
fn fill_disc(
    window: &mut Window,
    frame: &super::Frame,
    centre: (f32, f32),
    radius: f32,
    colour: u32,
) {
    fill_sheet(window, frame, &circle(centre, radius), colour);
}

/// Strokes a disc of `radius` about `centre` in the sheet's canvas, in `colour`
/// at `width`.
fn stroke_disc(
    window: &mut Window,
    frame: &super::Frame,
    centre: (f32, f32),
    radius: f32,
    colour: u32,
    width: f32,
) {
    stroke_sheet(window, frame, &circle(centre, radius), colour, width);
}

/// Paints the plate: the expanded watch or the folded tab's rim (PRD §47).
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

/// Paints the expanded watch: the bezel, the face and inner ring, the ticks,
/// `F`'s subdials, the centre rings and stub, the fixed hand and the sweep
/// hand (Atlas `volumeArt`, `ix === 6`).
fn paint_expanded(window: &mut Window, frame: super::Frame, scene: &Scene, strokes: Strokes) {
    draw_bezel(window, &frame, strokes);
    fill_disc(window, &frame, CENTRE, FACE_RADIUS, strokes.paper);
    stroke_disc(
        window,
        &frame,
        CENTRE,
        INNER_RING_RADIUS,
        strokes.accent,
        INNER_RING_STROKE * frame.u,
    );
    draw_ticks(window, &frame, strokes);
    draw_subdials(window, &frame, scene.form, strokes);
    stroke_disc(
        window,
        &frame,
        CENTRE,
        CENTRE_RING,
        strokes.accent,
        CENTRE_RING_STROKE * frame.u,
    );
    let stub = [CENTRE, (CENTRE.0 + CENTRE_STUB.0, CENTRE.1 + CENTRE_STUB.1)];
    stroke_sheet(
        window,
        &frame,
        &stub,
        strokes.node,
        CENTRE_STUB_STROKE * frame.u,
    );
    stroke_sheet(
        window,
        &frame,
        &fixed_hand(scene.cut),
        strokes.node,
        FIXED_HAND_STROKE * frame.u,
    );
    stroke_sheet(
        window,
        &frame,
        &sweep_hand(scene.phase),
        strokes.sweep,
        SWEEP_STROKE * frame.u,
    );
    fill_disc(window, &frame, CENTRE, SWEEP_HUB, strokes.accent);
    fill_disc(window, &frame, CENTRE, SWEEP_PIN, strokes.paper);
}

/// The bezel: [`BEZEL_SEGMENTS`] annular strips from radius 52 to 55, each
/// filled with the vertical gradient at its mid height (Atlas
/// `disk(60, 58, 55, gradient(0, 1, 0, 116, L, Y, D, Y, L))`).
fn draw_bezel(window: &mut Window, frame: &super::Frame, strokes: Strokes) {
    for index in 0..BEZEL_SEGMENTS {
        let colour = bezel_colour(
            bezel_mid_y(index),
            strokes.node,
            strokes.accent,
            strokes.paper,
        );
        fill_sheet(window, frame, &bezel_segment(index), colour);
    }
}

/// The 60 ticks: the twelve heavier five-minute indices in the study's ink,
/// the rest in the accent (Atlas `box(i%5 ? -.4 : -1.5, -46, i%5 ? .8 : 3,
/// i%5 ? 4 : 9, i%5 ? Y : F)`).
fn draw_ticks(window: &mut Window, frame: &super::Frame, strokes: Strokes) {
    for index in 0..TICKS {
        let tick = tick(index);
        let colour = if tick.major {
            strokes.node
        } else {
            strokes.accent
        };
        fill_sheet(window, frame, &tick.corners, colour);
    }
}

/// `F`'s subdials: `1 + F` paper discs ringed in the ink on radius 25 from
/// noon, each with its dyed face and paper stub (Atlas `for (let j = 0; j <=
/// id; j++) at(x, y, TAU*j/(id+1), …)`).
fn draw_subdials(window: &mut Window, frame: &super::Frame, form: u8, strokes: Strokes) {
    for index in 0..subdials(form) {
        let centre = subdial_centre(form, index);
        fill_disc(window, frame, centre, SUBDIAL_DISC, strokes.paper);
        stroke_disc(
            window,
            frame,
            centre,
            SUBDIAL_DISC,
            strokes.node,
            SUBDIAL_RING * frame.u,
        );
        fill_disc(window, frame, centre, SUBDIAL_DYE, strokes.dye);
        stroke_sheet(
            window,
            frame,
            &subdial_stub(form, index),
            strokes.paper,
            SUBDIAL_STUB_STROKE * frame.u,
        );
    }
}

/// The folded tab's rim, `1 + F` ink dots on radius 7 from noon and the
/// 2.7-unit ink fixed hand, with no sweep hand (Atlas mini `case 6`).
fn paint_tab(window: &mut Window, frame: super::Frame, scene: &Scene, strokes: Strokes) {
    stroke_disc(
        window,
        &frame,
        TAB_CENTRE,
        TAB_RIM_RADIUS,
        strokes.accent,
        TAB_RIM_STROKE * frame.u,
    );
    for index in 0..subdials(scene.form) {
        fill_disc(
            window,
            &frame,
            tab_dot_centre(scene.form, index),
            TAB_DOT_RADIUS,
            strokes.node,
        );
    }
    stroke_sheet(
        window,
        &frame,
        &tab_hand(scene.cut),
        strokes.node,
        TAB_HAND_STROKE * frame.u,
    );
}
