//! Pinion's frames against the handoff's own: the dump adapter `core.js`'s
//! `compare.cjs` reads, the peaks its `counts.json` records for Pinion, and the
//! resize contract its `palette.json` names — more length adds piston pairs, and
//! width deepens the working stroke.
//!
//! The adapter is ignored because it reads a fixture and writes a file it does not
//! own. What Pinion promises by itself — the counts, the stations along the long
//! edge and the pin a blocked agent holds short — is the tests beside it.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::super::frame;
use super::super::tests::shift;
use super::super::tests::support::{counted, dump, peaks_reach, peaks_within, unit};
use super::*;
use crate::ambient::draw::{Draw, Frame};
use spaceport_client::protocol::AgentStatus;
use spaceport_settings::AmbientOrnaments;

/// Pinion's place in the handoff's order.
const PINION: usize = 6;

/// Pinion's row of the handoff's `counts.json`: the most commands it draws, the
/// quads, paths, strokes and fills among them, the points those paths are built
/// from, and the longest path.
const HANDOFF: [usize; 7] = [1411, 161, 1352, 1097, 255, 4076, 73];

/// Every peak the handoff counts for Pinion, against the handoff's own row and
/// then against the family's draw ceiling.
#[test]
fn the_peaks_stay_within_the_handoffs_own_counts() {
    peaks_within(PINION, HANDOFF);
}

/// The peaks are the handoff's own order, not a quiet walk of the matrix.
#[test]
fn the_matrix_reaches_the_handoffs_own_order_of_magnitude() {
    peaks_reach(PINION, HANDOFF);
}

/// Pinion's own resize contract: the long edge is what buys another piston pair,
/// between the handoff's own floor and ceiling.
#[test]
fn a_longer_gap_adds_piston_pairs() {
    let counted = counted();
    let bench = |half| Bench::new(&counted, unit(), half, 1.);
    assert!(stations(bench((116., 800.))) > stations(bench((116., 240.))));
    assert_eq!(stations(bench((60., 20.))), 24);
    assert_eq!(stations(bench((116., 20_000.))), 124);
}

/// A blocked pin sits short of the surface it feels for, so the outline the tips
/// leave is not the one a working room leaves.
#[test]
fn a_blocked_pin_sits_short_of_the_surface() {
    let counted = counted();
    let bench = Bench::new(&counted, unit(), (116., 232.), 1.);
    let idle = lift(bench, 1.2, 0.3, 1., Some(AgentStatus::Idle));
    let blocked = lift(bench, 1.2, 0.3, 1., Some(AgentStatus::Blocked));
    assert!(
        blocked > idle,
        "a blocked pin reached {blocked} where an idle one reached {idle}"
    );
    // A station with no agent in it is bare machinery, drawn at the idle reach
    // rather than at a blocked one.
    assert_eq!(lift(bench, 1.2, 0.3, 1., None), idle);
}

/// A longer panel draws more of the machine: what the extra piston pairs buy.
#[test]
fn a_longer_panel_draws_more_of_the_machine() {
    let drawn = |h| frame(PINION, 300., h, 3., &[], &shift(13));
    assert!(paths(&drawn(900.)) > paths(&drawn(600.)));
}

/// Ornaments off keeps the whole frame: every draw the study makes is the
/// machine, so a config that turns the furniture off leaves the figure as drawn.
#[test]
fn ornaments_off_keeps_the_floor_and_the_figure() {
    let drawn = frame(PINION, 232., 780., 3., &[], &shift(13));
    let mut kept = drawn.clone();
    kept.retain_parts(AmbientOrnaments::None);
    assert_eq!(kept, drawn);
}

/// The dump adapter for the handoff's comparator:
/// `SPACEPORT_NEARFIELD_PINION_CASES` names Pinion's own fixture of one JSON input
/// per frame, and `SPACEPORT_NEARFIELD_PINION_DUMP` the file each input's ordered
/// draws are written to, for `compare.cjs` to hold against `core.js`.
#[test]
#[ignore = "reads the handoff's fixture and writes a dump it does not own"]
fn the_pinion_frames_export_for_the_handoffs_comparator() {
    dump(PINION, "PINION");
}

/// The paths `drawn` holds.
fn paths(drawn: &Frame) -> usize {
    drawn
        .draws
        .iter()
        .filter(|draw| matches!(draw, Draw::Path { .. }))
        .count()
}
