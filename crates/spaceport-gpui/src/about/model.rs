//! B1's generative model: the one seed an open draws its scene keys from, the
//! disturbances a pointer leaves on the art, the residue a committed switch
//! carries into the next drawing, and the decay that retires both.
//!
//! The model is one value per open ([`Model`]), held by the session beside its
//! clocks and told nothing it would have to ask a window for: the session hands
//! it the seconds of visible motion, the pointer's place over the art and the
//! geometry the scene on the stage presented, and it answers with the impulses
//! still in flight, the batches still fading and — through [`receipt`] — the
//! points of the one worked transition placed on the receiving scene's own
//! geometry (Deep Packet's tips onto Outer Track's rings). Nothing here draws, so
//! the model is reviewable on its own, and a box that does not run it draws
//! exactly what it drew before B1 existed.
//!
//! # The four rules
//!
//! - **Seed.** One unsigned 32-bit seed an open, drawn from the box's own
//!   entropy unless a development build pins one ([`GENERATIVE`]), which is
//!   the switch B1 stays behind. A scene's key
//!   is `hash(seed XOR picker × 0x9e3779b9 XOR visit)` with every step wrapping,
//!   where `hash` is the integer stage a scene's own fixed scatter is drawn
//!   from, the picker number is the catalog's one-based slot and the visit is
//!   the number of times that scene has been left this open. Every random
//!   choice a scene makes has an id of its own ([`feature`]), so a frame redraws
//!   the same choice, and no redraw, theme, treatment or resize rerolls the key.
//! - **Pointer.** A disturbance is admitted after at least twelve logical units
//!   of movement ([`pointer::UNITS`]) and 120 ms since the last one
//!   ([`pointer::GAP`]) — at most eight at once ([`pointer::MOST`]), each
//!   expiring 1.2 s of visible motion later ([`pointer::LIFE`]), and none at all
//!   while the frame holds. No trail, no sound, no click.
//! - **Residue.** A switch made after at least [`COMMIT`] seconds of visible
//!   motion takes up to [`residue::POINTS`] of the last frame's geometry,
//!   evenly spaced and in the scene's own order, into a batch that never
//!   changes again; an open keeps at most [`residue::BATCHES`] of them, and a
//!   batch is never fed back as a fresh frame's geometry.
//! - **Decay.** The `r`th batch, newest first, is drawn at
//!   `[.24, .12, .06][r] × max(0, 1 − age/6)²` ([`residue::fade`]) and
//!   discarded at six seconds or on close. Ages are the picture's seconds,
//!   which no selection and no song reset restarts.
//!
//! # Baseline
//!
//! [`Mode::Baseline`] is the default and the only mode a release build can
//! reach: it takes no seed, keeps no impulse and no residue, and runs no clock
//! of its own. A session that runs it calls the same methods and gets nothing
//! back, so the box stays shippable with B1 off and the slice is reviewable
//! apart from A1–A5.
//!
//! The goldens the kit ships — `spec/geometry.json` and `tests/geometry.py` —
//! pin the key vectors ([`Seed::key`]), the ring-gap remapping, the fade
//! weights and the interpolation of the first receiving geometry B1 has
//! ([`orbit`]), in [`tests`]. Each receiving geometry that followed — the two
//! rails, Last Exit's reflectors, Bad Sector's check banks, Sea of RAM's survey
//! stakes, Sprite Rider's distant air traffic, Bounce Test's floor echoes, Burn
//! Rate's spark origins and Deep Packet's branch roots — is held to its own scene's
//! evaluator in the same suite.

pub(in crate::about) mod branch;
pub(in crate::about) mod check;
pub(in crate::about) mod echo;
pub(in crate::about) mod orbit;
pub(in crate::about) mod pointer;
mod receipt;
pub(in crate::about) mod reflector;
pub(in crate::about) mod residue;
pub(in crate::about) mod ribbon;
pub(in crate::about) mod root;
pub(in crate::about) mod sky;
pub(in crate::about) mod spark;
pub(in crate::about) mod stake;
pub(in crate::about) mod strand;

#[cfg(test)]
mod tests;

#[cfg(test)]
pub(in crate::about) use branch::Branch;
pub(in crate::about) use branch::Plan;
pub(in crate::about) use pointer::Impulse;
pub(in crate::about) use pointer::Pulses;
pub(in crate::about) use receipt::Receipt;
pub(in crate::about) use receipt::Receipts;
pub(crate) use residue::Batch;

