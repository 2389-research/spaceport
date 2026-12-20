//! The bounded handoff between the About box and its renderer: one frame asked
//! for at a time, drawn off the UI thread, accepted only while it still belongs
//! to the box the reader is looking at, painted from one texture, and retired
//! back into the window's atlas.
//!
//! Nothing here draws a scene. A frame is a scene's own pass over the ground its
//! palette resolves, and the chrome every Vector scene wears, drawn by [`draw`]
//! one renderer id at a time; this module owns the life around it, so a scene
//! becomes a picture swap and nothing else.
//!
//! # The pieces
//!
//! - [`FrameInput`] is what a frame is drawn from and what identifies it. The
//!   job moves it, unchanged, into the frame it returns, and the mutable
//!   [`Scratch`] it draws in comes back with that frame.
//! - [`Handoff`] is the state machine: one job in flight with one replaceable
//!   latest request behind it, a generation that changes when the picture does
//!   and never when the clock does, the frame the stage shows, and the textures
//!   it no longer paints.
//! - [`FrameView`] is the only code that touches the executor, the window and
//!   the atlas: it starts the job on the background executor, completes through
//!   its own weak handle on the UI executor, paints the texture clipped to the
//!   stage, and drains the retired textures at the next paint and on the way
//!   out.
//!
//! # What keeps it bounded
//!
//! One job runs at a time, and one request waits behind it: the newest. A
//! request for the frame already in hand starts nothing, so a paused clock
//! costs nothing and a slow renderer coalesces the clock instead of queueing
//! it. A frame's box is bounded before a row length is formed from it
//! ([`Destination`]). One texture is shown and at most one waits to be dropped,
//! so a session of frames leaves no atlas entry behind.
//!
//! About imagery shares nothing with the remote terminal's graphics: no cache
//! key, no pane and no placement is read here.
//!
//! # When a frame cannot draw
//!
//! A frame that comes back as a failure — a picture that is not the box it was
//! drawn for, or a scene that panicked while drawing it — stops the handoff:
//! the job slot and the request waiting behind it go, the stage shows its
//! ground, and the view says it failed so the box falls back to the plain
//! document. Nothing is asked for again until the box opens anew.

mod draw;
mod error;

#[cfg(test)]
mod tests;

use super::AboutSession;
use super::catalog::Scene;
#[cfg(feature = "integration-test")]
use super::measure;
use super::model::Signal;
use super::render::{Rgba, Surface, mask, outer};
use super::session::{Ground, Palette, Style};
use error::Error;
use gpui::{prelude::*, *};
use image::RgbaImage;
use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;

/// The longest side a GPU atlas takes, and the bytes one visible session may
/// spend on a picture: the PRD's 48 MiB incremental CPU step.
const MAX_SIDE: u32 = 4096;
const MAX_BYTES: u64 = 48 * 1024 * 1024;

/// The stage's box in device pixels: the size one frame is drawn at, which the
/// frame is resampled to, so the window uploads it without asking a sampler
/// what to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Destination {
    height: u32,
    width: u32,
}

impl Destination {
    /// The box the stage is given at `scale`, or `None` when it holds no pixels:
    /// a zero-sized stage draws nothing and asks for nothing.
    fn of(box_: Size<Pixels>, scale: f32) -> Option<Self> {
        let side = |length: Pixels| {
            let device = f64::from(f32::from(length)) * f64::from(scale);
            // A box that rounds to no pixels is no box at all.
            (device.is_finite() && device >= 0.5).then(|| device.round() as u32)
        };
        Self::bounded(side(box_.width)?, side(box_.height)?)
    }

    /// `width` by `height`, shrunk together until neither side nor the bytes
    /// they hold pass [`MAX_SIDE`] and [`MAX_BYTES`]. The side ceiling comes
    /// first so the row length below is formed from a bounded size.
    fn bounded(width: u32, height: u32) -> Option<Self> {
        if width == 0 || height == 0 {
            return None;
        }
        let past = (f64::from(MAX_SIDE) / f64::from(width.max(height))).min(1.);
        let fit = |length: u32| ((f64::from(length) * past).floor() as u32).max(1);
        let (width, height) = (fit(width), fit(height));
        let bytes = u64::from(width) * u64::from(height) * 4;
        let past = (MAX_BYTES as f64 / bytes as f64).sqrt().min(1.);
        let fit = |length: u32| ((f64::from(length) * past).floor() as u32).max(1);
        Some(Self {
            height: fit(height),
            width: fit(width),
        })
    }
}

