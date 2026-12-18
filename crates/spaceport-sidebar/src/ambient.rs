//! An optional ambient scene behind the sidebar: a sky of stars over a nebula
//! wash, a woven mesh of flowing lines, and a radar sweep over rings that reach
//! past the panel's corners, or one of the studies ported from the handoff's
//! instrument packages. Each fills the whole panel, including the empty space
//! under the rows, so the sidebar reads as a lit room rather than as a list on a
//! page.
//!
//! A scene is a pure function of the panel's size and the loop's time, so a
//! frame depends on nothing before it and a test can pin the shapes rather than
//! the pixels. The sidebar's own three scenes are axis-aligned rectangles: a
//! broad field is drawn as a coarse grid of cells whose alpha falls off with it,
//! so the whole panel is a bounded number of quads a frame. A study draws an
//! ordered list of quads, strokes and fills instead, laid in the gap the panel's
//! rows leave, and everything after its floor is cut to that gap. Either way
//! bright shapes are small, so the rows painted over them keep their contrast;
//! nothing takes the pointer, and no accessibility node is made.
//!
//! The app drives the loop on the synced motion clock at [`AMBIENT_MAX_FPS`],
//! so QA > Slow Animations slows it with every other motion and GPUI holds
//! the first frame under reduced motion. Off by default; a style that is on
//! draws in a view of its own under the sidebar's rows, so a tick repaints the
//! scene and leaves the rows' cached view alone.

pub mod alien;
pub mod draw;
pub mod exo;
pub mod occupancy;
mod orbit;
mod readouts;
pub mod stage;
mod starfield;
pub mod study;
mod warp;

pub use occupancy::Occupancy;

use self::{
    draw::{Clip, Draw, Frame},
    study::Scene,
};
use gpui::{prelude::*, *};
use spaceport_motion::{AMBIENT_MAX_FPS, duration};
use spaceport_settings::{Ambient, Theme};
use std::{cell::RefCell, rc::Rc, time::Duration};

/// Seconds one turn of every scene takes. Each time term is a whole number of
/// turns in it, so the loop repeats without a seam.
pub const LOOP: f32 = 12.;

/// The most a single shape shows, whatever the theme: bright enough to read at
/// a glance, and still a wash where a shape is broad, so the rows over it keep
/// their contrast. Small shapes carry this; a field covering the panel stays
/// well under it.
pub const MAX_ALPHA: f32 = 0.6;

/// The old ceiling, kept to name what a scene has to beat: the first cut of
/// these scenes never rose past a wash this faint, and read as nothing at all.
pub const FAINT_CEILING: f32 = 0.26;

/// The glow every scene lays over the whole panel before anything else: no part
/// of it is left as flat background, and it is faint enough that the organic
/// shapes over it are what the eye finds.
pub const FLOOR: f32 = 0.05;

/// The cell a broad field is drawn in, in pixels: the field is smooth, and at
/// this step it fills the panel edge to edge in a bounded number of quads.
const WASH_STEP: f32 = 12.;

/// The height a preview is composed at, in pixels: [`stage::FULL_ROOM`], the
/// shortest panel a study draws its figure in at full strength. A thumbnail is
/// drawn as small as 56 × 28, and a study fades a panel that short to its floor
/// alone, so a preview is composed this tall and scaled into the box it is
/// drawn in rather than composed at the box's own size.
pub(crate) const PREVIEW_HEIGHT: f32 = stage::FULL_ROOM;

/// The width a preview is composed at: twice its height, the 2:1 box every
/// thumbnail is drawn in and the handoff's own stills are, so scaling a frame
/// into one of them distorts nothing.
pub(crate) const PREVIEW_WIDTH: f32 = PREVIEW_HEIGHT * 2.;

/// The narrowest a preview's stroke is drawn, in pixels: a shape scaled down to
/// a thumbnail keeps its lines rather than thinning them away.
const PREVIEW_HAIRLINE: f32 = 0.5;

