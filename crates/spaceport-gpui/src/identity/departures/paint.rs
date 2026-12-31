// ABOUTME: Departures' painter: the flap cells, the housing, the arrow and the six lamps on the board.
// ABOUTME: Holds GPUI types and decides no colour, size, form or motion: its caller brings all four.

//! Treatment 09's painted board (PRD §34), inside [`super`]'s constants: the
//! expanded plate's art canvas — the arrow's housing, the arrow and six lamps
//! with only the lit one at full alpha — and the folded tab's 26 px box with
//! its single split line, plus the project's flap cells above the host rail.
//!
//! Every colour comes from [`palette`](super::super::palette) through the
//! [`Reading`](super::super::palette::Reading), every form from
//! [`super::direction`] and [`super::housing`], and every size from the
//! supermodule's constants: this module chooses none of them.

use gpui::{
    AnyElement, Bounds, Corners, FontWeight, PathBuilder, Pixels, Window, canvas, div, fill, point,
    prelude::*, px, rgb, rgba, size,
};
use spaceport_widgets::fonts::StyledFont;

use super::super::display::Density;
use super::super::measure::{Placement, Rect};
use super::super::paint::Ink;
use super::super::palette::Reading;
use super::{
    ARROW_REACH, ARROW_STROKE, BORDER, CELL_GAP, CELL_RADIUS, CELL_SPLIT_BOTTOM, CELL_SPLIT_TOP,
    CELL_WIDTH, Frame, HOUSING_CENTRE, HOUSING_RADIUS, LAMP_ALPHA, LAMPS, LIT_ALPHA, Metrics,
    Shape, TAB_ARROW_REACH, TAB_ARROW_STROKE, TAB_BOX, TAB_CENTRE, TAB_FLAP, TAB_FLAP_ALPHA,
    TAB_RADIUS, TAB_SPLIT, TEXT_LEAD, TEXT_TRAIL, cell_bottom, cell_height, cell_split,
    cell_text_size, cell_top, cells, clamped_cut, direction, flap_ink, housing, lamp_rect,
    placed_strokes, reversed, soft,
};

/// How many points a housing disc is sampled into.
const DISC_SAMPLES: usize = 40;

/// Everything one plate's canvas paints, as plain data.
#[derive(Clone, Copy, Debug)]
struct Scene {
    /// `C`: the housing and the arrow's ink over it.
    cut: u8,
    /// The plate's density: the expanded board or the tab's departure box.
    density: Density,
    /// `F`: the arrow's direction.
    form: u8,
    /// The lamp lit now, frozen at the first where the plate may not animate.
    lit: usize,
}

/// The scene one plate draws from `ink`, or `None` where the workspace holds
/// every slot and there is no arrow or housing to draw (H-06).
fn scene(placement: &Placement, ink: &Ink<'_>) -> Option<Scene> {
    let display = &placement.display;
    let inputs = display.commit.art.inputs?;
    Some(Scene {
        cut: inputs.cut,
        density: display.density,
        form: inputs.form,
        lit: super::lit(ink.animates),
    })
}

/// The Departures body inside `paint::badge`'s plate: the board's canvas (or
/// the tab's 26 px departure box) and the words the lead leaves.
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

/// The board's canvas inside the mask box, under `identity-departures`.
fn art(scene: Scene, metrics: Metrics, reading: Reading) -> AnyElement {
    div()
        .debug_selector(|| "identity-departures".into())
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

/// The expanded plate's words — the project's flap cells above the host rail —
/// or the folded tab's line, in the column the lead leaves.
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
            .child(flaps(project, reading, ink))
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

/// The project set on the board: one fixed cell per uppercased character, each
/// with the sheet's two halves and dark split and its glyph centred in the cell
/// (PRD §34: "set the project in fixed uppercase cells with a horizontal
/// split").
fn flaps(project: &str, reading: Reading, ink: &Ink<'_>) -> AnyElement {
    let size = cell_text_size(ink.text_size);
    let height = cell_height(size);
    let painted = flap_ink(reading);
    let cells = cells(project).into_iter().map(|ch| {
        let glyph = ch.to_string();
        div()
            .debug_selector(|| "identity-flap".into())
            .relative()
            .flex_none()
            .w(px(CELL_WIDTH))
            .h(px(height))
            .overflow_hidden()
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, _, window, _| paint_flap(bounds, window, reading),
                )
                .absolute()
                .size_full(),
            )
            .child(
                div()
                    .absolute()
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(px(size))
                    .text_font(ink.project)
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(painted))
                    .whitespace_nowrap()
                    .child(crate::sidebar::label_text(&glyph)),
            )
            .into_any_element()
    });
    div()
        .debug_selector(|| "identity-project".into())
        .flex()
        .items_center()
        .gap(px(CELL_GAP))
        .children(cells)
        .into_any_element()
}

/// The corners a flap's quad rounds: its upper half the top two corners, its
/// lower half the bottom two (Atlas `.flap span { border-radius: 3px }`).
#[derive(Clone, Copy)]
enum Round {
    Bottom,
    Top,
}

