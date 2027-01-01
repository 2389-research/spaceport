// ABOUTME: Broadside's painter: the disc, the corridor wedges, the moving white wedge, the shards and the tilted title.
// ABOUTME: Holds GPUI types and decides no colour, size, form or motion: its caller brings all four.

//! Treatment 18's painted plate (PRD §43), inside [`super`]'s constants: the
//! dyed 52-unit disc at (30, 54) with the ordinal printed inside it, the host
//! and code along the head, the main diagonal in the dye and the cross diagonal
//! in the second ink inside the clear corridor above the title, the separate
//! white wedge travelling the main diagonal, `1 + F` parallel shards on the
//! right centred at (362, 46) in the dark ink and rotated by
//! `[0, −0.8, 0.7, −0.36, 1.43][F] + 0.73C`, the `-0.172` radian title along the
//! foot, and the folded tab's shards fitted into a 20-unit square with the
//! background wedges suppressed.
//!
//! Every colour comes from [`palette`](super::super::palette) through the
//! [`Reading`](super::super::palette::Reading), every polygon from [`super`]'s
//! geometry and every size from the supermodule's constants: this module
//! chooses none of them. The title and the head line stand on the plain printed
//! plate: the corridor wedges never cross their bands, so the inks the reading
//! derives against `reading.ground` hold AX-02's floor, and the ordinal takes
//! [`super::ordinal_ink`] so an exhausted plate inks it against the ground it
//! actually stands on. The moving white wedge paints above both corridor
//! wedges, and its white ink is held to the graphic floor over both the dye
//! and the second ink it crosses ([`super::wedge_ink`]); it is the only thing
//! that reads a clock, through [`super::phase`], which stands at phase zero
//! where the plate may not animate. The identifying shards stay fixed and the
//! folded tab reads no clock. GPUI 0.3 cannot rotate shaped glyphs, so the
//! title's `-0.172` radian tilt is carried by the glyphs' baseline anchors, as
//! Gridline carries its `-0.23` shear.

use gpui::{
    AnyElement, Bounds, Font, FontWeight, Hsla, PathBuilder, Pixels, ShapedLine, SharedString,
    TextRun, Window, canvas, div, point, prelude::*, px, rgb,
};
use spaceport_widgets::fonts::StyledFont;

use super::super::display::{Density, Metrics, Part, Role, Style};
use super::super::measure::{self, Placement, Rect};
use super::super::paint::Ink;
use super::super::palette::Reading;
use super::{
    BORDER, Frame, TITLE_DESCENT, cross_diagonal, deep, disc, disc_box, head_top, main_diagonal,
    ordinal_ink, ordinal_scale, phase, shards, tab_shards, text_room, title_anchor, title_point,
    title_rise, wedge, wedge_ink,
};

/// Everything one plate's canvas paints, as plain data.
#[derive(Clone, Copy, Debug)]
struct Scene {
    /// `C`: the shard rotation `0.73C` added to `F`'s angle.
    cut: u8,
    /// The plate's density: the expanded broadside or the folded tab's shards.
    density: Density,
    /// `F`: the shard count `1 + F` and the base rotation.
    form: u8,
    /// The sweep's phase in radians: the expanded plate's clock, zero at rest
    /// and never read in the folded tab.
    phase: f32,
    /// The body size every part is shaped at, which the corridor's clearance
    /// from the head band and the title's top edge reads.
    text_size: f32,
}

/// The scene one plate draws from `ink`, or `None` where the workspace holds
/// every slot and there are no shards to draw (H-06).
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
        text_size: ink.text_size,
    })
}

/// The Broadside body inside `paint::badge`'s plate: the disc, wedges and
/// shards' canvas (or the tab's 26 px shard box) and the words the lead leaves.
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

