//! Caldera's frames against the handoff's own: the dump adapter `core.js`'s
//! `compare.cjs` reads, and the peaks its `counts.json` records for Caldera.
//!
//! The adapter is ignored because it reads a fixture and writes a file it does
//! not own. What Caldera promises by itself — the counts and the shapes only its
//! own index draws — is the tests beside it.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::super::frame;
use super::super::tests::support::{dump_frames, ink};
use super::super::tests::{Peaks, shift, uniform};
use crate::ambient::draw::{Draw, Frame, Ink, Part};
use spaceport_client::protocol::AgentStatus;

/// Caldera's place in the handoff's order.
const CALDERA: usize = 7;

/// Caldera's row of the handoff's `counts.json`: the most commands it draws, the
/// quads, paths, strokes and fills among them, the points those paths are built
/// from, and the longest path.
const HANDOFF: [usize; 7] = [447, 161, 424, 394, 30, 8669, 117];

/// The strict ceilings the slice holds the family to, whatever the handoff's own
/// maxima: a study that crossed one of these would cost the sidebar more than a
/// frame of it is worth.
const CEILING: (usize, usize) = (2_000, 20_000);

/// Every peak the handoff counts for Caldera, named in [`HANDOFF`]'s order,
/// against the handoff's own and then against the ceilings.
#[test]
fn the_peaks_stay_within_the_handoffs_own_counts() {
    let peaks = Peaks::of(CALDERA, 4);
    for (found, handoff, what) in [
        (peaks.commands, HANDOFF[0], "commands"),
        (peaks.quads, HANDOFF[1], "quads"),
        (peaks.paths, HANDOFF[2], "paths"),
        (peaks.strokes, HANDOFF[3], "strokes"),
        (peaks.fills, HANDOFF[4], "fills"),
        (peaks.vertices, HANDOFF[5], "vertices"),
        (peaks.longest, HANDOFF[6], "longest path"),
    ] {
        assert!(
            found <= handoff,
            "{found} {what} against the handoff's {handoff}"
        );
    }
    assert!(
        peaks.commands < CEILING.0,
        "{} commands against the {CEILING:?} ceiling",
        peaks.commands
    );
    assert!(
        peaks.vertices < CEILING.1,
        "{} vertices against the {CEILING:?} ceiling",
        peaks.vertices
    );
}

/// The peaks are the handoff's own order, not a quiet walk of the matrix: a frame
/// of Caldera draws well over half of what the handoff counts for it.
#[test]
fn the_matrix_reaches_the_handoffs_own_order_of_magnitude() {
    let peaks = Peaks::of(CALDERA, 8);
    assert!(
        peaks.commands * 2 > HANDOFF[0],
        "{} commands is a narrower walk than the handoff's {}",
        peaks.commands,
        HANDOFF[0]
    );
}