/// The corners one flap quad rounds.
fn corners(round: Round) -> Corners<Pixels> {
    let radius = px(CELL_RADIUS);
    let none = px(0.);
    match round {
        Round::Top => Corners {
            bottom_left: none,
            bottom_right: none,
            top_left: radius,
            top_right: radius,
        },
        Round::Bottom => Corners {
            bottom_left: radius,
            bottom_right: radius,
            top_left: none,
            top_right: none,
        },
    }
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
    if let Ok(path) = builder.build() {
        window.paint_path(path, rgb(colour));
    }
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

/// Paints the flap's two halves and the dark split between them over the
/// plate's ground, with the cell's 3 px corners (Atlas `.flap span`; PRD §34).
fn paint_flap(bounds: Bounds<Pixels>, window: &mut Window, reading: Reading) {
    let (ox, oy) = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
    let (width, height) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
    let top = height * CELL_SPLIT_TOP;
    let bottom = height * CELL_SPLIT_BOTTOM;
    let mut band = |y: f32, band_height: f32, colour: u32, round: Option<Round>| {
        if band_height <= 0. || width <= 0. {
            return;
        }
        let bounds = Bounds::new(point(px(ox), px(y)), size(px(width), px(band_height)));
        let painted = fill(bounds, rgba(with_alpha(colour, 0xff)));
        let painted = match round {
            Some(round) => painted.corner_radii(corners(round)),
            None => painted,
        };
        window.paint_quad(painted);
    };
    band(oy, top, cell_top(reading.ground), Some(Round::Top));
    band(oy + top, bottom - top, cell_split(reading.ground), None);
    band(
        oy + bottom,
        height - bottom,
        cell_bottom(reading.ground),
        Some(Round::Bottom),
    );
}

/// Fills one housing shape through `frame` in `colour`.
fn fill_shape(window: &mut Window, frame: Frame, shape: &Shape, colour: u32) {
    match *shape {
        Shape::Disc { centre, radius } => {
            let points: Vec<(f32, f32)> = (0..DISC_SAMPLES)
                .map(|step| {
                    let turn = std::f32::consts::TAU * step as f32 / DISC_SAMPLES as f32;
                    frame.point(
                        centre.0 + radius * turn.cos(),
                        centre.1 + radius * turn.sin(),
                    )
                })
                .collect();
            fill_path(window, &points, colour);
        }
        Shape::Rect {
            x,
            y,
            width,
            height,
        } => {
            let (left, top) = frame.point(x, y);
            quad(
                window,
                left,
                top,
                width * frame.ux,
                height * frame.uy,
                with_alpha(colour, 0xff),
            );
        }
    }
}

/// Strokes the arrow's shaft and its two head strokes through `frame`: the
/// shaft and head of [`direction(form)`] around `centre` at `reach`, in
/// `colour` at `width`.
fn stroke_arrow(
    window: &mut Window,
    frame: Frame,
    form: u8,
    centre: (f32, f32),
    reach: f32,
    colour: u32,
    width: f32,
) {
    for stroke in placed_strokes(direction(form), centre, reach) {
        let points: Vec<(f32, f32)> = stroke.iter().map(|&(x, y)| frame.point(x, y)).collect();
        stroke_path(window, &points, colour, width);
    }
}

/// Paints the board: the expanded device — housing, arrow and six lamps — or
/// the folded tab's departure box with its single split line (PRD §34).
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

/// The ink the arrow takes over `C`'s housing: the plate's ground over a filled
/// round or square housing, the soft ink over a bare flap and between the rails
/// (PRD §34: "reverse arrow ink over filled housings").
fn arrow_ink(cut: u8, reading: Reading) -> u32 {
    if reversed(cut) {
        reading.ground
    } else {
        soft(reading)
    }
}

/// The expanded board's device: the housing and arrow, then the six lamps with
/// only `scene.lit` at full alpha (PRD §34).
fn paint_expanded(window: &mut Window, frame: Frame, scene: &Scene, reading: Reading) {
    let metal = soft(reading);
    for shape in housing(scene.cut, HOUSING_CENTRE, HOUSING_RADIUS) {
        fill_shape(window, frame, &shape, metal);
    }
    stroke_arrow(
        window,
        frame,
        scene.form,
        HOUSING_CENTRE,
        ARROW_REACH,
        arrow_ink(scene.cut, reading),
        ARROW_STROKE * frame.ux,
    );
    for index in 0..LAMPS {
        let (x, y, width, height) = lamp_rect(index);
        let alpha = if index == scene.lit {
            LIT_ALPHA
        } else {
            LAMP_ALPHA
        };
        let (left, top) = frame.point(x, y);
        quad(
            window,
            left,
            top,
            width * frame.ux,
            height * frame.uy,
            with_alpha(metal, alpha),
        );
    }
}

/// The folded tab's departure box: the bare flap's tile where `C` draws no
/// housing, the housing and arrow, then the single split line across the whole
/// box in the plate's ground (PRD §34).
fn paint_tab(window: &mut Window, frame: Frame, scene: &Scene, reading: Reading) {
    if clamped_cut(scene.cut) == 0 {
        let (x, y, width, height) = TAB_FLAP;
        let (left, top) = frame.point(x, y);
        quad(
            window,
            left,
            top,
            width * frame.ux,
            height * frame.uy,
            with_alpha(0xffffff, TAB_FLAP_ALPHA),
        );
    }
    let metal = soft(reading);
    for shape in housing(scene.cut, TAB_CENTRE, TAB_RADIUS) {
        fill_shape(window, frame, &shape, metal);
    }
    stroke_arrow(
        window,
        frame,
        scene.form,
        TAB_CENTRE,
        TAB_ARROW_REACH,
        arrow_ink(scene.cut, reading),
        TAB_ARROW_STROKE * frame.ux,
    );
    let (top, bottom) = TAB_SPLIT;
    let (left, y) = frame.point(0., top);
    quad(
        window,
        left,
        y,
        TAB_BOX * frame.ux,
        (bottom - top) * frame.uy,
        with_alpha(reading.ground, 0xff),
    );
}