/// What one frame is drawn from: the session that asked, the scene, its
/// treatment, the palette and whether the lettering is on — everything that
/// changes the picture — and the instant, kept in full precision by the caller
/// and narrowed when the frame is evaluated.
#[derive(Clone, Copy, Debug, PartialEq)]
struct FrameInput {
    /// The scene's own seconds, accumulated by the caller.
    elapsed: f64,
    /// The generation of the look below, stamped by [`Handoff::want`]: a frame
    /// drawn for an earlier one is stale.
    generation: u64,
    /// The panel the drawing is previewed on.
    ground: Ground,
    lettering: bool,
    palette: Palette,
    scene: Scene,
    /// The open that asked, so a frame never lands in another box.
    session: u64,
    /// B1's variation at this instant — the seed's branches, the pointer's
    /// impulses and the residue a switch carried — which the renderer is told
    /// rather than reaching back into the model for.
    signal: Signal,
    style: Style,
}

impl FrameInput {
    /// The frame `session` wants at `elapsed`. It carries no generation of its
    /// own: the handoff stamps the one it issued when the request is taken.
    fn of(session: &AboutSession, elapsed: f64) -> Self {
        let look = Look::of(session);
        Self {
            elapsed,
            generation: 0,
            ground: look.ground,
            lettering: look.lettering,
            palette: look.palette,
            scene: look.scene,
            session: look.session,
            // The scene's own seconds are what the receiving geometry that turns
            // with its scene is placed at; the clock is kept in full precision and
            // narrowed here, once, as the drawing narrows it again.
            signal: session.model.signal(session.scene, elapsed as f32),
            style: look.style,
        }
    }

    /// Everything but the clock: a change here is a different picture.
    fn look(self) -> Look {
        Look {
            ground: self.ground,
            lettering: self.lettering,
            palette: self.palette,
            scene: self.scene,
            session: self.session,
            style: self.style,
        }
    }
}

/// The part of a request that changes what is drawn, which is what a generation
/// is issued for. The clock is not in it: a new instant redraws the same
/// picture and must not starve the job that is already drawing it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Look {
    ground: Ground,
    lettering: bool,
    palette: Palette,
    scene: Scene,
    session: u64,
    style: Style,
}

impl Look {
    fn of(session: &AboutSession) -> Self {
        Self {
            ground: session.ground,
            lettering: session.lettering,
            palette: session.palette,
            scene: session.scene,
            session: session.token(),
            style: session.style,
        }
    }
}

/// One finished frame: the stage's picture in the order GPUI uploads it, with
/// the input and box that identify it.
struct Frame {
    destination: Destination,
    input: FrameInput,
    /// Rows from the top left, in BGRA: the swap happens once, in [`draw`], so
    /// the window's texture takes the buffer as it stands.
    picture: RgbaImage,
}

impl Frame {
    /// The frame as the window uploads it: a picture of its own, never an
    /// animation the atlas steps through.
    fn texture(self) -> RenderImage {
        RenderImage::new(vec![image::Frame::new(self.picture)])
    }
}

/// What a job draws into and gives back with its frame: the raster its
/// treatment draws at, the Pixel plate's mask and the Pixel treatment's nebula,
/// kept between frames so the next one paints over the first, stamps the second
/// and starts from the third instead of building any of them again.
#[derive(Default)]
struct Scratch {
    /// The nebula a Pixel frame starts from, measured once for the seed rather
    /// than per frame.
    nebula: Option<outer::Nebula>,
    /// The plate wordmark's mask, measured once for the artwork it is drawn
    /// from: 25,200 samples of it, which a frame reuses rather than rebuilds.
    plate: Option<mask::Cache>,
    raster: Option<Surface>,
}

