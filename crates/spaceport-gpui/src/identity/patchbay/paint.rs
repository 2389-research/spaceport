// ABOUTME: Patchbay's painter: the guides, the six sockets, two cables and the chasing lamp strip.
// ABOUTME: Holds GPUI types and decides no colour, size, form or motion: its caller brings all four.

//! Treatment 24's painted plate (PRD §49), inside [`super`]'s constants: the
//! expanded plate's seven hairline guides, the six sockets (a 14-unit ink ring,
//! a 12-unit light-to-ink shell and an 8-unit ink well), the two cables (an
//! 8-unit ink keyline under a 5-unit core, the second in the companion ink,
//! with 7-unit plugs), the lamp strip and the words — and the folded tab's two
//! straight runs with their plugs.
//!
//! Every colour comes from [`palette`](super::super::palette) through the
//! [`Reading`](super::super::palette::Reading), every size from the
//! supermodule's constants, and the route from [`super::cable`]: this module
//! chooses none of them. Only the lamp strip reads a clock, through
//! [`super::lit_now`], so the plate asks for a frame of its own only while it
//! may animate.

use gpui::{
    AnyElement, Bounds, FontWeight, PathBuilder, Pixels, Window, canvas, div, fill, point,
    prelude::*, px, rgb, rgba, size,
};
use spaceport_widgets::fonts::StyledFont;

use super::super::display::{Density, Metrics, Style};
use super::super::measure::{Placement, Rect};
use super::super::paint::Ink;
use super::super::palette::{self, Reading};
use super::{
    BORDER, CABLE_CORE, CABLE_KEYLINE, GUIDE_ALPHA, GUIDE_WIDTH, GUIDES, LAMP_DIM_ALPHA,
    LAMP_RADIUS, LAMP_RIM, LAMPS, MINI_BOX, PLUG_RADIUS, SOCKET_OUTER, SOCKET_SHELL, SOCKET_WELL,
    TAB_BOTTOM, TAB_COLUMN_STEP, TAB_ORIGIN, TAB_PLUG, TAB_RUN_WIDTH, TAB_TOP, TEXT_LEAD,
    TEXT_TRAIL, cable, cable_curve, circle_points, companion_ink, dye_ink, guide_x, ink, lamp,
    lit_now, paper, route, sockets,
};

/// How many horizontal bands approximate the socket shell's vertical gradient
/// (Atlas `gradient(x, y - 12, x, y + 12, L, F, L)`), the way Pennant lays its
/// sheen in bands.
const SHELL_BANDS: usize = 8;

/// Everything one plate's canvas paints, as plain data.
#[derive(Clone, Copy, Debug)]
struct Scene {
    /// `C`: the cut, which with `F` picks the route.
    cut: u8,
    /// The plate's density: the expanded plate or the folded tab.
    density: Density,
    /// `F`: the form, which with `C` picks the route.
    form: u8,
}

/// The scene one plate draws from `placement`, or `None` where the workspace
/// holds every slot and there is no route to draw (H-06).
fn scene(placement: &Placement) -> Option<Scene> {
    let display = &placement.display;
    let inputs = display.commit.art.inputs?;
    Some(Scene {
        cut: inputs.cut,
        density: display.density,
        form: inputs.form,
    })
}

/// The Patchbay body inside `paint::badge`'s plate: the socket plate (or the
/// tab's 26 px box) and the words the lead leaves.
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
    let box_ = match scene(placement) {
        Some(scene) => box_.child(art(scene, metrics, reading, ink.animates)),
        None => box_,
    };
    div()
        .child(box_)
        .child(words(placement, metrics, reading, ink, plate))
        .into_any_element()
}

/// The plate's canvas inside the mask box, under `identity-patchbay`.
fn art(scene: Scene, metrics: Metrics, reading: Reading, animates: bool) -> AnyElement {
    div()
        .debug_selector(|| "identity-patchbay".into())
        .absolute()
        .size_full()
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| {
                    paint(bounds, window, &scene, metrics, reading, animates)
                },
            )
            .absolute()
            .size_full(),
        )
        .into_any_element()
}

/// The expanded plate's words — the project above the host line, in the column
/// the lead leaves — or the folded tab's line.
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
/// [`Style::Patchbay`]'s scale, at the semibold weight the measure step shapes
/// it in, so the fitted room and the painted words agree (PRD §49).
fn project_line(project: &str, reading: Reading, ink: &Ink<'_>) -> AnyElement {
    div()
        .debug_selector(|| "identity-project".into())
        .flex_none()
        .text_size(px(Style::Patchbay.project_size(ink.text_size)))
        .text_font(ink.project)
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(reading.text))
        .whitespace_nowrap()
        .child(crate::sidebar::label_text(project))
        .into_any_element()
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

