// ABOUTME: Waterfall's painter: the 122 frequency columns of the reserved strip and the five meter marks.
// ABOUTME: Holds GPUI types and decides no colour, size, form or motion: its caller brings all four.

//! Treatment 10's painted plate (PRD §35), inside [`super`]'s constants: the
//! expanded plate's spectrum — the columns of separate horizontal segments in
//! the reserved strip, each lit from the ramp or, under the playhead, in the
//! pale ink — and the five meter marks beside the heading, plus the folded
//! tab's 12 columns in the pale ink.
//!
//! Every colour comes from [`palette`](super::super::palette) through the
//! [`Reading`](super::super::palette::Reading), every segment from
//! [`super::spectrum`], every meter from [`super::meter`], and every size from
//! the supermodule's constants: this module chooses none of them.

use gpui::{
    AnyElement, Bounds, FontWeight, Pixels, Window, canvas, div, fill, point, prelude::*, px, rgb,
    rgba, size,
};
use spaceport_widgets::fonts::StyledFont;

use super::super::display::{Density, Metrics, Style};
use super::super::measure::{Placement, Rect};
use super::super::paint::Ink;
use super::super::palette::Reading;
use super::{
    BORDER, COLUMNS, Frame, METERS, SEGMENTS, TEXT_LEAD, TEXT_TRAIL, meter, meter_rect, normalized,
    on_playhead, pale, phase, segment_rect, spectrum, step_ink, title_height,
};

/// Everything one plate's canvas paints, as plain data.
#[derive(Clone, Debug)]
struct Scene {
    /// The plate's density: the expanded spectrum or the tab's 12 columns.
    density: Density,
    /// `F`: the profile, which the lit meter mark follows.
    form: u8,
    /// The playhead's phase, frozen at zero where the plate may not move and
    /// never read in the folded tab.
    phase: f32,
    /// Every segment the plate lights, in column order.
    segments: Vec<super::Segment>,
}

/// The scene one plate draws from `ink`, or `None` where the workspace holds
/// every slot and there is no spectrum to draw (H-06).
fn scene(placement: &Placement, ink: &Ink<'_>) -> Option<Scene> {
    let display = &placement.display;
    let inputs = display.commit.art.inputs?;
    let density = display.density;
    Some(Scene {
        density,
        form: inputs.form,
        phase: match density {
            Density::Expanded => phase(ink.animates),
            Density::Tab => 0.,
        },
        segments: spectrum(inputs.form, inputs.cut, inputs.detail, density),
    })
}

/// The Waterfall body inside `paint::badge`'s plate: the spectrum's canvas (or
/// the tab's 26 px box) and the words the lead leaves.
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

/// The spectrum's canvas inside the mask box, under `identity-waterfall`.
fn art(scene: Scene, metrics: Metrics, reading: Reading) -> AnyElement {
    div()
        .debug_selector(|| "identity-waterfall".into())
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

/// The expanded plate's words — the project above the host line, in the area
/// the reserved strip leaves — or the folded tab's line, in the column the lead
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
    let height = match display.density {
        Density::Expanded => title_height(rect.width(), rect.height()),
        Density::Tab => rect.height(),
    };
    div()
        .absolute()
        .left(px(rect.left - plate.left))
        .top(px(rect.top - plate.top))
        .w(px(rect.width()))
        .h(px(height))
        .flex()
        .items_center()
        .pl(px(lead))
        .pr(px(trail))
        .child(column)
        .into_any_element()
}

/// The expanded plate's project line: the configured project face at
/// [`Style::Waterfall`]'s scale, at the semibold weight the measure step
/// shapes it in, so the fitted room and the painted words agree (PRD §35).
fn project_line(project: &str, reading: Reading, ink: &Ink<'_>) -> AnyElement {
    div()
        .debug_selector(|| "identity-project".into())
        .flex_none()
        .text_size(px(Style::Waterfall.project_size(ink.text_size)))
        .text_font(ink.project)
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(reading.text))
        .whitespace_nowrap()
        .child(crate::sidebar::label_text(project))
        .into_any_element()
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

/// Paints the spectrum: the columns in the reserved strip and, on the expanded
/// plate only, the five meter marks beside the heading. The canvas draws the
/// plate's inner box, so the plate's own frame is one border wider on every
/// side.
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
            paint_expanded(window, plate, Frame::expanded(plate), scene, reading);
        }
        Density::Tab => paint_tab(window, Frame::tab(metrics).at(ox, oy), scene, reading),
    }
}

/// The expanded spectrum: every segment in the reserved strip, each in its
/// ramp ink or the pale ink where the playhead crosses it, then the five meter
/// marks with the `F`-th in the soft ink (PRD §35).
fn paint_expanded(window: &mut Window, plate: Rect, frame: Frame, scene: &Scene, reading: Reading) {
    let ramp: [u32; SEGMENTS] = std::array::from_fn(|step| step_ink(step, reading));
    let pale_ink = pale(reading);
    for segment in &scene.segments {
        let (x, y, width, height) = segment_rect(segment, scene.density);
        let (left, top) = frame.band(plate, x, y);
        let colour = if on_playhead(scene.phase, normalized(segment.column, COLUMNS)) {
            pale_ink
        } else {
            ramp[segment.step]
        };
        quad(
            window,
            left,
            top,
            width * frame.ux,
            height * frame.uy,
            with_alpha(colour, 0xff),
        );
    }
    for index in 0..METERS {
        let (x, y, width, height) = meter_rect(index);
        let (left, top) = frame.point(x, y);
        let (colour, alpha) = meter(index, scene.form, reading);
        quad(
            window,
            left,
            top,
            width * frame.ux,
            height * frame.uy,
            with_alpha(colour, alpha),
        );
    }
}

/// The folded tab's 12 columns in the sheet's mini canvas, all in the pale ink
/// with no meters and no playhead (PRD §35).
fn paint_tab(window: &mut Window, frame: Frame, scene: &Scene, reading: Reading) {
    let ink = with_alpha(pale(reading), 0xff);
    for segment in &scene.segments {
        let (x, y, width, height) = segment_rect(segment, scene.density);
        let (left, top) = frame.point(x, y);
        quad(window, left, top, width * frame.ux, height * frame.uy, ink);
    }
}
