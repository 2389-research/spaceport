// ABOUTME: Primary's painter: the framed study, the quadrants, the five forms, the lower disc and the tab.
// ABOUTME: Holds GPUI types and decides no colour, size, form or motion: its caller brings all four.

//! Treatment 16's painted plate (PRD §41), inside [`super`]'s constants: the
//! expanded plate's 96 × 88 study — frame, paper panel, companion quadrant,
//! accent triangle, contrasting quadrant, the `F` form at `(F odd ? 78 : 35,
//! 31)` with its `C` cut, `C`'s foot marks on the baseline edge, the lower disc
//! and the little rule that turns on it — and the folded tab's 28 × 28 mini
//! study: the heavy baseline with its `C` square bites and the form at
//! `(14, 10)`.
//!
//! Every colour comes from [`palette`](super::super::palette) through the
//! [`Reading`](super::super::palette::Reading), every size from the
//! supermodule's constants, and every form from [`super::shape`] and
//! [`super::cut_of`]: this module chooses none of them. Only the little rule
//! reads a clock, through [`super::rule_angle`], so the plate asks for a frame
//! of its own only while it may animate.

use gpui::{
    AnyElement, Bounds, FontWeight, PathBuilder, Pixels, Window, canvas, div, fill, point,
    prelude::*, px, rgb, rgba, size,
};
use spaceport_settings::ColorMode;
use spaceport_widgets::fonts::StyledFont;

use super::super::display::{Density, Metrics, Style};
use super::super::measure::{Placement, Rect};
use super::super::paint::Ink;
use super::super::palette::Reading;
use super::{
    BORDER, CHANNEL_ACROSS, CHANNEL_HEIGHT, CHANNEL_WIDTH, CIRCLE_SAMPLES, Cut, DIAMOND_HALF,
    DISC_RADIUS, EYE_DROP, EYE_RADIUS, FIGURE_RADIUS, FIGURE_Y, FRAME, MINI_BOX, PANEL, QUADRANT,
    QUADRANT_LOW, RULE, SQUARE_OPENING, Shape, TAB_BASELINE, TAB_FIGURE, TAB_RADIUS, TEXT_LEAD,
    TEXT_TRAIL, TRIANGLE, accent_ink, companion_ink, companion_quadrant, cut_of, dye_ink, feet,
    figure_x, foot, paper, rule_angle, shape, tab_bite,
};

/// Everything one plate's canvas paints, as plain data.
#[derive(Clone, Copy, Debug)]
struct Scene {
    /// `C`: the cut, the foot marks and the tab's bites.
    cut: u8,
    /// The plate's density: the expanded study or the folded tab.
    density: Density,
    /// `F`: the form and the centre it sits at.
    form: u8,
}

/// The scene one plate draws from `ink`, or `None` where the workspace holds
/// every slot and there is no form to draw (H-06).
fn scene(placement: &Placement, _ink: &Ink<'_>) -> Option<Scene> {
    let display = &placement.display;
    let inputs = display.commit.art.inputs?;
    Some(Scene {
        cut: inputs.cut,
        density: display.density,
        form: inputs.form,
    })
}

/// The Primary body inside `paint::badge`'s plate: the study's canvas (or the
/// tab's 26 px study box) and the words the lead leaves.
pub(crate) fn body(
    placement: &Placement,
    metrics: Metrics,
    reading: Reading,
    ink: &Ink<'_>,
    plate: Rect,
) -> AnyElement {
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
        Some(scene) => box_.child(art(scene, metrics, reading, ink, ink.animates)),
        None => box_,
    };
    div()
        .child(box_)
        .child(words(placement, metrics, reading, ink, plate))
        .into_any_element()
}

/// The study's canvas inside the mask box, under `identity-primary`.
fn art(
    scene: Scene,
    metrics: Metrics,
    reading: Reading,
    ink: &Ink<'_>,
    animates: bool,
) -> AnyElement {
    let dark = crate::caption::dark(ink.theme);
    let pigment = Pigment {
        mode: ink.color_mode,
        hue: super::hue(ink.tint, ink.theme),
    };
    let strokes = strokes(reading, pigment, dark);
    div()
        .debug_selector(|| "identity-primary".into())
        .absolute()
        .size_full()
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| {
                    paint(bounds, window, &scene, metrics, strokes, animates)
                },
            )
            .absolute()
            .size_full(),
        )
        .into_any_element()
}

