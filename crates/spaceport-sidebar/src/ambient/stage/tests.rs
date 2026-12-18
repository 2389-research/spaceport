use super::*;
use core::prelude::v1::test;

/// The panel the retention cases are read in: the sidebar at its own width.
const PANEL: (f32, f32) = (232., 640.);

#[test]
fn a_retained_gap_holds_while_a_roomier_run_is_within_the_tie() {
    // A drag moved the row under the figure four pixels down to 368, so the
    // run the rows leave is 156 tall while the figure still holds a 164-tall
    // gap they keep clear: the held gap is still the roomier one, so the
    // figure stays where it is rather than shrinking into the run the drag
    // left.
    let stage = stage_retaining(
        0,
        PANEL.0,
        PANEL.1,
        &[(0., 188.), (368., 640.)],
        false,
        Some((200., 364.)),
    );
    assert_eq!((stage.top, stage.bottom), (200., 364.));
    assert!(stage.animate);
}

#[test]
fn a_retained_gap_within_the_tie_of_a_roomier_run_stays() {
    // The run the rows leave is 156 tall and the held gap is 154: two short,
    // exactly TIE, so the figure stays in the gap it drew in as a drag moves
    // the row past it.
    let stage = stage_retaining(
        0,
        PANEL.0,
        PANEL.1,
        &[(0., 188.), (368., 640.)],
        false,
        Some((202., 356.)),
    );
    assert_eq!((stage.top, stage.bottom), (202., 356.));
    assert!(stage.animate);
}

#[test]
fn a_retained_gap_a_taller_run_beats_by_more_than_the_tie_is_dropped() {
    // Three short of the run the rows leave: outside TIE, so the figure moves
    // into the roomier run.
    let stage = stage_retaining(
        0,
        PANEL.0,
        PANEL.1,
        &[(0., 188.), (368., 640.)],
        false,
        Some((203., 356.)),
    );
    assert_eq!((stage.top, stage.bottom), (200., 356.));
}

#[test]
fn a_retained_gap_a_roomier_run_beats_is_dropped() {
    // The workspaces list collapsed: the gap the figure holds under the rows is
    // still clear of them and still roomy, but the panel leaves one more than
    // twice as tall, so the figure fills that instead of staying small and low.
    let stage = stage_retaining(
        0,
        PANEL.0,
        1344.,
        &[(0., 200.), (1304., 1344.)],
        false,
        Some((827., 1292.)),
    );
    assert_eq!((stage.top, stage.bottom), (212., 1292.));
    assert_eq!(stage.room, 1080.);
}

#[test]
fn a_retained_gap_a_row_reaches_into_is_dropped() {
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

#[test]
fn the_roomiest_gap_takes_the_later_run_on_a_near_tie() {
    // Two runs of 188 pixels: the later one is the gap, so a split that lands
    // between them settles instead of flickering.
    assert_eq!(gap(&[(200., 240.), (452., 492.)], 640.), (252., 440.));
}

#[test]
fn a_wide_panel_scales_a_roomy_study_with_its_width() {
    // A gap taller than the study, in a panel wider than the 232 pixels the
    // studies are composed at: the figure grows with the panel, so widening the
    // sidebar draws it larger rather than leaving it at its base width.
    let wide = 400.;
    let stage = stage_retaining(0, wide, 1344., &[(0., 200.), (1304., 1344.)], false, None);
    assert_eq!((stage.top, stage.bottom), (212., 1292.));
    assert_eq!(stage.kind, StageKind::Wide);
    assert!(
        (stage.scale - wide / 232.).abs() < 1e-6,
        "scale {} is not the panel's width over the base",
        stage.scale
    );
}
