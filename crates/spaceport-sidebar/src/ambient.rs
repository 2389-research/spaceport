//! An optional ambient scene behind the sidebar: one of the studies ported from
//! the handoff's instrument packages, or the blocked beacon that reads the
//! fleet, filling the whole panel, including the empty space under the rows, so
//! the sidebar reads as a lit room rather than as a list on a page.
//!
//! A study is a pure function of the panel's size and the loop's time, so a
//! frame depends on nothing before it and a test can pin the shapes rather than
//! the pixels. It draws an ordered list of quads, strokes and fills, laid in the
//! gap the panel's rows leave, and everything after its floor is cut to that
//! gap. Bright shapes are small, so the rows painted over them keep their
//! contrast; nothing takes the pointer, and no accessibility node is made.
//!
//! The app drives the loop on the synced motion clock at [`AMBIENT_MAX_FPS`],
//! so QA > Slow Animations slows it with every other motion and GPUI holds
//! the first frame under reduced motion. Off by default; a style that is on
//! draws in a view of its own under the sidebar's rows, so a tick repaints the
//! scene and leaves the rows' cached view alone.

pub mod alien;
pub mod beacon;
pub mod draw;
pub mod exo;
pub mod occupancy;
mod palette;
mod readouts;
pub mod stage;
pub mod study;

pub use occupancy::Occupancy;

use self::draw::{Clip, Draw, Frame};
use self::study::Scene;
use gpui::{prelude::*, *};
use spaceport_client::protocol::AgentStatus;
use spaceport_motion::{AMBIENT_MAX_FPS, duration};
use spaceport_settings::{Ambient, AmbientColours, Theme};
use std::{cell::RefCell, rc::Rc, time::Duration};

/// Seconds one turn of every study takes. Each time term is a whole number of
/// turns in it, so the loop repeats without a seam.
pub const LOOP: f32 = 12.;

/// The most a single shape shows, whatever the theme: bright enough to read at
/// a glance, and still a wash where a shape is broad, so the rows over it keep
/// their contrast.
pub const MAX_ALPHA: f32 = 0.6;

/// The glow every study lays over the whole panel before anything else: no part
/// of it is left as flat background, and it is faint enough that the organic
/// shapes over it are what the eye finds.
pub const FLOOR: f32 = 0.05;

/// The height a preview is composed at, in pixels: [`stage::FULL_ROOM`], the
/// shortest panel a study draws its figure in at full strength. A thumbnail is
/// drawn as small as 56 × 28, and a study fades a panel that short to its floor
/// alone, so a preview is composed this tall and scaled into the box it is
/// drawn in rather than composed at the box's own size.
pub(crate) const PREVIEW_HEIGHT: f32 = stage::FULL_ROOM;

/// The width a preview is composed at: twice its height, the 2:1 box every
/// thumbnail is drawn in and the handoff's own stills are, so scaling a frame
/// into one of them distorts nothing. The stage stretches the composed figure
/// across this width as it does in any panel wider than the composed
/// `BASE_WIDTH`, so a thumbnail shows the wide look rather than a narrow figure
/// in a wide box.
pub(crate) const PREVIEW_WIDTH: f32 = PREVIEW_HEIGHT * 2.;

/// The narrowest a preview's stroke is drawn, in pixels: a shape scaled down to
/// a thumbnail keeps its lines rather than thinning them away.
const PREVIEW_HAIRLINE: f32 = 0.5;

/// The blocked count a preview shows the beacon at: the style's still has to
/// show what it looks like, and the beacon with nothing blocked draws nothing
/// at all, so its thumbnail lights the mark for two blocked agents.
const PREVIEW_BLOCKED: u32 = 2;

/// The styles whose preview has been composed on this thread, in the order they
/// were asked for.
const PREVIEW_CACHE_LIMIT: usize = 40;

type PreviewCache = RefCell<Vec<(Ambient, Rc<Frame>)>>;

thread_local! {
    static PREVIEWS: PreviewCache = const { RefCell::new(Vec::new()) };
}

/// The two inks a scene draws in, shown faintly — the muted one for a study's
/// secondary ink, the primary for its primary one — and the status ink the rows
/// draw a blocked agent in, which only the blocked beacon's mark uses. [`of`]
/// takes the two inks from the theme; [`for_scene`] gives a study the colours
/// the handoff authored for it when the config asks for them.
///
/// [`of`]: Ink::of
/// [`for_scene`]: Ink::for_scene
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ink {
    pub star: u32,
    pub accent: u32,
    pub blocked: u32,
}

impl Ink {
    /// The theme's own two inks, whatever the scene: what
    /// [`Ink::for_scene`] falls back to.
    pub fn of(theme: &Theme) -> Self {
        // The row's own source for the colour, never a literal of the scene's
        // own: a blocked mark reads in the red the status dot does, darkened
        // for light chrome the same way.
        let (_, _, blocked) = crate::agents::status_style(AgentStatus::Blocked, theme);
        Self {
            star: theme.muted,
            accent: theme.primary(),
            blocked,
        }
    }