/// The expanded plate's words — the project above the host line, in the column
/// the study leaves — or the folded tab's line, in the column the study box
/// leaves.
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
/// [`Style::Primary`]'s scale, at the semibold weight the measure step shapes
/// it in, so the fitted room and the painted words agree (PRD §41).
fn project_line(project: &str, reading: Reading, ink: &Ink<'_>) -> AnyElement {
    div()
        .debug_selector(|| "identity-project".into())
        .flex_none()
        .text_size(px(Style::Primary.project_size(ink.text_size)))
        .text_font(ink.project)
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(reading.text))
        .whitespace_nowrap()
        .child(crate::sidebar::label_text(project))
        .into_any_element()
}

/// One solid rectangle at `(x, y)` in the window's pixels, `width` by `height`,
/// in `colour` (`0xRRGGBB`, as the palette returns it), painted opaque.
fn quad(window: &mut Window, x: f32, y: f32, width: f32, height: f32, colour: u32) {
    if width <= 0. || height <= 0. {
        return;
    }
    window.paint_quad(fill(
        Bounds::new(point(px(x), px(y)), size(px(width), px(height))),
        rgba(((colour & 0x00ff_ffff) << 8) | 0xff),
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

/// The points of a circle about `(cx, cy)` of `radius`, sampled
/// [`CIRCLE_SAMPLES`] times.
fn circle_points(cx: f32, cy: f32, radius: f32) -> Vec<(f32, f32)> {
    (0..CIRCLE_SAMPLES)
        .map(|sample| {
            let turn = std::f32::consts::TAU * sample as f32 / CIRCLE_SAMPLES as f32;
            (cx + radius * turn.cos(), cy + radius * turn.sin())
        })
        .collect()
}

/// A filled disc about `(cx, cy)` in the window's pixels.
fn disc(window: &mut Window, cx: f32, cy: f32, radius: f32, colour: u32) {
    fill_path(window, &circle_points(cx, cy, radius), colour);
}

/// Where one plate's study stands, in the plate's own pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Frame {
    /// The study's origin across the plate.
    x: f32,
    /// The study's origin down the plate.
    y: f32,
    /// One sheet unit across and down, in logical pixels.
    u: f32,
}

impl Frame {
    /// The expanded plate's frame: the plate's own 362 × 104 canvas, stretched
    /// as one unit per plate pixel, centred when a plate has grown for larger
    /// text (AX-02).
    fn expanded(area: Rect) -> Self {
        let u = area.width() / super::CANVAS_WIDTH;
        let sheet = super::CANVAS_HEIGHT * u;
        Self {
            x: area.left,
            y: area.top + (area.height() - sheet) / 2.,
            u,
        }
    }

    /// The folded tab's frame: the Atlas's 28 × 28 mini canvas drawn into the
    /// 26 px art box at one scale, one unit being `mark / MINI_BOX` logical
    /// pixels.
    fn tab(metrics: Metrics) -> Self {
        let u = metrics.mark / MINI_BOX;
        Self { x: 0., y: 0., u }
    }

    /// This frame moved to the canvas origin `(ox, oy)`.
    fn at(self, ox: f32, oy: f32) -> Self {
        Self {
            x: self.x + ox,
            y: self.y + oy,
            ..self
        }
    }

    /// The sheet rectangle `(x, y, w, h)` in the window's pixels.
    fn rect(&self, x: f32, y: f32, w: f32, h: f32) -> (f32, f32, f32, f32) {
        (
            self.x + x * self.u,
            self.y + y * self.u,
            w * self.u,
            h * self.u,
        )
    }

    /// A sheet point in the window's pixels.
    fn point(&self, x: f32, y: f32) -> (f32, f32) {
        (self.x + x * self.u, self.y + y * self.u)
    }
}

/// The colour mode and the tint's hue one plate maps its study stops into
/// (PRD VS-06), copied out of the ink so the painter's canvas closure can hold
/// them.
#[derive(Clone, Copy)]
struct Pigment {
    mode: ColorMode,
    hue: u32,
}

/// The inks one plate paints with, from `reading` in `pigment`'s colour mode.
fn strokes(reading: Reading, pigment: Pigment, dark: bool) -> Strokes {
    let Pigment { mode, hue } = pigment;
    Strokes {
        node: super::ink(reading, mode, hue),
        paper: paper(reading.mark, dark),
        dye: dye_ink(reading, mode, hue),
        companion: companion_ink(reading, mode, hue),
        accent: accent_ink(reading, mode, hue),
    }
}

/// Paints the plate: the expanded study or the folded tab's mini study
/// (PRD §41).
fn paint(
    bounds: Bounds<Pixels>,
    window: &mut Window,
    scene: &Scene,
    metrics: Metrics,
    strokes: Strokes,
    animates: bool,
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
            paint_expanded(window, Frame::expanded(plate), scene, &strokes, animates);
        }
        Density::Tab => paint_tab(window, Frame::tab(metrics).at(ox, oy), scene, &strokes),
    }
}

