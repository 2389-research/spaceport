//! The alien instruments: ten invented information displays, ported from the
//! handoff's `core.js` and `instruments.js` as pure geometry. A frame is the
//! stage the sidebar's rows leave a study and the ordered draws it makes there;
//! nothing here reads the clock, the theme or the window.
//!
//! Each study is ported into its own module beside this one and named in
//! [`INSTRUMENTS`], so a study can be read beside its original. What all ten
//! share — the edge cues, the backlight and the readouts that fill the room the
//! figure does not use — is [`readouts`](super::readouts)'s.
//!
//! A study draws its figure as [`Part::Figure`] and tags the dressing it draws
//! about it — its beds, scales, frames and readouts — with [`Part::Plate`] or
//! [`Part::Hud`], so `[sidebar] ambient_ornaments = "none"` leaves the figure
//! alone. The ten studies' manifests are listed in `tests/ornaments.rs`.

use super::{
    draw::{G, Part},
    fleet::Mood,
    momentum::Whirl,
    readouts, stage,
};

/// The frame a caller paints, its shapes, and the stage they are laid out in.
/// The helpers the studies draw with stay in [`draw`](super::draw) and
/// [`stage`](super::stage), where the studies read them beside their originals.
pub use super::{
    draw::{Clip, Draw, Frame, Ink},
    stage::{Stage, StageKind},
};

mod flux;
mod fold;
mod hypercage;
mod intercept;
mod lock;
mod mind;
mod rosetta;
mod sideband;
mod strata;
mod xenotype;

/// The study at each index, in the review app's order: Phase Lock, Xenotype,
/// Fold Engine, Rosetta, Intercept, Flux Stack, Sideband, Hypercage, Mind Map,
/// Strata. All ten are ported.
const INSTRUMENTS: [Option<fn(&mut G)>; 10] = [
    Some(lock::plot),      // Phase Lock
    Some(xenotype::plot),  // Xenotype
    Some(fold::plot),      // Fold Engine
    Some(rosetta::plot),   // Rosetta
    Some(intercept::plot), // Intercept
    Some(flux::plot),      // Flux Stack
    Some(sideband::plot),  // Sideband
    Some(hypercage::plot), // Hypercage
    Some(mind::plot),      // Mind Map
    Some(strata::plot),    // Strata
];

/// Every draw study `i` makes in a `w` by `h` panel, `seconds` into the loop,
/// for the sidebar's occupied `bands` and the review `control` in 0..1. Off, or
/// a panel with no area, draws nothing; otherwise the first draw is always the
/// floor over the whole panel, and a panel too short for a figure keeps only
/// that.
///
/// Nothing here reads the clock: the caller passes the loop's seconds, and the
/// same arguments always give the same frame.
pub fn frame(
    i: usize,
    w: f32,
    h: f32,
    seconds: f32,
    bands: &[(f32, f32)],
    control: f32,
    off: bool,
) -> Frame {
    frame_retaining(i, w, h, seconds, bands, control, off, None)
}

/// The same frame, keeping `retained` — the gap the ambient layer last drew a
/// figure in, in panel pixels — while it is still in contention with the
/// roomiest run the rows leave.
#[allow(
    clippy::too_many_arguments,
    reason = "2026-12-18: the frame's seven inputs are the handoff's contract; the retained gap is the eighth"
)]
pub(super) fn frame_retaining(
    i: usize,
    w: f32,
    h: f32,
    seconds: f32,
    bands: &[(f32, f32)],
    control: f32,
    off: bool,
    retained: Option<(f32, f32)>,
) -> Frame {
    frame_retaining_in(
        i,
        w,
        h,
        seconds,
        bands,
        control,
        off,
        retained,
        None,
        Mood::default(),
        &Whirl::default(),
    )
}

/// The same frame in the fixed `lane` gap a locked ambient lane gives, in panel
/// pixels from the panel's top edge, rather than in the roomiest run the rows
/// leave, reacting to `mood` and standing as `whirl` has turned it.
#[allow(
    clippy::too_many_arguments,
    reason = "2026-12-28: the frame's seven inputs are the handoff's contract; the retained gap, the locked lane, the mood and the turning are the rest"
)]
pub(super) fn frame_retaining_in(
    i: usize,
    w: f32,
    h: f32,
    seconds: f32,
    bands: &[(f32, f32)],
    control: f32,
    off: bool,
    retained: Option<(f32, f32)>,
    lane: Option<(f32, f32)>,
    mood: Mood,
    whirl: &Whirl,
) -> Frame {
    let stage = stage::stage_retaining_in(i, w, h, bands, off, retained, lane);
    let mut draws = Vec::new();
    if off || w <= 0. || h <= 0. {
        return Frame { stage, draws };
    }
    // Off and empty panels have already returned, so the stage is the animating
    // one.
    draws.push(Draw::Quad {
        x: 0.,
        y: 0.,
        w,
        h,
        ink: Ink::Primary,
        alpha: crate::ambient::FLOOR,
        part: Part::Floor,
    });
    if !stage.animate {
        return Frame { stage, draws };
    }
    let mut g = G::new(i, w, seconds, control, stage, &mut draws);
    g.mood = mood;
    g.whirl = whirl.clone();
    readouts::draw(&mut g);
    if let Some(Some(plot)) = INSTRUMENTS.get(i) {
        plot(&mut g);
    }
    Frame { stage, draws }
}

#[cfg(test)]
mod tests;
