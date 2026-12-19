//! Flashover's frames against the handoff's own: the dump adapter `core.js`'s
//! `compare.cjs` reads, its row of `counts.json`, and the promise its resize
//! guidance makes — longer electrodes add teeth and fork sites, and a blockage
//! pulls the jaws together.
//!
//! The adapter is ignored because it reads a fixture and writes a file it does
//! not own. What Flashover promises by itself — the counts and the shapes only
//! its own index draws — is the tests beside it.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::super::frame;
use super::super::tests::support::dump_frames;
use super::super::tests::{Peaks, shift, uniform};
use crate::ambient::draw::{Draw, Frame};
use spaceport_client::protocol::AgentStatus;

/// Flashover's place in the handoff's order.
const FLASHOVER: usize = 3;

/// Flashover's row of the handoff's `counts.json`: the most commands it draws,
/// the quads, paths, strokes and fills among them, the points those paths are
/// built from, and the longest path.
const HANDOFF: [usize; 7] = [1723, 473, 1410, 824, 586, 18032, 58];

/// The strict ceilings the slice holds the family to, whatever the handoff's own
/// maxima: a study that crossed one of these would cost the sidebar more than a
/// frame of it is worth.
const CEILING: (usize, usize) = (2_000, 20_000);

/// Every peak the handoff counts for Flashover, named in [`HANDOFF`]'s order,
/// against the handoff's own and then against the ceilings.
#[test]
fn the_peaks_stay_within_the_handoffs_own_counts() {
    let peaks = Peaks::of(FLASHOVER, 4);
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
/// of Flashover draws well over half of what the handoff counts for it.
#[test]
fn the_matrix_reaches_the_handoffs_own_order_of_magnitude() {
    let peaks = Peaks::of(FLASHOVER, 8);
    assert!(
        peaks.commands * 2 > HANDOFF[0],
        "{} commands is a narrower walk than the handoff's {}",
        peaks.commands,
        HANDOFF[0]
    );
}

/// The teeth either rail is cut into: the handoff plates each one with a
/// four-point face and a closed five-point outline.
fn teeth(drawn: &Frame) -> usize {
    drawn
        .draws
        .iter()
        .filter(|draw| {
            matches!(draw, Draw::Path { points, width, .. } if *width > 0. && points.len() == 5)
        })
        .count()
}

/// How far the jaws stand off the machine's axis, in panel pixels: the furthest
/// point of any four-point face, which the rail bars and their teeth both are.
/// The machine turns with the gap, so the axis is the short one.
fn jaws(drawn: &Frame) -> f32 {
    let down = drawn.stage.room >= 2. * drawn.stage.x;
    drawn
        .draws
        .iter()
        .filter_map(|draw| match draw {
            Draw::Path { points, width, .. } if points.len() == 4 && *width == 0. => points
                .iter()
                .map(|&(x, y)| {
                    if down {
                        (x - drawn.stage.x).abs()
                    } else {
                        (y - drawn.stage.y).abs()
                    }
                })
                .reduce(f32::max),
            _ => None,
        })
        .fold(0., f32::max)
}

/// A longer electrode adds teeth: the rails are cut at one whole pitch, and the
/// two rails carry the same count.
#[test]
fn longer_electrodes_add_teeth() {
    let sidebar = frame(FLASHOVER, 232., 640., 3., &[], &shift(13));
    let longer = frame(FLASHOVER, 232., 900., 3., &[], &shift(13));
    let short = teeth(&sidebar);
    let long = teeth(&longer);
    assert_eq!(short % 2, 0, "{short} teeth over two rails");
    assert_eq!(long % 2, 0, "{long} teeth over two rails");
    assert!(
        long > short,
        "a longer electrode cut {long} teeth against {short}"
    );
}

/// The block: both rails turn to follow the long edge and the filaments bridge
/// the gap between them.
#[test]
fn the_rails_follow_the_long_edge() {
    let drawn = frame(FLASHOVER, 900., 385., 3., &[], &shift(13));
    let teeth = teeth(&drawn);
    assert_eq!(teeth % 2, 0);
    // A wide panel turns the machine across, so the teeth are spaced down it.
    let rail = drawn.draws.iter().find_map(|draw| match draw {
        Draw::Path { points, width, .. } if points.len() == 5 && *width > 0. => Some(points),
        _ => None,
    });
    let tooth = rail.expect("a tooth");
    let (dx, dy) = (
        (tooth[0].0 - tooth[2].0).abs(),
        (tooth[0].1 - tooth[2].1).abs(),
    );
    assert!(dx < dy, "a tooth is laid across the machine: {dx} by {dy}");
}

/// A blockage pulls the jaws together: a blocked fleet closes the rails in on
/// the axis, so the faces stand nearer it than a working room's do.
#[test]
fn a_blockage_pulls_the_jaws_together() {
    let blocked = frame(
        FLASHOVER,
        232.,
        780.,
        3.,
        &[],
        &uniform(20, AgentStatus::Blocked),
    );
    let working = frame(
        FLASHOVER,
        232.,
        780.,
        3.,
        &[],
        &uniform(20, AgentStatus::Working),
    );
    assert_ne!(blocked, working, "the census did not reach the rails");
    assert!(
        jaws(&blocked) < jaws(&working),
        "the jaws stayed open: {} against {}",
        jaws(&blocked),
        jaws(&working)
    );
}

/// The reveal strikes the arc: a working room's frame draws more light at
/// Flashover's own second than a still one's.
#[test]
fn the_working_room_strikes_the_arc() {
    let still = frame(
        FLASHOVER,
        232.,
        780.,
        8.,
        &[],
        &uniform(20, AgentStatus::Idle),
    );
    let working = frame(
        FLASHOVER,
        232.,
        780.,
        8.,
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
        "the arc drew less light than the still rails"
    );
}

/// The dump adapter for the handoff's comparator: `SPACEPORT_NEARFIELD_FLASHOVER_CASES`
/// names Flashover's own fixture of one JSON input per frame, and
/// `SPACEPORT_NEARFIELD_FLASHOVER_DUMP` the file each input's ordered draws are
/// written to, for `compare.cjs` to hold against `core.js` frame by frame.
#[test]
#[ignore = "reads the handoff's fixture and writes a dump it does not own"]
fn the_flashover_frames_export_for_the_handoffs_comparator() {
    let (Some(cases), Some(path)) = (
        std::env::var_os("SPACEPORT_NEARFIELD_FLASHOVER_CASES"),
        std::env::var_os("SPACEPORT_NEARFIELD_FLASHOVER_DUMP"),
    ) else {
        return;
    };
    dump_frames(
        FLASHOVER,
        &std::path::PathBuf::from(cases),
        &std::path::PathBuf::from(path),
    );
}
