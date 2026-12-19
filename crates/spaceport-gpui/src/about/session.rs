//! The About box's session: one open of the box, the scene it shows, how that
//! scene is presented, the clocks it is drawn at, and the token that says
//! whether a finished frame still belongs to it.
//!
//! One session lives on the window while `Page::About` is up: [`open_about`]
//! creates it after a successful open and every way out — OK, Escape, another
//! page, the window itself going away — ends in [`AboutSession::close`], which
//! is idempotent, so a second end has nothing left to do.
//!
//! Nothing here reads GPUI, a worker or a device. The window advances the
//! clocks from `motion::now()`, so QA > Slow Animations reaches the drawing,
//! and asks [`AboutSession::accepts`] before it banks a finished frame. This
//! slice ships the session without a renderer or a sound: the presentation
//! state carries the design's defaults, which the transport drives from the
//! next slice on.
//!
//! [`open_about`]: super::SpaceportWindow::open_about

// The clocks and the presentation are read by the stage, the transport and the
// sound of the slices that follow, so nothing below reads them yet.
#![cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "2026-12-18: the About session is read by the stage (1b) and the sound (5)"
    )
)]

use super::demos::Demo;
use std::{
    sync::atomic::{AtomicU64, Ordering},
    time::Instant,
};

/// The number the next open takes. One per process and never reused, so two
/// opens of the same scene are still two sessions.
static NEXT_ID: AtomicU64 = AtomicU64::new(1);

/// How the box draws the scene: the kit's line drawing, or its pixel raster.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Style {
    Pixel,
    /// What the box opens on: the treatment that reads at every size.
    #[default]
    Vector,
}

/// How the scene's own colours meet the host's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Palette {
    /// The scene's colours as the kit draws them.
    #[default]
    Full,
    /// One ink for every stroke.
    Mono,
    /// The scene drawn in the options' tint swatch.
    Tint(u32),
}

/// What one open draws with: both treatments, the palette they resolve
/// through, the decorative lettering, and the music switch and its volume.
///
/// Written through the session's setters: the style, the palette and the
/// lettering are part of the drawing and take a new generation with them,
/// while the music and its volume never do — turning the sound on restarts no
/// frame. The volume stays between 0 and 1 whatever it is handed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Presentation {
    // keep-sorted start
    pub(super) lettering: bool,
    pub(super) music: bool,
    pub(super) palette: Palette,
    pub(super) style: Style,
    pub(super) volume: f32,
    // keep-sorted end
}

impl Default for Presentation {
    /// The design's starting state: Vector, the scene's own colours, the
    /// decorative lettering on, the music off, and the volume at 45% ready for
    /// a reader who asks for it.
    fn default() -> Self {
        Self {
            lettering: true,
            music: false,
            palette: Palette::Full,
            style: Style::Vector,
            volume: 0.45,
        }
    }
}

/// The clocks the box is drawn at, and whether they run.
#[derive(Clone, Copy, Debug)]
struct Clock {
    /// Decorative elapsed visual seconds, in full precision: narrowing happens
    /// where a renderer evaluates it, so an afternoon of stills keeps the
    /// fraction a slow curve moves by.
    visual: f64,
    /// The current scene's own seconds, which a selection starts again.
    module: f64,
    /// Whether both clocks stand still, as they do while the box is hidden,
    /// minimized or paused.
    paused: bool,
    /// Where the two totals were last brought up to date.
    since: Instant,
}

impl Clock {
    /// The clock of an open at `now`: both times at zero and running.
    fn opened(now: Instant) -> Self {
        Self {
            module: 0.,
            paused: false,
            since: now,
            visual: 0.,
        }
    }

    /// Adds the time since the last reading to both totals, stopping where
    /// they stand while paused. Kept in full precision.
    fn advance(&mut self, now: Instant) {
        let run = now.saturating_duration_since(self.since).as_secs_f64();
        self.since = now;
        if self.paused {
            return;
        }
        self.module += run;
        self.visual += run;
    }

    /// Stops or restarts both clocks at `now`, keeping the time they reached.
    fn pause(&mut self, paused: bool, now: Instant) {
        self.advance(now);
        self.paused = paused;
    }
}

/// What a render or a decode sends back when it finishes: the open that asked
/// for it, and the generation of that open's drawing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Completion {
    pub(super) generation: u64,
    pub(super) session: u64,
}

/// One open of the About box, kept on the window for as long as the page is.
#[derive(Debug)]
pub(crate) struct AboutSession {
    // keep-sorted start
    clock: Clock,
    /// Moves whenever what the drawing is made of does, and only then: a late
    /// result carrying an older one releases its memory and nothing else.
    generation: u64,
    /// This open's own number, which changes on every open even for the same
    /// scene.
    id: u64,
    /// The token: true while this open still owns what it asked for. The first
    /// step of the close route, so a request that lands afterwards is
    /// discarded rather than drawn.
    open: bool,
    presentation: Presentation,
    selection: Demo,
    // keep-sorted end
}