/// What Caldera's bed draws: sections of one profile ruled together, a vent that
/// opens through the reveal, and the roster's scale along its receiving edge.
/// The wide panel draws fewer commands than the sidebar, as the handoff's own
/// counts do, because the bed's seamarch shortens rather than stretching.
#[test]
fn the_bed_is_the_sections_ruled_together() {
    let sidebar = frame(CALDERA, 232., 780., 3., &[], &shift(13));
    let wide = frame(CALDERA, 400., 780., 3., &[], &shift(13));
    let figure = |drawn: &Frame| {
        drawn
            .draws
            .iter()
            .filter(|draw| draw.part() == Part::Figure)
            .count()
    };
    assert!(
        figure(&sidebar) > 200,
        "{} draws of figure",
        figure(&sidebar)
    );
    assert!(figure(&wide) < figure(&sidebar), "the wide panel drew more");
    let mut strokes = 0;
    let mut fills = 0;
    for draw in &sidebar.draws {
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

/// How hard the fleet is working sharpens the relief, so a working room draws a
/// higher field than an idle one at the same instant.
#[test]
fn a_working_room_draws_a_sharper_field_than_an_idle_one() {
    let idle = frame(
        CALDERA,
        232.,
        780.,
        3.,
        &[],
        &uniform(20, AgentStatus::Idle),
    );
    let working = frame(
        CALDERA,
        232.,
        780.,
        3.,
        &[],
        &uniform(20, AgentStatus::Working),
    );
    assert_ne!(idle, working, "the field drew the same bed");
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
    assert!(
        light(&working) > light(&idle),
        "a working bed drew less light than a still one"
    );
}

/// The reveal opens a crater and throws fragments: the frame at Caldera's own
/// second draws more commands than the same bed with the reveal shut.
#[test]
fn the_reveal_opens_the_vent() {
    let shut = frame(
        CALDERA,
        232.,
        780.,
        0.,
        &[],
        &uniform(20, AgentStatus::Idle),
    );
    let open = frame(
        CALDERA,
        232.,
        780.,
        7.5,
        &[],
        &uniform(20, AgentStatus::Working),
    );
    assert!(
        open.draws.len() > shut.draws.len(),
        "the crater drew {} commands against the still bed's {}",
        open.draws.len(),
        shut.draws.len()
    );
}

/// Height adds slices behind the ridge and width adds profile samples: the bed
/// grows a section per four units of room, and a panel the room rather than the
/// width scales draws one sample per nine of the gap's width across.
#[test]
fn height_adds_slices_and_width_adds_samples() {
    let longest = |drawn: &Frame| {
        drawn
            .draws
            .iter()
            .filter_map(|draw| match draw {
                Draw::Path { points, .. } => Some(points.len()),
                Draw::Quad { .. } => None,
            })
            .max()
            .unwrap_or(0)
    };
    let short = frame(CALDERA, 232., 640., 3., &[], &shift(13));
    let tall = frame(CALDERA, 232., 900., 3., &[], &shift(13));
    let narrow = frame(CALDERA, 232., 385., 3., &[], &shift(13));
    let wide = frame(CALDERA, 900., 385., 3., &[], &shift(13));
    assert!(
        tall.draws.len() > short.draws.len(),
        "a taller bed drew {} commands against {}",
        tall.draws.len(),
        short.draws.len()
    );
    assert!(
        longest(&wide) > longest(&narrow),
        "a wider bed drew {} points a section against {}",
        longest(&wide),
        longest(&narrow)
    );
}

/// The scale along the receiving edge is the roster's own: a blocked fleet's
/// marks carry the blocked ink, and a working one's do not.
#[test]
fn the_receiving_edge_carries_the_rosters_marks() {
    let blocked = frame(
        CALDERA,
        232.,
        780.,
        3.,
        &[],
        &uniform(20, AgentStatus::Blocked),
    );
    let working = frame(
        CALDERA,
        232.,
        780.,
        3.,
        &[],
        &uniform(20, AgentStatus::Working),
    );
    let marks = |drawn: &Frame, wanted: Ink| {
        drawn
            .draws
            .iter()
            .filter(|draw| ink(draw) == wanted)
            .count()
    };
    assert!(marks(&blocked, Ink::Blocked) > 0, "no blocked mark");
    assert_eq!(marks(&working, Ink::Blocked), 0, "a blocked mark appeared");
}

/// The dump adapter for the handoff's comparator: `SPACEPORT_NEARFIELD_CALDERA_CASES`
/// names Caldera's own fixture of one JSON input per frame, and
/// `SPACEPORT_NEARFIELD_CALDERA_DUMP` the file each input's ordered draws are
/// written to, for `compare.cjs` to hold against `core.js` frame by frame.
#[test]
#[ignore = "reads the handoff's fixture and writes a dump it does not own"]
fn the_caldera_frames_export_for_the_handoffs_comparator() {
    let (Some(cases), Some(path)) = (
        std::env::var_os("SPACEPORT_NEARFIELD_CALDERA_CASES"),
        std::env::var_os("SPACEPORT_NEARFIELD_CALDERA_DUMP"),
    ) else {
        return;
    };
    dump_frames(
        CALDERA,
        &std::path::PathBuf::from(cases),
        &std::path::PathBuf::from(path),
    );
}
