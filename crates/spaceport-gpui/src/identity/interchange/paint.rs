// ABOUTME: Interchange's painter: the stopIcon, the edge-to-edge route and stops, the marker, the words and the folded sign.
// ABOUTME: Holds GPUI types and decides no colour, size, form or motion: its caller brings all four.

//! Treatment 21's painted plate (Atlas `volumeArt` `ix = 5`), inside
//! [`super`]'s constants: the expanded plate's `stopIcon(43, 40, 28)` in `C`'s
//! housing with `F`'s arrow, the edge-to-edge route with its six ringed stops
//! and the ringed marker travelling it, the host at (85, 47), the mono row at
//! (87, 67) and the ordinal by itself at (313, 54); and the folded tab's mini
//! `stopIcon(14, 14, 13)` alone.
//!
//! Every colour comes from [`palette`](super::super::palette) through the
//! [`Reading`](super::super::palette::Reading) and the volume-ink helpers in
//! [`super`], every polygon from [`super`]'s functions and every size from the
//! supermodule's geometry: this module chooses none of them. The marker's place
//! on the route is the only thing that reads a clock, through
//! [`super::marker`], which stands at the Atlas's rest frame where the plate
//! may not animate; the arrow, the housings and the folded tab read no clock
//! and no terminal activity.

use gpui::{
    AnyElement, Bounds, Font, FontWeight, PathBuilder, Pixels, ShapedLine, SharedString, TextRun,
    Window, canvas, div, point, prelude::*, px, rgb,
};
use spaceport_widgets::fonts::StyledFont;

use super::super::display::{Density, Metrics, Role, Style};
use super::super::measure::{Placement, Rect};
use super::super::paint::{Ink, part_of};
use super::super::palette::Reading;
use super::{
    ART_BAND, BORDER, EXPANDED, Frame, MARKER_RADIUS, MARKER_STROKE, MONO_INDENT, ORDINAL_LIFT,
    ORDINAL_MAX_WIDTH, ORDINAL_X, RING_RADIUS, RING_STROKE, ROUTE_STROKE, SIGN_CENTRE, SIGN_RADIUS,
    STOP_RADIUS, STOP_STROKE, TAB_CENTRE, TAB_SIGN_RADIUS, TEXT_LEAD, TEXT_TRAIL, arrow, arrow_ink,
    circle, deep, host_size, hub, hue, marker, marker_fill, ordinal_fit, ordinal_ink, ordinal_size,
    ring, route, route_stroke, stop_fill, stops,
};

/// The sign's own geometry: where it stands and how large it is.
#[derive(Clone, Copy, Debug)]
struct Sign {
    /// The sign's centre in the canvas.
    centre: (f32, f32),
    /// The sign's radius: half the box its housing fits.
    radius: f32,
}

/// The expanded plate's 28-unit sign at (43, 40).
const SIGN: Sign = Sign {
    centre: SIGN_CENTRE,
    radius: SIGN_RADIUS,
};

/// The folded tab's sign at (14, 14), at radius 13 on the 28-unit mini canvas.
const TAB_SIGN: Sign = Sign {
    centre: TAB_CENTRE,
    radius: TAB_SIGN_RADIUS,
};

/// Everything one plate's canvas paints, as plain data.
#[derive(Clone, Copy, Debug)]
struct Scene {
    /// `C`: which housing the sign draws and whether its paper ring is drawn.
    cut: u8,
    /// The plate's density: the expanded plate and its route or the folded
    /// sign alone.
    density: Density,
    /// `F`: the arrow's rotation, the route's detour height and its split.
    form: u8,
    /// Where the marker stands in the canvas: the expanded plate's clock
    /// position or rest frame, and never read in the folded tab.
    marker: Option<(f32, f32)>,
}

/// The scene one plate draws from `ink`, or `None` where the workspace holds
/// every slot and there is no sign to draw (H-06).
fn scene(placement: &Placement, ink: &Ink<'_>) -> Option<Scene> {
    let display = &placement.display;
    let inputs = display.commit.art.inputs?;
    let density = display.density;
    let form = inputs.form;
    Some(Scene {
        cut: inputs.cut,
        density,
        form,
        marker: match density {
            Density::Expanded => marker(form, ink.animates),
            Density::Tab => None,
        },
    })
}

