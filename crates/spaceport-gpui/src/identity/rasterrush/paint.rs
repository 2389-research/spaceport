// ABOUTME: Raster Rush's painter: the sunset, striped sun, star field, ridge, perspective grid, chrome host, scrolling lines, glint and folded sun.
// ABOUTME: Holds GPUI types and decides no colour, size, form or motion: its caller brings all four.

//! Treatment 35's painted plate (D3.35, Atlas `volumeArt` `ix = 19`), inside
//! [`super`]'s constants and in the Atlas branch's painting order: the tri-band
//! sunset, the clipped sun with its `1 + F` rotated paper slits, the 55 seeded
//! stars, the paper terrain ridge, the plain lower strip, the 19 static
//! perspective lines, the sheared chrome host in its seven-stop bands, the
//! plain project strip, the eight scrolling horizontal lines and the four-point
//! glint; and the folded tab's sampled sun with its `1 + F` cuts.
//!
//! Every colour comes from [`palette`](super::super::palette) through the
//! [`Reading`](super::super::palette::Reading) and [`super`]'s held volume-ink
//! helpers, every polygon from [`super`]'s geometry and every size from the
//! supermodule's constants: this module chooses none of them. Only the glint
//! and scrolling lines read a clock, through [`super::clock`], which stands at
//! zero where the plate may not animate and never runs on the folded tab.
//! GPUI 0.3 offers two-stop linear gradients and no skew or gradient fill for
//! shaped glyphs, so the sun and tab sun are sampled into wedges, the chrome
//! host is painted once per horizontal band under a content mask and the four
//! stop sky is laid as a solid third and two gradient thirds; the module doc
//! records each as a deviation.

use gpui::{
    AnyElement, Bounds, ContentMask, Font, FontWeight, Hsla, PathBuilder, Pixels, ShapedLine,
    SharedString, TextRun, Window, canvas, div, fill, linear_color_stop, linear_gradient, point,
    prelude::*, px, rgb, rgba, size,
};
use spaceport_widgets::fonts::StyledFont;

use super::super::display::{Density, Metrics, Role, Style};
use super::super::measure::{Placement, Rect};
use super::super::paint::{Ink, part_of, role_colour, selector};
use super::super::palette::Reading;
use super::{
    BORDER, CHROME_BASELINE, Frame, GRID_FIRST, GRID_LAST, GRID_STROKE, GRID_TOP, PLATE_HEIGHT,
    PLATE_WIDTH, SCROLL_STROKE, SHADOW_BASELINE, SHADOW_OFFSET_X, SKY_STOP, STRIP_HEIGHT,
    STRIP_LEFT, STRIP_TOP, STRIP_WIDTH, SUN_CENTRE, SUN_CLIP, SUN_GRADIENT_BOTTOM,
    SUN_GRADIENT_TOP, SUN_RADIUS, SUN_SAMPLES, TAB_SUN_CENTRE, TAB_SUN_GRADIENT_BOTTOM,
    TAB_SUN_GRADIENT_TOP, TAB_SUN_RADIUS, TAB_SUN_SAMPLES, TEXT_LEAD, chrome_bands, circle_points,
    clock, disc_gradient_at, dye_ink, glint_points, grid_ink, grid_line, host_fit, host_origin,
    host_point, light_ink, opaque, scroll_ink, scroll_lines, sector_mid_y, sector_points, star_ink,
    stars, sun_ink, sun_slits, tab_slits, terrain_points,
};

/// Everything one plate's canvas paints, as plain data.
#[derive(Clone, Copy, Debug)]
struct Scene {
    /// `C`: the slit rotation `C·π/4` and the folded cuts.
    cut: u8,
    /// `D`: the seed the 55 fixed stars are drawn from.
    detail: u32,
    /// The clock in seconds: the expanded plate's motion, zero where it may
    /// not animate and never read in the folded tab.
    elapsed: f64,
    /// `F`: the slit count `1 + F`, the terrain's offset and the folded cuts.
    form: u8,
}

