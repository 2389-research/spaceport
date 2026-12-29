//! Snowpack's slope: the slab lies whole until it lets go, the lowest snow runs
//! first and all of it is gone before new snow falls, and a frame keeps to its
//! budget.

use super::super::tests::depth::keeps_to_budget;
use super::*;

fn slice(t: f32) -> Slice {
    Slice::at(t, 0.5, 460.)
}

#[test]
fn a_frame_keeps_to_the_layers_budget() {
    keeps_to_budget(2, 3_000, 14_000);
}

#[test]
fn the_slab_holds_until_it_lets_go_and_then_runs_lowest_first() {
    for i in 0..BLOCKS.0 {
        assert_eq!(slice(RELEASE).slid(i, 0), 0.);
        let running = slice(RELEASE + 0.05);
        assert!(running.slid(i, BLOCKS.1 - 1) > running.slid(i, 0), "{i}");
        // Every block has left the mountain by the time the snow comes back.
        let turn = SPREAD * (2. * i as f32 / BLOCKS.0 as f32 - 1.);
        let (u, v) = Slice::below(SLAB.0 + slice(CLEAR).slid(i, 0), turn);
        assert!(u.max(v) > 1., "block {i} stopped at {u}, {v}");
    }
}

#[test]
fn the_slope_ends_the_loop_loaded_as_it_began() {
    assert_eq!(slice(0.).depth(), LOAD);
    assert_eq!(slice(0.999).depth(), LOAD);
    assert_eq!(slice(CLEAR).depth(), 0.);
    let (start, end) = (slice(0.).beat().0, slice(0.9999).beat().0);
    assert!(
        (start - end).abs() < 1e-3,
        "the plow jumped {start} to {end}"
    );
}

/// The summit clears its own cut edges, however shallow the bay is.
#[test]
fn the_summit_is_the_highest_ground() {
    for room in [240., 460., 700.] {
        let slice = Slice::at(0., 0.5, room);
        let top = slice.rise(SUMMIT.0, SUMMIT.1);
        for n in 0..=20 {
            let along = n as f32 / 10. - 1.;
            for place in [(along, 1.), (1., along), (along, -1.), (-1., along)] {
                assert!(slice.rise(place.0, place.1) < top, "{place:?} in {room}");
            }
        }
    }
}