/// `colour` as the opaque `rrggbbaa` value [`rgba`] paints: the palette's
/// colours are `rrggbb`, and `rgba` reads `rrggbbaa`.
fn opaque(colour: u32) -> u32 {
    with_alpha(colour, 0xff)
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
        window.paint_path(path, rgba(colour));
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
    if let Ok(path) = builder.build() {
        window.paint_path(path, rgba(colour));
    }
}

/// `colour` at `alpha` out of 255.
fn with_alpha(colour: u32, alpha: u32) -> u32 {
    ((colour & 0x00ff_ffff) << 8) | (alpha & 0xff)
}

/// A filled disc about `(cx, cy)` in the window's pixels.
fn disc(window: &mut Window, cx: f32, cy: f32, radius: f32, colour: u32) {
    fill_path(window, &circle_points(cx, cy, radius), colour);
}

/// The inks one plate paints with, decided once from the reading.
struct Inks {
    /// The study's ink (`#15171a` with 11% of the dye).
    node: u32,
    /// The study's paper (`#e4e0d5` with 18% of the dye).
    paper: u32,
    /// The dyed cable, plug and lit lamp.
    dye: u32,
    /// The companion cable and plug.
    companion: u32,
}

impl Inks {
    fn of(reading: Reading) -> Self {
        Self {
            node: ink(reading.mark),
            paper: paper(reading.mark),
            dye: dye_ink(reading),
            companion: companion_ink(reading),
        }
    }
}

/// Where one plate's study stands, in the plate's own pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Frame {
    x: f32,
    y: f32,
    u: f32,
}

impl Frame {
    /// The expanded plate: the plate's own 382 × 111 canvas, stretched as one
    /// unit per plate pixel, centred when a plate has grown for larger text
    /// (AX-02).
    fn expanded(area: Rect) -> Self {
        let u = area.width() / super::CANVAS_WIDTH;
        let sheet = super::CANVAS_HEIGHT * u;
        Self {
            x: area.left,
            y: area.top + (area.height() - sheet) / 2.,
            u,
        }
    }

    /// The folded tab: the Atlas's 28 × 28 mini canvas drawn into the 26 px art
    /// box at `mark / MINI_BOX` units per logical pixel.
    fn tab(metrics: Metrics) -> Self {
        Self {
            x: 0.,
            y: 0.,
            u: metrics.mark / MINI_BOX,
        }
    }

    fn at(self, ox: f32, oy: f32) -> Self {
        Self {
            x: self.x + ox,
            y: self.y + oy,
            ..self
        }
    }

    fn point(&self, x: f32, y: f32) -> (f32, f32) {
        (self.x + x * self.u, self.y + y * self.u)
    }
}

/// Paints the plate: the expanded socket plate or the folded tab's two runs.
fn paint(
    bounds: Bounds<Pixels>,
    window: &mut Window,
    scene: &Scene,
    metrics: Metrics,
    reading: Reading,
    animates: bool,
) {
    let (ox, oy) = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
    let (width, height) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
    let inks = Inks::of(reading);
    match scene.density {
        Density::Expanded => {
            let plate = Rect::new(
                ox - BORDER,
                oy - BORDER,
                width + 2. * BORDER,
                height + 2. * BORDER,
            );
            paint_expanded(window, Frame::expanded(plate), scene, &inks, animates);
        }
        Density::Tab => paint_tab(window, Frame::tab(metrics).at(ox, oy), scene, &inks),
    }
}