use super::catalog::Scene;
use super::pick;
use super::render::math::{hash, sample};
use super::render::vector;
use std::ffi::OsStr;

/// The golden ratio's fraction, as the integer both a scene key and a scene's
/// own choices are spaced with: the kit's `0x9e3779b9`.
const GOLDEN: u32 = 0x9e37_79b9;

/// How much visible motion a scene must have run before a switch carries its
/// geometry into the next drawing: a quick switch leaves nothing behind.
const COMMIT: f64 = 0.4;

/// The variable that asks for B1's generative model, for review while the one
/// worked transition is the only one drawn. Development builds only: a release
/// build always runs the baseline, which holds no seed at all.
pub(crate) const GENERATIVE: &str = "SPACEPORT_ABOUT_B1";

/// Whether this process asks for the model: the variable is set, and this is a
/// build that keeps a way to ask for it.
pub(in crate::about) fn asked() -> bool {
    asked_for(
        std::env::var_os(GENERATIVE).as_deref(),
        cfg!(debug_assertions),
    )
}

/// The same question asked of a value, so a test can pose it without reaching
/// for the process's environment.
pub(in crate::about) fn asked_for(value: Option<&OsStr>, development: bool) -> bool {
    development && value.is_some()
}

/// The id of the `choice`th decision behind the scene key `key`: every random
/// choice has a number of its own, so the same choice is the same number on
/// every frame and on every launch that pinned the same seed.
pub(crate) fn feature(key: u32, choice: u32) -> u32 {
    hash(key ^ choice.wrapping_mul(GOLDEN))
}

/// Whether an open runs the model at all, and through what it is seeded.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Mode {
    /// B1 off: the open holds no seed, no impulse, no residue and no clock, so
    /// the drawing is the baseline release and nothing else.
    #[default]
    Baseline,
    /// B1 on, with the one seed this open drew.
    Generative(Seed),
}

/// The one unsigned 32-bit number an open hashes its scene keys from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Seed(u32);

impl Seed {
    /// The seed an open draws from `entropy` — the box's own source, which the
    /// scene and the demo are also picked from: its low half, taken once, so
    /// two opens differ and no redraw ever asks again.
    pub(crate) fn opened(entropy: u64) -> Self {
        Self(entropy as u32)
    }

    /// The seed a test pins, so a golden has a picture it can hold to the kit.
    #[cfg(test)]
    pub(crate) fn fixed(seed: u32) -> Self {
        Self(seed)
    }

    /// The key of `scene`'s `visit`th showing this open: the seed mixed with
    /// the scene's one-based picker number and its zero-based visit, every step
    /// wrapping, then hashed. Pinned by the kit's own vectors.
    pub(crate) fn key(self, picker: u8, visit: u32) -> u32 {
        hash(self.0 ^ u32::from(picker).wrapping_mul(GOLDEN) ^ visit)
    }
}

/// A point of the art in normalized coordinates: (0, 0) its top left and (1, 1)
/// its bottom right, whichever box the stage gives it — so a drawing is the same
/// drawing in a compact window and a full-screen one.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Point {
    pub(crate) x: f32,
    pub(crate) y: f32,
}

impl Point {
    /// How far apart two points of the art are, in the kit's logical units —
    /// Vector's 800 × 450 — which is the unit the pointer's twelve is measured
    /// in.
    pub(crate) fn units(self, other: Point) -> f32 {
        let across = (self.x - other.x) * vector::UNITS_WIDTH;
        let down = (self.y - other.y) * vector::UNITS_HEIGHT;
        across.hypot(down)
    }
}

/// One point of the geometry a scene put on the stage: what a committed switch
/// carries into the next drawing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Sample {
    /// The bundle, strand or arm it belongs to.
    pub(crate) channel: u8,
    /// The stable id of the feature it was sampled from, so two frames of one
    /// feature carry one number.
    pub(crate) feature: u32,
    /// Where it is, normalized to the art.
    pub(crate) point: Point,
    /// Which way the geometry runs there, in radians.
    pub(crate) tangent: f32,
}