impl AboutSession {
    /// Opens the box on `selection` at `now`, with the presentation at its
    /// defaults and both clocks at zero.
    pub(super) fn open(selection: Demo, now: Instant) -> Self {
        Self {
            clock: Clock::opened(now),
            generation: 0,
            id: NEXT_ID.fetch_add(1, Ordering::Relaxed),
            open: true,
            presentation: Presentation::default(),
            selection,
        }
    }

    /// The scene this open shows.
    pub(super) fn selection(&self) -> Demo {
        self.selection
    }

    /// This open's own number, for a test or a log to tell two opens apart.
    pub(super) fn id(&self) -> u64 {
        self.id
    }

    /// What this open draws with.
    pub(super) fn presentation(&self) -> Presentation {
        self.presentation
    }

    /// The tag a request carries back: this open, and the drawing it wants.
    pub(super) fn completion(&self) -> Completion {
        Completion {
            generation: self.generation,
            session: self.id,
        }
    }

    /// Whether `done` still belongs to this open's current drawing. A result
    /// from a closed session, or from a generation the drawing has moved past,
    /// is discarded: it releases its memory and nothing else.
    pub(super) fn accepts(&self, done: Completion) -> bool {
        self.open && done == self.completion()
    }

    /// The elapsed visual seconds a renderer evaluates at: the full-precision
    /// total narrowed once, here.
    pub(super) fn visual(&self) -> f32 {
        self.clock.visual as f32
    }

    /// The scene's own seconds, which a selection starts again.
    pub(super) fn module(&self) -> f32 {
        self.clock.module as f32
    }

    /// Whether both clocks stand still.
    pub(super) fn paused(&self) -> bool {
        self.clock.paused
    }

    /// Brings both clocks up to `now`. Time passing is not a change to the
    /// drawing, so the generation stays where it is: a counter that moved with
    /// every tick would starve a slower renderer for ever. A closed session
    /// keeps the time the close left it at.
    pub(super) fn advance(&mut self, now: Instant) {
        if !self.open {
            return;
        }
        self.clock.advance(now);
    }

    /// Shows `demo` from `now`. Reselecting the scene already showing is a
    /// no-op; a new one starts the scene's own time at zero and keeps the
    /// visual clock's phase.
    pub(super) fn select(&mut self, demo: Demo, now: Instant) {
        if demo == self.selection {
            return;
        }
        self.clock.advance(now);
        self.clock.module = 0.;
        self.selection = demo;
        self.bump();
    }

    /// Pauses or restarts both clocks at `now`, from the time they reached.
    pub(super) fn set_paused(&mut self, paused: bool, now: Instant) {
        if paused == self.clock.paused {
            return;
        }
        self.clock.pause(paused, now);
        self.bump();
    }

    /// Changes the drawing treatment, preserving the phase: the clocks keep
    /// running.
    pub(super) fn set_style(&mut self, style: Style) {
        if style == self.presentation.style {
            return;
        }
        self.presentation.style = style;
        self.bump();
    }

    /// Changes the palette the scene resolves its colours through, tint
    /// included.
    pub(super) fn set_palette(&mut self, palette: Palette) {
        if palette == self.presentation.palette {
            return;
        }
        self.presentation.palette = palette;
        self.bump();
    }

    /// Hides or shows the decorative lettering.
    pub(super) fn set_lettering(&mut self, lettering: bool) {
        if lettering == self.presentation.lettering {
            return;
        }
        self.presentation.lettering = lettering;
        self.bump();
    }

    /// Turns the music on or off. Sound is not part of the drawing, so the
    /// generation holds still and a song is never restarted by a frame.
    pub(super) fn set_music(&mut self, music: bool) {
        self.presentation.music = music;
    }

    /// Sets the volume, inside 0–1 whatever it is handed. Like the switch, it
    /// leaves the drawing's generation alone.
    pub(super) fn set_volume(&mut self, volume: f32) {
        self.presentation.volume = volume.clamp(0., 1.);
    }

    /// Records that the box was resized: the caller only calls it when the
    /// stage's bounds actually moved.
    pub(super) fn resize(&mut self) {
        self.bump();
    }

    /// The one close route, taken by every way out of the box. The token goes
    /// first, then any completion this open asked for stops matching, and then
    /// whatever it started is cancelled. Returns whether this call tore the
    /// session down: a repeated call is a no-op, so a route that meets another
    /// still closes once.
    pub(super) fn close(&mut self, now: Instant) -> bool {
        if !self.open {
            return false;
        }
        self.open = false;
        self.clock.advance(now);
        self.bump();
        // Nothing is queued to cancel yet: this slice asks for no frame and
        // opens no device. The stage's render request and the player's stream
        // are cancelled here, after the token and the completions are gone.
        true
    }

    /// A change the drawing can see. Time passing is not one of them.
    fn bump(&mut self) {
        self.generation = self.generation.wrapping_add(1);
    }
}

impl Drop for AboutSession {
    fn drop(&mut self) {
        // A window torn down with the box open is the last way out, and it
        // takes the same route as the others.
        self.close(Instant::now());
    }
}
