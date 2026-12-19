//! Ward's frames against the handoff's own: the dump adapter `core.js`'s
//! `compare.cjs` reads, and the peaks its `counts.json` records for Ward.
//!
//! The adapter is ignored because it reads a fixture and writes a file it does
//! not own. What Ward promises by itself — the counts and the shapes only its own
//! index draws — is the tests beside it.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::super::frame;
use super::super::tests::support::{dump, peaks_reach, peaks_within};
use super::super::tests::{shift, uniform};
use crate::ambient::draw::Frame;
use crate::ambient::draw::{Draw, Part};
use spaceport_client::protocol::AgentStatus;

/// Ward's place in the handoff's order.
const WARD: usize = 9;

/// Ward's row of the handoff's `counts.json`: the most commands it draws, the
/// quads, paths, strokes and fills among them, the points those paths are built
/// from, and the longest path.
const HANDOFF: [usize; 7] = [1462, 161, 1357, 1251, 106, 5278, 210];

/// Every peak the handoff counts for Ward, against the handoff's own row and then
/// against the family's draw ceiling.
#[test]
fn the_peaks_stay_within_the_handoffs_own_counts() {
    peaks_within(WARD, HANDOFF);
}

/// The peaks are the handoff's own order, not a quiet walk of the matrix: a frame
/// of Ward draws well over half of what the handoff counts for it.
#[test]
fn the_matrix_reaches_the_handoffs_own_order_of_magnitude() {
    peaks_reach(WARD, HANDOFF);
}

/// What Ward's station machinery draws: a blank, a bow, a cutter and a scale, and
/// no status glyph of its own — a blocked cutter parks clear of the blade rather
/// than drawing a warning.
#[test]
fn the_blank_carries_its_marks_and_its_scale() {
    let drawn = frame(WARD, 232., 780., 3., &[], &shift(13));
    let figure = drawn
        .draws
        .iter()
        .filter(|draw| draw.part() == Part::Figure)
        .count();
    assert!(figure > 100, "{figure} draws of figure");
    let mut strokes = 0;
    let mut fills = 0;
    for draw in &drawn.draws {
        if let Draw::Path { width, .. } = draw {
            if *width > 0. {
                strokes += 1;
            } else {
                fills += 1;
            }
        }
    }
    assert!(strokes > fills, "{strokes} strokes against {fills} fills");
}

/// A blocked station parks its cutter clear of the blade, so the room a blocked
/// fleet draws is not the room an idle one does: the census reaches the cut.
#[test]
fn a_blocked_station_parks_its_cutter() {
    let idle = frame(WARD, 232., 780., 3., &[], &uniform(40, AgentStatus::Idle));
    let blocked = frame(
        WARD,
        232.,
        780.,
        3.,
        &[],
        &uniform(40, AgentStatus::Blocked),
    );
    assert_ne!(idle, blocked, "a blocked station cut the same blank");
}

/// The reveal opens only for a fleet with something working or finished: a still
/// room has the machinery, and a working one draws more light through it.
#[test]
fn the_working_room_draws_more_light_than_the_still_one() {
    let still = frame(WARD, 232., 780., 6.5, &[], &uniform(20, AgentStatus::Idle));
    let working = frame(
        WARD,
        232.,
        780.,
        6.5,
        &[],
        &uniform(20, AgentStatus::Working),
    );
    let light = |drawn: &Frame| {
        drawn
            .draws
            .iter()
            .skip(1)
            .map(|draw| match draw {
                Draw::Quad { alpha, .. } | Draw::Path { alpha, .. } => *alpha,
            })
            .sum::<f32>()
    };
    assert_ne!(still, working);
    assert!(
        light(&working) > light(&still),
        "the reveal drew less than the still room"
    );
}

/// The dump adapter for the handoff's comparator: `SPACEPORT_NEARFIELD_WARD_CASES`
/// names Ward's own fixture of one JSON input per frame, and
/// `SPACEPORT_NEARFIELD_WARD_DUMP` the file each input's ordered draws are written
/// to, for `compare.cjs` to hold against `core.js` frame by frame.
#[test]
#[ignore = "reads the handoff's fixture and writes a dump it does not own"]
fn the_ward_frames_export_for_the_handoffs_comparator() {
    dump(WARD, "WARD");
}