/// The variation one frame draws, gathered from the model at the instant the frame
/// is asked for: the branches the seed grew on the scene, the pointer's impulses,
/// the residue a switch carried, and the visible second they are aged at.
///
/// This is the one value a session hands the renderer, so the worker that draws a
/// frame is told everything it draws and never reaches back into the model — which
/// lives on the window's thread.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(in crate::about) struct Signal {
    /// The branches the seed grows on the scene on the stage.
    pub(crate) branches: Plan,
    /// The pointer's impulses, oldest first.
    pub(crate) pulses: Pulses,
    /// The residue a switch carried into the scene on the stage, placed on its own
    /// geometry.
    pub(crate) receipts: Receipts,
    /// The visible second the two are aged at, which is the picture's own clock.
    pub(crate) visual: f64,
}

/// Everything one open of the box knows about its own variation, and the
/// visible seconds that age it.
///
/// The default is the baseline: an open that draws nothing of B1 holds an empty
/// model until the window gives it the one this build asks for.
///
/// The model keeps one clock of its own: the seconds of visible motion this
/// open has run. The ages it measures are the picture's, not the song's — a
/// selection restarts the scene's clock and the module's playhead, and neither
/// may reset how old a batch of residue is.
#[derive(Clone, Debug, Default)]
pub(crate) struct Model {
    /// The residue this open carries: at most three batches, newest first.
    batches: residue::Batches,
    /// The visible second the scene on the stage started at: a switch takes
    /// residue only from a scene that has been moving this long.
    entered: f64,
    /// The frame holds — the reader paused, or the host asks for reduced
    /// motion — so nothing ages and the pointer answers nothing.
    held: bool,
    /// The mode this open runs, and through it the one seed.
    mode: Mode,
    /// The impulses the pointer has left on the art.
    pointer: pointer::Field,
    /// The last geometry the scene on the stage presented, in the scene's own
    /// stable order, which a committed switch thins into a batch.
    presented: Vec<Sample>,
    /// How many times each scene has been left this open, in picker order: the
    /// visit its key is hashed with.
    visits: [u32; Scene::ALL.len()],
    /// The visible seconds this open has run.
    visual: f64,
}

impl Model {
    /// A model in `mode` that starts `held` when the box opened on a still.
    pub(crate) fn new(mode: Mode, held: bool) -> Self {
        Self {
            batches: residue::Batches::default(),
            entered: 0.,
            held,
            mode,
            pointer: pointer::Field::default(),
            presented: Vec::new(),
            visits: [0; Scene::ALL.len()],
            visual: 0.,
        }
    }

    /// The model one open runs: the baseline, unless a development build asks
    /// for the generative one, whose seed is the open's one draw from the box's
    /// entropy. `held` is the still the box opened on, so a reduced-motion open
    /// carries nothing from its first frame.
    pub(crate) fn opening(held: bool) -> Self {
        if !asked() {
            return Self::new(Mode::Baseline, held);
        }
        Self::new(Mode::Generative(Seed::opened(pick::entropy())), held)
    }

    /// The mode this open runs.
    pub(crate) fn mode(&self) -> Mode {
        self.mode
    }

    /// The visible seconds this open has run: the clock every impulse and every
    /// batch is aged against.
    pub(crate) fn visual(&self) -> f64 {
        self.visual
    }

    /// Whether this open runs the model at all. The baseline answers every call
    /// below with nothing and runs no clock.
    pub(crate) fn generative(&self) -> bool {
        matches!(self.mode, Mode::Generative(_))
    }

    /// The key of the scene on the stage as it stands: the seed hashed with the
    /// scene's picker number and the visits it has had this open, or `None` in
    /// baseline mode.
    fn key(&self, scene: Scene) -> Option<u32> {
        let Mode::Generative(seed) = self.mode else {
            return None;
        };
        Some(seed.key(scene.slot(), self.visits[usize::from(scene.slot()) - 1]))
    }

    /// One frame of visible motion: the open's own clock runs, and what has
    /// lived its life is retired. A selection resets neither: the ages are the
    /// picture's, whatever the scene's clock and the song's playhead do.
    pub(crate) fn advance(&mut self, seconds: f64) {
        if !self.generative() || !(seconds.is_finite() && seconds > 0.) {
            return;
        }
        self.held = false;
        self.visual += seconds;
        self.pointer.advance(self.visual);
        self.batches.advance(self.visual);
    }

