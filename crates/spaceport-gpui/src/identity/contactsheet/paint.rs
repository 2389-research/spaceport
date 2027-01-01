// ABOUTME: Contact Sheet's painter: the film stock, sprockets, clipped aperture, sun, terrain, trees, grain, glint and tab.
// ABOUTME: Holds GPUI types and decides no colour, size, form or motion: its caller brings all four.

//! Treatment 23's painted plate (PRD §48), inside [`super`]'s constants: the
//! expanded plate's dark film stock with two rows of rounded sprocket holes;
//! the 121 × 70 picture aperture at (14, 18), clipped with a content mask,
//! holding the vertical sky gradient, the sun disc, three terrain bands, the
//! `1 + F` trees and the 680 fixed grain particles; the 26-unit glint that
//! sweeps the aperture while the plate may animate; and the folded tab's
//! 28 × 28 mini landscape: sky backdrop, mountain polygon, sun and `C`'s
//! knockout bands.
//!
//! Every colour comes from [`palette`](super::super::palette) through the
//! [`Reading`](super::super::palette::Reading), every size from the
//! supermodule's constants, and every form from [`super::sun_centre`],
//! [`super::sun_radius`], [`super::terrain_points`], [`super::tree_points`],
//! [`super::grain`] and the tab helpers: this module chooses none of them.
//! Only the glint reads a clock, through [`super::glint`], so the plate asks
//! for no frame of its own.

use gpui::{
    AnyElement, Bounds, ContentMask, FontWeight, PathBuilder, Pixels, Window, canvas, div, fill,
    linear_color_stop, linear_gradient, point, prelude::*, px, rgb, rgba, size,
};
use spaceport_settings::ColorMode;
use spaceport_widgets::fonts::StyledFont;

use super::super::display::{Density, Metrics, Style};
use super::super::measure::{Placement, Rect};
use super::super::paint::Ink;
use super::super::palette::Reading;
use super::{
    APERTURE, BORDER, CANVAS_HEIGHT, CANVAS_WIDTH, CIRCLE_SAMPLES, GLINT_HEIGHT, GLINT_PEAK_ALPHA,
    GLINT_WIDTH, GRAIN_DEEP_ALPHA, GRAIN_LIGHT_ALPHA, MINI_BOX, Particle, SKY_BOTTOM, SKY_TOP,
    SPROCKET_COLUMNS, SPROCKET_RADIUS, TAB_BACKDROP, TERRAIN_BANDS, TEXT_LEAD, TEXT_TRAIL,
    accent_ink, companion_ink, deep, glint, grain, hue, light, sprocket_rect, sun_centre,
    sun_radius, tab_band, tab_mountain, tab_sun, terrain_ink, terrain_points, tree_count,
    tree_points,
};

/// Everything one plate's canvas paints, as plain data.
#[derive(Clone, Debug)]
struct Scene {
    /// `C`: the sun's y and radius, the terrain's bands and the tab's bands.
    cut: u8,
    /// The plate's density: the expanded film plate or the folded tab.
    density: Density,
    /// `F`: the sun's x and radius, the trees and the terrain's frequency.
    form: u8,
    /// The 680 fixed grain particles `D` places.
    grain: Vec<Particle>,
}

/// The scene one plate draws from `ink`, or `None` where the workspace holds
/// every slot and there is no film plate to draw (H-06).
fn scene(placement: &Placement, _ink: &Ink<'_>) -> Option<Scene> {
    let display = &placement.display;
    let inputs = display.commit.art.inputs?;
    Some(Scene {
        cut: inputs.cut,
        density: display.density,
        form: inputs.form,
        grain: grain(inputs.detail),
    })
}

/// The Contact Sheet body inside `paint::badge`'s plate: the film canvas (or
/// the tab's 26 px study box) and the words the lead leaves.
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
    let box_ = match scene(placement, ink) {
        Some(scene) => box_.child(art(scene, metrics, reading, ink)),
        None => box_,
    };
    div()
        .child(box_)
        .child(words(placement, metrics, reading, ink, plate))
        .into_any_element()
}

