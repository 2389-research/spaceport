//! The three watch designs the Night Shift's rework brought over — Dunnage,
//! Muster and Brood — on the panels the sidebar's rows leave them: each lays a
//! figure out rather than the floor alone, and the smallest gaps a sidebar can
//! ask for keep the frame's contract rather than panicking on a deck, a pier or
//! a cup of no size.

use super::*;
use crate::ambient::stage::QUIET_ROOM;

/// The smallest panels a sidebar could ask a study for: one pixel square, a few
/// pixels across a tall gap, a wide panel a pixel tall, and a panel whose whole
/// room is the quiet one.
const TINY: [(f32, f32); 6] = [
    (1., 1.),
    (2., 2.),
    (3., 640.),
    (232., 1.),
    (232., 56.),
    (3., 56.),
];

#[test]
fn the_three_watch_designs_lay_out_a_figure() {
    let fleet = mixed(13);
    for (_, i) in WATCH {
        for (w, h) in [(232., 780.), (320., 420.), (400., 1200.)] {
            let drawn = frame(i, w, h, 3., &[], &fleet);
            assert!(drawn.stage.animate, "{i} {w}x{h}");
            assert!(drawn.draws.len() > 1, "{i} {w}x{h} drew the floor alone");
            assert_eq!(drawn.draws[0].part(), Part::Floor, "{i} {w}x{h}");
            assert!(
                drawn
                    .draws
                    .iter()
                    .skip(1)
                    .all(|draw| draw.part() != Part::Floor),
                "{i} {w}x{h} washed the floor twice"
            );
        }
    }
}

/// A panel a few pixels wide or tall lays its figure out without panicking and
/// without a draw that cannot be painted: a deck, a pier or a cup of no size is
/// never pushed, and a panel with no room keeps the floor alone.
#[test]
fn the_smallest_panels_a_sidebar_could_ask_for_keep_the_contract() {
    let fleet = mixed(40);
    for (_, i) in WATCH {
        for (w, h) in TINY {
            check(i, w, h, &[], 3., &fleet);
        }
    }
}

/// The narrowest gap a figure is drawn in: one pixel past the quiet room, the
/// decks, piers and cups are a few pixels deep, and the three designs still lay
/// out a frame the painter can draw.
#[test]
fn a_gap_just_past_the_quiet_room_still_keeps_the_contract() {
    let fleet = mixed(40);
    for (_, i) in WATCH {
        for room in [QUIET_ROOM, 60., 72.] {
            let bands = [(0., 640. - room - 12.)];
            let drawn = frame(i, 232., 640., 4., &bands, &fleet);
            assert_eq!(drawn.stage.room, room, "{i} at {room}");
            if room <= QUIET_ROOM {
                assert_eq!(drawn.draws.len(), 1, "{i} at {room}");
                continue;
            }
            check(i, 232., 640., &bands, 4., &fleet);
        }
    }
}