/// The inks one plate paints with, decided once from the reading.
#[derive(Clone, Copy)]
struct Strokes {
    /// The study's ink (`#141419` with 11% of the dye).
    node: u32,
    /// The study's paper (`#f5ecd7` with 18% of the dye, nudged on a dark
    /// theme).
    paper: u32,
    /// The dyed quadrant.
    dye: u32,
    /// The companion quadrant.
    companion: u32,
    /// The accent triangle.
    accent: u32,
}

/// The expanded study: frame, panel, quadrants, triangle, the form, the foot
/// marks, the lower disc and the turning rule (PRD §41).
fn paint_expanded(
    window: &mut Window,
    frame: Frame,
    scene: &Scene,
    inks: &Strokes,
    animates: bool,
) {
    // The plate's stock under everything: the study sits on the paper itself.
    quad(
        window,
        frame.x,
        frame.y,
        frame.u * super::CANVAS_WIDTH,
        frame.u * super::CANVAS_HEIGHT,
        inks.paper,
    );
    // The 96 × 88 framed study and the paper panel inside it.
    let (fx, fy, fw, fh) = frame.rect(FRAME.0, FRAME.1, FRAME.2, FRAME.3);
    quad(window, fx, fy, fw, fh, inks.node);
    let (px_, py_, pw, ph) = frame.rect(PANEL.0, PANEL.1, PANEL.2, PANEL.3);
    quad(window, px_, py_, pw, ph, inks.paper);
    // The companion quadrant and the contrasting quadrant.
    let (qx, qy) = companion_quadrant(scene.form);
    let (cx, cy, cw, ch) = frame.rect(qx, qy, QUADRANT.0, QUADRANT.1);
    quad(window, cx, cy, cw, ch, inks.companion);
    let (lx, ly, lw, lh) = frame.rect(56., QUADRANT_LOW, QUADRANT.0, QUADRANT.1);
    quad(window, lx, ly, lw, lh, inks.node);
    // The accent triangle up from the foot.
    let tri: Vec<(f32, f32)> = TRIANGLE.iter().map(|&(x, y)| frame.point(x, y)).collect();
    fill_path(window, &tri, inks.accent);
    // The foot marks `C` sets on the baseline edge.
    for q in 0..feet(scene.cut) {
        let (x, y, w, h) = foot(q);
        let (fx, fy, fw, fh) = frame.rect(x, y, w, h);
        quad(window, fx, fy, fw, fh, inks.node);
    }
    // The form and its cut.
    let (fx, fy) = frame.point(figure_x(scene.form), FIGURE_Y);
    draw_form(
        window,
        fx,
        fy,
        FIGURE_RADIUS * frame.u,
        scene,
        inks,
        frame.u,
    );
    // The lower disc, the paper disc and the rule that turns on it.
    let (dx, dy) = frame.point(super::DISC_CENTRE.0, super::DISC_CENTRE.1);
    disc(window, dx, dy, DISC_RADIUS * frame.u, inks.paper);
    draw_rule(window, dx, dy, scene, inks, frame.u, animates);
}

