// ABOUTME: Cut & Paste's painter (Atlas volumeArt ix = 16, PRD §57): the clipped torn plate, the grain, band, slips, strip, burst, underline and folded square.
// ABOUTME: Holds GPUI types and decides no colour, size, form or motion: its caller brings all four.

//! Treatment 32's painted plate (PRD §57, Atlas `volumeArt` `ix = 16`), inside
//! [`super`]'s constants: the torn `.folio.t31` plate in its pale paper with a
//! 1 px edge, the 2400 grain boxes, the tilted accent band and its halftone
//! dots, the host's slips with their letters, the paper project strip and its
//! words, the ink burst with the ordinal over it, the flexing underline and,
//! on the folded tab, the turned ink square with a paper burst reversed out of
//! it.
//!
//! Every colour comes from [`palette`](super::super::palette) through the
//! [`Reading`](super::super::palette::Reading) and [`super`]'s volume-ink
//! helpers, every polygon from [`super`]'s geometry and every size from the
//! supermodule: this module chooses none of them. The grain, band, dots, slips,
//! strip and burst are cut to the plate's ear-clipped triangles, so the torn
//! clip removes them exactly as the CSS clip-path does; the strip lies inside
//! the outline and is painted whole. An exhausted workspace (H-06) draws the
//! plate and the words alone. Only the underline reads a clock, through
//! [`super::scene_underline_x`], which stands at its rest frame where the plate
//! may not animate; the folded tab reads no clock. GPUI 0.3 cannot rotate
//! shaped glyphs, so the slip boxes turn in the canvas while each glyph stands
//! upright on its slip's rotated baseline anchor, as Broadside carries its
//! tilted host.

use gpui::{
    AnyElement, Bounds, Font, FontWeight, Hsla, PathBuilder, Pixels, ShapedLine, SharedString,
    TextRun, Window, canvas, div, fill, point, prelude::*, px, rgb, rgba, size,
};
use spaceport_settings::ColorMode;
use spaceport_widgets::fonts::StyledFont;

use super::super::display::{Density, Metrics, Role, Style};
use super::super::measure::{Placement, Rect};
use super::super::paint::{Ink, part_of};
use super::super::palette::Reading;
use super::*;

/// Everything one plate's art paints, as plain data.
#[derive(Clone, Copy, Debug)]
struct Scene {
    /// `C`: the burst's inner radius and rotation, the tab's turn and table.
    cut: u8,
    /// `D`: the seed the grain and slip draws come from.
    detail: u32,
    /// `F`: the burst's point count and the tab's burst.
    form: u8,
    /// The underline's end x: the expanded plate's clock, the rest frame where
    /// it may not animate and the folded tab's own rest.
    underline: f32,
}

/// One plate's painted inks, decided once from the reading, the mode and the
/// hue.
#[derive(Clone, Copy, Debug)]
struct Inks {
    /// The accent `A`: the tilted band and the flexing underline.
    accent: u32,
    /// The burst's ink `F`.
    burst: u32,
    /// The pane's code over the strip.
    code: u32,
    /// The opaque deep ink `D`: dark slips, the strip box and the tab's square.
    deep: u32,
    /// The deep ink on a light slip.
    deep_text: u32,
    /// Whether an accepted slot draws the art (H-06): false keeps the plate and
    /// the words in the reading's own inks.
    drawn: bool,
    /// The plate's 1 px edge.
    edge: u32,
    /// The reading's muted ink for an exhausted plate's code.
    fallback_muted: u32,
    /// The reading's text ink for an exhausted plate's words.
    fallback_text: u32,
    /// The plate's paper `P` and the light slips.
    ground: u32,
    /// The paper `L` on dark slips and the strip.
    light_text: u32,
    /// The ordinal over the burst.
    ordinal: u32,
    /// The paper burst reversed out of the folded tab's ink square.
    tab_reverse: u32,
    /// The raw study ink `F`/`D` for the low-alpha grain and halftone dots.
    texture: u32,
}

