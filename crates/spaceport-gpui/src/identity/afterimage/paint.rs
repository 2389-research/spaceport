// ABOUTME: Afterimage's painter: the warped checker field, its opaque pill nameplate, the centred host and project/ordinal lines and the folded checker.
// ABOUTME: Holds GPUI types and decides no colour, size, form or motion: its caller brings all four.

//! Treatment 20's painted plate (PRD §45, Atlas `volumeArt` `ix = 4`), inside
//! [`super`]'s constants: the warped dark checks clipped to the 48/5 px rounded
//! plate, the 240 × 84 opaque paper pill at (14, 12) over the checks, the host
//! centred at x = 132 above the `project / ordinal` line, and the folded tab's
//! rotated checker clipped to the 28 × 28 box.
//!
//! Every colour comes from [`palette`](super::super::palette) through the
//! [`Reading`](super::super::palette::Reading), the Atlas `volumeInk` ink
//! through [`check_ink`], every warp and checker polygon from [`super`] and
//! every size from the supermodule's geometry: this module chooses none of
//! them. The expanded field is the only thing that reads a clock, through
//! [`super::phase`], which stands at phase zero where the plate may not
//! animate; the folded tab draws the fixed phase-zero checker.

use gpui::{
    AnyElement, Bounds, Corners, FontWeight, PathBuilder, Pixels, Window, canvas, div, fill, point,
    prelude::*, px, rgb, rgba, size,
};
use spaceport_settings::ColorMode;
use spaceport_widgets::fonts::StyledFont;

use super::super::display::{Density, Metrics, Role, Style};
use super::super::measure::{Placement, Rect};
use super::super::paint::{Ink, role_colour, selector};
use super::super::palette::Reading;
use super::{
    BORDER, Frame, LINE_MAX_WIDTH, NAMEPLATE_RADIUS, SEPARATOR, TAB_BOX, TEXT_LEAD, check_ink,
    host_size, hue, nameplate_box, phase, plate_checks, tab_checks,
};

/// Everything one plate's canvas paints, as plain data.
#[derive(Clone, Copy, Debug)]
struct Scene {
    /// `C`: the horizontal amplitude, the shear and the folded rotation.
    cut: u8,
    /// The plate's density: the expanded checker field or the folded tab's
    /// checker.
    density: Density,
    /// `F`: the tile size, the vertical sign and phase offset and the folded
    /// cell count.
    form: u8,
    /// The field's phase in radians: the expanded plate's clock, zero at rest
    /// and never read in the folded tab.
    phase: f32,
}

/// The scene one plate draws from `ink`, or `None` where the workspace holds
/// every slot and there are no checks to draw (H-06).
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

/// The Afterimage body inside `paint::badge`'s plate: the checker canvas (or
/// the tab's 28 px checker box) and the words the lead leaves.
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

/// The checker canvas inside the mask box, under the density's own selector:
/// `identity-afterimage` on the expanded plate and `identity-afterimage-tab` on
/// the folded tab, so a proof reads one canvas and never the other.
fn art(scene: Scene, metrics: Metrics, reading: Reading, ink: &Ink<'_>) -> AnyElement {
    let selector = match scene.density {
        Density::Expanded => "identity-afterimage",
        Density::Tab => "identity-afterimage-tab",
    };
    let mode = ink.color_mode;
    let tint = hue(ink.tint, ink.theme.primary());
    div()
        .debug_selector(move || selector.into())
        .absolute()
        .size_full()
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| {
                    paint(bounds, window, &scene, metrics, reading, mode, tint)
                },
            )
            .absolute()
            .size_full(),
        )
        .into_any_element()
}

