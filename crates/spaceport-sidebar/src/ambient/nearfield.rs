//! The Nearfield: ten instrument studies the handoff drew for a fleet, each one a
//! machine aboard a ship that works the room's agents into its own figure. A
//! frame is the stage the sidebar's rows leave a study and the ordered draws it
//! makes there; nothing here reads the clock, the theme or the window.
//!
//! Every study in the family reads the fleet's census and nothing else about it —
//! how many agents stand in each state, never which agent or which pane. The
//! census is a station on the machine: a gauge slider's cutter, a pin that feels
//! for a dent, a chit punched for one row. The marks carry the rows' own five
//! status inks, and each carries a structural keyline as well, so a single-ink
//! panel still tells a blocked agent from a working one by shape. An empty fleet
//! draws the floor and nothing else: there is nobody at the machine.
//!
//! The fleet also sets the machine's temper. How hard it is working raises the
//! glow a faint structural mark is drawn at, and it crossfades each figure's sway
//! from a slow harmonic to one that runs as fast as the fleet takes up the work.
//! A working or finished agent opens the family's one reveal, [`support::story`]:
//! a four-second action each study places at its own second of the loop.
//!
//! Each study is ported into its own module beside this one and named in
//! [`STUDIES`], in the handoff's own order, so a study can be read beside its
//! original. What all ten share — the bench their figures are laid out on, the
//! status mark, the reveal, the bays a roomy gap earns — is the ambient
//! [`bench`](crate::ambient::bench)'s and this family's [`support`]'s.
//!
//! The handoff marks no ornament groups of its own: every shape a study draws is
//! the machine. Each study therefore tags its whole figure [`Part::Figure`], so
//! a config that drops the ornamentals leaves the frame exactly as the study drew
//! it: Ward's blank and its bow, Sounder's fan and the ice over it, are the
//! machine rather than furniture about one. Keel draws the family's one piece of
//! furniture: the motes drifting behind its field are the bench's haze,
//! [`Part::Atmosphere`], so a config that drops the ornamentals leaves the field
//! on the floor and the dust out of it. A study that lays a bed under its figure
//! or a measure over it tags those [`Part::Plate`] and [`Part::Hud`] as the other
//! families do.

use super::{
    bench::Bench,
    census::{self, Unit},
    draw::{Draw, Frame, G, Ink, Part},
    fleet::Fleet,
    momentum::Whirl,
    stage,
};

mod caldera;
mod cantor;
mod cascade;
mod chit;
mod flashover;
mod keel;
mod pinion;
mod sounder;
mod support;
mod transfer;
mod ward;

/// The height each study is composed for, in local pixels, in the handoff's
/// order — Keel, Sounder, Cantor, Flashover, Transfer, Chit, Pinion, Caldera,
/// Cascade and Ward. A taller reserve draws the study taller, up to the width's
/// own scale.
const SPANS: [f32; 10] = [246., 252., 248., 240., 238., 254., 246., 240., 238., 248.];

/// The loop's second each study's four-second action is centred on, in the
/// handoff's order: the reveal's own `at`.
const REVEALS: [f32; 10] = [4.5, 7., 5.5, 8., 3.5, 6., 4., 7.5, 5., 6.5];

/// One study's figure, drawn on the bench its frame was measured in.
type Plot = fn(&mut G, Bench);

/// The study at each index, in the handoff's order. All ten are ported.
const STUDIES: [Option<Plot>; 10] = [
    Some(keel::plot),      // Keel
    Some(sounder::plot),   // Sounder
    Some(cantor::plot),    // Cantor
    Some(flashover::plot), // Flashover
    Some(transfer::plot),  // Transfer
    Some(chit::plot),      // Chit
    Some(pinion::plot),    // Pinion
    Some(caldera::plot),   // Caldera
    Some(cascade::plot),   // Cascade
    Some(ward::plot),      // Ward
];