/// The film canvas inside the mask box, under `identity-contactsheet`.
fn art(scene: Scene, metrics: Metrics, reading: Reading, ink: &Ink<'_>) -> AnyElement {
    let strokes = Strokes::of(reading, ink);
    let animates = ink.animates;
    div()
        .debug_selector(|| "identity-contactsheet".into())
        .absolute()
        .size_full()
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| {
                    paint(bounds, window, &scene, metrics, reading, strokes, animates)
                },
            )
            .absolute()
            .size_full(),
        )
        .into_any_element()
}

/// The expanded plate's words — the project above the host line, in the column
/// the film strip leaves — or the folded tab's line, in the column the study
/// box leaves.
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
        .pr(px(trail))
        .child(column)
        .into_any_element()
}

/// The expanded plate's project line: the configured project face at
/// [`Style::ContactSheet`]'s scale, at the semibold weight the measure step
/// shapes it in, so the fitted room and the painted words agree (PRD §48).
fn project_line(project: &str, reading: Reading, ink: &Ink<'_>) -> AnyElement {
    div()
        .debug_selector(|| "identity-project".into())
        .flex_none()
        .text_size(px(Style::ContactSheet.project_size(ink.text_size)))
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
/// in `colour` (24-bit `rrggbb`).
fn quad(window: &mut Window, x: f32, y: f32, width: f32, height: f32, colour: u32) {
    if width <= 0. || height <= 0. {
        return;
    }
    window.paint_quad(fill(
        Bounds::new(point(px(x), px(y)), size(px(width), px(height))),
        rgb(colour),
    ));
}

/// One solid rectangle in `colour` at `alpha` out of 255.
fn quad_alpha(
    window: &mut Window,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    colour: u32,
    alpha: u32,
) {
    if width <= 0. || height <= 0. {
        return;
    }
    window.paint_quad(fill(
        Bounds::new(point(px(x), px(y)), size(px(width), px(height))),
        rgba(with_alpha(colour, alpha)),
    ));
}

/// One rounded rectangle, the Atlas `roundRect(x, y, w, h, radius)`.
fn rounded(window: &mut Window, x: f32, y: f32, width: f32, height: f32, radius: f32, colour: u32) {
    if width <= 0. || height <= 0. {
        return;
    }
    window.paint_quad(
        fill(
            Bounds::new(point(px(x), px(y)), size(px(width), px(height))),
            rgb(colour),
        )
        .corner_radii(px(radius)),
    );
}

/// One linear-gradient rectangle at `angle` degrees (0 up, 90 right, 180 down)
/// from `from` to `to`, each a `(colour, alpha)` pair.
fn gradient(
    window: &mut Window,
    rect: (f32, f32, f32, f32),
    angle: f32,
    from: (u32, u32),
    to: (u32, u32),
) {
    let (x, y, width, height) = rect;
    if width <= 0. || height <= 0. {
        return;
    }
    window.paint_quad(fill(
        Bounds::new(point(px(x), px(y)), size(px(width), px(height))),
        linear_gradient(
            angle,
            linear_color_stop(rgba(with_alpha(from.0, from.1)), 0.),
            linear_color_stop(rgba(with_alpha(to.0, to.1)), 1.),
        ),
    ));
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

/// The points of a circle about `(cx, cy)` of `radius`, sampled
/// [`CIRCLE_SAMPLES`] times.
fn circle_points(cx: f32, cy: f32, radius: f32) -> Vec<(f32, f32)> {
    (0..CIRCLE_SAMPLES)
        .map(|sample| {
            let turn = std::f32::consts::TAU * sample as f32 / CIRCLE_SAMPLES as f32;
            (cx + radius * turn.cos(), cy + radius * turn.sin())
        })
        .collect()
}

/// A filled disc about `(cx, cy)` in the window's pixels.
fn disc(window: &mut Window, cx: f32, cy: f32, radius: f32, colour: u32) {
    fill_path(window, &circle_points(cx, cy, radius), colour);
}

/// Where one plate's sheet stands, in the plate's own pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Frame {
    /// The sheet's origin across the plate.
    x: f32,
    /// The sheet's origin down the plate.
    y: f32,
    /// One sheet unit across and down, in logical pixels.
    u: f32,
}

impl Frame {
    /// The expanded plate's frame: the plate's own 387 × 109 canvas, one unit
    /// per plate pixel, centred when a plate has grown for larger text (AX-02).
    fn expanded(area: Rect) -> Self {
        let u = area.width() / CANVAS_WIDTH;
        let sheet = CANVAS_HEIGHT * u;
        Self {
            x: area.left,
            y: area.top + (area.height() - sheet) / 2.,
            u,
        }
    }

    /// The folded tab's frame: the Atlas's 28 × 28 mini canvas drawn into the
    /// 26 px art box at one scale, one unit being `mark / MINI_BOX` logical
    /// pixels.
    fn tab(metrics: Metrics) -> Self {
        let u = metrics.mark / MINI_BOX;
        Self { x: 0., y: 0., u }
    }

    /// This frame moved to the canvas origin `(ox, oy)`.
    fn at(self, ox: f32, oy: f32) -> Self {
        Self {
            x: self.x + ox,
            y: self.y + oy,
            ..self
        }
    }

    /// The sheet rectangle `(x, y, w, h)` in the window's pixels.
    fn rect(&self, x: f32, y: f32, w: f32, h: f32) -> (f32, f32, f32, f32) {
        (
            self.x + x * self.u,
            self.y + y * self.u,
            w * self.u,
            h * self.u,
        )
    }

    /// A sheet point in the window's pixels.
    fn point(&self, x: f32, y: f32) -> (f32, f32) {
        (self.x + x * self.u, self.y + y * self.u)
    }
}

/// Paints the plate: the expanded film plate or the folded tab's mini
/// landscape (PRD §48).
fn paint(
    bounds: Bounds<Pixels>,
    window: &mut Window,
    scene: &Scene,
    metrics: Metrics,
    reading: Reading,
    strokes: Strokes,
    animates: bool,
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
            paint_expanded(
                window,
                Frame::expanded(plate),
                scene,
                reading,
                &strokes,
                animates,
            );
        }
        Density::Tab => paint_tab(window, Frame::tab(metrics).at(ox, oy), scene, &strokes),
    }
}