/// The expanded plate's words — the oversized host centred above the
/// `project / ordinal` line inside the pill — or the folded tab's line in the
/// column the checker box leaves.
fn words(
    placement: &Placement,
    metrics: Metrics,
    reading: Reading,
    ink: &Ink<'_>,
    plate: Rect,
) -> AnyElement {
    let display = &placement.display;
    let rect = placement.rect;
    let origin = div()
        .absolute()
        .left(px(rect.left - plate.left - BORDER))
        .top(px(rect.top - plate.top - BORDER))
        .w(px(rect.width()))
        .h(px(rect.height()));
    match display.density {
        Density::Expanded => {
            let nameplate = nameplate_box(rect);
            let top = nameplate.top - rect.top;
            let mut lines: Vec<AnyElement> = Vec::with_capacity(2);
            if let Some(host) = display.line.iter().find(|part| part.role == Role::Host) {
                lines.push(host_line(host, reading, ink));
            }
            let mut lower: Vec<AnyElement> = Vec::with_capacity(3);
            let ordinal = display.line.iter().find(|part| part.role == Role::Ordinal);
            if let Some(project) = &display.project {
                lower.push(project_line(project, reading, ink));
            }
            if display.project.is_some() && ordinal.is_some() {
                lower.push(separator_line(reading, ink));
            }
            if let Some(ordinal) = ordinal {
                lower.push(ordinal_line(ordinal, reading, ink));
            }
            if !lower.is_empty() {
                lines.push(
                    div()
                        .flex()
                        .items_center()
                        .children(lower)
                        .into_any_element(),
                );
            }
            origin
                .child(
                    div()
                        .absolute()
                        .left(px(TEXT_LEAD))
                        .top(px(top))
                        .w(px(LINE_MAX_WIDTH))
                        .h(px(nameplate.height()))
                        .flex()
                        .flex_col()
                        .items_center()
                        .justify_center()
                        .gap(px(metrics.gap))
                        .children(lines),
                )
                .into_any_element()
        }
        Density::Tab => {
            let line =
                div()
                    .flex()
                    .items_center()
                    .gap(px(metrics.gap))
                    .children(display.line.iter().map(|part| {
                        super::super::paint::part_of(part.role, &part.shaped(), reading, ink)
                    }));
            origin
                .flex()
                .items_center()
                .pl(px(metrics.inset + metrics.mark + metrics.mark_gap))
                .pr(px(metrics.inset))
                .child(line)
                .into_any_element()
        }
    }
}

/// The expanded plate's oversized host, centred on x = 132 inside the pill and
/// fitted to the Atlas 188 px maximum width (AX-02).
fn host_line(part: &super::super::display::Part, reading: Reading, ink: &Ink<'_>) -> AnyElement {
    let size = host_size(ink.text_size);
    let content = part.shaped();
    div()
        .debug_selector(|| selector(Role::Host).into())
        .flex_none()
        .text_size(px(size))
        .line_height(px(size))
        .text_font(ink.mono)
        .font_weight(crate::config::font_for(ink.mono).weight)
        .text_color(rgb(role_colour(Role::Host, reading)))
        .whitespace_nowrap()
        .child(crate::sidebar::label_text(&content))
        .into_any_element()
}