    /// The inks `scene` draws its figure in when the config asks for `colours`:
    /// the theme's own pair, or, for [`AmbientColours::Own`], the palette the
    /// handoff authored for that study in the variant for the side of the
    /// panel `theme` paints, an ink lifted where that panel is far enough from
    /// both of the handoff's own to leave it short of 3:1.
    ///
    /// The blocked ink is the theme's either way, and a scene with no study —
    /// [`Scene::Beacon`], and the floor a style with no scene draws — keeps the
    /// theme's pair: the beacon's red means what a blocked row's dot means, and
    /// there is no authored colour for it to wear instead.
    pub fn for_scene(theme: &Theme, scene: Option<Scene>, colours: AmbientColours) -> Self {
        let inks = Self::of(theme);
        match (scene, colours) {
            (Some(Scene::Study(study)), AmbientColours::Own) => {
                let pair = palette::of(study).of_panel(theme.sidebar_background());
                Self {
                    star: pair.muted,
                    accent: pair.primary,
                    blocked: inks.blocked,
                }
            }
            _ => inks,
        }
    }
}

/// The seconds of the loop `delta`, the share of it one animation frame has
/// run, has reached.
pub fn time(delta: f32) -> f32 {
    delta * LOOP
}

/// The loop every study runs on: phase-locked to the app's clock so all of a
/// panel's shapes agree, at the ambient rate the window's motion budget sets.
pub fn animation() -> Animation {
    Animation::new(duration(Duration::from_secs_f32(LOOP)))
        .repeat_synced()
        .with_max_fps(AMBIENT_MAX_FPS)
}

/// Whether `ambient` draws anything at all: a study or the beacon, and nothing
/// when it is off.
pub fn draws(ambient: Ambient) -> bool {
    study::scene(ambient).is_some()
}

/// The scene behind the sidebar's rows, filling the panel it is given, or
/// none when the ambient animation is off. It takes no pointer events and
/// makes no accessibility nodes, and it reads the fleet only as the `blocked`
/// count of agents the rows list, which the blocked beacon alone draws from.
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
///
/// A frame with nothing to draw — the blocked beacon with no agent blocked, or
/// with no room for its mark — paints nothing at all, not even the floor, so the
/// panel reads exactly as it does with the style off while the scene keeps its
/// own animation running and can light up the moment something blocks.
pub fn layer(
    ambient: Ambient,
    ink: Ink,
    blocked: u32,
    occupancy: &Occupancy,
) -> Option<impl IntoElement> {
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
                // The canvas outlives this tick, so it takes its own handle on
                // the measurement.
                let measured = watched.clone();
                let retained = watched.retained_gap();
                let paints = scene.paints(blocked);
                let drawn = seen.as_ref().filter(|_| paints).map(|seen| {
                    study::frame_retaining(
                        scene,
                        seen.width,
                        seen.height,
                        seconds,
                        &seen.bands,
                        blocked,
                        retained,
                    )
                });
                // A scene that draws nothing leaves the panel bare rather than
                // washing it with the floor, and is still measured: the gap the
                // rows leave is what the next frame draws in.
                let bare = !paints || drawn.as_ref().is_some_and(|frame| frame.draws.is_empty());
                layer
                    .child(
                        canvas(
                            |_, _, _| (),
                            move |bounds, _, window, _| {
                                measured.see_panel(bounds);
                                if !bare {
                                    paint_floor(&ink, bounds, window);
                                }
                            },
                        )
                        .size_full(),
                    )
                    // A frame that draws only the floor has no figure to cut,
                    // so it gets no box on an empty canvas.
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
            }),
    )
}

/// Paints `ambient` as a thumbnail in `bounds`: the panel's fill and the
/// study's own frame with the loop at its start, so the settings window can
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

/// The first frame of `ambient` at preview size, composed once on this thread
/// and shared from then on: the settings window draws a thumbnail for every
/// style each time its picker is laid out, and the heaviest study makes some
/// 1,300 draws.
///
/// `None` for Off, which draws no scene.
pub fn preview_frame(ambient: Ambient) -> Option<Rc<Frame>> {
    let scene = study::scene(ambient)?;
    PREVIEWS.with(|previews| {
        if let Some((_, frame)) = previews
            .borrow()
            .iter()
            .find(|(style, _)| *style == ambient)
        {
            return Some(frame.clone());
        }
        let frame = Rc::new(study::frame(
            scene,
            PREVIEW_WIDTH,
            PREVIEW_HEIGHT,
            0.,
            &[],
            PREVIEW_BLOCKED,
        ));
        let mut previews = previews.borrow_mut();
        if previews.len() >= PREVIEW_CACHE_LIMIT {
            previews.clear();
        }
        previews.push((ambient, frame.clone()));
        Some(frame)
    })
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
        draw::Ink::Blocked => ink.blocked,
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

#[cfg(test)]
mod tests;