/// The inks one plate paints with, decided once from the reading.
struct Strokes {
    /// The warm accent `a`: the sky gradient's foot.
    accent: u32,
    /// The blue companion `b`: the sky gradient's head and the terrain's dye.
    companion: u32,
    /// The dark film stock, the deep ink: the trees, the grain's dark side and
    /// the tab's mountain.
    deep: u32,
    /// The colour mode the study's stops are mapped into (PRD VS-06).
    mode: ColorMode,
    /// The light ink: the sun, the sprocket holes, the grain's light side and
    /// the glint.
    light: u32,
    /// The hue a tint names for the mapped study stops.
    hue: u32,
}

impl Strokes {
    /// The strokes `reading` paints in `ink`'s colour mode.
    fn of(reading: Reading, ink: &Ink<'_>) -> Self {
        let mode = ink.color_mode;
        let hue = hue(ink.tint, ink.theme);
        Self {
            accent: accent_ink(reading, mode, hue),
            companion: companion_ink(reading, mode, hue),
            deep: deep(reading),
            mode,
            light: light(reading, mode, hue),
            hue,
        }
    }
}

/// The expanded plate: the stock, both sprocket rows, the clipped aperture and
/// the glint (PRD §48).
fn paint_expanded(
    window: &mut Window,
    frame: Frame,
    scene: &Scene,
    reading: Reading,
    strokes: &Strokes,
    animates: bool,
) {
    // The plate's film stock under everything.
    let (sx, sy, sw, sh) = frame.rect(0., 0., CANVAS_WIDTH, CANVAS_HEIGHT);
    quad(window, sx, sy, sw, sh, strokes.deep);
    // The two sprocket rows across the film stock.
    for row in 0..super::SPROCKET_ROWS.len() {
        for column in 0..SPROCKET_COLUMNS {
            let (x, y, w, h) = sprocket_rect(row, column);
            let (rx, ry, rw, rh) = frame.rect(x, y, w, h);
            rounded(
                window,
                rx,
                ry,
                rw,
                rh,
                SPROCKET_RADIUS * frame.u,
                strokes.light,
            );
        }
    }
    // The picture aperture, clipped over everything inside it.
    let (ax, ay, aw, ah) = frame.rect(APERTURE.0, APERTURE.1, APERTURE.2, APERTURE.3);
    let mask = ContentMask {
        bounds: Bounds::new(point(px(ax), px(ay)), size(px(aw), px(ah))),
    };
    window.with_content_mask(Some(mask), |window| {
        paint_aperture(window, frame, scene, reading, strokes);
    });
    // The glint sweeps the aperture only, while the plate may animate.
    if let Some(x) = glint(animates, Density::Expanded)
        && x + GLINT_WIDTH > APERTURE.0
        && x < APERTURE.0 + APERTURE.2
    {
        window.with_content_mask(Some(mask), |window| {
            paint_glint(window, frame, x, strokes);
        });
    }
}