/// The folded tab's mini study: the heavy baseline, its `C` square bites and
/// the form at `(14, 10)` (PRD §41).
fn paint_tab(window: &mut Window, frame: Frame, scene: &Scene, inks: &Strokes) {
    let (bx, by, bw, bh) = frame.rect(
        TAB_BASELINE.0,
        TAB_BASELINE.1,
        TAB_BASELINE.2,
        TAB_BASELINE.3,
    );
    quad(window, bx, by, bw, bh, inks.node);
    for q in 0..feet(scene.cut) {
        let (x, y, w, h) = tab_bite(q);
        let (tx, ty, tw, th) = frame.rect(x, y, w, h);
        quad(window, tx, ty, tw, th, inks.paper);
    }
    let (fx, fy) = frame.point(TAB_FIGURE.0, TAB_FIGURE.1);
    draw_form(window, fx, fy, TAB_RADIUS * frame.u, scene, inks, frame.u);
}

/// The `F` form at `(cx, cy)` of radius `r`, with `C`'s cut painted over it
/// (Atlas `primary(x, y, r)`).
fn draw_form(
    window: &mut Window,
    cx: f32,
    cy: f32,
    r: f32,
    scene: &Scene,
    inks: &Strokes,
    unit: f32,
) {
    match shape(scene.form) {
        Shape::Circle => disc(window, cx, cy, r, inks.dye),
        Shape::Triangle => fill_path(
            window,
            &[(cx, cy - r), (cx + r, cy + r), (cx - r, cy + r)],
            inks.dye,
        ),
        Shape::PerforatedSquare => {
            quad(window, cx - r, cy - r, 2. * r, 2. * r, inks.dye);
            disc(window, cx, cy, r * SQUARE_OPENING, inks.paper);
        }
        Shape::Semicircle => {
            disc(window, cx, cy, r, inks.dye);
            quad(window, cx - r, cy, 2. * r, r, inks.paper);
        }
        Shape::Diamond => {
            let half = r * DIAMOND_HALF;
            let (sin, cos) = std::f32::consts::FRAC_PI_4.sin_cos();
            let corners = [(-half, -half), (half, -half), (half, half), (-half, half)]
                .map(|(x, y)| (cx + x * cos - y * sin, cy + x * sin + y * cos));
            fill_path(window, &corners, inks.dye);
        }
    }
    match cut_of(scene.cut) {
        Cut::Solid => {}
        Cut::Horizontal => {
            quad(
                window,
                cx - r,
                cy - CHANNEL_HEIGHT,
                2. * r,
                CHANNEL_HEIGHT,
                inks.paper,
            );
        }
        Cut::Vertical => {
            for q in CHANNEL_ACROSS {
                quad(
                    window,
                    cx + q * r,
                    cy - r,
                    r * CHANNEL_WIDTH,
                    2. * r,
                    inks.paper,
                );
            }
        }
        Cut::Eye => {
            // Atlas `disk(x, y - r*.31, r*.33, F, P, 1)`: the eye is filled in
            // the ink and rimmed in the paper at one unit.
            disc(window, cx, cy - r * EYE_DROP, r * EYE_RADIUS, inks.node);
            let rim = circle_points(cx, cy - r * EYE_DROP, r * EYE_RADIUS);
            stroke_path(window, &rim, inks.paper, unit);
        }
    }
}

/// The little rule on the lower disc, turned by [`super::rule_angle`] (Atlas
/// `at(79, 73, t*.84, () => box(-15, -1.5, 30, 3, F))`).
fn draw_rule(
    window: &mut Window,
    cx: f32,
    cy: f32,
    scene: &Scene,
    inks: &Strokes,
    unit: f32,
    animates: bool,
) {
    let angle = rule_angle(animates, scene.density);
    let (rx, ry, rw, rh) = (RULE.0 * unit, RULE.1 * unit, RULE.2 * unit, RULE.3 * unit);
    // At rest the rule is an axis-aligned rectangle, so a still plate and its
    // test see one plain quad; turned, it is a rotated path.
    if angle == 0. {
        quad(window, cx + rx, cy + ry, rw, rh, inks.node);
        return;
    }
    let (sin, cos) = angle.sin_cos();
    let corners = [(rx, ry), (rx + rw, ry), (rx + rw, ry + rh), (rx, ry + rh)]
        .map(|(x, y)| (cx + x * cos - y * sin, cy + x * sin + y * cos));
    fill_path(window, &corners, inks.node);
}