/// The control the app draws every study at: the handoff's neutral setting. The
/// Nearfield studies take no control at all — the fleet is what moves them — so
/// the helper set is given the setting a study anywhere else is drawn at, and no
/// frame reads it.
const CONTROL: f32 = 0.5;

/// Every draw study `i` makes in a `w` by `h` panel, `seconds` into the loop, for
/// the sidebar's occupied `bands` and the `fleet` the daemon reported. A panel
/// with no area draws nothing, and the first draw is otherwise always the floor
/// over the whole panel — a panel too short for a figure, or a fleet with no
/// agent in it, keeps only that.
///
/// Nothing here reads the clock: the caller passes the loop's seconds, and the
/// same arguments always give the same frame.
pub fn frame(i: usize, w: f32, h: f32, seconds: f32, bands: &[(f32, f32)], fleet: &Fleet) -> Frame {
    frame_retaining_in(
        i,
        w,
        h,
        seconds,
        bands,
        fleet,
        None,
        None,
        &Whirl::default(),
    )
}

/// The same frame, keeping `retained` — the gap the ambient layer last drew a
/// figure in, in panel pixels — while it is still in contention with the roomiest
/// run the rows leave, and in the fixed `lane` gap a locked ambient lane gives
/// when the sidebar locks one. `whirl` is how a hand has set the figure turning.
///
/// Off never reaches a study: [`super::study::scene`] answers [`None`] for it, so
/// the stage is asked for the animating one and a gap with no room for a figure
/// fades its own strength away instead.
#[allow(
    clippy::too_many_arguments,
    reason = "2026-12-18: the frame's six inputs are the handoff's contract; the retained gap, the locked lane and the turning are the rest"
)]
pub(super) fn frame_retaining_in(
    i: usize,
    w: f32,
    h: f32,
    seconds: f32,
    bands: &[(f32, f32)],
    fleet: &Fleet,
    retained: Option<(f32, f32)>,
    lane: Option<(f32, f32)>,
    whirl: &Whirl,
) -> Frame {
    // An index past the table is not a study: it lays out at the first one's span
    // rather than panicking on a caller's arithmetic.
    let stage = stage::stage_span_retaining_in(
        SPANS.get(i).copied().unwrap_or(SPANS[0]),
        w,
        h,
        bands,
        false,
        retained,
        lane,
    );
    let mut draws = Vec::new();
    if w <= 0. || h <= 0. {
        return Frame { stage, draws };
    }
    draws.push(Draw::Quad {
        x: 0.,
        y: 0.,
        w,
        h,
        ink: Ink::Primary,
        alpha: crate::ambient::FLOOR,
        part: Part::Floor,
    });
    // Every study in the family draws the fleet, so a fleet with no agent in it
    // has no figure to draw: the floor alone washes the panel.
    if !stage.animate || fleet.agents().is_empty() {
        return Frame { stage, draws };
    }
    let census = census::census(fleet);
    // One local unit is worth `unit.u` panel pixels on both axes: the width's own
    // scale in a roomy gap, and a little more in a shallow one, where the margins
    // round a figure composed for a taller span are spent on the figure itself.
    let unit = Unit::new(stage.scale_x, stage.scale_y, stage.span, stage.room);
    let half = (
        f64::from(w) / (2. * f64::from(unit.u)),
        f64::from(stage.room) / (2. * f64::from(unit.u)),
    );
    // How much of the panel's own detail the room and the width admit, in 0..1:
    // `core.js`'s `fine`.
    let fine = f64::from(stage::ramp(88., 188., stage.room) * stage::ramp(76., 175., w));
    let bench = Bench::new(&census, unit, half, fine);
    let mut g = G::new(i, w, seconds, CONTROL, stage, &mut draws);
    g.hear(fleet.mood(), &census);
    g.whirl = whirl.clone();
    if let Some(Some(plot)) = STUDIES.get(i) {
        plot(&mut g, bench);
    }
    Frame { stage, draws }
}

#[cfg(test)]
mod tests;