/// The inks one plate paints with, decided once from the reading and the
/// colour mode.
#[derive(Clone, Copy, Debug)]
struct Strokes {
    /// The chrome host's seven held gradient stops `B, F, F, B, P, A, F`.
    chrome: [u32; 7],
    /// The painted accent `A`: the sunset's foot, sun's foot and folded sun.
    dye: u32,
    /// The plate's paper, the sky's head, the ridge, the strips and the slits.
    ground: u32,
    /// The held static perspective grid ink.
    grid: u32,
    /// The held light ink `F`: the glint and the chrome's white bands.
    light: u32,
    /// The held scrolling line ink.
    scroll: u32,
    /// The star field's ink: the held light ink at the Atlas `0xbb` alpha.
    star: u32,
    /// The four held sunset stops `P, P, B@0x99, A`.
    sky: [u32; 4],
    /// The held third ink `Y`: the sun's head.
    sun: u32,
}

impl Strokes {
    /// The inks for `reading` in `ink`'s colour mode and tint.
    fn of(reading: Reading, ink: &Ink<'_>) -> Self {
        let mode = ink.color_mode;
        let hue = super::hue(ink.tint, ink.theme);
        Self {
            chrome: super::chrome_stops(reading, mode, hue),
            dye: dye_ink(reading, mode, hue),
            ground: reading.ground,
            grid: grid_ink(reading, mode, hue),
            light: light_ink(reading, mode, hue),
            scroll: scroll_ink(reading, mode, hue),
            sky: super::sky_stops(reading, mode, hue),
            star: star_ink(reading, mode, hue),
            sun: sun_ink(reading, mode, hue),
        }
    }
}

/// The inks a host canvas paints with: the chrome stops and shadow when the
/// workspace holds a slot, or the reading's muted word ink where it has no
/// art to draw (H-06).
#[derive(Clone, Copy, Debug)]
struct HostPaint {
    /// The seven held chrome stops, or `None` where no art is drawn.
    chrome: Option<[u32; 7]>,
    /// The solid fallback ink used when `chrome` is `None`.
    fallback: u32,
    /// The paper shadow drawn behind the chrome pass.
    shadow: u32,
}

/// The scene one plate draws from `ink`, or `None` where the workspace holds
/// every slot and there is no art to draw (H-06).
fn scene(placement: &Placement, ink: &Ink<'_>) -> Option<Scene> {
    let display = &placement.display;
    let inputs = display.commit.art.inputs?;
    Some(Scene {
        cut: inputs.cut,
        detail: inputs.detail,
        elapsed: clock(ink.animates, display.density),
        form: inputs.form,
    })
}

/// The Raster Rush body inside `paint::badge`'s plate: the art canvas, the
/// host canvas, the front strip/motion canvas and the words.
pub(crate) fn body(
    placement: &Placement,
    metrics: Metrics,
    reading: Reading,
    ink: &Ink<'_>,
    plate: Rect,
) -> AnyElement {
    match placement.display.density {
        Density::Expanded => expanded(placement, reading, ink, plate),
        Density::Tab => tab(placement, metrics, reading, ink, plate),
    }
}

/// The inner plate's box in the badge's content coordinates: the badge's 1 px
/// border shifts absolute children inward, so every absolute layer subtracts
/// it to sit on the box the measure step returned.
fn inner_mask(placement: &Placement, plate: Rect) -> Rect {
    let mask = placement.mask;
    Rect::new(
        mask.left - plate.left - BORDER,
        mask.top - plate.top - BORDER,
        mask.width(),
        mask.height(),
    )
}