/// What one job paints into, borrowed together: the raster its treatment draws
/// at and the two things a Pixel frame is made from.
struct Painted<'a> {
    nebula: &'a mut Option<outer::Nebula>,
    plate: &'a mut mask::Cache,
    surface: &'a mut Surface,
}

impl Scratch {
    /// The `width` by `height` raster cleared to `ground`, with the plate mask
    /// and the nebula kept beside it. A treatment switch — or a compact stage
    /// dropping Vector's supersampling — replaces the raster rather than
    /// copying between sizes; the mask and the nebula are measured once,
    /// whatever the treatment.
    fn paint(&mut self, ground: Rgba, (width, height): (usize, usize)) -> Painted<'_> {
        if self
            .raster
            .as_ref()
            .is_some_and(|surface| surface.width() != width || surface.height() != height)
        {
            self.raster = None;
        }
        let Self {
            nebula,
            plate,
            raster,
        } = self;
        let surface = raster.get_or_insert_with(|| Surface::filled(width, height, ground));
        surface.clear(ground);
        Painted {
            nebula,
            plate: plate.get_or_insert_with(|| mask::Cache::new(&mask::ARTWORK)),
            surface,
        }
    }
}

/// What became of a finished frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Taken {
    /// The stage was still waiting for it, and shows it.
    Current,
    /// It belongs to a picture, a box or an open the stage has left: it gives
    /// its memory back and nothing else happens.
    Stale,
}

/// The texture the stage paints and the frame it was drawn from.
struct Shown {
    destination: Destination,
    input: FrameInput,
    texture: Arc<RenderImage>,
}

/// One About box's frame handoff: the job in flight, the request waiting behind
/// it, the picture the stage shows and the textures the window no longer does.
#[derive(Default)]
struct Handoff {
    /// Whether the box has shut: nothing is asked for or accepted after it.
    closed: bool,
    /// The box the frames are drawn for, in device pixels.
    destination: Option<Destination>,
    /// The one job in flight.
    drawing: Option<FrameInput>,
    /// How many textures this handoff has asked the window to drop, which is
    /// what a session of frames that leaked an atlas entry would show as zero.
    dropped: u64,
    /// Whether a frame failed to draw: nothing is asked for again until the
    /// box opens anew, and the box falls back to the plain document.
    failed: bool,
    /// One per picture the stage asked for, so a frame drawn for an older one
    /// can tell that it is stale.
    generation: u64,
    /// The picture the generation was issued for.
    look: Option<Look>,
    /// Textures no paint draws any more, waiting for the window to drop them.
    retired: Vec<Arc<RenderImage>>,
    /// The scratch the last job gave back, for the next one.
    scratch: Scratch,
    /// The frame the reader is looking at.
    shown: Option<Shown>,
    /// The newest request made while one was in flight; an older one here is
    /// dropped, never queued.
    waiting: Option<FrameInput>,
}

impl Handoff {
    /// Records the frame the stage wants at `destination`. A change in the
    /// picture takes a generation — and puts the new session's ground back on
    /// the stage until its first frame arrives, so music and name never
    /// identify the scene it replaced — and so does a change in the box, since
    /// a frame drawn for another size cannot be shown at this one.
    ///
    /// Answers the job to start: one at a time, with the newest request waiting
    /// behind it. A request for a frame already in hand starts nothing.
    fn want(&mut self, mut input: FrameInput, destination: Destination) -> Option<FrameInput> {
        if self.closed || self.failed {
            return None;
        }
        let look = input.look();
        if self.look != Some(look) {
            self.look = Some(look);
            self.generation = self.generation.wrapping_add(1);
            self.retire();
        }
        if self.destination != Some(destination) {
            self.destination = Some(destination);
            self.generation = self.generation.wrapping_add(1);
        }
        input.generation = self.generation;
        if self.already(&input) {
            return None;
        }
        #[cfg(feature = "integration-test")]
        measure::requested();
        if self.drawing.is_some() {
            self.waiting = Some(input);
            return None;
        }
        self.drawing = Some(input);
        Some(input)
    }

