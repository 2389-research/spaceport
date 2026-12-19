//! Resonance as the handoff measures it: the peaks of its own draw list, and
//! the surface rising under the pole pieces turning with the loop and with the fleet.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::super::frame;
use super::super::tests::{peaks, shift, shot};

/// The study's index in the handoff's order.
const STUDY: usize = 9;

/// The handoff's own counts for this study, from the `counts.json` it ships
/// beside the frames: the most commands it draws, the quads and paths among
/// them, and the points those paths are built from.
const HANDOFF: [usize; 4] = [747, 202, 575, 11965];

#[test]
fn the_peaks_stay_near_the_handoffs_own_counts() {
    peaks(STUDY, 8).held_to(HANDOFF);
}

#[test]
fn the_figure_turns_with_the_loop() {
    let opened = shot(STUDY, 240., 900., 0., &[]);
    assert_ne!(opened, shot(STUDY, 240., 900., 3., &[]));
    assert_ne!(opened, shot(STUDY, 240., 900., 6.9, &[]));
}

/// The study is drawn from the fleet: a room with a shift in it is not the room
/// a panel with nobody in it draws.
#[test]
fn the_room_draws_what_its_shift_is_doing() {
    let drawn = frame(STUDY, 240., 640., 2., &[], &shift(13));
    assert!(drawn.draws.len() > 1);
}
