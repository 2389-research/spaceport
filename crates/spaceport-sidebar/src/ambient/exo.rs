//! The Exo Array: sixteen invented instruments in four groups of four, ported
//! from the handoff's `core.js` and `instruments.js` as pure geometry. A frame
//! is the stage the sidebar's rows leave a study and the ordered draws it makes
//! there; nothing here reads the clock, the theme or the window.
//!
//! Each study is ported into its own module beside this one and named in
//! [`INSTRUMENTS`], so a study can be read beside its original. What all
//! sixteen share — the edge cues, the backlight and the readouts that fill the
//! room the figure does not use — is [`readouts`]'s, the Exo Array's own
//! preamble rather than the alien instruments'.
//!
//! A study draws its figure as [`Part::Figure`] and tags the dressing it draws
//! about it — its beds, scales, frames and readouts — with [`Part::Plate`] or
//! [`Part::Hud`], so `[sidebar] ambient_ornaments = "none"` leaves the figure
//! alone. The sixteen studies' manifests are listed in `tests/ornaments.rs`.

use super::{
    draw::{G, Part},
    fleet::Mood,
    stage,
};

/// The frame a caller paints, its shapes, and the stage they are laid out in.
/// The helpers the studies draw with stay in [`draw`](super::draw) and
/// [`stage`](super::stage), where the studies read them beside their originals.
pub use super::{
    draw::{Clip, Draw, Frame, Ink},
    stage::{Stage, StageKind},
};

mod bridge;
mod cleavage;
mod colony;
mod cymatics;
mod facsimile;
mod hive;
mod knot;
mod lexicon;
mod occultation;
mod parallax;
mod peristalsis;
mod readouts;
mod shipwright;
mod splice;
mod switchyard;
mod vigil;
mod wayfinder;

/// The height each instrument is composed for, in local pixels, in the
/// handoff's order — Wayfinder, Vigil, Occultation, Parallax, Facsimile,
/// Splice, Colony, Peristalsis, Switchyard, Lexicon, Cymatics, Vector Hive,
/// Shipwright, Flux Bridge, Knot Lab, Cleavage. A taller reserve draws the
/// study taller, up to the width's own scale.
const SPANS: [f32; 16] = [
    254., 232., 275., 256., 300., 312., 270., 316., 285., 278., 241., 270., 302., 273., 248., 286.,
];

/// The study at each index, in the handoff's order: all sixteen are ported, and
/// an index past the table draws the shared readouts alone.
const INSTRUMENTS: [Option<fn(&mut G)>; 16] = [
    Some(wayfinder::plot),   // Wayfinder
    Some(vigil::plot),       // Vigil
    Some(occultation::plot), // Occultation
    Some(parallax::plot),    // Parallax
    Some(facsimile::plot),   // Facsimile
    Some(splice::plot),      // Splice
    Some(colony::plot),      // Colony
    Some(peristalsis::plot), // Peristalsis
    Some(switchyard::plot),  // Switchyard
    Some(lexicon::plot),     // Lexicon
    Some(cymatics::plot),    // Cymatics
    Some(hive::plot),        // Vector Hive
    Some(shipwright::plot),  // Shipwright
    Some(bridge::plot),      // Flux Bridge
    Some(knot::plot),        // Knot Lab
    Some(cleavage::plot),    // Cleavage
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
    )
}

/// The same frame in the fixed `lane` gap a locked ambient lane gives, in panel
/// pixels from the panel's top edge, reacting to
/// `mood`.
#[allow(
    clippy::too_many_arguments,
    reason = "2026-12-28: the frame's seven inputs are the handoff's contract; the retained gap, the locked lane and the mood are the rest"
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
) -> Frame {
    // An index past the table is not a study: it lays out at the first one's
    // span rather than panicking on a caller's arithmetic.
    let stage = stage::stage_span_retaining_in(
        SPANS.get(i).copied().unwrap_or(SPANS[0]),
        w,
        h,
        bands,
        off,
        retained,
        lane,
    );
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
    readouts::draw(&mut g);
    if let Some(Some(plot)) = INSTRUMENTS.get(i) {
        plot(&mut g);
    }
    Frame { stage, draws }
}

#[cfg(test)]
mod tests;