/// The expanded plate: the back canvas, the chrome host, the front
/// strip/motion canvas and the plain-strip words, in that stacking order.
fn expanded(placement: &Placement, reading: Reading, ink: &Ink<'_>, plate: Rect) -> AnyElement {
    let area = inner_mask(placement, plate);
    let scene = scene(placement, ink);
    let strokes = Strokes::of(reading, ink);
    let host = placement
        .display
        .line
        .iter()
        .find(|part| part.role == Role::Host);
    let mut layers: Vec<AnyElement> = Vec::with_capacity(4);
    if let Some(scene) = scene {
        layers.push(back_layer(area, scene, strokes));
    }
    if let Some(host) = host {
        layers.push(host_layer(
            area,
            host,
            ink,
            HostPaint {
                chrome: scene.map(|_| strokes.chrome),
                fallback: role_colour(Role::Host, reading),
                shadow: strokes.ground,
            },
        ));
    }
    if let Some(scene) = scene {
        layers.push(front_layer(area, scene, strokes));
    }
    layers.push(words(placement, reading, ink, plate));
    div().children(layers).into_any_element()
}

/// The back canvas, under `identity-rasterrush`: the sunset, sun, stars, ridge,
/// lower strip and static grid.
fn back_layer(area: Rect, scene: Scene, strokes: Strokes) -> AnyElement {
    div()
        .debug_selector(|| "identity-rasterrush".into())
        .absolute()
        .left(px(area.left))
        .top(px(area.top))
        .w(px(area.width()))
        .h(px(area.height()))
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| paint_back(bounds, window, &scene, strokes),
            )
            .absolute()
            .size_full(),
        )
        .into_any_element()
}

/// The chrome host canvas, under `identity-host`: the sheared host in its
/// chrome bands and paper shadow, or the solid fallback word where no art is
/// drawn.
fn host_layer(
    area: Rect,
    host: &super::super::display::Part,
    ink: &Ink<'_>,
    paint: HostPaint,
) -> AnyElement {
    let text = host.shaped();
    let natural = super::host_size(ink.text_size);
    let mut font = crate::config::font_for(ink.project);
    font.weight = FontWeight::SEMIBOLD;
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
                    paint_host(bounds, window, &text, natural, &font, paint)
                },
            )
            .absolute()
            .size_full(),
        )
        .into_any_element()
}

/// The front canvas, under `identity-rasterrush-front`: the plain project
/// strip over the host's descenders, the eight scrolling grid lines and the
/// glint star.
fn front_layer(area: Rect, scene: Scene, strokes: Strokes) -> AnyElement {
    div()
        .debug_selector(|| "identity-rasterrush-front".into())
        .absolute()
        .left(px(area.left))
        .top(px(area.top))
        .w(px(area.width()))
        .h(px(area.height()))
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| paint_front(bounds, window, &scene, strokes),
            )
            .absolute()
            .size_full(),
        )
        .into_any_element()
}

/// The expanded plate's words — the project, the separator and the ordinal —
/// centred inside the Atlas plain strip `box(12, 65, 204, 21, P)`.
fn words(placement: &Placement, reading: Reading, ink: &Ink<'_>, plate: Rect) -> AnyElement {
    let display = &placement.display;
    let frame = Frame::expanded(placement.rect);
    let (strip_x, strip_y, strip_w, strip_h) =
        frame.rect(STRIP_LEFT, STRIP_TOP, STRIP_WIDTH, STRIP_HEIGHT);
    let ordinal = display.line.iter().find(|part| part.role == Role::Ordinal);
    let mut lower: Vec<AnyElement> = Vec::with_capacity(3);
    if let Some(project) = &display.project {
        lower.push(project_line(project, reading, ink));
    }
    if display.project.is_some() && ordinal.is_some() {
        lower.push(separator_line(reading, ink));
    }
    if let Some(ordinal) = ordinal {
        lower.push(ordinal_line(ordinal, reading, ink));
    }
    div()
        .absolute()
        .left(px(strip_x - plate.left - BORDER))
        .top(px(strip_y - plate.top - BORDER))
        .w(px(strip_w))
        .h(px(strip_h))
        .flex()
        .items_center()
        .pl(px((TEXT_LEAD - STRIP_LEFT) * frame.ux))
        .children(lower)
        .into_any_element()
}