/// The inks one plate paints its art with, decided once from the reading and
/// the mode.
#[derive(Clone, Copy, Debug)]
struct Strokes {
    /// The accent `A`: the route and the sign's housing.
    accent: u32,
    /// The plate's paper `P`/`D`: the rings and the arrow's dark pole.
    deep: u32,
    /// The light ink `F`/`L`: the stops' fill and the arrow's light pole.
    light: u32,
    /// The third ink `Y`: the marker's fill.
    marker: u32,
    /// The arrow's ink: the Atlas's `lum(A) > .34 ? D : L`, held over `A`.
    arrow: u32,
    /// The ordinal's ink: the Atlas's `lum(A) < .36 ? L : A`, held over the
    /// plate.
    ordinal: u32,
}

impl Strokes {
    /// The inks for `reading` in the ink's colour mode and tint.
    fn of(reading: Reading, ink: &Ink<'_>) -> Self {
        let hue = hue(ink.tint, ink.theme);
        let mode = ink.color_mode;
        let accent = route_stroke(reading, mode, hue);
        Self {
            accent,
            arrow: arrow_ink(reading, mode, hue, accent),
            deep: deep(reading),
            light: stop_fill(reading, mode, hue),
            marker: marker_fill(reading, mode, hue),
            ordinal: ordinal_ink(reading, mode, hue, accent),
        }
    }
}

/// The Interchange body inside `paint::badge`'s plate: the wayside canvas (or
/// the tab's 26 px sign box), the words the sign's lead leaves and, on the
/// expanded plate, the ordinal by itself at the far end.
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
    let words = match placement.display.density {
        Density::Expanded => div()
            .children(expanded_words(placement, reading, ink, plate, strokes))
            .into_any_element(),
        Density::Tab => tab_words(placement, metrics, reading, ink, plate),
    };
    div().child(box_).child(words).into_any_element()
}

/// The canvas inside the mask box, under the density's own selector:
/// `identity-interchange` on the expanded plate and `identity-interchange-tab`
/// on the folded tab, so a proof reads one canvas and never the other.
fn art(scene: Scene, metrics: Metrics, strokes: Strokes) -> AnyElement {
    let selector = match scene.density {
        Density::Expanded => "identity-interchange",
        Density::Tab => "identity-interchange-tab",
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

/// The expanded plate's words and its separate ordinal: the host in 41 px type
/// at (85, 47), the mono row at (87, 67) and the ordinal at (313, 54) at the
/// far end (Atlas `volumeArt` `ix = 5`).
fn expanded_words(
    placement: &Placement,
    reading: Reading,
    ink: &Ink<'_>,
    plate: Rect,
    strokes: Strokes,
) -> Vec<AnyElement> {
    let display = &placement.display;
    let rect = placement.rect;
    let host_size = host_size(ink.text_size);
    let project_size = Style::Interchange.project_size(ink.text_size);
    let mut column = div().flex().flex_col().items_start().gap(px(EXPANDED.gap));
    if let Some(host) = display.line.iter().find(|part| part.role == Role::Host) {
        column = column.child(
            div()
                .debug_selector(|| "identity-host".into())
                .flex_none()
                .text_size(px(host_size))
                .line_height(px(host_size))
                .text_font(ink.mono)
                .font_weight(crate::config::font_for(ink.mono).weight)
                .text_color(rgb(reading.text))
                .whitespace_nowrap()
                .child(crate::sidebar::label_text(&host.shaped())),
        );
    }
    let mut mono: Vec<AnyElement> = Vec::with_capacity(2);
    if let Some(project) = &display.project {
        mono.push(project_line(project, project_size, reading, ink));
    }
    if let Some(code) = display.line.iter().find(|part| part.role == Role::Code) {
        mono.push(code_line(&code.shaped(), reading, ink));
    }
    if !mono.is_empty() {
        column = column.child(
            div()
                .flex()
                .items_center()
                .gap(px(EXPANDED.gap))
                .pl(px(MONO_INDENT))
                .children(mono),
        );
    }
    // The badge's 1 px border shifts absolute children inward; the Atlas
    // measures the lead and the art box from the plate's outer edge, so the
    // column subtracts that pixel as the art canvas does. The column stands on
    // the foot of the words band, so the mono row's foot is the Atlas's y = 67
    // on a standard plate and the route's band stays clear (AX-02).
    let words = div()
        .absolute()
        .left(px(rect.left - plate.left - BORDER))
        .top(px(rect.top - plate.top - BORDER))
        .w(px(rect.width()))
        .h(px(rect.height()))
        .flex()
        .items_end()
        .pl(px(TEXT_LEAD))
        .pr(px(TEXT_TRAIL))
        .pb(px(ART_BAND))
        .child(column)
        .into_any_element();
    let ordinal = ordinal_layer(placement, ink, plate, strokes);
    let mut out = vec![words];
    out.extend(ordinal);
    out
}

/// The expanded plate's ordinal, alone at (313, 54) in its 53 px box and scaled
/// to fit it with the window's own shaping (AX-02).
fn ordinal_layer(
    placement: &Placement,
    ink: &Ink<'_>,
    plate: Rect,
    strokes: Strokes,
) -> Option<AnyElement> {
    let part = placement
        .display
        .line
        .iter()
        .find(|part| part.role == Role::Ordinal)?;
    let text = part.shaped();
    let font = crate::config::font_for(ink.mono);
    let natural = ordinal_size(ink.text_size);
    let rect = placement.rect;
    let colour = strokes.ordinal;
    Some(
        div()
            .debug_selector(|| "identity-ordinal".into())
            .absolute()
            .left(px(rect.left - plate.left - BORDER + ORDINAL_X))
            .top(px(rect.bottom
                - plate.top
                - BORDER
                - ART_BAND
                - ORDINAL_LIFT
                - natural))
            .w(px(ORDINAL_MAX_WIDTH))
            .h(px(natural))
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, _, window, _| {
                        paint_ordinal(window, bounds, &text, &font, natural, colour)
                    },
                )
                .absolute()
                .size_full(),
            )
            .into_any_element(),
    )
}

