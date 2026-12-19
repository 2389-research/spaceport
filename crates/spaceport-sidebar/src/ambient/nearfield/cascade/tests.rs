//! Cascade's frames against the handoff's own: the dump adapter `core.js`'s
//! `compare.cjs` reads, the peaks its `counts.json` records for Cascade, and the
//! resize contract its `palette.json` names — the track count comes from the short
//! edge, and the long edge buys hinges.
//!
//! The adapter is ignored because it reads a fixture and writes a file it does not
//! own. What Cascade promises by itself — the counts, the lanes and the lock a
//! blocked agent keeps shut — is the tests beside it.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::super::frame;
use super::super::tests::shift;
use super::super::tests::support::{counted, dump, peaks_reach, peaks_within, unit};
use super::*;
use crate::ambient::draw::{Draw, Frame};
use spaceport_client::protocol::AgentStatus;
use spaceport_settings::AmbientOrnaments;

/// Cascade's place in the handoff's order.
const CASCADE: usize = 8;

/// Cascade's row of the handoff's `counts.json`: the most commands it draws, the
/// quads, paths, strokes and fills among them, the points those paths are built
/// from, and the longest path.
const HANDOFF: [usize; 7] = [1112, 366, 890, 670, 220, 3225, 5];

/// Every peak the handoff counts for Cascade, against the handoff's own row and
/// then against the family's draw ceiling.
#[test]
fn the_peaks_stay_within_the_handoffs_own_counts() {
    peaks_within(CASCADE, HANDOFF);
}

/// The peaks are the handoff's own order, not a quiet walk of the matrix.
#[test]
fn the_matrix_reaches_the_handoffs_own_order_of_magnitude() {
    peaks_reach(CASCADE, HANDOFF);
}

/// Cascade's own resize contract: the lanes split the short edge, so a gap laid
/// out either way holds lanes of the same width, and the long edge is spent on
/// hinges down every lane.
#[test]
fn the_lanes_split_the_short_edge_and_the_long_one_buys_hinges() {
    let counted = counted();
    let bench = |half| Bench::new(&counted, unit(), half, 1.);
    let down = bench((116., 232.));
    let across = bench((232., 116.));
    // A count taken from the long edge would give these two gaps different lanes.
    let lane = |laid: Bench| 2. * Stock::of(laid).wide / lanes(laid) as f64;
    assert!(
        (lane(down) - lane(across)).abs() < 1e-9,
        "the lane's own width: {} against {}",
        lane(down),
        lane(across)
    );
    assert!(hinges(bench((116., 800.)), 3) > hinges(bench((116., 240.)), 3));
    // A lane never holds fewer hinges than the agents standing on it need, and
    // the handoff's own floor and ceiling hold whatever the room does.
    assert_eq!(hinges(bench((116., 20.)), 1), 13);
    assert_eq!(hinges(bench((116., 20_000.)), 5), 41);
    // A panel that keeps none of its own detail holds the fewest lanes.
    assert_eq!(lanes(Bench::new(&counted, unit(), (116., 232.), 0.)), 3);
    assert_eq!(lanes(bench((116., 232.))), 5);
}

/// A blocked lock stays shut whatever the wave does, and the reveal stands the
/// whole rank upright: the two halves of the face's own throw.
#[test]
fn a_blocked_lock_stays_shut() {
    let counted = counted();
    let bench = Bench::new(&counted, unit(), (116., 232.), 1.);
    for phase in [0., 1.4, 3.9, 5.2] {
        let q = phase;
        assert_eq!(
            open(bench, q, 0.4, 1, Some(AgentStatus::Blocked), 0.),
            0.,
            "a blocked lock opened at {phase}"
        );
        assert!(
            open(bench, q, 0.4, 1, Some(AgentStatus::Idle), 1.) == 1.,
            "the reveal did not stand the rank up at {phase}"
        );
    }
}

/// A longer lane draws more than a shorter one: what the extra hinges buy on the
/// panel.
#[test]
fn a_longer_panel_draws_more_hinges() {
    let drawn = |h| frame(CASCADE, 300., h, 3., &[], &shift(13));
    assert!(paths(&drawn(900.)) > paths(&drawn(600.)));
}

/// Ornaments off keeps the whole frame: every draw the study makes is the
/// machine, so a config that turns the furniture off leaves the figure as drawn.
#[test]
fn ornaments_off_keeps_the_floor_and_the_figure() {
    let drawn = frame(CASCADE, 232., 780., 3., &[], &shift(13));
    let mut kept = drawn.clone();
    kept.retain_parts(AmbientOrnaments::None);
    assert_eq!(kept, drawn);
}

/// The dump adapter for the handoff's comparator:
/// `SPACEPORT_NEARFIELD_CASCADE_CASES` names Cascade's own fixture of one JSON
/// input per frame, and `SPACEPORT_NEARFIELD_CASCADE_DUMP` the file each input's
/// ordered draws are written to, for `compare.cjs` to hold against `core.js`.
#[test]
#[ignore = "reads the handoff's fixture and writes a dump it does not own"]
fn the_cascade_frames_export_for_the_handoffs_comparator() {
    dump(CASCADE, "CASCADE");
}

/// The paths `drawn` holds.
fn paths(drawn: &Frame) -> usize {
    drawn
        .draws
        .iter()
        .filter(|draw| matches!(draw, Draw::Path { .. }))
        .count()
}
