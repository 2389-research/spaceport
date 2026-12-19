//! Transfer's frames against the handoff's own: its row of `counts.json`, and the
//! promise its resize guidance makes — a longer gap adds paired reservoirs, and
//! the valve marks are divided between the pairs rather than repeated in each.
//!
//! The dump `core.js`'s `compare.cjs` reads is the family's one, in
//! `ambient::tests::parity`. What Transfer promises by itself — the counts and the
//! shapes only its own index draws — is the tests beside it.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::super::frame;
use super::super::tests::support::{HANDOFF_COUNTS, ink};
use super::super::tests::{Peaks, shift, uniform};
use crate::ambient::draw::{Draw, Frame, Ink};
use spaceport_client::protocol::AgentStatus;

/// Transfer's place in the handoff's order.
const TRANSFER: usize = 4;

/// Transfer's row of the handoff's `counts.json`: the most commands it draws,
/// the quads, paths, strokes and fills among them, the points those paths are
/// built from, and the longest path.
const HANDOFF: [usize; 7] = HANDOFF_COUNTS[TRANSFER];

/// The strict ceilings the slice holds the family to, whatever the handoff's own
/// maxima: a study that crossed one of these would cost the sidebar more than a
/// frame of it is worth.
const CEILING: (usize, usize) = (2_000, 20_000);

/// The shells one reservoir is drawn with, from its rim in, and the paths each
/// one costs: its outline, and the rim's own fill.
const SHELLS: usize = 7;
const SHELL_PATHS: usize = SHELLS + 1;

/// Every peak the handoff counts for Transfer, named in [`HANDOFF`]'s order,
/// against the handoff's own and then against the ceilings.
#[test]
fn the_peaks_stay_within_the_handoffs_own_counts() {
    let peaks = Peaks::of(TRANSFER, 4);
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
/// of Transfer draws well over half of what the handoff counts for it.
#[test]
fn the_matrix_reaches_the_handoffs_own_order_of_magnitude() {
    let peaks = Peaks::of(TRANSFER, 8);
    assert!(
        peaks.commands * 2 > HANDOFF[0],
        "{} commands is a narrower walk than the handoff's {}",
        peaks.commands,
        HANDOFF[0]
    );
}

/// The pairs of reservoirs a frame draws, one plot to a bay: each shell is one
/// path, and a pair costs two reservoirs' worth of them.
fn pairs(drawn: &Frame) -> usize {
    drawn
        .draws
        .iter()
        .filter(|draw| matches!(draw, Draw::Path { points, .. } if points.len() == 43))
        .count()
        / (2 * SHELL_PATHS)
}

/// A longer gap adds paired reservoirs at a whole pitch rather than stretching
/// the pair it has.
#[test]
fn a_longer_gap_adds_paired_reservoirs() {
    let sidebar = frame(TRANSFER, 232., 640., 3., &[], &shift(13));
    let longer = frame(TRANSFER, 232., 900., 3., &[], &shift(13));
    let shells = |drawn: &Frame| {
        drawn
            .draws
            .iter()
            .filter(|draw| matches!(draw, Draw::Path { points, .. } if points.len() == 43))
            .count()
    };
    assert!(pairs(&sidebar) > 0);
    assert_eq!(shells(&sidebar) % (2 * SHELL_PATHS), 0, "half a reservoir");
    assert_eq!(shells(&longer) % (2 * SHELL_PATHS), 0, "half a reservoir");
    assert!(
        pairs(&longer) > pairs(&sidebar),
        "the longer gap drew {} pairs against {}",
        pairs(&longer),
        pairs(&sidebar)
    );
}

/// The two reservoirs of a pair are the same body in the two structural inks,
/// so the pair reads as one tanker rather than two unrelated shapes.
#[test]
fn a_pair_draws_both_reservoirs() {
    let drawn = frame(TRANSFER, 232., 640., 3., &[], &shift(13));
    let mut primary = 0;
    let mut muted = 0;
    for draw in &drawn.draws {
        if matches!(draw, Draw::Path { points, .. } if points.len() == 43) {
            match ink(draw) {
                Ink::Primary => primary += 1,
                Ink::Muted => muted += 1,
                _ => {}
            }
        }
    }
    assert_eq!(primary, muted, "{primary} against {muted} shells");
}

/// A blocked agent closes one feeder gate in the bay it stands in, and a room
/// with nothing blocked holds every gate open: two per reservoir.
#[test]
fn a_blocked_agent_closes_a_feeder_gate() {
    let blocked = frame(
        TRANSFER,
        232.,
        900.,
        3.,
        &[],
        &uniform(40, AgentStatus::Blocked),
    );
    let working = frame(
        TRANSFER,
        232.,
        900.,
        3.,
        &[],
        &uniform(40, AgentStatus::Working),
    );
    // A gate is a stroke across the saddle; the row's own blocked marks are
    // the census's, drawn on the valve scale rather than at the gates.
    let gates = |drawn: &Frame| {
        drawn
            .draws
            .iter()
            .filter(|draw| {
                matches!(draw, Draw::Path { points, .. } if points.len() == 2)
                    && ink(draw) == Ink::Blocked
            })
            .count()
    };
    let pairs = pairs(&blocked);
    assert!(pairs > 0);
    assert_eq!(
        gates(&blocked),
        2 * pairs,
        "a pair of gates closes in every bay"
    );
    assert_eq!(gates(&working), 0, "a working room closed a gate");
}

/// The reveal overflows the receiving tank: a working room draws more light at
/// Transfer's own second than a still one's.
#[test]
fn the_working_room_overflows_the_tank() {
    let still = frame(
        TRANSFER,
        232.,
        780.,
        3.5,
        &[],
        &uniform(20, AgentStatus::Idle),
    );
    let working = frame(
        TRANSFER,
        232.,
        780.,
        3.5,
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
        "the plume drew less light than the still tank"
    );
}