/// The folded tab's line, in the column the sign box leaves (Atlas mini
/// `case 5`, PRD §46).
fn tab_words(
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
            .map(|part| part_of(part.role, &part.shaped(), reading, ink)),
    );
    let lead = metrics.inset + metrics.mark + metrics.mark_gap;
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
        .pr(px(metrics.inset))
        .child(line)
        .into_any_element()
}

/// The expanded plate's mono row: the project in the configured project face at
/// [`Style::Interchange`]'s scale, semibold, on a 1.0 line box (Atlas
/// `mono(proj, 87, 67, 14)`, AX-02).
fn project_line(project: &str, size: f32, reading: Reading, ink: &Ink<'_>) -> AnyElement {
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

/// The pane's code beside the project on the mono row, in the mono face at the
/// body size on a 1.0 line box.
fn code_line(code: &str, reading: Reading, ink: &Ink<'_>) -> AnyElement {
    div()
        .debug_selector(|| "identity-code".into())
        .flex_none()
        .text_size(px(ink.text_size))
        .line_height(px(ink.text_size))
        .text_font(ink.mono)
        .font_weight(crate::config::font_for(ink.mono).weight)
        .text_color(rgb(reading.muted))
        .whitespace_nowrap()
        .child(crate::sidebar::label_text(code))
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

/// Strokes the open polyline `points` — already in the window's pixels — in
/// `colour` at `width`: the route, whose ends run edge to edge.
fn stroke_open(window: &mut Window, points: &[(f32, f32)], colour: u32, width: f32) {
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

/// A canvas polygon through `frame`, filled in `colour`.
fn fill_sheet(window: &mut Window, frame: &Frame, points: &[(f32, f32)], colour: u32) {
    let placed: Vec<(f32, f32)> = points.iter().map(|&(x, y)| frame.point(x, y)).collect();
    fill_points(window, &placed, colour);
}

/// A canvas polyline through `frame`, left open, stroked in `colour` at
/// `width`.
fn stroke_sheet(
    window: &mut Window,
    frame: &Frame,
    points: &[(f32, f32)],
    colour: u32,
    width: f32,
) {
    let placed: Vec<(f32, f32)> = points.iter().map(|&(x, y)| frame.point(x, y)).collect();
    stroke_open(window, &placed, colour, width);
}

/// A circle about `centre` in the canvas, through `frame`, filled in `colour`.
fn fill_disc(window: &mut Window, frame: &Frame, centre: (f32, f32), radius: f32, colour: u32) {
    fill_sheet(window, frame, &circle(centre, radius), colour);
}

/// A circle about `centre` in the canvas, through `frame`, stroked closed in
/// `colour` at `width`.
fn stroke_disc(
    window: &mut Window,
    frame: &Frame,
    centre: (f32, f32),
    radius: f32,
    colour: u32,
    width: f32,
) {
    let placed: Vec<(f32, f32)> = circle(centre, radius)
        .iter()
        .map(|&(x, y)| frame.point(x, y))
        .collect();
    stroke_points(window, &placed, colour, width);
}

/// The Atlas `disk(x, y, r, fill, line, lw)`: a disc of `radius` filled in
/// `fill` and ringed on its own edge in `ring` at `width`.
fn ringed_disc(
    window: &mut Window,
    frame: &Frame,
    centre: (f32, f32),
    radius: f32,
    fill: u32,
    ring: u32,
    width: f32,
) {
    fill_disc(window, frame, centre, radius, fill);
    stroke_disc(window, frame, centre, radius, ring, width);
}

/// Paints the plate: the expanded plate or the folded tab's mini `stopIcon`.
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
            paint_expanded(window, Frame::expanded(plate), scene, strokes);
        }
        Density::Tab => paint_tab(window, Frame::tab(metrics).at(ox, oy), scene, strokes),
    }
}

