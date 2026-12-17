use super::*;
use core::prelude::v1::test;

/// The panel the retention cases are read in: the sidebar at its own width.
const PANEL: (f32, f32) = (232., 640.);

#[test]
fn a_retained_gap_holds_while_the_rows_still_leave_it_clear() {
    // The figure sits under the rows at 472..640.
    let stage = stage_retaining(
        0,
        PANEL.0,
        PANEL.1,
        &[(0., 300.), (320., 460.)],
        false,
        None,
    );
    assert_eq!((stage.top, stage.bottom), (472., 640.));
    // A row moved up and left a taller run at 212..640, but the row above the
    // figure still ends before it, so the figure stays where it is.
    let held = stage_retaining(
        0,
        PANEL.0,
        PANEL.1,
        &[(0., 200.)],
        false,
        Some((472., 640.)),
    );
    assert_eq!((held.top, held.bottom), (472., 640.));
    assert!(held.animate);
}

#[test]
fn a_retained_gap_yields_when_a_row_reaches_into_it() {
    // The agents list grew over the gap the figure held, to 512..640.
    let stage = stage_retaining(
        0,
        PANEL.0,
        PANEL.1,
        &[(0., 500.)],
        false,
        Some((472., 640.)),
    );
    assert_eq!((stage.top, stage.bottom), (512., 640.));
}

#[test]
fn a_retained_gap_too_short_for_a_figure_yields_to_the_rows_own() {
    // The split shrank the held gap under QUIET_ROOM while the rows left a
    // larger run elsewhere: the figure moves to the run it can be drawn in.
    let stage = stage_retaining(
        0,
        PANEL.0,
        PANEL.1,
        &[(0., 300.), (356., 400.)],
        false,
        Some((472., 500.)),
    );
    assert_eq!((stage.top, stage.bottom), (412., 640.));
}

#[test]
fn a_retained_gap_outside_a_shorter_panel_yields() {
    let stage = stage_retaining(0, PANEL.0, 600., &[], false, Some((472., 640.)));
    assert_eq!((stage.top, stage.bottom), (0., 600.));
}