    /// The frame that waited behind the job that just finished, at the box it
    /// was asked for, if the stage still wants one.
    fn next(&mut self) -> Option<(FrameInput, Destination)> {
        if self.closed || self.failed || self.drawing.is_some() {
            return None;
        }
        let destination = self.destination?;
        let input = self.waiting.take()?;
        self.drawing = Some(input);
        Some((input, destination))
    }

    /// Files a finished frame with the scratch it drew in. The busy slot is
    /// released whatever came back; a frame that is not the one the stage waits
    /// for — a shut box, an earlier picture, another open, another box — gives
    /// its memory back and nothing else.
    fn accept(&mut self, frame: Frame, scratch: Scratch) -> Taken {
        self.scratch = scratch;
        self.drawing = None;
        if self.closed
            || self.look != Some(frame.input.look())
            || self.generation != frame.input.generation
            || self.destination != Some(frame.destination)
        {
            return Taken::Stale;
        }
        if let Some(shown) = &self.shown
            && shown.input == frame.input
            && shown.destination == frame.destination
        {
            // An unchanged frame keeps the texture already on the stage: the
            // atlas is never asked for the same picture twice.
            return Taken::Current;
        }
        self.retire();
        self.shown = Some(Shown {
            destination: frame.destination,
            input: frame.input,
            texture: Arc::new(frame.texture()),
        });
        #[cfg(feature = "integration-test")]
        measure::presented();
        Taken::Current
    }

    /// The ground the stage paints until the session's first frame arrives:
    /// what a selection change shows instead of the picture it replaced.
    fn ground(&self) -> Option<Rgba> {
        self.look
            .map(|look| draw::ground(look.scene, look.palette, look.style, look.ground))
    }

    /// Stops after a frame failed to draw: the job slot and the request waiting
    /// behind it go, the stage shows its ground, and nothing is asked for again
    /// until the box opens anew.
    fn fail(&mut self) {
        self.failed = true;
        self.drawing = None;
        self.waiting = None;
        self.retire();
    }

    /// Shuts the box: every completion is invalidated before the requests and
    /// the picture are let go, so a frame that lands afterwards finds nothing
    /// to accept and releases only its own memory.
    fn shut(&mut self) {
        self.closed = true;
        self.destination = None;
        self.drawing = None;
        self.look = None;
        self.waiting = None;
        self.retire();
    }

    /// Ends the handoff: shuts it, then gives the window the textures no paint
    /// draws any more, on the thread that owns the atlas.
    fn close(&mut self, window: &mut Window) {
        self.shut();
        self.drop_retired(window);
    }

    /// Drops every texture the stage no longer paints. Called on the window
    /// thread at a paint, and once more on the way out; a texture the frame
    /// being painted still uses is released by the window's own bookkeeping.
    fn drop_retired(&mut self, window: &mut Window) {
        for texture in std::mem::take(&mut self.retired) {
            if window.drop_image(texture).is_ok() {
                self.dropped += 1;
            }
        }
    }

    /// Whether `input` is a frame already in hand: the one the stage shows, has
    /// in flight or has waiting. A paused clock asks again for the instant it
    /// holds, which is nothing new to draw.
    fn already(&self, input: &FrameInput) -> bool {
        self.shown
            .as_ref()
            .is_some_and(|shown| shown.input == *input)
            || self.drawing == Some(*input)
            || self.waiting == Some(*input)
    }

    /// Whether `input` at `destination` is a look or a box this handoff has not
    /// been asked for: the stage's look or its size moved since the last
    /// request. A paused box asks nothing of its clocks, so this is what tells
    /// the window that a palette, a style, a ground, the lettering or a chosen
    /// scene still wants a picture.
    fn stale(&self, input: &FrameInput, destination: Destination) -> bool {
        self.look != Some(input.look()) || self.destination != Some(destination)
    }

    /// Takes the presented picture off the stage, keeping its texture for the
    /// window to drop at the next paint.
    fn retire(&mut self) {
        if let Some(shown) = self.shown.take() {
            self.retired.push(shown.texture);
        }
    }
}

