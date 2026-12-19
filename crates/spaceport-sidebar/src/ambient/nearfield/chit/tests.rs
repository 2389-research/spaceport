//! Chit's frames against the handoff's own: the dump adapter `core.js`'s
//! `compare.cjs` reads, the peaks its `counts.json` records for Chit, and the
//! resize contract its `palette.json` names — length buys more twists and a longer
//! paper trail, and width opens the strip and spreads its punch columns.
//!
//! The adapter is ignored because it reads a fixture and writes a file it does not
//! own. What Chit promises by itself — the counts, the twist count along the stock
//! and the two square punches a blocked chit gains — is the tests beside it.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::super::frame;
use super::super::tests::support::{counted, dump, peaks_reach, peaks_within, unit};
use super::super::tests::{shift, uniform};
use super::*;
use crate::ambient::census;
use crate::ambient::draw::{Draw, Frame};
use spaceport_client::protocol::AgentStatus;
use spaceport_settings::AmbientOrnaments;

/// Chit's place in the handoff's order.
const CHIT: usize = 5;

/// Chit's row of the handoff's `counts.json`: the most commands it draws, the
/// quads, paths, strokes and fills among them, the points those paths are built
/// from, and the longest path — the pack's own longest, the strip's trailing edge.
const HANDOFF: [usize; 7] = [1096, 165, 1091, 572, 519, 6567, 309];

/// Every peak the handoff counts for Chit, against the handoff's own row and then
/// against the family's draw ceiling.
#[test]
fn the_peaks_stay_within_the_handoffs_own_counts() {
    peaks_within(CHIT, HANDOFF);
}

/// The peaks are the handoff's own order, not a quiet walk of the matrix.
#[test]
fn the_matrix_reaches_the_handoffs_own_order_of_magnitude() {
    peaks_reach(CHIT, HANDOFF);
}

/// Chit's own resize contract: the twist count runs along the stock, so the long
/// edge buys more of them, and the strip's rows are as many as the agents standing
/// on it need, up to the handoff's own ceiling.
#[test]
fn a_longer_gap_twists_the_strip_more() {
    let counted = counted();
    let bench = |half| Bench::new(&counted, unit(), half, 1.);
    assert!(twists(bench((116., 800.))) > twists(bench((116., 240.))));
    assert_eq!(twists(bench((116., 20.))), 1);
    assert_eq!(twists(bench((116., 20_000.))), 7);
    assert_eq!(rows(bench((116., 800.))), 100);
    // A strip with more agents on it than its length alone gives rows carries one
    // row for each of them.
    let crowded = census::census(&uniform(40, AgentStatus::Working));
    assert_eq!(rows(Bench::new(&crowded, unit(), (116., 240.), 1.)), 40);
    assert_eq!(rows(bench((116., 240.))), 33);
}

/// A blocked chit gains two square punches of its own, where every other chit is
/// punched from its own row and the state its agent stands in.
#[test]
fn a_blocked_chit_gains_two_square_punches() {
    let cut = |status, row| {
        (0..PUNCHES)
            .filter(|&punch| punched(status, row, punch))
            .collect::<Vec<_>>()
    };
    assert_eq!(cut(AgentStatus::Blocked, 0), vec![2, 3]);
    assert_eq!(cut(AgentStatus::Blocked, 7), vec![2, 3]);
    // Every other state's punches are its row's and its state's, and two rows do
    // not carry the same ones.
    assert_ne!(cut(AgentStatus::Working, 0), cut(AgentStatus::Working, 3));
    assert!(!cut(AgentStatus::Idle, 0).is_empty());
}

/// A longer panel twists the strip more, which is what the extra twists buy.
#[test]
fn a_longer_panel_twists_the_strip_more() {
    let drawn = |h| frame(CHIT, 300., h, 3., &[], &shift(13));
    assert!(vertices(&drawn(900.)) > vertices(&drawn(600.)));
}

/// Ornaments off keeps the whole frame: every draw the study makes is the
/// machine, so a config that turns the furniture off leaves the figure as drawn.
#[test]
fn ornaments_off_keeps_the_floor_and_the_figure() {
    let drawn = frame(CHIT, 232., 780., 3., &[], &shift(13));
    let mut kept = drawn.clone();
    kept.retain_parts(AmbientOrnaments::None);
    assert_eq!(kept, drawn);
}

/// The dump adapter for the handoff's comparator: `SPACEPORT_NEARFIELD_CHIT_CASES`
/// names Chit's own fixture of one JSON input per frame, and
/// `SPACEPORT_NEARFIELD_CHIT_DUMP` the file each input's ordered draws are written
/// to, for `compare.cjs` to hold against `core.js` frame by frame.
#[test]
#[ignore = "reads the handoff's fixture and writes a dump it does not own"]
fn the_chit_frames_export_for_the_handoffs_comparator() {
    dump(CHIT, "CHIT");
}

/// The points every path of `drawn` is built from.
fn vertices(drawn: &Frame) -> usize {
    drawn
        .draws
        .iter()
        .map(|draw| match draw {
            Draw::Path { points, .. } => points.len(),
            Draw::Quad { .. } => 0,
        })
        .sum()
}