/// The styles whose preview has been composed on this thread, in the order they
/// were asked for.
const PREVIEW_CACHE_LIMIT: usize = 40;

type PreviewCache = RefCell<Vec<(Ambient, Rc<Frame>)>>;

thread_local! {
    static PREVIEWS: PreviewCache = const { RefCell::new(Vec::new()) };
}

/// The panel's own colours, shown faintly: the muted ink for the stars and the
/// primary accent for the washes, the mesh and the orbits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ink {
    pub star: u32,
    pub accent: u32,
}

impl Ink {
    pub fn of(theme: &Theme) -> Self {
        Self {
            star: theme.muted,
            accent: theme.primary(),
        }
    }
}

/// One rectangle a scene paints, in pixels from the panel's top-left corner.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mark {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub color: u32,
    pub alpha: f32,
}

/// The seconds of the loop `delta`, the share of it one animation frame has
/// run, has reached.
pub fn time(delta: f32) -> f32 {
    delta * LOOP
}

/// The loop every scene runs on: phase-locked to the app's clock so all of a
/// panel's shapes agree, at the ambient rate the window's motion budget sets.
pub fn animation() -> Animation {
    Animation::new(duration(Duration::from_secs_f32(LOOP)))
        .repeat_synced()
        .with_max_fps(AMBIENT_MAX_FPS)
}

/// Whether `ambient` draws anything at all: one of the sidebar's own scenes or
/// a ported study, and nothing when it is off.
pub fn draws(ambient: Ambient) -> bool {
    study::scene(ambient).is_some()
}

/// The scene behind the sidebar's rows, filling the panel it is given, or
/// none when the ambient animation is off. It takes no pointer events and
/// makes no accessibility nodes.
///
/// A study draws its floor over the whole panel and everything after the floor
/// into a box as tall as `occupancy`'s gap at its top, so the panel's own
/// clipping cuts the shapes that reach past it: nothing of a study is ever
/// drawn over a heading or a row. A frame with nothing above its floor — a
/// panel with no room for a figure, or one nothing has measured yet — keeps the
/// floor alone and gets no box to cut. The gap comes from what the sidebar
/// measured on the frame before, and the gap the layer last drew a figure in is
/// kept while it is still in contention with the roomiest run the rows leave,
/// so a split does not move the figure until the rows free a clearly taller
/// gap.
pub fn layer(ambient: Ambient, ink: Ink, occupancy: &Occupancy) -> Option<impl IntoElement> {
    let scene = study::scene(ambient)?;
    let seen = occupancy.occupied();
    let watched = occupancy.clone();
    Some(
        div()
            .debug_selector(|| "sidebar-ambient".into())
            .absolute()
            .inset_0()
            .with_animation("sidebar-ambient", animation(), move |layer, delta| {
                let seconds = time(delta);
                match scene {
                    Scene::Quad(style) => layer.child(
                        canvas(
                            |_, _, _| (),
                            move |bounds, _, window, _| paint(style, &ink, bounds, seconds, window),
                        )
                        .size_full(),
                    ),
                    Scene::Study(study) => {
                        // The canvas outlives this tick, so it takes its own
                        // handle on the measurement.
                        let measured = watched.clone();
                        let retained = watched.retained_gap();
                        let drawn = seen.as_ref().map(|seen| {
                            study::frame_retaining(
                                study,
                                seen.width,
                                seen.height,
                                seconds,
                                &seen.bands,
                                retained,
                            )
                        });
                        layer
                            .child(
                                canvas(
                                    |_, _, _| (),
                                    move |bounds, _, window, _| {
                                        measured.see_panel(bounds);
                                        paint_floor(&ink, bounds, window);
                                    },
                                )
                                .size_full(),
                            )
                            // A frame that draws only the floor has no figure
                            // to cut, so it gets no box on an empty canvas.
                            .when_some(
                                drawn.filter(|frame| frame.draws.len() > 1),
                                |layer, frame| {
                                    watched.retain_gap((frame.stage.top, frame.stage.bottom));
                                    let clip = frame.clip();
                                    layer.child(
                                        div()
                                            .debug_selector(|| "sidebar-ambient-gap".into())
                                            .absolute()
                                            .top(px(clip.y))
                                            .left_0()
                                            .right_0()
                                            .h(px(clip.h))
                                            .overflow_hidden()
                                            .child(
                                                canvas(
                                                    |_, _, _| (),
                                                    move |bounds, _, window, _| {
                                                        paint_frame(
                                                            &frame,
                                                            &ink,
                                                            bounds.origin,
                                                            1.,
                                                            window,
                                                        );
                                                    },
                                                )
                                                .size_full(),
                                            ),
                                    )
                                },
                            )
                    }
                }
            }),
    )
}