/// What a test asks the next draw to answer instead of drawing, so the box's
/// fallback is exercised on both the failure it returns and a panic.
#[cfg(test)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Injected {
    Error,
    Panic,
}

/// The About stage's frame as a view: the seam the 1.0 document embeds, and the
/// only code that touches the executor, the window and the atlas.
pub(crate) struct FrameView {
    /// The box the stage's picture was last painted in, in window pixels: the box
    /// a pointer is placed on the art through.
    art: Rc<Cell<Option<Bounds<Pixels>>>>,
    handoff: Handoff,
    #[cfg(test)]
    injected: Option<Injected>,
}

impl FrameView {
    pub(crate) fn new() -> Self {
        Self {
            art: Rc::new(Cell::new(None)),
            handoff: Handoff::default(),
            #[cfg(test)]
            injected: None,
        }
    }

    /// Where the pointer `at` is over the art, normalized to it — (0, 0) the
    /// picture's top left and (1, 1) its bottom right — or `None` when it is off
    /// the stage or over a surface the page opened over it (`covered`). Only a
    /// pointer on the unobstructed art is a disturbance.
    pub(crate) fn art_at(&self, at: Point<Pixels>, covered: bool) -> Option<super::model::Point> {
        let bounds = self.art.get()?;
        if covered || !bounds.contains(&at) {
            return None;
        }
        Some(super::model::Point {
            x: f32::from(at.x - bounds.origin.x) / f32::from(bounds.size.width),
            y: f32::from(at.y - bounds.origin.y) / f32::from(bounds.size.height),
        })
    }

    /// The box the picture was last painted in, which is the box [`Self::art_at`]
    /// reads: a test places a pointer through the same box the stage paints into.
    #[cfg(test)]
    pub(crate) fn art_bounds(&self) -> Option<Bounds<Pixels>> {
        self.art.get()
    }

    /// Asks the next draw to answer with `injected` rather than drawing, for
    /// the tests that pose a render failure without a scene that can fail.
    #[cfg(test)]
    pub(crate) fn inject(&mut self, injected: Injected) {
        self.injected = Some(injected);
    }

    /// How many textures the window has dropped for this handoff: one for every
    /// picture a switch replaced, so a leak shows as fewer drops than switches.
    #[cfg(feature = "integration-test")]
    pub(crate) fn dropped(&self) -> u64 {
        self.handoff.dropped
    }

    /// The picture the stage shows: its scene, treatment and instant, or `None`
    /// until the first frame lands or after a look change or failure retired it.
    #[cfg(any(test, feature = "integration-test"))]
    pub(crate) fn showing(&self) -> Option<(Scene, Style, f64)> {
        self.handoff
            .shown
            .as_ref()
            .map(|shown| (shown.input.scene, shown.input.style, shown.input.elapsed))
    }

    /// Asks for the frame `session` wants at `elapsed` in the box the stage has.
    /// One job at a time; the newest request waits behind it, and a zero-sized
    /// stage asks for nothing.
    pub(crate) fn request(
        &mut self,
        session: &AboutSession,
        elapsed: f64,
        stage: Size<Pixels>,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let Some(destination) = Destination::of(stage, window.scale_factor()) else {
            return;
        };
        if let Some(input) = self
            .handoff
            .want(FrameInput::of(session, elapsed), destination)
        {
            self.start(input, destination, cx);
        }
    }

    /// Whether a frame failed to draw: the box falls back to the plain document
    /// and does not ask this handoff for another picture.
    pub(crate) fn failed(&self) -> bool {
        self.handoff.failed
    }

    /// Whether the box's look or the stage's size has moved since the last
    /// request, so a box whose motion is paused still asks for its new picture.
    pub(crate) fn stale(
        &self,
        session: &AboutSession,
        elapsed: f64,
        stage: Size<Pixels>,
        window: &Window,
    ) -> bool {
        let Some(destination) = Destination::of(stage, window.scale_factor()) else {
            return false;
        };
        self.handoff
            .stale(&FrameInput::of(session, elapsed), destination)
    }