/// The art's canvas inside the mask box, under the density's own selector:
/// `identity-broadside` on the expanded plate and `identity-broadside-tab` on
/// the folded tab, so a proof reads one canvas and never the other.
fn art(scene: Scene, metrics: Metrics, reading: Reading) -> AnyElement {
    let selector = match scene.density {
        Density::Expanded => "identity-broadside",
        Density::Tab => "identity-broadside-tab",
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

/// The expanded plate's words — the ordinal inside the disc, the host and code
/// along the head and the tilted project title along the foot — or the folded
/// tab's line, in the column the shard box leaves.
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
            let mut layers: Vec<AnyElement> = Vec::with_capacity(3);
            let has_art = display.commit.art.inputs.is_some();
            if let Some(ordinal) = display.line.iter().find(|part| part.role == Role::Ordinal) {
                let disc = disc_box(rect);
                layers.push(disc_ordinal(
                    ordinal,
                    disc,
                    rect,
                    ordinal_ink(has_art, reading),
                    ink,
                ));
            }
            let (anchor_x, anchor_y) = title_anchor(rect);
            let lead = anchor_x - rect.left;
            let room = text_room(rect);
            let head_y = head_top(rect) - rect.top;
            layers.push(
                div()
                    .absolute()
                    .left(px(lead))
                    .top(px(head_y))
                    .w(px(room))
                    .flex()
                    .items_center()
                    .gap(px(metrics.gap))
                    .children(
                        display
                            .line
                            .iter()
                            .filter(|part| part.role != Role::Ordinal)
                            .map(|part| head_part(part, reading, ink)),
                    )
                    .into_any_element(),
            );
            if let Some(project) = &display.project {
                let size = Style::Broadside.project_size(ink.text_size);
                let baseline = anchor_y - rect.top;
                layers.push(project_title(
                    project,
                    lead,
                    room,
                    baseline,
                    size,
                    reading.text,
                    ink,
                ));
            }
            origin.children(layers).into_any_element()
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

/// The ordinal printed inside the disc: the visible tab number shaped in the
/// monospaced face and fitted to the disc's box, so a long ordinal or a 200%
/// text scale never leaves the circle (PRD §43, AX-02).
fn disc_ordinal(part: &Part, disc: Rect, rect: Rect, colour: u32, ink: &Ink<'_>) -> AnyElement {
    let text = part.shaped();
    let size = ink.text_size;
    let font = crate::config::font_for(ink.mono);
    div()
        .debug_selector(|| "identity-ordinal".into())
        .absolute()
        .left(px(disc.left - rect.left))
        .top(px(disc.top - rect.top))
        .w(px(disc.width()))
        .h(px(disc.height()))
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| {
                    paint_ordinal(bounds, window, &text, size, colour, &font)
                },
            )
            .absolute()
            .size_full(),
        )
        .into_any_element()
}

/// One part of the expanded plate's head line: the same monospaced face,
/// colour ([`paint::role_colour`](super::super::paint::role_colour)) and
/// selector ([`paint::selector`](super::super::paint::selector)) the shared
/// painter gives a host or code, at the body's own line height so the head band
/// [`head_band`](super::head_band) bounds the drawn line exactly and the
/// corridor stays clear of it (AX-02).
fn head_part(part: &Part, reading: Reading, ink: &Ink<'_>) -> AnyElement {
    let colour = super::super::paint::role_colour(part.role, reading);
    let selector = super::super::paint::selector(part.role);
    let content = part.shaped();
    div()
        .debug_selector(move || selector.into())
        .flex_none()
        .text_size(px(ink.text_size))
        .line_height(px(measure::body_height(ink.text_size)))
        .text_font(ink.mono)
        .font_weight(crate::config::font_for(ink.mono).weight)
        .text_color(rgb(colour))
        .whitespace_nowrap()
        .child(crate::sidebar::label_text(&content))
        .into_any_element()
}

/// The expanded plate's condensed project title along the foot: the fitted
/// project shaped in the project face at [`Style::Broadside`]'s scale and
/// semibold weight, then painted on a `-0.172` radian baseline. The element's
/// box is the upright bounds of a full-room run (the fitted room's rise and
/// [`TITLE_DESCENT`] below the baseline), which stays below the head band at
/// the plate's reserved height, so a proof reads the title inside the plate.
fn project_title(
    project: &str,
    lead: f32,
    room: f32,
    baseline: f32,
    size: f32,
    colour: u32,
    ink: &Ink<'_>,
) -> AnyElement {
    let text = project.to_owned();
    let rise = title_rise(room);
    let top = baseline - size - rise;
    let height = size + rise + size * TITLE_DESCENT;
    let baseline_local = size + rise;
    let mut font = crate::config::font_for(ink.project);
    font.weight = FontWeight::SEMIBOLD;
    div()
        .debug_selector(|| "identity-project".into())
        .absolute()
        .left(px(lead))
        .top(px(top))
        .w(px(room))
        .h(px(height))
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| {
                    paint_title(bounds, window, &text, size, baseline_local, colour, &font)
                },
            )
            .absolute()
            .size_full(),
        )
        .into_any_element()
}