/// The expanded plate's project line in the configured project face at
/// [`Style::RasterRush`]'s scale, semibold on its single line box.
fn project_line(project: &str, reading: Reading, ink: &Ink<'_>) -> AnyElement {
    let size = Style::RasterRush.project_size(ink.text_size);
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

/// The Atlas's three spaces between the project and the ordinal, shaped in the
/// monospaced face the measure step reserves room for.
fn separator_line(reading: Reading, ink: &Ink<'_>) -> AnyElement {
    let size = Style::RasterRush.project_size(ink.text_size);
    div()
        .flex_none()
        .text_size(px(size))
        .line_height(px(size))
        .text_font(ink.mono)
        .font_weight(crate::config::font_for(ink.mono).weight)
        .text_color(rgb(role_colour(Role::Ordinal, reading)))
        .whitespace_nowrap()
        .child(crate::sidebar::label_text(super::SEPARATOR))
        .into_any_element()
}

/// The ordinal on the strip: the display's literal `#n` at the project size in
/// the monospaced face, never elided.
fn ordinal_line(part: &super::super::display::Part, reading: Reading, ink: &Ink<'_>) -> AnyElement {
    let role = part.role;
    let size = Style::RasterRush.project_size(ink.text_size);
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

/// The folded tab: the 26 px mini sun box at the tab's leading inset when the
/// workspace holds a slot, and the words in the column the box leaves.
fn tab(
    placement: &Placement,
    metrics: Metrics,
    reading: Reading,
    ink: &Ink<'_>,
    plate: Rect,
) -> AnyElement {
    let mask = inner_mask(placement, plate);
    let scene = scene(placement, ink);
    let strokes = Strokes::of(reading, ink);
    let box_ = div()
        .debug_selector(|| "identity-mark".into())
        .absolute()
        .left(px(mask.left))
        .top(px(mask.top))
        .w(px(mask.width()))
        .h(px(mask.height()))
        .overflow_hidden();
    let box_ = match scene {
        Some(scene) => box_.child(
            div()
                .debug_selector(|| "identity-rasterrush-tab".into())
                .absolute()
                .size_full()
                .child(
                    canvas(
                        |_, _, _| (),
                        move |bounds, _, window, _| {
                            paint_tab(bounds, window, &scene, strokes, metrics)
                        },
                    )
                    .absolute()
                    .size_full(),
                ),
        ),
        None => box_,
    };
    let rect = placement.rect;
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
                .left(px(rect.left - plate.left - BORDER))
                .top(px(rect.top - plate.top - BORDER))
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

/// The outer plate rect from a layer canvas `bounds`: the layer covers the
/// inner plate, so expanding by the 1 px border recovers the destination plate
/// the sheet is drawn on.
fn frame_of(bounds: Bounds<Pixels>) -> Frame {
    let (ox, oy) = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
    let (width, height) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
    Frame::expanded(Rect::new(
        ox - BORDER,
        oy - BORDER,
        width + 2. * BORDER,
        height + 2. * BORDER,
    ))
}

/// Paints the back canvas in the Atlas's order: sunset, clipped sun and slits,
/// stars, ridge, lower strip and static perspective lines.
fn paint_back(bounds: Bounds<Pixels>, window: &mut Window, scene: &Scene, strokes: Strokes) {
    let frame = frame_of(bounds);
    paint_sky(window, &frame, strokes);
    paint_sun(window, &frame, scene, strokes);
    paint_stars(window, &frame, scene, strokes);
    paint_terrain(window, &frame, scene, strokes);
    quad_sheet(
        window,
        &frame,
        0.,
        GRID_TOP,
        PLATE_WIDTH,
        PLATE_HEIGHT - GRID_TOP,
        opaque(strokes.ground),
    );
    paint_grid(window, &frame, strokes);
}

/// Paints the front canvas in the Atlas's order: the plain project strip over
/// the host's descenders, the eight scrolling horizontal lines and the glint.
fn paint_front(bounds: Bounds<Pixels>, window: &mut Window, scene: &Scene, strokes: Strokes) {
    let frame = frame_of(bounds);
    quad_sheet(
        window,
        &frame,
        STRIP_LEFT,
        STRIP_TOP,
        STRIP_WIDTH,
        STRIP_HEIGHT,
        opaque(strokes.ground),
    );
    for y in scroll_lines(scene.elapsed) {
        let points = [frame.point(0., y), frame.point(PLATE_WIDTH, y)];
        stroke_open(
            window,
            &points,
            opaque(strokes.scroll),
            SCROLL_STROKE * frame.ux,
        );
    }
    let points: Vec<(f32, f32)> = glint_points(scene.elapsed)
        .into_iter()
        .map(|(x, y)| frame.point(x, y))
        .collect();
    fill_path(window, &points, opaque(strokes.light));
}

/// The sunset: the first third in paper, then the two linear-gradient thirds
/// from paper through the composite companion to the accent.
fn paint_sky(window: &mut Window, frame: &Frame, strokes: Strokes) {
    quad_sheet(
        window,
        frame,
        0.,
        SKY_STOP[0],
        PLATE_WIDTH,
        SKY_STOP[1] - SKY_STOP[0],
        opaque(strokes.sky[0]),
    );
    gradient_sheet(
        window,
        frame,
        (0., SKY_STOP[1], PLATE_WIDTH, SKY_STOP[2] - SKY_STOP[1]),
        opaque(strokes.sky[0]),
        opaque(strokes.sky[2]),
    );
    gradient_sheet(
        window,
        frame,
        (0., SKY_STOP[2], PLATE_WIDTH, SKY_STOP[3] - SKY_STOP[2]),
        opaque(strokes.sky[2]),
        opaque(strokes.sky[3]),
    );
}

/// The clipped sun: [`SUN_SAMPLES`] wedges reading the `Y→A` vertical gradient
/// at their centroid heights, then the `1 + F` paper slits.
fn paint_sun(window: &mut Window, frame: &Frame, scene: &Scene, strokes: Strokes) {
    let (x, y, width, height) = frame.rect(SUN_CLIP.0, SUN_CLIP.1, SUN_CLIP.2, SUN_CLIP.3);
    let mask = ContentMask {
        bounds: Bounds::new(point(px(x), px(y)), size(px(width), px(height))),
    };
    window.with_content_mask(Some(mask), |window| {
        for index in 0..SUN_SAMPLES {
            let mid = sector_mid_y(SUN_CENTRE, SUN_RADIUS, index, SUN_SAMPLES);
            let colour = disc_gradient_at(
                mid,
                SUN_GRADIENT_TOP,
                SUN_GRADIENT_BOTTOM,
                strokes.sun,
                strokes.dye,
            );
            let wedge = sector_points(SUN_CENTRE, SUN_RADIUS, index, SUN_SAMPLES);
            fill_sheet(window, frame, &wedge, opaque(colour));
        }
        for slit in sun_slits(scene.form, scene.cut) {
            fill_sheet(window, frame, &slit, opaque(strokes.ground));
        }
    });
}

/// The 55 fixed stars `D` places, each in the held ink at the Atlas `0xbb`
/// alpha.
fn paint_stars(window: &mut Window, frame: &Frame, scene: &Scene, strokes: Strokes) {
    let colour = strokes.star;
    for star in stars(scene.detail) {
        let points: Vec<(f32, f32)> = circle_points((star.x, star.y), star.r)
            .into_iter()
            .map(|(x, y)| frame.point(x, y))
            .collect();
        fill_path(window, &points, colour);
    }
}

/// The paper terrain ridge `terrain(217, 0, 190, 100, .73, 2, F, P)`.
fn paint_terrain(window: &mut Window, frame: &Frame, scene: &Scene, strokes: Strokes) {
    let points: Vec<(f32, f32)> = terrain_points(scene.form)
        .into_iter()
        .map(|(x, y)| frame.point(x, y))
        .collect();
    fill_path(window, &points, opaque(strokes.ground));
}

/// The 19 static perspective lines `ln(201 + 18i, 83, 201 + 62i, 117, B+'a4',
/// .8)` for `i = −9..9`.
fn paint_grid(window: &mut Window, frame: &Frame, strokes: Strokes) {
    for index in GRID_FIRST..=GRID_LAST {
        let (from, to) = grid_line(index);
        let points = [frame.point(from.0, from.1), frame.point(to.0, to.1)];
        stroke_open(
            window,
            &points,
            opaque(strokes.grid),
            GRID_STROKE * frame.ux,
        );
    }
}

/// Paints the folded tab's mini canvas: the sampled 13-unit sun and its
/// `1 + F` paper cuts, without the ridge, flare or grid (Atlas mini `ix === 19`).
fn paint_tab(
    bounds: Bounds<Pixels>,
    window: &mut Window,
    scene: &Scene,
    strokes: Strokes,
    metrics: Metrics,
) {
    let (ox, oy) = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
    let frame = Frame::tab(metrics).at(ox, oy);
    for index in 0..TAB_SUN_SAMPLES {
        let mid = sector_mid_y(TAB_SUN_CENTRE, TAB_SUN_RADIUS, index, TAB_SUN_SAMPLES);
        let colour = disc_gradient_at(
            mid,
            TAB_SUN_GRADIENT_TOP,
            TAB_SUN_GRADIENT_BOTTOM,
            strokes.sun,
            strokes.dye,
        );
        let wedge = sector_points(TAB_SUN_CENTRE, TAB_SUN_RADIUS, index, TAB_SUN_SAMPLES);
        fill_sheet(window, &frame, &wedge, opaque(colour));
    }
    for slit in tab_slits(scene.form, scene.cut) {
        fill_sheet(window, &frame, &slit, opaque(strokes.ground));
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

/// Paints the chrome host: the shaped host at its fitted size, then either the
/// solid fallback word where no art is drawn or the paper shadow and chrome
/// passes, one per horizontal chrome band under a content mask, each band
/// carrying the shear's displacement at its mid height (Atlas
/// `at(18, 0, … transform(1, 0, −.19, 1, 10, 0))`).
fn paint_host(
    bounds: Bounds<Pixels>,
    window: &mut Window,
    text: &str,
    natural: f32,
    font: &Font,
    paint: HostPaint,
) {
    if text.is_empty() || natural <= 0. {
        return;
    }
    let line = shape(&*window, font, text, natural);
    let width = line.width().as_f32();
    let scale = host_fit(width);
    let fitted = natural * scale;
    if fitted <= 0. {
        return;
    }
    let frame = frame_of(bounds);
    let run = GlyphRun {
        line: &line,
        scale,
        size: fitted,
        ux: frame.ux,
    };
    match paint.chrome {
        None => {
            let (x, baseline) = host_origin(0., CHROME_BASELINE);
            let (x, y) = frame.point(x, baseline);
            run.paint(window, x, y, paint.fallback);
        }
        Some(stops) => {
            let full = frame.rect(0., 0., PLATE_WIDTH, PLATE_HEIGHT);
            for band in chrome_bands(stops) {
                let top = frame.y + band.top * frame.uy;
                let bottom = frame.y + band.bottom * frame.uy;
                if bottom <= top {
                    continue;
                }
                let mask = ContentMask {
                    bounds: Bounds::new(
                        point(px(full.0), px(top)),
                        size(px(full.2), px(bottom - top)),
                    ),
                };
                let mid = (band.top + band.bottom) / 2.;
                window.with_content_mask(Some(mask), |window| {
                    let shadow = host_point(SHADOW_OFFSET_X, SHADOW_BASELINE, mid, 0.);
                    let (sx, sy) = frame.point(shadow.0, shadow.1);
                    run.paint(window, sx, sy, paint.shadow);
                    let chrome = host_point(0., CHROME_BASELINE, mid, 0.);
                    let (cx, cy) = frame.point(chrome.0, chrome.1);
                    run.paint(window, cx, cy, band.colour);
                });
            }
        }
    }
}

/// One shaped host line ready to paint at any band's origin and colour.
struct GlyphRun<'a> {
    /// The shaped line at its natural size.
    line: &'a ShapedLine,
    /// The scale fitting the run to [`super::HOST_MAX_WIDTH`].
    scale: f32,
    /// The glyph size after scaling.
    size: f32,
    /// One sheet unit across, in logical pixels.
    ux: f32,
}

impl GlyphRun<'_> {
    /// Paints one shaped host line at `(x, baseline)` in `colour` (`0xRRGGBB`),
    /// scaling its glyph advances by [`GlyphRun::scale`] and `ux`.
    fn paint(&self, window: &mut Window, x: f32, baseline: f32, colour: u32) {
        let ink: Hsla = rgb(colour).into();
        for run in &self.line.runs {
            for glyph in &run.glyphs {
                let at = x + glyph.position.x.as_f32() * self.scale * self.ux;
                let origin = point(px(at), px(baseline));
                if glyph.is_emoji {
                    let _ = window.paint_emoji(origin, run.font_id, glyph.id, px(self.size));
                } else {
                    let _ = window.paint_glyph(origin, run.font_id, glyph.id, px(self.size), ink);
                }
            }
        }
    }
}

/// A solid sheet rectangle in `colour_rgba`.
fn quad_sheet(
    window: &mut Window,
    frame: &Frame,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    colour_rgba: u32,
) {
    let (left, top, w, h) = frame.rect(x, y, width, height);
    if w <= 0. || h <= 0. {
        return;
    }
    window.paint_quad(fill(
        Bounds::new(point(px(left), px(top)), size(px(w), px(h))),
        rgba(colour_rgba),
    ));
}

/// A vertical linear-gradient sheet rectangle from `from_rgba` at the top to
/// `to_rgba` at the bottom.
fn gradient_sheet(
    window: &mut Window,
    frame: &Frame,
    area: (f32, f32, f32, f32),
    from_rgba: u32,
    to_rgba: u32,
) {
    let (left, top, w, h) = frame.rect(area.0, area.1, area.2, area.3);
    if w <= 0. || h <= 0. {
        return;
    }
    window.paint_quad(fill(
        Bounds::new(point(px(left), px(top)), size(px(w), px(h))),
        linear_gradient(
            180.,
            linear_color_stop(rgba(from_rgba), 0.),
            linear_color_stop(rgba(to_rgba), 1.),
        ),
    ));
}

/// Fills `points` — already in the window's pixels — with `colour_rgba`.
fn fill_path(window: &mut Window, points: &[(f32, f32)], colour_rgba: u32) {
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
        window.paint_path(path, rgba(colour_rgba));
    }
}

/// Strokes the open polyline `points` — already in the window's pixels — in
/// `colour_rgba` at `width`.
fn stroke_open(window: &mut Window, points: &[(f32, f32)], colour_rgba: u32, width: f32) {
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
        window.paint_path(path, rgba(colour_rgba));
    }
}

/// A sheet polygon through `frame`, filled in `colour_rgba`.
fn fill_sheet(window: &mut Window, frame: &Frame, points: &[(f32, f32)], colour_rgba: u32) {
    let placed: Vec<(f32, f32)> = points.iter().map(|&(x, y)| frame.point(x, y)).collect();
    fill_path(window, &placed, colour_rgba);
}