impl Inks {
    /// The inks for `reading` in `mode` and `hue`, with `drawn` false where an
    /// exhausted workspace draws no art (H-06).
    fn of(reading: Reading, mode: ColorMode, hue: u32, drawn: bool) -> Self {
        let deep = deep_fill(reading, mode, hue);
        let accent = accent_fill(reading, mode, hue);
        let burst = burst_fill(reading, mode, hue);
        Self {
            accent,
            burst,
            code: code_on_deep(reading, mode, hue),
            deep,
            deep_text: deep_on_paper(reading, mode, hue),
            drawn,
            edge: reading.edge,
            fallback_muted: reading.muted,
            fallback_text: reading.text,
            ground: reading.ground,
            light_text: lights_on_deep(reading, mode, hue),
            ordinal: ordinal_on_burst(reading, burst),
            tab_reverse: tab_reversal(reading, mode, hue),
            texture: study_ink(reading, mode, hue),
        }
    }

    /// The host word's ink on a slip, in the paper `L` over a deep slip when
    /// `rev` and the deep ink over the paper slip otherwise.
    fn host_text(&self, rev: bool) -> u32 {
        if !self.drawn {
            self.fallback_text
        } else if rev {
            self.light_text
        } else {
            self.deep_text
        }
    }

    /// The project's ink: the strip's paper when the strip is drawn, and the
    /// reading's own text over the bare plate otherwise.
    fn project_text(&self) -> u32 {
        if self.drawn {
            self.light_text
        } else {
            self.fallback_text
        }
    }

    /// The pane code's ink: over the strip when drawn, muted over the plate
    /// otherwise.
    fn code_text(&self) -> u32 {
        if self.drawn {
            self.code
        } else {
            self.fallback_muted
        }
    }

    /// The ordinal's ink: the paper held over the burst when drawn, and the
    /// reading's text over the bare plate otherwise.
    fn ordinal_text(&self) -> u32 {
        if self.drawn {
            self.ordinal
        } else {
            self.fallback_text
        }
    }
}

/// The host's shaped run and the geometry its clusters are placed on.
struct HostLayout {
    /// The sheet frame the slips are mapped through.
    frame: Frame,
    /// The intact shaped host run.
    line: ShapedLine,
    /// The host's shape size at the body's `text_size`.
    natural: f32,
    /// One slip's width on the sheet.
    width: f32,
}

/// The scene one plate draws from `ink`, or `None` where the workspace holds
/// every slot and there is no art to draw (H-06).
fn scene(placement: &Placement, ink: &Ink<'_>) -> Option<Scene> {
    let display = &placement.display;
    let inputs = display.commit.art.inputs?;
    let underline = scene_underline_x(display.density, ink.animates);
    Some(Scene {
        cut: inputs.cut,
        detail: inputs.detail,
        form: inputs.form,
        underline,
    })
}

/// The Cut & Paste body inside `paint::badge`'s plate: the clipped plate and
/// its art (or the folded tab's square and burst) and the words.
pub(crate) fn body(
    placement: &Placement,
    metrics: Metrics,
    reading: Reading,
    ink: &Ink<'_>,
    plate: Rect,
) -> AnyElement {
    match placement.display.density {
        Density::Expanded => expanded(placement, metrics, reading, ink, plate),
        Density::Tab => tab(placement, metrics, reading, ink, plate),
    }
}

/// The measured rect's area in the plate's own pixels, as the handoff clips the
/// plate around the anchor.
fn plate_area(placement: &Placement, plate: Rect) -> Rect {
    let rect = placement.rect;
    Rect::new(
        rect.left - plate.left,
        rect.top - plate.top,
        rect.width(),
        rect.height(),
    )
}

/// The expanded plate: its own clipped plate, the grain and band, the host's
/// slips and letters, the strip and burst, the project and code row and the
/// ordinal.
fn expanded(
    placement: &Placement,
    metrics: Metrics,
    reading: Reading,
    ink: &Ink<'_>,
    plate: Rect,
) -> AnyElement {
    let area = plate_area(placement, plate);
    let scene = scene(placement, ink);
    let hue = hue(ink.tint, ink.theme);
    let inks = Inks::of(reading, ink.color_mode, hue, scene.is_some());
    let mut layers: Vec<AnyElement> = Vec::with_capacity(6);
    layers.push(plate_layer(area, inks));
    if let Some(scene) = scene {
        layers.push(base_layer(area, scene, inks));
    }
    if placement
        .display
        .line
        .iter()
        .any(|part| part.role == Role::Host)
    {
        layers.push(host_layer(area, placement, scene, inks, ink));
    }
    if let Some(scene) = scene {
        layers.push(top_layer(area, scene, inks));
    }
    if let Some(row) = project_row(placement, metrics, inks, ink, area) {
        layers.push(row);
    }
    if placement
        .display
        .line
        .iter()
        .any(|part| part.role == Role::Ordinal)
    {
        layers.push(ordinal_layer(placement, inks, ink, area));
    }
    div().children(layers).into_any_element()
}

