//! Cantor's frames against the handoff's own: the dump adapter `core.js`'s
//! `compare.cjs` reads, its row of `counts.json`, and the promise its resize
//! guidance makes — a longer gap replicates the emitters along that axis and
//! phases each one separately.
//!
//! The adapter is ignored because it reads a fixture and writes a file it does
//! not own. What Cantor promises by itself — the counts and the shapes only its
//! own index draws — is the tests beside it.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::super::frame;
use super::super::tests::support::{dump_frames, ink};
use super::super::tests::{Peaks, shift, uniform};
use crate::ambient::draw::{Draw, Frame, Ink};
use spaceport_client::protocol::AgentStatus;

/// Cantor's place in the handoff's order.
const CANTOR: usize = 2;

/// Cantor's row of the handoff's `counts.json`: the most commands it draws, the
/// quads, paths, strokes and fills among them, the points those paths are built
/// from, and the longest path.
const HANDOFF: [usize; 7] = [1673, 169, 1584, 1144, 440, 19693, 119];

/// The strict ceilings the slice holds the family to, whatever the handoff's own
/// maxima: a study that crossed one of these would cost the sidebar more than a
/// frame of it is worth.
const CEILING: (usize, usize) = (2_000, 20_000);

/// The samples one trace of the sheet is drawn from.
const TRACE_STEPS: usize = 118;