/// Paints `ambient` as a thumbnail in `bounds`: the panel's fill and the
/// style's own frame with the loop at its start, so the settings window can
/// show what a scene looks like before it is chosen. Off draws the panel's
/// fill alone.
///
/// `bounds` is the 2:1 box a thumbnail is drawn in, which is what a study's
/// frame is composed at in miniature: it is laid out at [`PREVIEW_WIDTH`] by
/// [`PREVIEW_HEIGHT`] and scaled to `bounds`' width, because a study fades a
/// panel as short as a thumbnail to its floor alone. A box off that ratio is
/// drawn at its width and its edges are cut, so a caller that sizes one from a
/// layout keeps the 2:1 it was drawn for. Nothing here reads the clock, so a
/// thumbnail is the still of the scene it names.
pub fn preview(ambient: Ambient, ink: &Ink, bounds: Bounds<Pixels>, window: &mut Window) {
    if f32::from(bounds.size.width) <= 0. || f32::from(bounds.size.height) <= 0. {
        return;
    }
    match study::scene(ambient) {
        // Off: the panel's own fill, and nothing over it.
        None => paint_floor(ink, bounds, window),
        // The sidebar's three scenes lay their own floor before anything else.
        Some(Scene::Quad(style)) => paint(style, ink, bounds, 0., window),
        Some(Scene::Study(_)) => {
            paint_floor(ink, bounds, window);
            if let Some(frame) = preview_frame(ambient) {
                paint_frame(
                    &frame,
                    ink,
                    bounds.origin,
                    f32::from(bounds.size.width) / PREVIEW_WIDTH,
                    window,
                );
            }
        }
    }
}

/// The first frame of `ambient` at preview size, composed once on this thread
/// and shared from then on: the settings window draws a thumbnail for every
/// style each time its picker is laid out, and the heaviest study makes some
/// 1,300 draws.
///
/// `None` for Off and the sidebar's own three scenes, which draw as marks
/// rather than as a study's frame.
pub fn preview_frame(ambient: Ambient) -> Option<Rc<Frame>> {
    let Scene::Study(study) = study::scene(ambient)? else {
        return None;
    };
    PREVIEWS.with(|previews| {
        if let Some((_, frame)) = previews
            .borrow()
            .iter()
            .find(|(style, _)| *style == ambient)
        {
            return Some(frame.clone());
        }
        let frame = Rc::new(study::frame(study, PREVIEW_WIDTH, PREVIEW_HEIGHT, 0., &[]));
        let mut previews = previews.borrow_mut();
        if previews.len() >= PREVIEW_CACHE_LIMIT {
            previews.clear();
        }
        previews.push((ambient, frame.clone()));
        Some(frame)
    })
}

/// Paints the quads of the sidebar's own scene `bounds` covers, `t` seconds
/// into the loop.
pub fn paint(ambient: Ambient, ink: &Ink, bounds: Bounds<Pixels>, t: f32, window: &mut Window) {
    let (width, height) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
    for mark in marks(ambient, width, height, t, ink) {
        let at = bounds.origin + point(px(mark.x), px(mark.y));
        let quad = Bounds::new(at, size(px(mark.w), px(mark.h)));
        window.paint_quad(fill(quad, rgb(mark.color).opacity(mark.alpha)));
    }
}

