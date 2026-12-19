//! Sounder's frames against the handoff's own: the dump adapter `core.js`'s
//! `compare.cjs` reads, its row of `counts.json`, and the promise its resize
//! guidance makes — extra length buys adjacent sweeps rather than a taller fan.
//!
//! The adapter is ignored because it reads a fixture and writes a file it does
//! not own. What Sounder promises by itself — the counts and the shapes only its
//! own index draws — is the tests beside it.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::super::frame;
use super::super::tests::support::{dump_frames, ink};
use super::super::tests::{Peaks, shift, uniform};
use crate::ambient::draw::{Draw, Frame, Ink};
use spaceport_client::protocol::AgentStatus;

/// Sounder's place in the handoff's order.
const SOUNDER: usize = 1;

/// Sounder's row of the handoff's `counts.json`: the most commands it draws, the
/// quads, paths, strokes and fills among them, the points those paths are built
/// from, and the longest path.
const HANDOFF: [usize; 7] = [1706, 177, 1601, 1081, 520, 15042, 96];

/// The strict ceilings the slice holds the family to, whatever the handoff's own
/// maxima: a study that crossed one of these would cost the sidebar more than a
/// frame of it is worth.
const CEILING: (usize, usize) = (2_000, 20_000);

/// The range arcs each sweep carries, and the steps each one is cut into.
const RANGES: usize = 7;
const RANGE_STEPS: usize = 48;

/// Every peak the handoff counts for Sounder, named in [`HANDOFF`]'s order,
/// against the handoff's own and then against the ceilings.
#[test]
fn the_peaks_stay_within_the_handoffs_own_counts() {
    let peaks = Peaks::of(SOUNDER, 4);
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
/// of Sounder draws well over half of what the handoff counts for it.
#[test]
fn the_matrix_reaches_the_handoffs_own_order_of_magnitude() {
    let peaks = Peaks::of(SOUNDER, 8);
    assert!(
        peaks.commands * 2 > HANDOFF[0],
        "{} commands is a narrower walk than the handoff's {}",
        peaks.commands,
        HANDOFF[0]
    );
}

/// The range arcs a frame draws: one fan of them per sweep.
fn arcs(drawn: &Frame) -> usize {
    drawn
        .draws
        .iter()
        .filter(|draw| {
            matches!(draw, Draw::Path { points, width, .. }
                if *width > 0. && points.len() == RANGE_STEPS + 1)
        })
        .count()
}

/// The sweep a taller panel buys draws another fan of range arcs, and the range
/// arcs come seven to a sweep: length adds adjacent soundings rather than a
/// taller single fan.
#[test]
fn a_longer_sounding_cable_buys_another_sweep() {
    let sidebar = arcs(&frame(SOUNDER, 232., 640., 3., &[], &shift(13)));
    let taller = arcs(&frame(SOUNDER, 232., 900., 3., &[], &shift(13)));
    assert_eq!(sidebar % RANGES, 0, "{sidebar} arcs are not whole fans");
    assert_eq!(taller % RANGES, 0, "{taller} arcs are not whole fans");
    assert_eq!(
        taller / RANGES,
        sidebar / RANGES + 1,
        "the taller gap bought {} sweeps, not one more than {}",
        taller / RANGES,
        sidebar / RANGES
    );
}

/// The sounding cable runs the whole machine, once, whatever the sweeps do.
#[test]
fn the_sounding_cable_runs_the_whole_machine() {
    let drawn = frame(SOUNDER, 232., 640., 3., &[], &shift(13));
    let cables = drawn
        .draws
        .iter()
        .filter(|draw| {
            matches!(draw, Draw::Path { points, .. } if points.len() == 2 && ink(draw) == Ink::Muted)
        })
        .count();
    // Two-point muted strokes are the cable and the bearing scale round each
    // fan; the cable is one of them, drawn before the first sweep.
    assert!(cables > 1, "{cables} muted lines");
    assert_eq!(ink(&drawn.draws[1]), Ink::Muted, "the cable is drawn first");
}

/// A blocked reading leaves its cut in the depth line: the blocked ink reaches
/// the fan, and a room with nothing blocked draws none of it.
#[test]
fn a_blocked_reading_cuts_the_depth_line() {
    let blocked = frame(
        SOUNDER,
        232.,
        780.,
        3.,
        &[],
        &uniform(20, AgentStatus::Blocked),
    );
    let idle = frame(
        SOUNDER,
        232.,
        780.,
        3.,
        &[],
        &uniform(20, AgentStatus::Idle),
    );
    let cuts = |drawn: &Frame| {
        drawn
            .draws
            .iter()
            .filter(|draw| ink(draw) == Ink::Blocked)
            .count()
    };
    assert_eq!(cuts(&idle), 0, "an idle room drew a cut");
    assert!(cuts(&blocked) > 0, "a blocked reading drew no cut");
    assert_ne!(blocked, idle, "the census did not reach the fan");
}

/// The reveal is the second pulse: a working room sends one out and draws more
/// light through it than a still one at the same instant.
#[test]
fn the_working_room_sends_a_second_pulse() {
    let still = frame(
        SOUNDER,
        232.,
        780.,
        7.,
        &[],
        &uniform(20, AgentStatus::Idle),
    );
    let working = frame(
        SOUNDER,
        232.,
        780.,
        7.,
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
        "the pulse drew less light than the still room"
    );
}

/// The dump adapter for the handoff's comparator: `SPACEPORT_NEARFIELD_SOUNDER_CASES`
/// names Sounder's own fixture of one JSON input per frame, and
/// `SPACEPORT_NEARFIELD_SOUNDER_DUMP` the file each input's ordered draws are
/// written to, for `compare.cjs` to hold against `core.js` frame by frame.
#[test]
#[ignore = "reads the handoff's fixture and writes a dump it does not own"]
fn the_sounder_frames_export_for_the_handoffs_comparator() {
    let (Some(cases), Some(path)) = (
        std::env::var_os("SPACEPORT_NEARFIELD_SOUNDER_CASES"),
        std::env::var_os("SPACEPORT_NEARFIELD_SOUNDER_DUMP"),
    ) else {
        return;
    };
    dump_frames(
        SOUNDER,
        &std::path::PathBuf::from(cases),
        &std::path::PathBuf::from(path),
    );
}