    /// Ends the handoff of a box that is closing.
    pub(crate) fn close(&mut self, window: &mut Window) {
        self.handoff.close(window);
    }

    /// Starts `input`'s frame on the background executor. The job owns its input
    /// and its scratch and holds nothing of this window: no handle, no entity
    /// context, no lock. It completes through this view's weak handle on the UI
    /// executor, so a frame that outlives the view releases its memory and
    /// nothing else.
    fn start(&mut self, input: FrameInput, destination: Destination, cx: &mut Context<Self>) {
        let scratch = std::mem::take(&mut self.handoff.scratch);
        #[cfg(test)]
        let injected = self.injected.take();
        let drawing = cx.background_spawn(async move {
            #[cfg(feature = "integration-test")]
            let started = std::time::Instant::now();
            #[cfg(test)]
            let outcome = match injected {
                Some(Injected::Error) => Err(Error::Picture),
                Some(Injected::Panic) => draw::guarded(|| panic!("injected About render panic")),
                None => draw::rendered(input, destination, scratch),
            };
            #[cfg(not(test))]
            let outcome = draw::rendered(input, destination, scratch);
            #[cfg(feature = "integration-test")]
            measure::worker(started.elapsed());
            outcome
        });
        cx.spawn(async move |view, cx| {
            let outcome = drawing.await;
            let _ = view.update(cx, |view, cx| view.finish(outcome, cx));
        })
        .detach();
    }

    /// Files a finished frame and starts the one that waited behind it. A frame
    /// that failed to draw stops the handoff and tells the window to paint the
    /// stage's ground; the box falls back to the plain document on its next
    /// display frame.
    fn finish(&mut self, outcome: Result<(Frame, Scratch), Error>, cx: &mut Context<Self>) {
        #[cfg(feature = "integration-test")]
        let _measure = measure::scope(measure::Kind::Finish);
        let (frame, scratch) = match outcome {
            Ok(pair) => pair,
            Err(error) => {
                tracing::warn!(%error, "About frame did not draw");
                self.handoff.fail();
                cx.notify();
                return;
            }
        };
        if self.handoff.accept(frame, scratch) == Taken::Current {
            cx.notify();
        }
        if let Some((input, destination)) = self.handoff.next() {
            self.start(input, destination, cx);
        }
    }
}

impl Render for FrameView {
    fn render(&mut self, window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(feature = "integration-test")]
        let _measure = measure::scope(measure::Kind::Render);
        // A paint is the one moment the window is at hand to take a texture out
        // of its atlas: everything a replaced frame left behind goes now.
        self.handoff.drop_retired(window);
        let texture = self
            .handoff
            .shown
            .as_ref()
            .map(|shown| shown.texture.clone());
        let art = self.art.clone();
        // Until the session's first frame the stage is the ground the new look
        // resolves, never the picture it replaced.
        let ground = self.handoff.ground().map_or(transparent_black(), colour);
        div()
            .debug_selector(|| "about-frame".into())
            .relative()
            .size_full()
            .overflow_hidden()
            .bg(ground)
            .child(
                canvas(
                    move |bounds, _, _| art.set(Some(bounds)),
                    move |bounds, _, window, _| {
                        let Some(texture) = &texture else {
                            return;
                        };
                        #[cfg(feature = "integration-test")]
                        let _measure = measure::scope(measure::Kind::Paint);
                        // The picture was resampled for this box, so it is
                        // painted one texel to a pixel inside it and clipped to
                        // the stage's own edge.
                        window.with_content_mask(Some(ContentMask { bounds }), |window| {
                            let _ = window.paint_image(
                                bounds,
                                bounds,
                                Corners::default(),
                                texture.clone(),
                                0,
                                false,
                            );
                        });
                        #[cfg(feature = "integration-test")]
                        measure::art_painted();
                    },
                )
                .size_full(),
            )
    }
}

/// A surface colour as the stage paints it.
fn colour(pixel: Rgba) -> Hsla {
    rgb((u32::from(pixel[0]) << 16) | (u32::from(pixel[1]) << 8) | u32::from(pixel[2])).into()
}