/// The sky gradient, the sun, the three terrain bands, the trees and the 680
/// grain particles inside the aperture.
fn paint_aperture(
    window: &mut Window,
    frame: Frame,
    scene: &Scene,
    reading: Reading,
    strokes: &Strokes,
) {
    // The vertical sky gradient runs from y = 17 to y = 90; the aperture mask
    // cuts its top and bottom to 18..88.
    let (kx, ky, kw, kh) = frame.rect(APERTURE.0, SKY_TOP, APERTURE.2, SKY_BOTTOM - SKY_TOP);
    gradient(
        window,
        (kx, ky, kw, kh),
        180.,
        (strokes.companion, 0xff),
        (strokes.accent, 0xff),
    );
    // The sun.
    let (cx, cy) = sun_centre(scene.form, scene.cut);
    let (px_, py_) = frame.point(cx, cy);
    disc(
        window,
        px_,
        py_,
        sun_radius(scene.form, scene.cut) * frame.u,
        strokes.light,
    );
    // The three terrain bands.
    for band in 0..TERRAIN_BANDS {
        let points: Vec<(f32, f32)> = terrain_points(scene.form, band)
            .into_iter()
            .map(|(x, y)| frame.point(x, y))
            .collect();
        fill_path(
            window,
            &points,
            terrain_ink(reading, band, strokes.mode, strokes.hue),
        );
    }
    // The trees.
    for index in 0..tree_count(scene.form) {
        let points: Vec<(f32, f32)> = tree_points(index)
            .into_iter()
            .map(|(x, y)| frame.point(x, y))
            .collect();
        fill_path(window, &points, strokes.deep);
    }
    // The 680 fixed grain particles.
    for particle in &scene.grain {
        let (gx, gy) = frame.point(particle.x, particle.y);
        let (colour, alpha) = if particle.light {
            (strokes.light, GRAIN_LIGHT_ALPHA)
        } else {
            (strokes.deep, GRAIN_DEEP_ALPHA)
        };
        quad_alpha(window, gx, gy, frame.u, frame.u, colour, alpha);
    }
}

/// The 26-unit glint at sheet x, two gradient halves from transparent through
/// the light ink at `0x44` and back.
fn paint_glint(window: &mut Window, frame: Frame, x: f32, strokes: &Strokes) {
    let half = GLINT_WIDTH / 2.;
    for (offset, from, to) in [
        (0., (strokes.light, 0), (strokes.light, GLINT_PEAK_ALPHA)),
        (half, (strokes.light, GLINT_PEAK_ALPHA), (strokes.light, 0)),
    ] {
        let rect = frame.rect(x + offset, APERTURE.1, half, GLINT_HEIGHT);
        gradient(window, rect, 90., from, to);
    }
}

/// The folded tab's mini landscape: the sky backdrop, the mountain polygon,
/// the sun and `C`'s knockout bands (PRD §48).
fn paint_tab(window: &mut Window, frame: Frame, scene: &Scene, strokes: &Strokes) {
    let (bx, by, bw, bh) = frame.rect(
        TAB_BACKDROP.0,
        TAB_BACKDROP.1,
        TAB_BACKDROP.2,
        TAB_BACKDROP.3,
    );
    quad(window, bx, by, bw, bh, strokes.companion);
    let points: Vec<(f32, f32)> = tab_mountain(scene.form)
        .into_iter()
        .map(|(x, y)| frame.point(x, y))
        .collect();
    fill_path(window, &points, strokes.deep);
    let (sun_x, sun_y, radius) = tab_sun(scene.form, scene.cut);
    let (cx, cy) = frame.point(sun_x, sun_y);
    disc(window, cx, cy, radius * frame.u, strokes.light);
    for index in 0..usize::from(super::clamped_cut(scene.cut)) {
        let (x, y, w, h) = tab_band(index);
        let (rx, ry, rw, rh) = frame.rect(x, y, w, h);
        quad(window, rx, ry, rw, rh, strokes.deep);
    }
}