/// Every peak the handoff counts for Cantor, named in [`HANDOFF`]'s order,
/// against the handoff's own and then against the ceilings.
#[test]
fn the_peaks_stay_within_the_handoffs_own_counts() {
    let peaks = Peaks::of(CANTOR, 4);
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
/// of Cantor draws well over half of what the handoff counts for it.
#[test]
fn the_matrix_reaches_the_handoffs_own_order_of_magnitude() {
    let peaks = Peaks::of(CANTOR, 8);
    assert!(
        peaks.commands * 2 > HANDOFF[0],
        "{} commands is a narrower walk than the handoff's {}",
        peaks.commands,
        HANDOFF[0]
    );
}

/// The emitters a frame lays out: one bay each, at the middle of the axis line
/// that bay draws right across itself, in the order the bays are laid down the
/// gap. No other stroke in the figure runs level across a whole bay.
fn origins(drawn: &Frame) -> Vec<(f32, f32)> {
    drawn
        .draws
        .iter()
        .filter_map(|draw| match draw {
            Draw::Path { points, .. }
                if points.len() == 2
                    && points[0].1 == points[1].1
                    && (points[0].0 - points[1].0).abs() > 100. =>
            {
                Some(((points[0].0 + points[1].0) / 2., points[0].1))
            }
            _ => None,
        })
        .collect()
}

/// The traces the sheet is drawn from, one path each.
fn traces(drawn: &Frame) -> usize {
    drawn
        .draws
        .iter()
        .filter(|draw| {
            matches!(draw, Draw::Path { points, width, .. }
                if *width > 0. && points.len() == TRACE_STEPS + 1)
        })
        .count()
}

/// The trace of the sheet nearest `origin`: the emitter's own copy of the same
/// ordered samples.
fn nearest_trace(drawn: &Frame, origin: (f32, f32)) -> Vec<(f32, f32)> {
    drawn
        .draws
        .iter()
        .filter_map(|draw| match draw {
            Draw::Path { points, width, .. } if *width > 0. && points.len() == TRACE_STEPS + 1 => {
                Some(points)
            }
            _ => None,
        })
        .min_by(|a, b| {
            let from =
                |p: &Vec<(f32, f32)>| (p[0].0 - origin.0).powi(2) + (p[0].1 - origin.1).powi(2);
            from(a).total_cmp(&from(b))
        })
        .cloned()
        .unwrap_or_default()
}

/// A wide gap replicates the emitters across it and a tall one down it, at one
/// whole pitch each; a taller gap buys another emitter rather than a taller
/// sheet.
#[test]
fn the_sheet_replicates_across_the_long_axis() {
    let across = frame(CANTOR, 900., 385., 3., &[], &shift(13));
    let down = frame(CANTOR, 232., 640., 3., &[], &shift(13));
    let taller = frame(CANTOR, 232., 900., 3., &[], &shift(13));
    let row = origins(&across);
    let column = origins(&down);
    assert!(row.len() > 1 && column.len() > 1, "{row:?} {column:?}");
    // A row: every emitter at the same height, one pitch apart across the panel.
    assert!(
        row.iter().all(|at| at.1 == row[0].1),
        "the wide gap stacked its emitters: {row:?}"
    );
    assert!(
        row.windows(2).all(|pair| pair[0].0 < pair[1].0),
        "the wide gap does not run across: {row:?}"
    );
    // A column: the same, turned down the panel.
    assert!(
        column.iter().all(|at| at.0 == column[0].0),
        "the tall gap spread its emitters: {column:?}"
    );
    assert!(column.windows(2).all(|pair| pair[0].1 < pair[1].1));
    // The pitch is the bays' own, the same between every pair of neighbours.
    for laid in [&row, &column] {
        let first = (laid[1].0 - laid[0].0, laid[1].1 - laid[0].1);
        for pair in laid.windows(2) {
            let step = (pair[1].0 - pair[0].0, pair[1].1 - pair[0].1);
            assert!(
                (step.0 - first.0).abs() < 1e-3 && (step.1 - first.1).abs() < 1e-3,
                "the emitters are not one pitch apart: {laid:?}"
            );
        }
    }
    // Extra length buys another emitter, and its own share of the traces.
    assert_eq!(origins(&taller).len(), column.len() + 1, "a taller gap");
    assert!(
        traces(&taller) > traces(&down),
        "the taller gap drew {} traces against {}",
        traces(&taller),
        traces(&down)
    );
}

/// Each emitter is phased from the last: two emitters' traces, brought to one
/// origin, are different curves rather than one curve drawn twice.
#[test]
fn each_emitter_is_phased_from_the_last() {
    let drawn = frame(CANTOR, 900., 312., 3., &[], &shift(13));
    let laid = origins(&drawn);
    let traces = laid
        .iter()
        .map(|&at| nearest_trace(&drawn, at))
        .collect::<Vec<_>>();
    assert!(
        traces.iter().all(|trace| trace.len() == TRACE_STEPS + 1),
        "a trace of the sheet is missing"
    );
    let shaped = traces
        .iter()
        .zip(&laid)
        .map(|(trace, &from)| {
            trace
                .iter()
                .map(|&(x, y)| (x - from.0, y - from.1))
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    for pair in shaped.windows(2) {
        assert!(
            pair[0]
                .iter()
                .zip(&pair[1])
                .any(|(a, b)| (a.0 - b.0).abs() > 1e-3 || (a.1 - b.1).abs() > 1e-3),
            "an emitter repeated its neighbour's phase"
        );
    }
}

/// What the sheet draws: a ruled surface of traces and their chords, far more of
/// them stroked than filled, since a sheet of light is lines.
#[test]
fn the_sheet_is_ruled_rather_than_filled() {
    let drawn = frame(CANTOR, 232., 780., 3., &[], &shift(13));
    let (mut strokes, mut fills) = (0, 0);
    for draw in &drawn.draws {
        if let Draw::Path { width, .. } = draw {
            if *width > 0. {
                strokes += 1;
            } else {
                fills += 1;
            }
        }
    }
    assert!(
        strokes > fills * 4,
        "{strokes} strokes against {fills} fills"
    );
}

/// A blocked bed leaves the row's own marks on the rail, and a room with nothing
/// blocked draws none of them.
#[test]
fn a_blocked_bed_leaves_its_marks_on_the_rail() {
    let blocked = frame(
        CANTOR,
        232.,
        780.,
        3.,
        &[],
        &uniform(20, AgentStatus::Blocked),
    );
    let idle = frame(CANTOR, 232., 780., 3., &[], &uniform(20, AgentStatus::Idle));
    let marks = |drawn: &Frame| {
        drawn
            .draws
            .iter()
            .filter(|draw| ink(draw) == Ink::Blocked)
            .count()
    };
    assert_eq!(marks(&idle), 0, "an idle bed drew a blocked mark");
    assert!(marks(&blocked) > 0, "a blocked bed drew no mark");
    assert_ne!(blocked, idle, "the census did not reach the sheet");
}

/// The reveal draws the loops apart: a working room opens the sheet further than
/// a still one at Cantor's own second of the loop.
#[test]
fn the_working_room_opens_the_sheet() {
    let still = frame(
        CANTOR,
        232.,
        780.,
        5.5,
        &[],
        &uniform(20, AgentStatus::Idle),
    );
    let working = frame(
        CANTOR,
        232.,
        780.,
        5.5,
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
        "the perfect fifth drew less light than the still room"
    );
}

/// The dump adapter for the handoff's comparator: `SPACEPORT_NEARFIELD_CANTOR_CASES`
/// names Cantor's own fixture of one JSON input per frame, and
/// `SPACEPORT_NEARFIELD_CANTOR_DUMP` the file each input's ordered draws are
/// written to, for `compare.cjs` to hold against `core.js` frame by frame.
#[test]
#[ignore = "reads the handoff's fixture and writes a dump it does not own"]
fn the_cantor_frames_export_for_the_handoffs_comparator() {
    let (Some(cases), Some(path)) = (
        std::env::var_os("SPACEPORT_NEARFIELD_CANTOR_CASES"),
        std::env::var_os("SPACEPORT_NEARFIELD_CANTOR_DUMP"),
    ) else {
        return;
    };
    dump_frames(
        CANTOR,
        &std::path::PathBuf::from(cases),
        &std::path::PathBuf::from(path),
    );
}