/// The plate itself: its torn `.folio.t31` outline filled with the stock and
/// stroked once in its edge.
fn plate_layer(area: Rect, inks: Inks) -> AnyElement {
    div()
        .debug_selector(|| "identity-cutpaste-plate".into())
        .absolute()
        .left(px(area.left))
        .top(px(area.top))
        .w(px(area.width()))
        .h(px(area.height()))
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| paint_plate(bounds, window, inks),
            )
            .absolute()
            .size_full(),
        )
        .into_any_element()
}

/// The expanded plate's base art: the grain, the tilted band and its halftone
/// dots, in the Atlas's order.
fn base_layer(area: Rect, scene: Scene, inks: Inks) -> AnyElement {
    div()
        .debug_selector(|| "identity-cutpaste".into())
        .absolute()
        .left(px(area.left))
        .top(px(area.top))
        .w(px(area.width()))
        .h(px(area.height()))
        .overflow_hidden()
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| paint_base(bounds, window, &scene, inks),
            )
            .absolute()
            .size_full(),
        )
        .into_any_element()
}

/// The expanded plate's host: the slips and their letters, shaped as one
/// intact run under the `identity-host` selector.
fn host_layer(
    area: Rect,
    placement: &Placement,
    scene: Option<Scene>,
    inks: Inks,
    ink: &Ink<'_>,
) -> AnyElement {
    let text = placement
        .display
        .line
        .iter()
        .find(|part| part.role == Role::Host)
        .map(|part| upper(&part.text));
    let font = crate::config::font_for(ink.mono);
    let natural = host_size(ink.text_size);
    div()
        .debug_selector(|| "identity-host".into())
        .absolute()
        .left(px(area.left))
        .top(px(area.top))
        .w(px(area.width()))
        .h(px(area.height()))
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| {
                    paint_host(bounds, window, text.as_deref(), scene, inks, &font, natural)
                },
            )
            .absolute()
            .size_full(),
        )
        .into_any_element()
}

/// The expanded plate's top art: the project strip, the clipped burst and the
/// flexing underline, in the Atlas's painting order.
fn top_layer(area: Rect, scene: Scene, inks: Inks) -> AnyElement {
    div()
        .debug_selector(|| "identity-cutpaste-top".into())
        .absolute()
        .left(px(area.left))
        .top(px(area.top))
        .w(px(area.width()))
        .h(px(area.height()))
        .overflow_hidden()
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| paint_top(bounds, window, &scene, inks),
            )
            .absolute()
            .size_full(),
        )
        .into_any_element()
}

/// The expanded plate's project and code row: the fitted project in the
/// configured project face and the pane's code beside it, centred in the
/// strip's 172 px room.
fn project_row(
    placement: &Placement,
    metrics: Metrics,
    inks: Inks,
    ink: &Ink<'_>,
    area: Rect,
) -> Option<AnyElement> {
    let display = &placement.display;
    let size = Style::CutPaste.project_size(ink.text_size);
    let height = size.max(ink.text_size);
    let mut row = div()
        .absolute()
        .left(px(
            area.left + STRIP_TEXT_LEAD * (area.width() / CANVAS_WIDTH)
        ))
        .top(px(area.top
            + STRIP_TEXT_Y * (area.height() / CANVAS_HEIGHT)
            - height / 2.))
        .w(px(STRIP_TEXT_MAX * (area.width() / CANVAS_WIDTH)))
        .h(px(height))
        .flex()
        .flex_row()
        .items_center()
        .justify_center()
        .gap(px(metrics.gap));
    let mut any = false;
    if let Some(project) = &display.project {
        any = true;
        row = row.child(
            div()
                .debug_selector(|| "identity-project".into())
                .flex_none()
                .text_size(px(size))
                .line_height(px(size))
                .text_font(ink.project)
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(inks.project_text()))
                .whitespace_nowrap()
                .child(crate::sidebar::label_text(project)),
        );
    }
    if let Some(code) = display.line.iter().find(|part| part.role == Role::Code) {
        any = true;
        row = row.child(
            div()
                .debug_selector(|| "identity-code".into())
                .flex_none()
                .text_size(px(ink.text_size))
                .line_height(px(ink.text_size))
                .text_font(ink.mono)
                .font_weight(crate::config::font_for(ink.mono).weight)
                .text_color(rgb(inks.code_text()))
                .whitespace_nowrap()
                .child(crate::sidebar::label_text(&code.shaped())),
        );
    }
    any.then(|| row.into_any_element())
}

