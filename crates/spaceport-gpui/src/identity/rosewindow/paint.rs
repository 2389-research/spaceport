// ABOUTME: Rose Window's painter: the disc, the sectors' facets and lead lines, the spokes, the boss and the folded rosette.
// ABOUTME: Holds GPUI types and decides no colour, size, form or motion: its caller brings all four.

//! Treatment 14's painted plate (PRD §39), inside [`super`]'s constants: the
//! 50-unit disc at (57, 54), `F`'s sectors split into two lead-lined facets
//! each, the leadwork spokes in the light ink with their deep outline, `C`'s
//! boss with its opening or band, and the folded tab's rosette with its own
//! spokes, boss and rings.
//!
//! Every colour comes from [`palette`](super::super::palette) through the
//! [`Reading`](super::super::palette::Reading), every polygon from [`super`]'s
//! functions and every size from the supermodule's geometry: this module
//! chooses none of them. The `q = 1` facet brightness is the only thing that
//! reads a clock, through [`super::phase`], which stands at phase zero where
//! the plate may not animate; the folded tab reads no clock.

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
    BORDER, CENTRE, DISC_RADIUS, DISC_STROKE, Frame, HOLLOW_OPENING, OUTER_BAND, OUTER_BAND_STROKE,
    QUAD_LEAD, SPOKE_HIGH, SPOKE_LOW, SPOKE_STROKE, TAB_BAND, TAB_BAND_STROKE, TAB_BOSS,
    TAB_BOSS_STROKE, TAB_DISC, TAB_DISC_STROKE, TAB_OPENING, TAB_SPOKE_HIGH, TAB_SPOKE_LOW,
    TAB_SPOKE_REACH, TAB_SPOKE_START, TAB_SPOKE_STROKE, TEXT_LEAD, TEXT_TRAIL, TRIANGLE_LEAD,
    boss_radius, clamped_cut, deep, facet_ink, facets, light, phase, quad, spokes, tab_spoke_inks,
    triangle,
};

/// How many points a disc is sampled into, as Ex Libris and Cassette sample
/// theirs.
pub(crate) const CIRCLE_SAMPLES: usize = 64;

/// Everything one plate's canvas paints, as plain data.
#[derive(Clone, Copy, Debug)]
struct Scene {
    /// `C`: the boss radius, opening, band or the folded polarity.
    cut: u8,
    /// The plate's density: the expanded rosette or the folded tab's.
    density: Density,
    /// `F`: the sector count and the shift.
    form: u8,
    /// The facet clock in radians: the expanded plate's clock, zero at rest and
    /// never read in the folded tab.
    phase: f32,
}