    /// The frame holds: nothing ages, and the pointer's response is dropped, so
    /// a paused or reduced box shows no disturbance at all.
    pub(crate) fn hold(&mut self) {
        self.held = true;
        self.pointer.hold();
    }

    /// The reader left `from` for another scene. A switch made after at least
    /// [`COMMIT`] seconds of visible motion carries the geometry its last frame
    /// presented into the next drawing; a switch under a still clears the traces
    /// instead, so the still it shows is clean.
    pub(crate) fn leave(&mut self, from: Scene) {
        if !self.generative() {
            return;
        }
        let visit = &mut self.visits[usize::from(from.slot()) - 1];
        *visit = visit.saturating_add(1);
        if self.held {
            self.batches.clear();
        } else if self.visual - self.entered >= COMMIT {
            self.batches.take(&self.presented, self.visual, from);
        }
        self.entered = self.visual;
        self.presented.clear();
    }

    /// The geometry the scene on the stage drew this frame, in the scene's own
    /// stable order: what a switch may carry forward. A batch the model already
    /// holds is never fed back here as fresh geometry.
    pub(crate) fn present(&mut self, geometry: &[Sample]) {
        if !self.generative() {
            return;
        }
        self.presented.clear();
        self.presented.extend_from_slice(geometry);
    }

    /// One presented frame with the pointer over the art at `at`, or over
    /// nothing when it is outside it, over a control or over a surface the page
    /// opened. A call is one frame, so the response is sampled once a frame; a
    /// held frame admits nothing.
    pub(crate) fn point_at(&mut self, at: Option<Point>) {
        if !self.generative() || self.held {
            return;
        }
        self.pointer.track(at, self.visual);
    }

    /// The impulses the pointer has left on the art, oldest first: at most
    /// eight, and none once the frame holds.
    pub(crate) fn impulses(&self) -> &[Impulse] {
        self.pointer.impulses()
    }

    /// The residue this open carries, newest first with the opacity each batch
    /// is drawn at now: at most three, and none in baseline mode.
    pub(crate) fn residue(&self) -> impl Iterator<Item = (f32, &Batch)> {
        let visual = self.visual;
        self.batches
            .iter()
            .enumerate()
            .map(move |(rank, batch)| (residue::fade(rank, batch.age(visual)), batch))
    }

    /// Drops what the open carries and starts its ages again: what the host's
    /// reduced motion asks for when the reader turns it on mid-flight, so the
    /// still it leaves shows no trace of what moved.
    pub(crate) fn clear(&mut self) {
        self.batches.clear();
        self.pointer.hold();
    }

    /// The branches `scene`'s drawing grows off its own geometry, in a stable
    /// order: what a reader can recognise from this drawing in the next one, and
    /// empty for a scene that grows none — and for a baseline open, which grows
    /// nothing at all.
    pub(in crate::about) fn branches(&self, scene: Scene) -> Plan {
        self.key(scene).map(branch::plan).unwrap_or_default()
    }

    /// The variation the scene on the stage draws this frame: its branches, the
    /// pointer's impulses and the residue it carries, all set for the renderer.
    /// `clock` is the scene's own seconds, which the receiving geometry that turns
    /// with its scene reads.
    pub(in crate::about) fn signal(&self, scene: Scene, clock: f32) -> Signal {
        Signal {
            branches: self.branches(scene),
            pulses: self.pulses(),
            receipts: self.receipts(scene, clock),
            visual: self.visual,
        }
    }

    /// The pointer's impulses, oldest first: what a frame displaces Deep Packet's
    /// heads and wires by, and flares the shutter with.
    fn pulses(&self) -> Pulses {
        self.pointer.pulses()
    }

    /// The residue `scene` draws this frame, placed on its own geometry: what a
    /// committed switch carried out of another scene, in the receiving scene's
    /// own terms, `clock` being that scene's own seconds. Empty unless `scene`
    /// draws the batch's source.
    pub(in crate::about) fn receipts(&self, scene: Scene, clock: f32) -> Receipts {
        let mut receipts = Receipts::default();
        if !self.generative() {
            return receipts;
        }
        for (rank, batch) in self.batches.iter().enumerate() {
            if !receipt::draws(scene, batch.from()) {
                continue;
            }
            let age = batch.age(self.visual);
            let opacity = residue::fade(rank, age);
            receipt::place(scene, batch, age, opacity, clock, &mut receipts);
        }
        receipts
    }
}