/// The expanded plate's project word on the lower line, in the configured
/// project face at the body's own size and semibold weight, one line high so
/// the fitted room and the painted words agree (AX-02).
fn project_line(project: &str, reading: Reading, ink: &Ink<'_>) -> AnyElement {
    let size = Style::Afterimage.project_size(ink.text_size);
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

/// The `" / "` between the project and the ordinal on the lower line, shaped in
/// the monospaced face the measure step reserves room for.
fn separator_line(reading: Reading, ink: &Ink<'_>) -> AnyElement {
    let size = Style::Afterimage.project_size(ink.text_size);
    div()
        .flex_none()
        .text_size(px(size))
        .line_height(px(size))
        .text_font(ink.mono)
        .font_weight(crate::config::font_for(ink.mono).weight)
        .text_color(rgb(role_colour(Role::Ordinal, reading)))
        .whitespace_nowrap()
        .child(crate::sidebar::label_text(SEPARATOR))
        .into_any_element()
}

/// The ordinal on the lower line: the display's literal `#n` at the project
/// size in the monospaced face, never elided.
fn ordinal_line(part: &super::super::display::Part, reading: Reading, ink: &Ink<'_>) -> AnyElement {
    let role = part.role;
    let size = Style::Afterimage.project_size(ink.text_size);
    let content = part.shaped();
    div()
        .debug_selector(move || selector(role).into())
        .flex_none()
        .text_size(px(size))
        .line_height(px(size))
        .text_font(ink.mono)
        .font_weight(crate::config::font_for(ink.mono).weight)
        .text_color(rgb(role_colour(Role::Ordinal, reading)))
        .whitespace_nowrap()
        .child(crate::sidebar::label_text(&content))
        .into_any_element()
}

/// `colour` as the `rrggbbaa` value [`rgba`] paints at `alpha` out of 255.
fn with_alpha(colour: u32, alpha: u32) -> u32 {
    (colour << 8) | (alpha & 0xff)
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

/// The opaque rounded paper pill over the checks: `bevel(14, 12, 240, 84, P)`
/// at radius 42.
fn paint_nameplate(window: &mut Window, plate: Rect, reading: Reading) {
    let box_ = nameplate_box(plate);
    if box_.width() <= 0. || box_.height() <= 0. {
        return;
    }
    let radius = px(NAMEPLATE_RADIUS);
    let bounds = Bounds::new(
        point(px(box_.left), px(box_.top)),
        size(px(box_.width()), px(box_.height())),
    );
    window.paint_quad(
        fill(bounds, rgba(with_alpha(reading.ground, 0xff))).corner_radii(Corners {
            bottom_left: radius,
            bottom_right: radius,
            top_left: radius,
            top_right: radius,
        }),
    );
}

/// Paints the plate: the expanded warped checker under its pill, or the fused
/// tab's rotated checker.
fn paint(
    bounds: Bounds<Pixels>,
    window: &mut Window,
    scene: &Scene,
    metrics: Metrics,
    reading: Reading,
    mode: ColorMode,
    tint: u32,
) {
    let (ox, oy) = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
    let (width, height) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
    let dark = check_ink(reading, mode, tint);
    match scene.density {
        Density::Expanded => {
            let plate = Rect::new(
                ox - BORDER,
                oy - BORDER,
                width + 2. * BORDER,
                height + 2. * BORDER,
            );
            paint_expanded(window, plate, Frame::expanded(plate), scene, reading, dark);
        }
        Density::Tab => {
            paint_tab(window, Frame::tab(metrics).at(ox, oy), scene, reading, dark);
        }
    }
}

/// The expanded plate: the dark checks of the warped field clipped to the
/// plate's rounded shape, then the opaque paper pill over them.
fn paint_expanded(
    window: &mut Window,
    plate: Rect,
    frame: Frame,
    scene: &Scene,
    reading: Reading,
    dark: u32,
) {
    for check in plate_checks(scene.form, scene.cut, scene.phase) {
        let placed: Vec<(f32, f32)> = check.iter().map(|&(x, y)| frame.point(x, y)).collect();
        fill_path(window, &placed, dark);
    }
    paint_nameplate(window, plate, reading);
}

/// The folded tab: the paper backing the 28 × 28 box, then its rotated dark
/// checks clipped to the box.
fn paint_tab(window: &mut Window, frame: Frame, scene: &Scene, reading: Reading, dark: u32) {
    let paper = Bounds::new(
        point(px(frame.x), px(frame.y)),
        size(px(TAB_BOX * frame.ux), px(TAB_BOX * frame.uy)),
    );
    window.paint_quad(fill(paper, rgba(with_alpha(reading.ground, 0xff))));
    for check in tab_checks(scene.form, scene.cut) {
        let placed: Vec<(f32, f32)> = check
            .corners
            .iter()
            .map(|&(x, y)| frame.point(x, y))
            .collect();
        fill_path(window, &placed, dark);
    }
}