/// The expanded plate's ordinal in its 26 × 26 box over the burst.
fn ordinal_layer(placement: &Placement, inks: Inks, ink: &Ink<'_>, area: Rect) -> AnyElement {
    let Some(part) = placement
        .display
        .line
        .iter()
        .find(|part| part.role == Role::Ordinal)
    else {
        return div().into_any_element();
    };
    let text = part.shaped();
    let font = crate::config::font_for(ink.mono);
    let natural = ordinal_size(ink.text_size);
    let colour = inks.ordinal_text();
    let box_ = ordinal_box(area);
    div()
        .debug_selector(|| "identity-ordinal".into())
        .absolute()
        .left(px(box_.left))
        .top(px(box_.top))
        .w(px(box_.width()))
        .h(px(box_.height()))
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
        .into_any_element()
}

/// The folded tab: the 26 px mini square at the leading inset and the line in
/// the column it leaves.
fn tab(
    placement: &Placement,
    metrics: Metrics,
    reading: Reading,
    ink: &Ink<'_>,
    plate: Rect,
) -> AnyElement {
    let scene = scene(placement, ink);
    let hue = hue(ink.tint, ink.theme);
    let inks = Inks::of(reading, ink.color_mode, hue, scene.is_some());
    let rect = placement.rect;
    // The badge's 1 px border shifts absolute children inward, so the art box
    // and the line subtract it to sit on the measured plate.
    let (left, top) = (
        rect.left - plate.left - BORDER,
        rect.top - plate.top - BORDER,
    );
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
    let box_ = match scene {
        Some(scene) => box_.child(tab_art(scene, metrics, inks)),
        None => box_,
    };
    let line = div().flex().items_center().gap(px(metrics.gap)).children(
        placement
            .display
            .line
            .iter()
            .map(|part| part_of(part.role, &part.shaped(), reading, ink)),
    );
    let lead = metrics.inset + metrics.mark + metrics.mark_gap;
    div()
        .child(box_)
        .child(
            div()
                .absolute()
                .left(px(left))
                .top(px(top))
                .w(px(rect.width()))
                .h(px(rect.height()))
                .flex()
                .items_center()
                .pl(px(lead))
                .pr(px(metrics.inset))
                .child(line),
        )
        .into_any_element()
}

/// The folded tab's mini `case 16` square and reversed burst, under the
/// `identity-cutpaste-tab` selector so a proof reads one canvas and never the
/// other.
fn tab_art(scene: Scene, metrics: Metrics, inks: Inks) -> AnyElement {
    div()
        .debug_selector(|| "identity-cutpaste-tab".into())
        .absolute()
        .size_full()
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| paint_tab(bounds, window, &scene, metrics, inks),
            )
            .absolute()
            .size_full(),
        )
        .into_any_element()
}

/// The window's extent for `bounds`: origin across and down, width and height.
fn extent(bounds: Bounds<Pixels>) -> (f32, f32, f32, f32) {
    (
        f32::from(bounds.origin.x),
        f32::from(bounds.origin.y),
        f32::from(bounds.size.width),
        f32::from(bounds.size.height),
    )
}

/// The expanded sweep's sheet frame for a canvas at `bounds`.
fn frame_of(bounds: Bounds<Pixels>) -> Frame {
    let (ox, oy, width, height) = extent(bounds);
    Frame::expanded(Rect::new(ox, oy, width, height))
}

/// The plate's torn outline in the window's pixels for a canvas at `bounds`.
fn outline_of(bounds: Bounds<Pixels>) -> Vec<(f32, f32)> {
    let (ox, oy, width, height) = extent(bounds);
    plate_outline(width, height)
        .into_iter()
        .map(|(x, y)| (ox + x, oy + y))
        .collect()
}

/// The plate's ear-clipped triangles in the window's pixels for a canvas at
/// `bounds`.
fn triangles_of(bounds: Bounds<Pixels>) -> Vec<[(f32, f32); 3]> {
    let (ox, oy, width, height) = extent(bounds);
    plate_triangles(width, height)
        .into_iter()
        .map(|triangle| triangle.map(|(x, y)| (ox + x, oy + y)))
        .collect()
}

