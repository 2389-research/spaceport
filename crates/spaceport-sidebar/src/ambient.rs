//! An optional ambient scene behind the sidebar: one of the studies ported from
//! the handoff's instrument packages, or one of the fleet's own scenes — the
//! blocked beacon, the fleet garden and the fleet weather — filling the whole
//! panel, including the empty space under the rows, so the sidebar reads as a
//! lit room rather than as a list on a page.
//!
//! A study is a pure function of the panel's size and the loop's time, so a
//! frame depends on nothing before it and a test can pin the shapes rather than
//! the pixels. It draws an ordered list of quads, strokes and fills, laid in the
//! gap the panel's rows leave, and everything after its floor is cut to that
//! gap. Bright shapes are small, so the rows painted over them keep their
//! contrast, and no accessibility node is made. One style takes the pointer
//! over the gap — the fleet garden: its creatures are highlighted under the
//! pointer and a click on one opens the row the creature stands for, while
//! everything outside the gap is the rows' own. The gap box is also the ambient
//! gallery's click target, whatever the style: a click there that lands on no
//! creature opens the gallery, and the pointer shows it can. That watch is the
//! window's own, in the capture phase, so it adds no hitbox and no accessibility
//! node, and the garden's ripple still plays for the same click.
//!
//! The fleet weather takes a press too, anywhere on the panel: the nodes near
//! where it landed flare and settle over a loop second. That watch is the
//! panel's own box in the capture phase as well, so a press on a row is still
//! the row's; there is no hover and no hitbox.
//!
//! Flashover, Xenotype and the garden can be thrown as well: a drag on the gap
//! turns the figure or blows the air, which runs on after the hand lets go. See
//! [`momentum`]. A drag, or a press that catches a turning figure, opens nothing.
//!
//! The app drives the loop on the synced motion clock at [`AMBIENT_MAX_FPS`],
//! so QA > Slow Animations slows it with every other motion and GPUI holds
//! the first frame under reduced motion. Off by default; a style that is on
//! draws in a view of its own under the sidebar's rows, so a tick repaints the
//! scene and leaves the rows' cached view alone.

pub mod alien;
pub mod beacon;
mod bench;
mod census;
pub mod draw;
pub mod duty_cycle;
pub mod exo;
pub mod far_reach;
pub mod fleet;
pub mod gap;
pub mod garden;
mod herald;
pub mod momentum;
pub mod nearfield;
pub mod night_shift;
pub mod occupancy;
mod palette;
mod readouts;
mod space;
pub mod stage;
mod strain;
pub mod study;

pub use fleet::{Creature, Fleet, FleetCounts, Ripple, RippleField, Surroundings, Turn};
pub use gap::GapTarget;
pub use momentum::Momentum;
pub use occupancy::Occupancy;

use self::draw::{Clip, Draw, Frame};
use self::garden::Playfield;
use self::study::{Scene, Study};
use gpui::{prelude::*, *};
use spaceport_client::protocol::AgentStatus;
use spaceport_motion::{AMBIENT_MAX_FPS, duration};
use spaceport_settings::{Ambient, AmbientColours, AmbientOrnaments, Theme};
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

/// The height a preview is composed at, in pixels: taller than the tallest span
/// any family composes a study for, so the stage scales a study's figure the
/// same down the preview as across it — `scale_y == scale_x`, the panel at
/// full room — rather than squashing it into a shorter box.
pub(crate) const PREVIEW_HEIGHT: f32 = 320.;

/// The width a preview is composed at: the sidebar's own composed width,
/// [`stage::BASE_WIDTH`], so a thumbnail shows the figure the rows get rather
/// than that figure stretched across a wider panel.
pub(crate) const PREVIEW_WIDTH: f32 = stage::BASE_WIDTH;

/// The proportions a preview is composed at — a tall panel, `232 × 320` — which
/// a thumbnail's box keeps: a frame painted into a box of this ratio is neither
/// stretched nor cut, so a study reads in a gallery as it does in the sidebar.
pub const PREVIEW_ASPECT: f32 = PREVIEW_WIDTH / PREVIEW_HEIGHT;

/// The narrowest a preview's stroke is drawn, in pixels: a shape scaled down to
/// a thumbnail keeps its lines rather than thinning them away.
const PREVIEW_HAIRLINE: f32 = 0.5;

