//! Ward's frames against the handoff's own: the dump adapter `core.js`'s
//! `compare.cjs` reads, and the peaks its `counts.json` records for Ward.
//!
//! The adapter is ignored because it reads a fixture and writes a file it does
//! not own. What Ward promises by itself — the counts and the shapes only its own
//! index draws — is the tests beside it.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::super::frame;
use super::super::tests::{Peaks, fleet, shift, uniform};
use super::*;
use crate::ambient::draw::Frame;
use crate::ambient::draw::{Draw, Part};
use spaceport_client::protocol::AgentStatus;

/// Ward's place in the handoff's order.
const WARD: usize = 9;

/// Ward's row of the handoff's `counts.json`: the most commands it draws, the
/// quads, paths, strokes and fills among them, the points those paths are built
/// from, and the longest path.
const HANDOFF: [usize; 7] = [1462, 161, 1357, 1251, 106, 5278, 210];

/// The strict ceilings the slice holds the family to, whatever the handoff's own
/// maxima: a study that crossed one of these would cost the sidebar more than a
/// frame of it is worth.
const CEILING: (usize, usize) = (3_000, 6_000);

/// Every peak the handoff counts for Ward, named in [`HANDOFF`]'s order, against
/// the handoff's own and then against the ceilings.
#[test]
fn the_peaks_stay_within_the_handoffs_own_counts() {
    let peaks = Peaks::of(WARD, 4);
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
/// of Ward draws well over half of what the handoff counts for it.
#[test]
fn the_matrix_reaches_the_handoffs_own_order_of_magnitude() {
    let peaks = Peaks::of(WARD, 8);
    assert!(
        peaks.commands * 2 > HANDOFF[0],
        "{} commands is a narrower walk than the handoff's {}",
        peaks.commands,
        HANDOFF[0]
    );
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
/// to, for `compare.cjs` to hold against `core.js` frame by frame. The input is
/// echoed exactly as the fixture carries it, so the comparator's own key matches.
#[test]
#[ignore = "reads the handoff's fixture and writes a dump it does not own"]
fn the_ward_frames_export_for_the_handoffs_comparator() {
    let (Some(cases), Some(dump)) = (
        std::env::var_os("SPACEPORT_NEARFIELD_WARD_CASES"),
        std::env::var_os("SPACEPORT_NEARFIELD_WARD_DUMP"),
    ) else {
        return;
    };
    let cases = std::fs::read_to_string(cases).unwrap();
    let fixtures: serde_json::Value = serde_json::from_str(&cases).unwrap();
    let mut written = String::new();
    for fixture in fixtures.as_array().unwrap() {
        let input = &fixture["input"];
        let w = input["w"].as_f64().unwrap() as f32;
        let h = input["h"].as_f64().unwrap() as f32;
        let seconds = input["seconds"].as_f64().unwrap() as f32;
        let bands = input["bands"]
            .as_array()
            .unwrap()
            .iter()
            .map(|band| {
                let band = band.as_array().unwrap();
                (
                    band[0].as_f64().unwrap() as f32,
                    band[1].as_f64().unwrap() as f32,
                )
            })
            .collect::<Vec<_>>();
        let statuses = input["fleet"]
            .as_array()
            .unwrap()
            .iter()
            .map(|agent| named(agent["status"].as_str().unwrap()))
            .collect::<Vec<_>>();
        let drawn = frame(WARD, w, h, seconds, &bands, &fleet(&statuses));
        written.push_str(
            &serde_json::json!({
                "input": input,
                "draws": drawn.draws.iter().map(exported).collect::<Vec<_>>(),
            })
            .to_string(),
        );
        written.push('\n');
    }
    std::fs::write(dump, written).unwrap();
}

/// One draw as the handoff's comparator reads it: the primitive, its ink, its
/// opacity and its own geometry, in the order the study drew it.
fn exported(draw: &Draw) -> serde_json::Value {
    match draw {
        Draw::Quad {
            x,
            y,
            w,
            h,
            ink,
            alpha,
            ..
        } => serde_json::json!({
            "type": "quad", "x": x, "y": y, "w": w, "h": h,
            "alpha": alpha, "ink": ink_name(*ink),
        }),
        Draw::Path {
            points,
            width,
            ink,
            alpha,
            ..
        } => serde_json::json!({
            "type": "path", "points": points, "width": width,
            "alpha": alpha, "ink": ink_name(*ink),
        }),
    }
}

/// The name `core.js` draws an ink under: the two structural inks are `Primary`
/// and `Muted`, and a status mark carries the daemon's own name for the state its
/// row draws the ink in.
fn ink_name(ink: Ink) -> &'static str {
    match ink {
        Ink::Primary => "Primary",
        Ink::Muted => "Muted",
        Ink::Blocked => "blocked",
        Ink::Working => "working",
        Ink::Idle => "idle",
        Ink::Done => "done",
        Ink::Unknown => "unknown",
    }
}

/// The status the handoff's own name for a state stands for.
fn named(status: &str) -> AgentStatus {
    match status {
        "blocked" => AgentStatus::Blocked,
        "working" => AgentStatus::Working,
        "idle" => AgentStatus::Idle,
        "done" => AgentStatus::Done,
        _ => AgentStatus::Unknown,
    }
}