/// Paints the glow a study lays over the whole `panel` before anything else: no
/// part of the panel is left flat, and the rows' contrast comes from it too.
fn paint_floor(ink: &Ink, panel: Bounds<Pixels>, window: &mut Window) {
    window.paint_quad(fill(panel, rgb(ink.accent).opacity(FLOOR)));
}

/// Paints `frame`'s draws after the floor into a canvas whose top-left corner is
/// `origin`, which is where the frame's clip begins: the draws are moved the
/// same way and scaled by `scale`, so their own pixels and the panel's stay the
/// same distance apart. Whatever passes outside the canvas is cut by it, as the
/// handoff's clip cuts it.
fn paint_frame(frame: &Frame, ink: &Ink, origin: Point<Pixels>, scale: f32, window: &mut Window) {
    let clip = frame.clip();
    let shade = |shade: draw::Ink| match shade {
        draw::Ink::Primary => ink.accent,
        draw::Ink::Muted => ink.star,
    };
    let at = |x: f32, y: f32| origin + point(px((x - clip.x) * scale), px((y - clip.y) * scale));
    for draw in frame.draws.iter().skip(1) {
        match draw {
            Draw::Quad {
                x,
                y,
                w,
                h,
                ink: colour,
                alpha,
            } => {
                let quad = Bounds::new(at(*x, *y), size(px(*w * scale), px(*h * scale)));
                window.paint_quad(fill(quad, rgb(shade(*colour)).opacity(*alpha)));
            }
            Draw::Path {
                ink: colour, alpha, ..
            } => {
                if let Some(path) = placed(draw, origin, clip, scale) {
                    window.paint_path(path, rgb(shade(*colour)).opacity(*alpha));
                }
            }
        }
    }
}

/// The outline a study's `Draw::Path` paints into a canvas whose top-left
/// corner is `origin`, moved so the frame's `clip` begins there: the painter's
/// own conversion, so what it hands GPUI is what a measurement builds.
///
/// `None` for a quad, which paints as one rectangle, and for a path that cannot
/// be built, which paints nothing either way.
pub fn outline(draw: &Draw, origin: Point<Pixels>, clip: Clip) -> Option<Path> {
    placed(draw, origin, clip, 1.)
}

/// [`outline`] for a draw laid out `scale` times its frame's pixels, as a
/// preview in a box smaller than the frame it was composed in: a stroke keeps
/// at least [`PREVIEW_HAIRLINE`] pixels so a thumbnail still reads.
fn placed(draw: &Draw, origin: Point<Pixels>, clip: Clip, scale: f32) -> Option<Path> {
    let Draw::Path { points, width, .. } = draw else {
        return None;
    };
    let width = width * scale;
    // A scaled-down preview keeps its lines at least this wide, where the
    // frame's own hairline would thin them away along with the shape.
    let drawn = if scale < 1. {
        width.max(PREVIEW_HAIRLINE)
    } else {
        width
    };
    let mut path = if width > 0. {
        stroke(drawn)
    } else {
        PathBuilder::fill()
    };
    let at = |x: f32, y: f32| origin + point(px((x - clip.x) * scale), px((y - clip.y) * scale));
    let mut steps = points.iter();
    if let Some(&(x, y)) = steps.next() {
        path.move_to(at(x, y));
    }
    for &(x, y) in steps {
        path.line_to(at(x, y));
    }
    if width <= 0. {
        // A fill closes its outline, as `ctx.fill()` does.
        path.close();
    }
    path.build().ok()
}

/// A stroke `width` pixels wide, round-joined as the handoff's `paint.js` draws
/// its lines, so a turning figure's corners read as one line rather than as a
/// burr.
fn stroke(width: f32) -> PathBuilder {
    PathBuilder::stroke(px(width)).with_style(PathStyle::Stroke(StrokeOptions {
        line_width: width,
        line_join: LineJoin::Round,
        ..StrokeOptions::default()
    }))
}