/// `colour` as the `rrggbbaa` value [`rgba`] paints at `alpha` out of 255.
fn with_alpha(colour: u32, alpha: u32) -> u32 {
    (colour << 8) | (alpha & 0xff)
}

/// Fills the closed polygon `points` — already in the window's pixels — in
/// `colour` at `alpha` out of 255.
fn fill_path(window: &mut Window, points: &[(f32, f32)], colour: u32, alpha: u32) {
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
        window.paint_path(path, rgba(with_alpha(colour, alpha)));
    }
}

/// Strokes the closed polygon `points` — already in the window's pixels — in
/// `colour` at `width`.
fn stroke_closed(window: &mut Window, points: &[(f32, f32)], colour: u32, width: f32) {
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

/// Strokes the open polyline `points` — already in the window's pixels — in
/// `colour` at `width`.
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

/// Fills the polygon `points` — already in the window's pixels — cut to each
/// of the plate's convex `triangles`.
fn paint_clipped(
    window: &mut Window,
    points: &[(f32, f32)],
    triangles: &[[(f32, f32); 3]],
    colour: u32,
    alpha: u32,
) {
    for triangle in triangles {
        let kept = clip_convex(points, triangle);
        fill_path(window, &kept, colour, alpha);
    }
}

/// The plate's torn outline and ear-clipped triangles in the window's pixels,
/// as one value the art layer clips against.
#[derive(Clone, Copy)]
struct PlateClip<'a> {
    /// The torn `.folio.t31` outline.
    outline: &'a [(f32, f32)],
    /// Its ear-clipped triangles.
    triangles: &'a [[(f32, f32); 3]],
}

/// Paints the rectangle `(x, y, width, height)` in the window's pixels in
/// `colour` at `alpha`: one quad where it lies inside the plate, cut to the
/// plate's triangles where it crosses the torn outline.
fn paint_rect_clipped(
    window: &mut Window,
    rect: (f32, f32, f32, f32),
    colour: u32,
    alpha: u32,
    clip: PlateClip<'_>,
) {
    let (x, y, width, height) = rect;
    if width <= 0. || height <= 0. {
        return;
    }
    let quad = [
        (x, y),
        (x + width, y),
        (x + width, y + height),
        (x, y + height),
    ];
    if quad
        .iter()
        .all(|&corner| inside_outline(corner, clip.outline))
    {
        window.paint_quad(fill(
            Bounds::new(point(px(x), px(y)), size(px(width), px(height))),
            rgba(with_alpha(colour, alpha)),
        ));
        return;
    }
    paint_clipped(window, &quad, clip.triangles, colour, alpha);
}

/// Paints the plate: its torn `.folio.t31` outline filled with the paper and
/// stroked once in its edge, inset half a pixel so the 1 px edge lies inside
/// the plate.
fn paint_plate(bounds: Bounds<Pixels>, window: &mut Window, inks: Inks) {
    let (ox, oy, width, height) = extent(bounds);
    let outline: Vec<(f32, f32)> = plate_outline(width, height)
        .into_iter()
        .map(|(x, y)| (ox + x, oy + y))
        .collect();
    fill_path(window, &outline, inks.ground, 0xff);
    let inset = BORDER / 2.;
    let edge: Vec<(f32, f32)> = plate_outline(width - 2. * inset, height - 2. * inset)
        .into_iter()
        .map(|(x, y)| (ox + inset + x, oy + inset + y))
        .collect();
    stroke_closed(window, &edge, inks.edge, BORDER);
}

/// Paints the expanded plate's base art in the Atlas's order: the 2400 grain
/// boxes, the tilted accent band and its 1820 halftone dots, all cut to the
/// plate's torn outline.
fn paint_base(bounds: Bounds<Pixels>, window: &mut Window, scene: &Scene, inks: Inks) {
    let frame = frame_of(bounds);
    let outline = outline_of(bounds);
    let triangles = triangles_of(bounds);
    let clip = PlateClip {
        outline: &outline,
        triangles: &triangles,
    };
    for box_ in grain(scene.detail) {
        let width = box_.w.max(GRAIN_FLOOR);
        let height = box_.h.max(GRAIN_FLOOR);
        let rect = frame.rect(box_.x, box_.y, width, height);
        paint_rect_clipped(window, rect, inks.texture, GRAIN_ALPHA, clip);
    }
    let band: Vec<(f32, f32)> = band_quad()
        .into_iter()
        .map(|(x, y)| frame.point(x, y))
        .collect();
    paint_clipped(window, &band, &triangles, inks.accent, 0xff);
    for dot in dots() {
        let (cx, cy) = frame.point(dot.0, dot.1);
        let side_x = 2. * DOT_SIZE * frame.ux;
        let side_y = 2. * DOT_SIZE * frame.uy;
        paint_rect_clipped(
            window,
            (cx - side_x / 2., cy - side_y / 2., side_x, side_y),
            inks.texture,
            DOT_ALPHA,
            clip,
        );
    }
}

