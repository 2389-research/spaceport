//! Stacks' archive: the log leaves its row and comes home to the same gap, opens
//! only on the lectern, no volume jumps, and a frame keeps to its budget.

use super::super::tests::depth::{in_a_berth, keeps_to_budget, never_jumps};
use super::*;
use crate::ambient::space::{dot, sub};

const HALF: (f32, f32) = (116., 236.);

#[test]
fn a_frame_keeps_to_the_layers_budget() {
    keeps_to_budget(11, 5_600, 20_000);
}

#[test]
fn the_log_opens_only_once_it_lies_on_the_lectern() {
    in_a_berth(HALF, 13, |berth| {
        let mut read = 0;
        for step in 0..600 {
            let archive = Archive::at(step as f32 / 600., 0.5, berth);
            if archive.open() > 0.01 {
                assert!(archive.down() > 0.98, "open in the air at {step}");
                read += 1;
            }
        }
        assert!(read > 240, "open for only {read} of 600");
    });
}

/// The log is one solid thing: it never jumps, and it ends the loop in the gap
/// it left.
#[test]
fn the_log_goes_out_and_comes_home_without_a_jump() {
    in_a_berth(HALF, 13, |berth| {
        never_jumps(7., |t| vec![Archive::at(t, 0.5, berth).held().at]);
        let archive = Archive::at(0., 0.5, berth);
        let away = sub(archive.held().at, archive.pose.place(archive.stops().0));
        assert!(dot(away, away).sqrt() < 0.5);
    });
}

#[test]
fn no_mark_jumps_and_a_blocked_volume_stands_proud() {
    in_a_berth(HALF, 40, |berth| {
        never_jumps(2.5, |t| {
            let archive = Archive::at(t, 1., berth);
            (0..40)
                .map(|j| archive.mark(j, berth.marks.get(j)))
                .collect()
        });
        let archive = Archive::at(0.3, 1., berth);
        let out = |status| archive.place(0, status).spine[2];
        assert!(out(AgentStatus::Blocked) > out(AgentStatus::Working));
        assert!(out(AgentStatus::Working) > out(AgentStatus::Idle));
    });
}
