// ABOUTME: Afterimage's painter: the warped checker field, its opaque nameplate, the centred words and the folded checker.
// ABOUTME: Holds GPUI types and decides no colour, size, form or motion: its caller brings all four.

//! Treatment 20's painted plate (PRD §45), inside [`super`]'s constants: the
//! warped dark checks clipped to the rounded plate, the 240 × 84 opaque paper
//! nameplate over the checks, the host and the smaller project and ordinal
//! centred on the plate, and the folded tab's rotated checker clipped to a
//! 26 × 26 inner square so every partial check keeps a 2 px light margin.
//!
//! Every colour comes from [`palette`](super::super::palette) through the
//! [`Reading`](super::super::palette::Reading), every warp and checker polygon
//! from [`super`] and every size from the supermodule's geometry: this module
//! chooses none of them. The expanded field is the only thing that reads a
//! clock, through [`super::phase`], which stands at phase zero where the plate
//! may not animate; the folded tab draws the fixed phase-zero checker.

use gpui::{
    AnyElement, Bounds, Corners, FontWeight, PathBuilder, Pixels, Window, canvas, div, fill, point,
    prelude::*, px, rgb, rgba, size,
};
use spaceport_widgets::fonts::StyledFont;

use super::super::display::{Density, Metrics, Role, Style};
use super::super::measure::{Placement, Rect};
use super::super::paint::{Ink, selector};
use super::super::palette::Reading;
use super::{
    BORDER, Frame, NAMEPLATE_RADIUS, TAB_BOX, deep, nameplate_box, phase, plate_checks, tab_checks,
};

/// Everything one plate's canvas paints, as plain data.
#[derive(Clone, Copy, Debug)]
struct Scene {
    /// `C`: the horizontal amplitude, the shear and the folded rotation.
    cut: u8,
    /// The plate's density: the expanded checker field or the folded tab's
    /// checker.
    density: Density,
    /// `F`: the tile size, the vertical sign and the folded cell count.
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
        Some(scene) => box_.child(art(scene, metrics, reading)),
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
fn art(scene: Scene, metrics: Metrics, reading: Reading) -> AnyElement {
    let selector = match scene.density {
        Density::Expanded => "identity-afterimage",
        Density::Tab => "identity-afterimage-tab",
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

/// The expanded plate's words, centred on the plate inside the nameplate, or
/// the folded tab's line in the column the checker box leaves.
fn words(
    placement: &Placement,
    metrics: Metrics,
    reading: Reading,
    ink: &Ink<'_>,
    plate: Rect,
) -> AnyElement {
    let display = &placement.display;
    let rect = placement.rect;
    let expanded = display.density == Density::Expanded;
    let line = div()
        .flex()
        .items_center()
        .gap(px(metrics.gap))
        .children(display.line.iter().map(|part| {
            line_part(
                part.role,
                &part.shaped(),
                reading,
                ink,
                expanded && part.role == Role::Ordinal,
            )
        }));
    let column = match &display.project {
        Some(project) => div()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(metrics.gap))
            .child(project_line(project, reading, ink))
            .child(line),
        None => div().flex().child(line),
    };
    // The badge's 1 px border shifts absolute children inward; the plate's
    // own geometry is measured from its outer edge, so the column subtracts
    // that pixel as the art canvas does.
    let frame = div()
        .absolute()
        .left(px(rect.left - plate.left - BORDER))
        .top(px(rect.top - plate.top - BORDER))
        .w(px(rect.width()))
        .h(px(rect.height()));
    match display.density {
        Density::Expanded => frame
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .child(column)
            .into_any_element(),
        Density::Tab => frame
            .flex()
            .items_center()
            .pl(px(metrics.inset + metrics.mark + metrics.mark_gap))
            .pr(px(metrics.inset))
            .child(column)
            .into_any_element(),
    }
}

/// One part of the host line: the ordinal takes the smaller project size on
/// the expanded plate (PRD §45: "smaller project/ordinal"), the host and code
/// keep the body size, and each takes the colour its role states in the shared
/// painter.
fn line_part(
    role: Role,
    content: &str,
    reading: Reading,
    ink: &Ink<'_>,
    small: bool,
) -> AnyElement {
    let colour = match role {
        Role::Code | Role::Host => reading.muted,
        Role::Initials | Role::Ordinal | Role::Project => reading.text,
    };
    let size = if small {
        Style::Afterimage.project_size(ink.text_size)
    } else {
        ink.text_size
    };
    div()
        .debug_selector(move || selector(role).into())
        .flex_none()
        .text_size(px(size))
        .text_font(ink.mono)
        // `text_font` sets family and fallbacks only; the configured weight is
        // what LY-01 measured this role at.
        .font_weight(crate::config::font_for(ink.mono).weight)
        .text_color(rgb(colour))
        .whitespace_nowrap()
        .child(crate::sidebar::label_text(content))
        .into_any_element()
}

/// The expanded plate's project line: the configured project face at
/// [`Style::Afterimage`]'s scale, at the semibold weight the measure step
/// shapes it in, on a single line so a grown plate keeps its words inside
/// (AX-02).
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

/// The opaque rounded paper nameplate over the checks (PRD §45: "a 240 × 84
/// opaque rounded nameplate").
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

/// Paints the plate: the expanded warped checker under its nameplate, or the
/// folded tab's rotated checker (PRD §45).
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

/// The expanded plate: the dark checks of the warped field clipped to the
/// plate's rounded shape, then the opaque paper nameplate over them (PRD §45).
fn paint_expanded(window: &mut Window, plate: Rect, frame: Frame, scene: &Scene, reading: Reading) {
    let dark = deep(reading);
    for check in plate_checks(scene.form, scene.cut, scene.phase) {
        let placed: Vec<(f32, f32)> = check.iter().map(|&(x, y)| frame.point(x, y)).collect();
        fill_path(window, &placed, dark);
    }
    paint_nameplate(window, plate, reading);
}

/// The folded tab: the lightly dyed paper backing the 28 × 28 box, then its
/// rotated dark checks clipped to the 26 × 26 inner square, so every partial
/// check keeps a 2 px light margin of paper (PRD §45).
fn paint_tab(window: &mut Window, frame: Frame, scene: &Scene, reading: Reading) {
    let paper = Bounds::new(
        point(px(frame.x), px(frame.y)),
        size(px(TAB_BOX * frame.ux), px(TAB_BOX * frame.uy)),
    );
    window.paint_quad(fill(paper, rgba(with_alpha(reading.ground, 0xff))));
    let dark = deep(reading);
    for check in tab_checks(scene.form, scene.cut) {
        let placed: Vec<(f32, f32)> = check
            .corners
            .iter()
            .map(|&(x, y)| frame.point(x, y))
            .collect();
        fill_path(window, &placed, dark);
    }
}