/// The blocked count a preview shows the beacon at: the style's still has to
/// show what it looks like, and the beacon with nothing blocked draws nothing
/// at all, so its thumbnail lights the mark for two blocked agents.
const PREVIEW_BLOCKED: u32 = 2;

/// The previews kept on this thread, in the order they were asked for: every
/// style under each of the two settings a picker draws it in, so switching
/// `ambient_ornaments` recomposes no tile of the gallery.
const PREVIEW_CACHE_LIMIT: usize = 2 * Ambient::ALL.len();

type PreviewCache = RefCell<Vec<(Ambient, AmbientOrnaments, Rc<Frame>)>>;

thread_local! {
    static PREVIEWS: PreviewCache = const { RefCell::new(Vec::new()) };
}

/// The two inks a scene draws in, shown faintly — the muted one for a study's
/// secondary ink, the primary for its primary one — and the status inks the rows
/// draw their own marks in, which the fleet's scenes read: the blocked beacon's
/// one mark, the fleet garden's creatures and the fleet weather's nodes.
/// [`of`] takes the inks from the theme; [`for_scene`] gives a study the
/// colours the handoff authored for it when the config asks for them.
///
/// [`of`]: Ink::of
/// [`for_scene`]: Ink::for_scene
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ink {
    pub star: u32,
    pub accent: u32,
    pub blocked: u32,
    pub working: u32,
    pub idle: u32,
    pub done: u32,
    pub unknown: u32,
}

/// The colour the theme draws `status` in, from the row's own source.
fn status_ink(status: AgentStatus, theme: &Theme) -> u32 {
    crate::agents::status_style(status, theme).2
}

impl Ink {
    /// The theme's own two inks and the theme's status inks, whatever the
    /// scene: what [`Ink::for_scene`] falls back to.
    pub fn of(theme: &Theme) -> Self {
        // The row's own source for the colour, never a literal of the scene's
        // own: a blocked mark reads in the red the status dot does, darkened
        // for light chrome the same way.
        Self {
            star: theme.muted,
            accent: theme.primary(),
            blocked: status_ink(AgentStatus::Blocked, theme),
            working: status_ink(AgentStatus::Working, theme),
            idle: status_ink(AgentStatus::Idle, theme),
            done: status_ink(AgentStatus::Done, theme),
            unknown: status_ink(AgentStatus::Unknown, theme),
        }
    }