/// The scene one plate draws from `ink`, or `None` where the workspace holds
/// every slot and there is no rosette to draw (H-06).
fn scene(placement: &Placement, ink: &Ink<'_>) -> Option<Scene> {
    let display = &placement.display;
    let inputs = display.commit.art.inputs?;
    let density = display.density;
    Some(Scene {
        cut: inputs.cut,
        density,
        form: inputs.form,
        phase: match density {
            Density::Expanded => phase(ink.animates),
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
/// `identity-rosewindow` on the expanded plate and `identity-rosewindow-tab`
/// on the folded tab, so a proof reads one canvas and never the other.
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
    // The badge's 1 px border shifts absolute children inward; the atlas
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
/// [`Style::RoseWindow`]'s scale, at the semibold weight the measure step
/// shapes it in, on the single line the Atlas `.t13 .project` (`8.4cqw/1`)
/// states so a grown plate keeps its words inside (AX-02).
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
fn fill_sheet(window: &mut Window, frame: &Frame, points: &[(f32, f32)], colour: u32) {
    let placed: Vec<(f32, f32)> = points.iter().map(|&(x, y)| frame.point(x, y)).collect();
    fill_points(window, &placed, colour);
}

/// A sheet polygon through `frame`, stroked closed in `colour` at `width`.
fn stroke_sheet(
    window: &mut Window,
    frame: &Frame,
    points: &[(f32, f32)],
    colour: u32,
    width: f32,
) {
    let placed: Vec<(f32, f32)> = points.iter().map(|&(x, y)| frame.point(x, y)).collect();
    stroke_points(window, &placed, colour, width);
}

/// A circle about `centre` in the sheet's canvas, sampled [`CIRCLE_SAMPLES`]
/// times from angle zero.
pub(crate) fn circle(centre: (f32, f32), radius: f32) -> Vec<(f32, f32)> {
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
fn fill_disc(window: &mut Window, frame: &Frame, centre: (f32, f32), radius: f32, colour: u32) {
    fill_sheet(window, frame, &circle(centre, radius), colour);
}

/// Strokes a disc of `radius` about `centre` in the sheet's canvas, in `colour`
/// at `width`.
fn stroke_disc(
    window: &mut Window,
    frame: &Frame,
    centre: (f32, f32),
    radius: f32,
    colour: u32,
    width: f32,
) {
    stroke_sheet(window, frame, &circle(centre, radius), colour, width);
}

/// Paints the plate: the expanded rosette or the folded tab's rosette (PRD
/// §39).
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

/// The disc, its two lead-lined facets per sector, the spokes and the boss
/// (Atlas `device()` block, `k === 13`).
fn paint_rosette(window: &mut Window, frame: &Frame, scene: &Scene, reading: Reading) {
    let deep_ink = deep(reading);
    let light_ink = light(reading);
    fill_disc(window, frame, CENTRE, DISC_RADIUS, deep_ink);
    stroke_disc(
        window,
        frame,
        CENTRE,
        DISC_RADIUS,
        light_ink,
        DISC_STROKE * frame.ux,
    );
    for facet in facets(scene.form) {
        let (quad_ink, triangle_ink) = facet_ink(facet, scene.phase, reading);
        let quad_points = quad(facet);
        fill_sheet(window, frame, &quad_points, quad_ink);
        stroke_sheet(
            window,
            frame,
            &quad_points,
            reading.ground,
            QUAD_LEAD * frame.ux,
        );
        let triangle_points = triangle(facet);
        fill_sheet(window, frame, &triangle_points, triangle_ink);
        stroke_sheet(
            window,
            frame,
            &triangle_points,
            reading.ground,
            TRIANGLE_LEAD * frame.ux,
        );
    }
}

/// The expanded plate: the rosette, the leadwork spokes (10 and 21 units from
/// angle zero), `C`'s boss and its opening or band.
fn paint_expanded(window: &mut Window, frame: Frame, scene: &Scene, reading: Reading) {
    paint_rosette(window, &frame, scene, reading);
    let light_ink = light(reading);
    let deep_ink = deep(reading);
    let leads = spokes(scene.form, SPOKE_LOW, SPOKE_HIGH, 0., CENTRE);
    fill_sheet(window, &frame, &leads, light_ink);
    stroke_sheet(window, &frame, &leads, deep_ink, SPOKE_STROKE * frame.ux);
    fill_disc(window, &frame, CENTRE, boss_radius(scene.cut), deep_ink);
    match clamped_cut(scene.cut) {
        2 => fill_disc(window, &frame, CENTRE, HOLLOW_OPENING, light_ink),
        3 => stroke_disc(
            window,
            &frame,
            CENTRE,
            OUTER_BAND,
            light_ink,
            OUTER_BAND_STROKE * frame.ux,
        ),
        _ => {}
    }
}

/// The folded tab's rosette at rest: the same disc and facets (read at phase
/// zero), the general spokes at their 28-unit reach, the boss and its cut,
/// then the tab's own `spokes(57,54,n,14,38,−1.57)` in the polarity `C`
/// picks, its 15-unit boss for `C` 1, 19-unit disc for `C` 2 and 44-unit ring
/// for `C` 3 (Atlas mini `device()` block, `k === 13`).
fn paint_tab(window: &mut Window, frame: Frame, scene: &Scene, reading: Reading) {
    paint_rosette(window, &frame, scene, reading);
    let deep_ink = deep(reading);
    let light_ink = light(reading);
    let leads = spokes(scene.form, SPOKE_LOW, TAB_SPOKE_REACH, 0., CENTRE);
    fill_sheet(window, &frame, &leads, light_ink);
    stroke_sheet(window, &frame, &leads, deep_ink, SPOKE_STROKE * frame.ux);
    fill_disc(window, &frame, CENTRE, boss_radius(scene.cut), deep_ink);
    match clamped_cut(scene.cut) {
        2 => fill_disc(window, &frame, CENTRE, HOLLOW_OPENING, light_ink),
        3 => stroke_disc(
            window,
            &frame,
            CENTRE,
            OUTER_BAND,
            light_ink,
            OUTER_BAND_STROKE * frame.ux,
        ),
        _ => {}
    }
    let (fill, stroke) = tab_spoke_inks(scene.cut, reading);
    let own = spokes(
        scene.form,
        TAB_SPOKE_LOW,
        TAB_SPOKE_HIGH,
        TAB_SPOKE_START,
        CENTRE,
    );
    fill_sheet(window, &frame, &own, fill);
    stroke_sheet(window, &frame, &own, stroke, TAB_SPOKE_STROKE * frame.ux);
    match clamped_cut(scene.cut) {
        1 => {
            fill_disc(window, &frame, CENTRE, TAB_BOSS, deep_ink);
            stroke_disc(
                window,
                &frame,
                CENTRE,
                TAB_BOSS,
                light_ink,
                TAB_BOSS_STROKE * frame.ux,
            );
        }
        2 => {
            fill_disc(window, &frame, CENTRE, TAB_DISC, light_ink);
            stroke_disc(
                window,
                &frame,
                CENTRE,
                TAB_DISC,
                deep_ink,
                TAB_DISC_STROKE * frame.ux,
            );
            fill_disc(window, &frame, CENTRE, TAB_OPENING, deep_ink);
        }
        3 => stroke_disc(
            window,
            &frame,
            CENTRE,
            TAB_BAND,
            light_ink,
            TAB_BAND_STROKE * frame.ux,
        ),
        _ => {}
    }
}