/// Shapes `text` in `font` at `size`.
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

/// The four corners of one host slip in the sheet's canvas: the
/// `box(-width/2, -27, width - 1, 51)` turned by `slip.offset` about the slip's
/// centre.
fn slip_quad(slip: &Slip, width: f32) -> [(f32, f32); 4] {
    let (sin, cos) = slip.offset.sin_cos();
    let left = -width / 2.;
    let right = width / 2. - SLIP_GAP;
    let top = SLIP_TOP;
    let bottom = SLIP_TOP + SLIP_HEIGHT;
    let point = |x: f32, y: f32| (slip.x + x * cos - y * sin, slip.y + x * sin + y * cos);
    [
        point(left, top),
        point(right, top),
        point(right, bottom),
        point(left, bottom),
    ]
}

impl HostLayout {
    /// Paints the glyphs whose source bytes fall in `start..end`, centred on
    /// `slip` and fitted to its `width - 5` maximum; the glyph keeps its
    /// original shaping and stands upright on the rotated baseline anchor.
    fn paint_cluster(
        &self,
        window: &mut Window,
        start: usize,
        end: usize,
        slip: &Slip,
        colour: u32,
    ) {
        let start_x = self.line.x_for_index(start).as_f32();
        let end_x = self.line.x_for_index(end).as_f32();
        let span = (end_x - start_x).max(1.);
        let max_width = (self.width * self.frame.ux - TEXT_INSET).max(0.);
        let scale = (max_width / span).min(1.);
        let fitted = self.natural * scale;
        if fitted <= 0. || max_width <= 0. {
            return;
        }
        let (cx, cy) = self.frame.point(slip.x, slip.y);
        let baseline = HOST_BASELINE * self.frame.uy;
        let (sin, cos) = slip.offset.sin_cos();
        let ink: Hsla = rgb(colour).into();
        for run in &self.line.runs {
            for glyph in &run.glyphs {
                if glyph.index < start || glyph.index >= end {
                    continue;
                }
                let local_x = (glyph.position.x.as_f32() - start_x) * scale - span * scale / 2.;
                let x = cx + local_x * cos - baseline * sin;
                let y = cy + local_x * sin + baseline * cos;
                let origin = point(px(x), px(y));
                if glyph.is_emoji {
                    let _ = window.paint_emoji(origin, run.font_id, glyph.id, px(fitted));
                } else {
                    let _ = window.paint_glyph(origin, run.font_id, glyph.id, px(fitted), ink);
                }
            }
        }
    }
}

/// Paints the expanded host: on its slips with alternating papers when the
/// workspace holds an accepted slot, or as one intact run centred in the host
/// band over the bare plate when it does not (H-06).
fn paint_host(
    bounds: Bounds<Pixels>,
    window: &mut Window,
    text: Option<&str>,
    scene: Option<Scene>,
    inks: Inks,
    font: &Font,
    natural: f32,
) {
    let Some(text) = text else {
        return;
    };
    if text.is_empty() {
        return;
    }
    let frame = frame_of(bounds);
    let line = shape(window, font, text, natural);
    let parts = clusters(text);
    let width = slip_width(parts.len());
    match scene {
        Some(scene) if width > 0. => {
            let layout = HostLayout {
                frame,
                line,
                natural,
                width,
            };
            let placed = slips(scene.detail, parts.len());
            let mut start = 0_usize;
            for (index, (cluster, slip)) in parts.iter().zip(placed.iter()).enumerate() {
                let end = start + cluster.len();
                let rev = index % 3 != 1;
                let fill = if rev { inks.deep } else { inks.ground };
                let corners: Vec<(f32, f32)> = slip_quad(slip, width)
                    .into_iter()
                    .map(|(x, y)| frame.point(x, y))
                    .collect();
                fill_path(window, &corners, fill, 0xff);
                layout.paint_cluster(window, start, end, slip, inks.host_text(rev));
                start = end;
            }
        }
        _ => paint_host_centred(window, &frame, &line, natural, inks.fallback_text),
    }
}

