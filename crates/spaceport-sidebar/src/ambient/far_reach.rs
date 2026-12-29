//! The Far Reach: twenty studies the handoff drew for a fleet, each one a place
//! the room's agents are working in rather than an instrument on its own.
//!
//! Every study reads the fleet's census and nothing else about it — how many
//! agents stand in each state, never which agent or which pane — so a frame
//! depends on the panel's size, the gap the rows leave and the census, and the
//! same three always draw the same frame. A counted agent is a mark in the
//! scene: a jelly's rim light, a satellite's watch, a stake in the snow, a bird
//! on the wire, a firefly over the reeds. The marks carry the rows' own five
//! status inks, and each carries a structural keyline as well, so a single-ink
//! panel still tells a blocked agent from a working one by shape.
//!
//! The fleet also sets the room's temper. How hard it is working raises the glow
//! a faint structural mark is drawn at, and it crossfades each figure's sway from
//! a slow harmonic to one that runs as fast as the fleet takes up the work, so a
//! still room breathes slowly and a busy one is in motion. An empty fleet draws
//! the floor and nothing else: there is nobody in the room to draw.
//!
//! A study's figure is laid out on one isotropic bench, so a circle stays
//! circular in a gap shallower than the span the study was composed for, and the
//! bays fill the gap's long axis so the same study stacks in a sidebar and
//! spreads across a wide panel.

use super::{
    bench::Bench,
    census::{self, Unit},
    draw::{Draw, Frame, G, Ink, Part},
    fleet::Fleet,
    stage,
};

mod auger;
mod brocade;
mod bunting;
mod buoyancy;
mod carillon;
mod concourse;
mod deck;
mod depth;
mod fenlight;
mod grist;
mod hotwork;
mod pelagia;
mod pennon;
mod regatta;
mod resonance;
mod rinse;
mod roost;
mod seine;
mod snowpack;
mod stacks;
mod stillwater;
mod support;
mod tempest;

/// The height each study is composed for, in local pixels, in the handoff's
/// order — Pelagia, Tempest, Snowpack, Roost, Fenlight, Hotwork, Brocade, Grist,
/// Rinse, Resonance, Carillon, Stacks, Bunting, Stillwater, Concourse, Regatta,
/// Buoyancy, Seine, Auger, Pennon. A taller reserve draws the study taller, up to
/// the width's own scale.
const SPANS: [f32; 20] = [
    258., 246., 250., 240., 260., 252., 244., 256., 240., 250., 264., 252., 242., 242., 248., 264.,
    254., 250., 262., 256.,
];

/// One study: the frame it draws in and the fleet's bench it draws on.
type Study = fn(&mut G, Bench);

/// The study at each index, in the handoff's order. The five Habitats, Workshop,
/// Commons and Exterior studies are ported; every one of the twenty draws its
/// figure.
const STUDIES: [Option<Study>; 20] = [
    Some(pelagia::plot),    // Pelagia
    Some(tempest::plot),    // Tempest
    Some(snowpack::plot),   // Snowpack
    Some(roost::plot),      // Roost
    Some(fenlight::plot),   // Fenlight
    Some(hotwork::plot),    // Hotwork
    Some(brocade::plot),    // Brocade
    Some(grist::plot),      // Grist
    Some(rinse::plot),      // Rinse
    Some(resonance::plot),  // Resonance
    Some(carillon::plot),   // Carillon
    Some(stacks::plot),     // Stacks
    Some(bunting::plot),    // Bunting
    Some(stillwater::plot), // Stillwater
    Some(concourse::plot),  // Concourse
    Some(regatta::plot),    // Regatta
    Some(buoyancy::plot),   // Buoyancy
    Some(seine::plot),      // Seine
    Some(auger::plot),      // Auger
    Some(pennon::plot),     // Pennon
];

/// The control every Far Reach study is drawn at: the handoff's own studies read
/// no review control — a review of this family slides the fleet rather than a
/// dial — so the helper set is given its neutral setting and no frame reads it.
const CONTROL: f32 = 0.5;

/// The frame study `i` draws in a `w` by `h` panel, `seconds` into the loop, for
/// the sidebar's occupied `bands` and the `fleet` the daemon reported.
///
/// Nothing here reads the clock: the caller passes the loop's seconds, and the
/// same arguments always give the same frame, which is what lets the handoff's
/// own frames be compared against these.
pub fn frame(i: usize, w: f32, h: f32, seconds: f32, bands: &[(f32, f32)], fleet: &Fleet) -> Frame {
    frame_retaining_in(i, w, h, seconds, bands, fleet, None, None)
}

/// The same frame, keeping `retained` — the gap the ambient layer last drew a
/// figure in, in panel pixels — while it is still in contention with the roomiest
/// run the rows leave.
///
/// Off never reaches a study: [`super::study::scene`] answers [`None`] for it, so
/// the stage is asked for the animating one and a gap with no room for a figure
/// fades its own strength away instead.
#[allow(
    clippy::too_many_arguments,
    reason = "2026-12-18: the frame's seven inputs are the handoff's contract; the locked lane is the eighth"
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
    // A room with nobody in it draws its floor and nothing else, and neither
    // does a gap too short for a figure.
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
    {
        // The Far Reach draws its detail wherever the gap puts it: no study of the
        // family reads the bench's `fine` term, and the panel's own detail is what
        // the bench carries for one that does.
        let bench = Bench::new(&census, unit, half, 1.);
        let mut g = G::new(i, w, seconds, CONTROL, stage, &mut draws);
        g.hear(fleet.mood(), &census);
        if let Some(plot) = STUDIES.get(i).copied().flatten() {
            plot(&mut g, bench);
        }
    }
    Frame { stage, draws }
}

#[cfg(test)]
mod tests;