/// Paints the ordinal's shaped glyphs centred in the disc's box, scaled by
/// [`ordinal_scale`] so the number never leaves the circle.
fn paint_ordinal(
    bounds: Bounds<Pixels>,
    window: &mut Window,
    text: &str,
    size: f32,
    colour: u32,
    font: &Font,
) {
    if text.is_empty() {
        return;
    }
    let ink: Hsla = rgb(colour).into();
    let line = shape(window, font, text, size, colour);
    let (box_width, box_height) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
    let run_width = line.width().as_f32();
    let line_height = line.ascent.as_f32() + line.descent.as_f32();
    let scale = ordinal_scale(run_width, line_height, box_width, box_height);
    let fitted = size * scale;
    let start = f32::from(bounds.origin.x) + (box_width - run_width * scale) / 2.;
    let baseline = f32::from(bounds.origin.y)
        + (box_height - line_height * scale) / 2.
        + line.ascent.as_f32() * scale;
    for run in &line.runs {
        for glyph in &run.glyphs {
            let x = start + glyph.position.x.as_f32() * scale;
            let origin = point(px(x), px(baseline));
            if glyph.is_emoji {
                let _ = window.paint_emoji(origin, run.font_id, glyph.id, px(fitted));
            } else {
                let _ = window.paint_glyph(origin, run.font_id, glyph.id, px(fitted), ink);
            }
        }
    }
}

/// Shapes `text` in `font` at `size`, in `colour`.
fn shape(window: &Window, font: &Font, text: &str, size: f32, colour: u32) -> ShapedLine {
    window.text_system().shape_line(
        SharedString::from(text.to_owned()),
        px(size),
        &[TextRun {
            len: text.len(),
            font: font.clone(),
            color: rgb(colour).into(),
            background_color: None,
            underline: None,
            strikethrough: None,
        }],
        None,
    )
}

/// Paints the title's shaped glyphs along the tilted baseline: GPUI 0.3 cannot
/// rotate shaped glyphs, so each glyph stands at its advance along the
/// `-0.172` radian axis, as Gridline stands its numeral on the sheared panel.
/// Emoji runs paint through the window's emoji path so no shaped glyph of the
/// heading is dropped.
fn paint_title(
    bounds: Bounds<Pixels>,
    window: &mut Window,
    text: &str,
    size: f32,
    baseline_local: f32,
    colour: u32,
    font: &Font,
) {
    if text.is_empty() {
        return;
    }
    let ink: Hsla = rgb(colour).into();
    let line = shape(window, font, text, size, colour);
    let origin = (
        f32::from(bounds.origin.x),
        f32::from(bounds.origin.y) + baseline_local,
    );
    for run in &line.runs {
        for glyph in &run.glyphs {
            let (x, y) = title_point(origin, glyph.position.x.as_f32());
            let origin = point(px(x), px(y));
            if glyph.is_emoji {
                let _ = window.paint_emoji(origin, run.font_id, glyph.id, px(size));
            } else {
                let _ = window.paint_glyph(origin, run.font_id, glyph.id, px(size), ink);
            }
        }
    }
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

/// A sheet polygon through `frame`, filled in `colour`.
fn fill_sheet(window: &mut Window, frame: &Frame, points: &[(f32, f32)], colour: u32) {
    let placed: Vec<(f32, f32)> = points.iter().map(|&(x, y)| frame.point(x, y)).collect();
    fill_points(window, &placed, colour);
}

/// Paints the plate: the expanded broadside or the folded tab's fitted shards
/// (PRD §43).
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

/// The expanded plate: the main diagonal in the dye, the descending cross
/// diagonal in the second ink, the separate white wedge through them, the dyed
/// disc and `1 + F` shards in the dark ink (PRD §43). The white wedge paints
/// above both corridor wedges and its ink is held to the graphic floor over
/// both surfaces it crosses ([`super::wedge_ink`]).
fn paint_expanded(window: &mut Window, plate: Rect, frame: Frame, scene: &Scene, reading: Reading) {
    let main = main_diagonal(plate, scene.text_size);
    fill_points(window, &main, reading.mark);
    let cross = cross_diagonal(plate, scene.text_size);
    fill_points(window, &cross, reading.contour);
    let moving = wedge(plate, scene.text_size, scene.phase);
    fill_points(window, &moving, wedge_ink(reading));
    let disc_points: Vec<(f32, f32)> = disc().iter().map(|&(x, y)| frame.point(x, y)).collect();
    fill_points(window, &disc_points, reading.mark);
    let dark = deep(reading);
    for triangle in shards(scene.form, scene.cut) {
        fill_sheet(window, &frame, &triangle, dark);
    }
}

/// The folded tab's shards at rest: the same cut paper shards fitted into the
/// 20-unit square centred in the tab's 26-unit art box, in the dark ink, with
/// the background wedges and the disc suppressed (PRD §43).
fn paint_tab(window: &mut Window, frame: Frame, scene: &Scene, reading: Reading) {
    let dark = deep(reading);
    for triangle in tab_shards(scene.form, scene.cut) {
        fill_sheet(window, &frame, &triangle, dark);
    }
}