/// The exhausted workspace's host: the intact run centred in the host band and
/// scaled only as far as [`HOST_MAX_WIDTH`] needs, in the reading's own text
/// ink.
fn paint_host_centred(
    window: &mut Window,
    frame: &Frame,
    line: &ShapedLine,
    natural: f32,
    colour: u32,
) {
    let width = line.width().as_f32();
    let scale = if width > 0. {
        (HOST_MAX_WIDTH * frame.ux / width).min(1.)
    } else {
        1.
    };
    let fitted = natural * scale;
    if fitted <= 0. {
        return;
    }
    let centre = frame.point(
        TEXT_LEAD + HOST_MAX_WIDTH / 2.,
        HOST_BASELINE + HOST_Y_BASE + HOST_Y_SPAN / 2.,
    );
    let start = centre.0 - width * scale / 2.;
    let ink: Hsla = rgb(colour).into();
    for run in &line.runs {
        for glyph in &run.glyphs {
            let x = start + glyph.position.x.as_f32() * scale;
            let origin = point(px(x), px(centre.1));
            if glyph.is_emoji {
                let _ = window.paint_emoji(origin, run.font_id, glyph.id, px(fitted));
            } else {
                let _ = window.paint_glyph(origin, run.font_id, glyph.id, px(fitted), ink);
            }
        }
    }
}

/// Paints the expanded plate's top art in the Atlas's order: the paper strip
/// box, the clipped burst in the ink and the flexing accent underline.
fn paint_top(bounds: Bounds<Pixels>, window: &mut Window, scene: &Scene, inks: Inks) {
    let frame = frame_of(bounds);
    let triangles = triangles_of(bounds);
    let strip: Vec<(f32, f32)> = project_strip_quad()
        .into_iter()
        .map(|(x, y)| frame.point(x, y))
        .collect();
    fill_path(window, &strip, inks.deep, 0xff);
    let burst: Vec<(f32, f32)> = expanding_burst(scene.form, scene.cut)
        .into_iter()
        .map(|(x, y)| frame.point(x, y))
        .collect();
    paint_clipped(window, &burst, &triangles, inks.burst, 0xff);
    let line: Vec<(f32, f32)> = underline_points(scene.underline)
        .into_iter()
        .map(|(x, y)| frame.point(x, y))
        .collect();
    stroke_open(window, &line, inks.accent, UNDERLINE_STROKE * frame.ux);
}

/// Paints the ordinal centred in its box and fitted to it and the Atlas's
/// 26-unit maximum (AX-02).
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
    let line = shape(window, font, text, natural);
    let (box_width, box_height) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
    let run_width = line.width().as_f32();
    let line_height = line.ascent.as_f32() + line.descent.as_f32();
    let scale = ordinal_scale(run_width, line_height, box_width, box_height);
    if scale <= 0. {
        return;
    }
    let fitted = natural * scale;
    let start = f32::from(bounds.origin.x) + (box_width - run_width * scale) / 2.;
    let baseline = f32::from(bounds.origin.y)
        + (box_height - line_height * scale) / 2.
        + line.ascent.as_f32() * scale;
    let ink: Hsla = rgb(colour).into();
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

/// Paints the folded tab's 28-unit mini canvas: the turned 22-unit ink square
/// and the paper burst reversed out of it (Atlas mini `ix === 16`).
fn paint_tab(
    bounds: Bounds<Pixels>,
    window: &mut Window,
    scene: &Scene,
    metrics: Metrics,
    inks: Inks,
) {
    let (ox, oy) = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
    let frame = Frame::tab(metrics).at(ox, oy);
    let square: Vec<(f32, f32)> = tab_square(scene.cut)
        .into_iter()
        .map(|(x, y)| frame.point(x, y))
        .collect();
    fill_path(window, &square, inks.deep, 0xff);
    let burst: Vec<(f32, f32)> = tab_burst(scene.form, scene.cut)
        .into_iter()
        .map(|(x, y)| frame.point(x, y))
        .collect();
    fill_path(window, &burst, inks.tab_reverse, 0xff);
}
