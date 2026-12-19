//! Keel's frames against the handoff's own: the dump adapter `core.js`'s
//! `compare.cjs` reads, the peaks its `counts.json` records for Keel, and the
//! resize contract its `palette.json` names — height opens a longer approach, and
//! width a wider rim.
//!
//! The adapter is ignored because it reads a fixture and writes a file it does not
//! own. What Keel promises by itself — the counts, the field's own layout and the
//! posts a blocked job lowers — is the tests beside it.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::super::frame;
use super::super::tests::support::{counted, dump, peaks_reach, peaks_within, unit};
use super::super::tests::{shift, uniform};
use super::*;
use crate::ambient::draw::{Draw, Frame, Part};
use spaceport_client::protocol::AgentStatus;
use spaceport_settings::AmbientOrnaments;

/// Keel's place in the handoff's order.
const KEEL: usize = 0;

/// Keel's row of the handoff's `counts.json`: the most commands it draws, the
/// quads, paths, strokes and fills among them, the points those paths are built
/// from, and the longest path.
const HANDOFF: [usize; 7] = [667, 327, 474, 433, 41, 5747, 121];

/// Every peak the handoff counts for Keel, against the handoff's own row and then
/// against the family's draw ceiling.
#[test]
fn the_peaks_stay_within_the_handoffs_own_counts() {
    peaks_within(KEEL, HANDOFF);
}

/// The peaks are the handoff's own order, not a quiet walk of the matrix.
#[test]
fn the_matrix_reaches_the_handoffs_own_order_of_magnitude() {
    peaks_reach(KEEL, HANDOFF);
}

/// Keel's own resize contract: the field is cut into one contour per profile down
/// the gap, so a taller gap opens a longer approach, and each profile is sampled
/// across it, so a wider one extends the rim.
#[test]
fn a_taller_gap_opens_a_longer_approach_and_a_wider_one_a_wider_rim() {
    let counted = counted();
    let bench = |half| Bench::new(&counted, unit(), half, 1.);
    assert!(
        profiles(bench((116., 800.))) > profiles(bench((116., 240.))),
        "a taller gap measured no more of the field"
    );
    assert!(
        samples(bench((200., 300.))) > samples(bench((116., 300.))),
        "a wider gap sampled no more of the rim"
    );
    // Both counts are held between the handoff's own floor and ceiling whatever
    // the gap holds.
    assert_eq!(profiles(bench((116., 20.))), 20);
    assert_eq!(profiles(bench((116., 20_000.))), 86);
    assert_eq!(samples(bench((10., 300.))), 42);
    assert_eq!(samples(bench((10_000., 300.))), 120);
}

/// A blocked job lowers a pair of fence posts either side of the gorge: the ink
/// says a row is blocked, and a working room draws none of it.
#[test]
fn a_blocked_job_lowers_a_pair_of_fence_posts() {
    let drawn = |status| frame(KEEL, 232., 780., 3., &[], &uniform(13, status));
    assert!(ink(&drawn(AgentStatus::Blocked), Ink::Blocked) > 0);
    assert_eq!(ink(&drawn(AgentStatus::Working), Ink::Blocked), 0);
}

/// A taller gap draws more of the field than a shorter one, which is what the
/// counted contours above buy on the panel.
#[test]
fn a_taller_panel_draws_more_of_the_field() {
    let drawn = |h| frame(KEEL, 232., h, 3., &[], &shift(13));
    assert!(paths(&drawn(1600.)) > paths(&drawn(900.)));
}

/// Ornaments off leaves Keel's field on the floor: the motes behind it are the
/// bench's haze, and everything the study draws as the machine is the figure.
#[test]
fn ornaments_off_keeps_the_field_and_the_floor() {
    let drawn = frame(KEEL, 232., 780., 3., &[], &shift(13));
    let mut kept = drawn.clone();
    kept.retain_parts(AmbientOrnaments::None);
    assert_eq!(kept.draws[0].part(), Part::Floor);
    assert!(kept.draws.len() > 1, "the field went with the haze");
    assert!(
        kept.draws
            .iter()
            .all(|draw| matches!(draw.part(), Part::Floor | Part::Figure)),
        "{:?} survived ornaments off",
        kept.draws.iter().map(Draw::part).collect::<Vec<_>>()
    );
    assert!(
        kept.draws.len() < drawn.draws.len(),
        "the haze stayed in the field's frame"
    );
}

/// The dump adapter for the handoff's comparator: `SPACEPORT_NEARFIELD_KEEL_CASES`
/// names Keel's own fixture of one JSON input per frame, and
/// `SPACEPORT_NEARFIELD_KEEL_DUMP` the file each input's ordered draws are written
/// to, for `compare.cjs` to hold against `core.js` frame by frame.
#[test]
#[ignore = "reads the handoff's fixture and writes a dump it does not own"]
fn the_keel_frames_export_for_the_handoffs_comparator() {
    dump(KEEL, "KEEL");
}

/// The draws of `drawn` that carry `ink`.
fn ink(drawn: &Frame, want: Ink) -> usize {
    drawn
        .draws
        .iter()
        .filter(|draw| match draw {
            Draw::Quad { ink, .. } | Draw::Path { ink, .. } => *ink == want,
        })
        .count()
}

/// The paths `drawn` holds.
fn paths(drawn: &Frame) -> usize {
    drawn
        .draws
        .iter()
        .filter(|draw| matches!(draw, Draw::Path { .. }))
        .count()
}