/// The expanded plate: the guide hairlines, the six sockets, the two cables,
/// the lamp strip and the stock under them all (PRD §49).
fn paint_expanded(window: &mut Window, frame: Frame, scene: &Scene, inks: &Inks, animates: bool) {
    // The plate's stock under everything.
    quad(
        window,
        frame.x,
        frame.y,
        frame.u * super::CANVAS_WIDTH,
        frame.u * super::CANVAS_HEIGHT,
        opaque(inks.paper),
    );
    // The seven hairline guides.
    for index in 0..GUIDES {
        let (x, _) = frame.point(guide_x(index), 0.);
        let (_, top) = frame.point(0., 0.);
        let (_, bottom) = frame.point(0., super::CANVAS_HEIGHT);
        stroke_path(
            window,
            &[(x, top), (x, bottom)],
            with_alpha(inks.node, GUIDE_ALPHA),
            GUIDE_WIDTH * frame.u,
        );
    }
    // The six sockets: a 14-unit ink ring, a 12-unit shell and an 8-unit well.
    for (sx, sy) in sockets() {
        let (cx, cy) = frame.point(sx, sy);
        disc(window, cx, cy, SOCKET_OUTER * frame.u, opaque(inks.node));
        shell(window, cx, cy, SOCKET_SHELL * frame.u, inks);
        disc(window, cx, cy, SOCKET_WELL * frame.u, opaque(inks.node));
    }
    // The two cables: an 8-unit ink keyline under a 5-unit core.
    for index in 0..2 {
        let (upper, lower) = cable(scene.form, scene.cut, index);
        let curve: Vec<(f32, f32)> = cable_curve(upper, lower)
            .into_iter()
            .map(|(x, y)| frame.point(x, y))
            .collect();
        let core = if index == 0 { inks.dye } else { inks.companion };
        stroke_path(window, &curve, opaque(inks.node), CABLE_KEYLINE * frame.u);
        stroke_path(window, &curve, opaque(core), CABLE_CORE * frame.u);
        for (x, y) in [(upper, super::SOCKET_Y[0]), (lower, super::SOCKET_Y[1])] {
            let (px_, py_) = frame.point(x, y);
            disc(window, px_, py_, PLUG_RADIUS * frame.u, opaque(core));
        }
    }
    // The lamp strip: one lamp lit in the dye, the rest in the ink dimmed, each
    // rimmed in the ink.
    let lit = lit_now(animates, scene.density);
    for index in 0..LAMPS {
        let (lx, ly) = lamp(index);
        let (cx, cy) = frame.point(lx, ly);
        let colour = if lit == Some(index) {
            opaque(inks.dye)
        } else {
            with_alpha(inks.node, LAMP_DIM_ALPHA)
        };
        disc(window, cx, cy, LAMP_RADIUS * frame.u, colour);
        let rim = circle_points(cx, cy, LAMP_RADIUS * frame.u);
        stroke_path(window, &rim, opaque(inks.node), LAMP_RIM * frame.u);
    }
}

/// The socket's 12-unit shell: the Atlas's vertical gradient `L → F → L` laid
/// in [`SHELL_BANDS`] horizontal bands across the disc.
fn shell(window: &mut Window, cx: f32, cy: f32, radius: f32, inks: &Inks) {
    let band = 2. * radius / SHELL_BANDS as f32;
    for index in 0..SHELL_BANDS {
        let top = -radius + band * index as f32;
        let middle = top + band / 2.;
        let half = (radius * radius - middle * middle).max(0.).sqrt();
        if half <= 0. {
            continue;
        }
        // The gradient's stops: the light at both edges and the ink in the
        // middle (Atlas `gradient(x, y - 12, x, y + 12, L, F, L)`).
        let share = (middle.abs() / radius).clamp(0., 1.);
        let colour = palette_mix(inks.node, inks.paper, share);
        quad(
            window,
            cx - half,
            cy + top,
            2. * half,
            band + 0.5,
            opaque(colour),
        );
    }
}

/// `from` mixed `share` of the way to `to`.
fn palette_mix(from: u32, to: u32, share: f32) -> u32 {
    palette::blend(from, to, share.clamp(0., 1.))
}

/// The folded tab: two straight runs from `(4 + 10·upper, 4)` to
/// `(4 + 10·lower, 24)` with 3.6-unit plugs (Atlas mini `case 8`).
fn paint_tab(window: &mut Window, frame: Frame, scene: &Scene, inks: &Inks) {
    let row = route(scene.form, scene.cut);
    for index in 0..2 {
        let (upper, lower) = if index == 0 {
            (row[0], row[1])
        } else {
            (row[2], row[3])
        };
        let (ux, uy) = frame.point(TAB_ORIGIN + TAB_COLUMN_STEP * f32::from(upper), TAB_TOP);
        let (dx, dy) = frame.point(TAB_ORIGIN + TAB_COLUMN_STEP * f32::from(lower), TAB_BOTTOM);
        stroke_path(
            window,
            &[(ux, uy), (dx, dy)],
            opaque(inks.node),
            TAB_RUN_WIDTH * frame.u,
        );
        disc(window, ux, uy, TAB_PLUG * frame.u, opaque(inks.dye));
        disc(window, dx, dy, TAB_PLUG * frame.u, opaque(inks.companion));
    }
}