    /// The inks `scene` draws its figure in when the config asks for `colours`:
    /// the theme's own pair, or, for [`AmbientColours::Own`], the palette the
    /// handoff authored for that study in the variant for the side of the
    /// panel `theme` paints, an ink lifted where that panel is far enough from
    /// both of the handoff's own to leave it short of 3:1.
    ///
    /// The status inks are the theme's either way, and a scene with no study —
    /// [`Scene::Beacon`], [`Scene::Garden`], [`Scene::Weather`] and the floor a
    /// style with no scene draws — keeps the theme's pair: the fleet's states
    /// mean what the rows' own dots mean, and there is no authored colour for
    /// them to wear instead.
    pub fn for_scene(theme: &Theme, scene: Option<Scene>, colours: AmbientColours) -> Self {
        let inks = Self::of(theme);
        match (scene, colours) {
            (Some(Scene::Study(study)), AmbientColours::Own) => {
                let pair = palette::of(study).of_panel(theme.sidebar_background());
                Self {
                    star: pair.muted,
                    accent: pair.primary,
                    ..inks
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

/// What the scene takes the pointer with, each kept by the ambient view between
/// frames and `None` where the style does not take it.
#[derive(Clone, Default)]
pub struct Pointer {
    /// The garden's hover and its clicks.
    pub playfield: Option<Playfield>,
    /// The fleet weather's press: a press anywhere on the panel flares the nodes
    /// near it and settles.
    pub ripple: Option<RippleField>,
    /// The hand that throws Flashover and Xenotype and blows the garden's air.
    pub momentum: Option<Momentum>,
    /// The empty box as the ambient gallery's click target: it watches the same box
    /// the garden's playfield does, and offers the pointer over it, so a click on
    /// the gap opens the gallery while a row keeps its own click.
    pub gap: Option<GapTarget>,
}

impl Pointer {
    /// The frame `scene` makes in the panel `seen` measured, with whatever the
    /// pointer has done to it so far.
    fn compose(
        &self,
        scene: Scene,
        fleet: &Fleet,
        seen: &occupancy::Occupied,
        retained: Option<(f32, f32)>,
        seconds: f32,
    ) -> Frame {
        let (width, height, bands, lane) = (seen.width, seen.height, &seen.bands, seen.lane);
        match scene {
            Scene::Garden => {
                let mut input = self.playfield.as_ref().map_or_default(Playfield::input);
                input.air = self.momentum.as_ref().and_then(Momentum::air);
                let garden =
                    garden::played_in(fleet, width, height, seconds, bands, input, retained, lane);
                if let Some(playfield) = &self.playfield {
                    playfield.drew(garden.glyphs.clone(), seconds);
                }
                garden.frame
            }
            Scene::Weather => fleet::frame_retaining_in(
                width,
                height,
                seconds,
                bands,
                fleet.counts(),
                retained,
                lane,
                fleet.mood(),
                self.ripple.as_ref().and_then(RippleField::ripple),
            ),
            _ => study::frame_retaining_in(
                scene,
                width,
                height,
                seconds,
                bands,
                fleet,
                retained,
                lane,
                &self.momentum.as_ref().map_or_default(Momentum::whirl),
            ),
        }
    }

    /// Lets the gap's pointer go: a frame that boxes no gap registers no listener
    /// to see it leave.
    fn idle(&self) {
        if let Some(gap) = &self.gap {
            gap.idle();
        }
        if let Some(momentum) = &self.momentum {
            momentum.idle();
        }
    }

    /// Whether an open menu or gallery owns a press on the panel.
    fn covered(&self) -> Rc<dyn Fn(&mut App) -> bool> {
        self.gap
            .as_ref()
            .map_or_else(|| Rc::new(|_: &mut App| false) as Rc<_>, GapTarget::covered)
    }

    /// Takes the pointer over `bounds`, the box the frame is cut to, for one frame.
    fn watch(
        &self,
        frame: &Frame,
        bounds: Bounds<Pixels>,
        seconds: f32,
        window: &mut Window,
        cx: &mut App,
    ) {
        let clip = frame.clip();
        let momentum = self.momentum.as_ref();
        // First, so the others know how far a press went when it lets go.
        if let Some(momentum) = momentum {
            let scale = frame.stage.scale_x;
            momentum.watch(bounds, clip, scale, self.covered(), window);
        }
        if let Some(playfield) = &self.playfield {
            playfield.watch(bounds, clip, seconds, momentum, window);
        }
        if let Some(gap) = &self.gap {
            gap.watch(bounds, clip, self.playfield.as_ref(), momentum, window);
            gap.offer(bounds, momentum.and_then(Momentum::cursor), cx, window);
        }
    }
}

/// The scene behind the sidebar's rows, filling the panel it is given, or
/// none when the ambient animation is off. It makes no accessibility nodes and
/// paints no hitbox of its own, and it reads the fleet as the state of the
/// agents the rows list rather than as any text about them.
///
/// A scene draws its floor over the whole panel and everything after the floor
/// into a box as tall as `occupancy`'s gap at its top, so the panel's own
/// clipping cuts the shapes that reach past it: nothing of a scene is ever
/// drawn over a heading or a row. A frame with nothing above its floor — a
/// panel with no room for a figure, or one nothing has measured yet — keeps the
/// floor alone and gets no box to cut. The gap comes from what the sidebar
/// measured on the frame before, and the gap the layer last drew a figure in is
/// kept while it is still clear of the rows and in contention with the roomiest
/// run they leave, so a split does not move the figure until the rows free a
/// clearly taller gap. When the sidebar locks an ambient lane, the stage is that
/// lane's own run rather than the roomiest gap the rows leave.
///
/// A frame with nothing to draw — the blocked beacon with no agent blocked, or
/// with no room for its mark — paints nothing at all, not even the floor, so the
/// panel reads exactly as it does with the style off while the scene keeps its
/// own animation running and can light up the moment something blocks.
///
/// `ornaments` decides what of the frame reaches the canvas: with
/// [`AmbientOrnaments::None`] the frame's ornamental parts are dropped as it is
/// made, before the painter lists or cuts it, so the scene draws its floor and
/// its figure and nothing about them.
///
pub fn layer(
    ambient: Ambient,
    ornaments: AmbientOrnaments,
    ink: Ink,
    fleet: Fleet,
    occupancy: &Occupancy,
    pointer: Pointer,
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
                // The gap the last frame drew in is offered again only while
                // the rows still clear it: a row that moved into it would be
                // drawn over otherwise.
                let retained = seen
                    .as_ref()
                    .and_then(|seen| watched.retained_gap(&seen.bands));
                let paints = scene.paints(&fleet);
                if let Some(momentum) = &pointer.momentum {
                    momentum.advance(spaceport_motion::now());
                }
                let mut drawn = seen
                    .as_ref()
                    .filter(|_| paints)
                    .map(|seen| pointer.compose(scene, &fleet, seen, retained, seconds));
                if let Some(field) = &pointer.ripple {
                    field.settle(seconds);
                }
                // Drop the parts the config leaves out before the frame is cut.
                if let Some(frame) = &mut drawn {
                    frame.retain_parts(ornaments);
                }
                // A scene with nothing to draw leaves the panel bare, not washed.
                let bare = !paints || drawn.as_ref().is_some_and(|frame| frame.draws.is_empty());
                let boxed = drawn.as_ref().is_some_and(|frame| frame.draws.len() > 1);
                let pressed = pointer.clone();
                let watching = pointer.clone();
                layer
                    .child(
                        canvas(
                            |_, _, _| (),
                            move |bounds, _, window, _| {
                                measured.see_panel(bounds);
                                // The panel's own box, not a hitbox: a press
                                // anywhere inside it starts the weather's
                                // ripple, and rows keep their clicks. A press a
                                // surface over the panel owns is not the field's.
                                if let Some(field) = &pressed.ripple {
                                    field.watch(bounds, seconds, pressed.covered(), window);
                                }
                                if !bare {
                                    paint_floor(&ink, bounds, window);
                                }
                                if !boxed {
                                    pressed.idle();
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
                                        // The pointer is taken only over this
                                        // box, which is the gap the rows left.
                                        canvas(
                                            |_, _, _| (),
                                            move |bounds, _, window, cx| {
                                                watching.watch(&frame, bounds, seconds, window, cx);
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
/// `bounds` is the box a thumbnail is drawn in, which keeps [`PREVIEW_ASPECT`]:
/// the study's frame is composed at [`PREVIEW_WIDTH`] by [`PREVIEW_HEIGHT`] and
/// scaled to `bounds`' width, so a box of those proportions shows the figure
/// the sidebar draws, unsquashed. A box off that ratio is drawn at its width and
/// its edges are cut, so a caller that sizes one from a layout keeps the
/// preview's own aspect. `ornaments` is what the config asks the scene to draw
/// about its figure, so a thumbnail shows what picking the style would put
/// behind the rows. Nothing here reads the clock, so a thumbnail is the still of
/// the scene it names.
pub fn preview(
    ambient: Ambient,
    ornaments: AmbientOrnaments,
    ink: &Ink,
    bounds: Bounds<Pixels>,
    window: &mut Window,
) {
    if f32::from(bounds.size.width) <= 0. || f32::from(bounds.size.height) <= 0. {
        return;
    }
    paint_floor(ink, bounds, window);
    if let Some(frame) = preview_frame(ambient, ornaments) {
        paint_frame(
            &frame,
            ink,
            bounds.origin,
            f32::from(bounds.size.width) / PREVIEW_WIDTH,
            window,
        );
    }
}

/// The fleet a thumbnail is drawn from: the live one never reaches a still, and
/// a style whose figure is the fleet's needs a fleet to show what it looks like
/// at all. The beacon lights its one mark for [`PREVIEW_BLOCKED`] blocked
/// agents, the garden poses the small mixed cast of [`garden::preview_fleet`],
/// the weather draws that same cast's counts as nodes, and a ported study reads
/// none of it.
pub(crate) fn preview_fleet(scene: Scene) -> Fleet {
    match scene {
        // The weather reads the same mixed cast's counts, so its tile draws all
        // four of its inks rather than the floor alone.
        Scene::Garden | Scene::Weather => garden::preview_fleet(),
        Scene::Beacon => Fleet::new(
            (0..PREVIEW_BLOCKED)
                .map(|index| Creature {
                    endpoint: "preview".into(),
                    pane: format!("blocked-{index}").into(),
                    status: AgentStatus::Blocked,
                })
                .collect(),
        ),
        // A fleet-fed study (Far Reach, Night Shift, Nearfield) is shown in the
        // picker with the same small synthetic mixed fleet the garden poses, so
        // its tile draws its figure rather than the floor alone; a decorative
        // study reads no fleet at all.
        Scene::Study(Study::FarReach(_) | Study::NightShift(_) | Study::Nearfield(_)) => {
            garden::preview_fleet()
        }
        Scene::Study(_) => Fleet::default(),
    }
}

/// The first frame of `ambient` at preview size with the parts `ornaments`
/// shows, composed once on this thread and shared from then on: the settings
/// window draws a thumbnail for every style each time its picker is laid out,
/// and the heaviest study makes some 1,300 draws.
///
/// `None` for Off, which draws no scene.
pub fn preview_frame(ambient: Ambient, ornaments: AmbientOrnaments) -> Option<Rc<Frame>> {
    let scene = study::scene(ambient)?;
    PREVIEWS.with(|previews| {
        if let Some((_, _, frame)) = previews
            .borrow()
            .iter()
            .find(|(style, kept, _)| *style == ambient && *kept == ornaments)
        {
            return Some(frame.clone());
        }
        let mut composed = study::frame(
            scene,
            PREVIEW_WIDTH,
            PREVIEW_HEIGHT,
            0.,
            &[],
            &preview_fleet(scene),
        );
        composed.retain_parts(ornaments);
        let frame = Rc::new(composed);
        let mut previews = previews.borrow_mut();
        if previews.len() >= PREVIEW_CACHE_LIMIT {
            previews.clear();
        }
        previews.push((ambient, ornaments, frame.clone()));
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
        draw::Ink::Working => ink.working,
        draw::Ink::Idle => ink.idle,
        draw::Ink::Done => ink.done,
        draw::Ink::Unknown => ink.unknown,
    };
    let at = |x: f32, y: f32| origin + point(px((x - clip.x) * scale), px((y - clip.y) * scale));
    for layer in layers(frame.draws.get(1..).unwrap_or_default()) {
        window.paint_layer(|window| {
            for draw in layer {
                match draw {
                    Draw::Quad {
                        x,
                        y,
                        w,
                        h,
                        ink: colour,
                        alpha,
                        ..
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
        });
    }
}

/// `draws` in the runs GPUI can paint as one layer each. Outside a layer GPUI
/// looks up what every shape overlaps to find its place in the drawing order,
/// which for a thousand shapes costs as much as building them; inside one they
/// share a place and keep the order they were painted in. A layer draws its
/// rectangles before its paths, so a rectangle after a path starts another.
fn layers(draws: &[Draw]) -> impl Iterator<Item = &[Draw]> {
    draws.chunk_by(|before, after| {
        !matches!((before, after), (Draw::Path { .. }, Draw::Quad { .. }))
    })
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
    let at = |x: f32, y: f32| origin + point(px((x - clip.x) * scale), px((y - clip.y) * scale));
    if width > 0.
        && let [(ax, ay), (bx, by)] = points[..]
    {
        return line(at(ax, ay), at(bx, by), drawn);
    }
    let mut path = if width > 0. {
        stroke(drawn)
    } else {
        PathBuilder::fill()
    };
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

/// The straight line from `a` to `b`, `width` pixels wide with square-cut ends:
/// the four corners a stroke of it comes to, without the general stroker. A
/// line with no length paints nothing.
fn line(a: Point<Pixels>, b: Point<Pixels>, width: f32) -> Option<Path> {
    let (dx, dy) = (f32::from(b.x - a.x), f32::from(b.y - a.y));
    let length = dx.hypot(dy);
    if length <= f32::EPSILON {
        return None;
    }
    let half = width / 2. / length;
    let side = point(px(-dy * half), px(dx * half));
    let mut path = PathBuilder::fill();
    path.add_polygon(&[a + side, b + side, b - side, a - side], true);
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