/// The expanded plate, in the Atlas's painting order: the `stopIcon`, the
/// route, the six ringed stops and the ringed marker.
fn paint_expanded(window: &mut Window, frame: Frame, scene: &Scene, strokes: Strokes) {
    paint_sign(window, &frame, scene, SIGN, strokes);
    stroke_sheet(
        window,
        &frame,
        &route(scene.form),
        strokes.accent,
        ROUTE_STROKE * frame.u,
    );
    for stop in stops(scene.form) {
        ringed_disc(
            window,
            &frame,
            stop,
            STOP_RADIUS,
            strokes.light,
            strokes.deep,
            STOP_STROKE * frame.u,
        );
    }
    if let Some(marker) = scene.marker {
        ringed_disc(
            window,
            &frame,
            marker,
            MARKER_RADIUS,
            strokes.marker,
            strokes.deep,
            MARKER_STROKE * frame.u,
        );
    }
}

/// The folded tab's mini `stopIcon(14, 14, 13)` alone, and no route, stops,
/// marker or clock.
fn paint_tab(window: &mut Window, frame: Frame, scene: &Scene, strokes: Strokes) {
    paint_sign(window, &frame, scene, TAB_SIGN, strokes);
}

/// One `stopIcon`: `C`'s housing in the accent, the `C` = 3 paper ring and the
/// `F`-turned arrow in the arrow ink.
fn paint_sign(window: &mut Window, frame: &Frame, scene: &Scene, sign: Sign, strokes: Strokes) {
    fill_sheet(
        window,
        frame,
        &hub(scene.cut, sign.centre, sign.radius),
        strokes.accent,
    );
    if ring(scene.cut) {
        stroke_disc(
            window,
            frame,
            sign.centre,
            sign.radius * RING_RADIUS,
            strokes.deep,
            sign.radius * RING_STROKE * frame.u,
        );
    }
    fill_sheet(
        window,
        frame,
        &arrow(sign.centre, sign.radius, scene.form),
        strokes.arrow,
    );
}

/// The ordinal shaped in the app's own text system at `size`.
fn shape(window: &Window, font: &Font, text: &str, size: f32) -> ShapedLine {
    window.text_system().shape_line(
        SharedString::from(text.to_owned()),
        px(size),
        &[TextRun {
            len: text.len(),
            font: font.clone(),
            color: rgb(0xffffff).into(),
            background_color: None,
            underline: None,
            strikethrough: None,
        }],
        None,
    )
}

/// Paints the ordinal left-aligned in its box, scaled only as far as the
/// Atlas's [`ORDINAL_MAX_WIDTH`](super::ORDINAL_MAX_WIDTH) needs (AX-02).
fn paint_ordinal(
    window: &mut Window,
    bounds: Bounds<Pixels>,
    text: &str,
    font: &Font,
    natural: f32,
    colour: u32,
) {
    if text.is_empty() || natural <= 0. {
        return;
    }
    let line = shape(&*window, font, text, natural);
    let width = line.width().as_f32();
    let scale = ordinal_fit(width);
    let fitted = natural * scale;
    if fitted <= 0. || width <= 0. {
        return;
    }
    let left = f32::from(bounds.origin.x);
    let ascent = line.ascent.as_f32() * scale;
    let descent = line.descent.as_f32() * scale;
    let baseline = f32::from(bounds.origin.y) + (natural - ascent - descent) / 2. + ascent;
    let colour = rgb(colour).into();
    for run in &line.runs {
        for glyph in &run.glyphs {
            if glyph.is_emoji {
                continue;
            }
            let x = left + glyph.position.x.as_f32() * scale;
            let _ = window.paint_glyph(
                point(px(x), px(baseline)),
                run.font_id,
                glyph.id,
                px(fitted),
                colour,
            );
        }
    }
}