/// Every shape the sidebar's own scene draws in a panel `width` by `height`
/// pixels, `t` seconds into the loop. Off draws nothing, and a panel with no
/// room draws nothing either. A study draws through [`study::frame`] instead:
/// its draws are strokes and fills as well as quads, so none of them is a mark.
pub fn marks(ambient: Ambient, width: f32, height: f32, t: f32, ink: &Ink) -> Vec<Mark> {
    if width <= 0. || height <= 0. {
        return Vec::new();
    }
    match ambient {
        Ambient::Starfield => starfield::marks(width, height, t, ink),
        Ambient::Warp => warp::marks(width, height, t, ink),
        Ambient::Orbit => orbit::marks(width, height, t, ink),
        // The ported studies draw strokes and fills through the engine's
        // frame, not as marks: none of them is a quad.
        _ => Vec::new(),
    }
}

/// A number in 0..1 for `index` and `salt`, hashed from them alone: every
/// launch scatters the same field, and a test can name a shape's place.
fn scatter(index: usize, salt: u32) -> f32 {
    let mut hash = (index as u32)
        .wrapping_mul(0x9E37_79B9)
        .wrapping_add(salt.wrapping_mul(0x85EB_CA6B));
    hash ^= hash >> 15;
    hash = hash.wrapping_mul(0x2C1B_3C6D);
    hash ^= hash >> 12;
    (hash % 10_000) as f32 / 10_000.
}

/// The glow a scene paints over the whole panel before anything else, so no
/// part of it is left as flat background: the organic shapes read over this
/// floor, and the rows keep their contrast against it.
fn floor(width: f32, height: f32, color: u32, alpha: f32) -> Mark {
    Mark {
        x: 0.,
        y: 0.,
        w: width,
        h: height,
        color,
        alpha,
    }
}

/// The quads a broad field over a panel `width` by `height` makes, all of them
/// `color`: `field` reads each cell's middle, in shares of the panel, and
/// gives how strongly it shows, or `None` to leave the cell clear.
fn wash(
    width: f32,
    height: f32,
    color: u32,
    field: impl Fn((f32, f32)) -> Option<f32>,
) -> Vec<Mark> {
    let columns = (width / WASH_STEP).ceil().max(1.) as usize;
    let rows = (height / WASH_STEP).ceil().max(1.) as usize;
    let mut marks = Vec::with_capacity(columns * rows);
    for row in 0..rows {
        let top = row as f32 * WASH_STEP;
        let cell = (height - top).min(WASH_STEP);
        for column in 0..columns {
            let left = (column as f32 * WASH_STEP).min(width);
            let across = (width - left).min(WASH_STEP);
            let at = ((left + across / 2.) / width, (top + cell / 2.) / height);
            let Some(alpha) = field(at) else {
                continue;
            };
            marks.push(Mark {
                x: left,
                y: top,
                w: across,
                h: cell,
                color,
                alpha: alpha.clamp(0., MAX_ALPHA),
            });
        }
    }
    marks
}

/// A quad `w` by `h` pixels centred on `at`, or `None` when its middle falls
/// outside the panel: a shape leaving the edge is cut rather than dragged back
/// onto it, which would pile shapes along the border.
fn quad_at(
    at: (f32, f32),
    w: f32,
    h: f32,
    width: f32,
    height: f32,
    color: u32,
    alpha: f32,
) -> Option<Mark> {
    (at.0 >= 0. && at.0 <= width && at.1 >= 0. && at.1 <= height && alpha > 0.).then(|| Mark {
        x: (at.0 - w / 2.).clamp(0., (width - w).max(0.)),
        y: (at.1 - h / 2.).clamp(0., (height - h).max(0.)),
        w: w.min(width),
        h: h.min(height),
        color,
        alpha: alpha.clamp(0., MAX_ALPHA),
    })
}

#[cfg(test)]
mod tests;
