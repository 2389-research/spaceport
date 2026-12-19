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
    // sidebar draws it larger rather than leaving it at its base width. The
    // room is roomier than the width, so both axes take the width's scale.
    let wide = 400.;
    let stage = stage_retaining(0, wide, 1344., &[(0., 200.), (1304., 1344.)], false, None);
    assert_eq!((stage.top, stage.bottom), (212., 1292.));
    assert_eq!(stage.kind, StageKind::Wide);
    let width = wide / 232.;
    assert!(
        (stage.scale_x - width).abs() < 1e-6 && (stage.scale_y - width).abs() < 1e-6,
        "scales {} and {} are not the panel's width over the base",
        stage.scale_x,
        stage.scale_y
    );
}

#[test]
fn a_short_gap_in_a_wide_panel_stretches_the_study_across_it() {
    // The owner's case: a wide sidebar with a short gap. The room the gap has
    // against the study's span is all the height it can take, but the panel is
    // wider than the study is composed at, so the figure stretches across the
    // width it was given rather than sitting narrow in the middle of it.
    let wide = 400.;
    let stage = stage_retaining(0, wide, 232., &[], false, None);
    assert_eq!(stage.room, 232.);
    assert_eq!(stage.scale_x, wide / 232.);
    assert_eq!(stage.scale_y, 1.);
    assert!(stage.scale_x > stage.scale_y);
}

#[test]
fn a_roomy_gap_takes_the_widths_scale_down_the_panel_too() {
    // The vertical scale is the width's own, held under what the room allows: a
    // gap with room to spare keeps the two axes equal, and a short one only
    // ever shortens the vertical.
    let roomy = stage_retaining(0, 232., 640., &[], false, None);
    assert_eq!((roomy.scale_x, roomy.scale_y), (1., 1.));
    let short = stage_retaining(1, 232., 240., &[], false, None);
    assert_eq!(short.scale_x, 1.);
    assert!((short.scale_y - 240. / short.span).abs() < 1e-6);
    assert!(short.scale_y < short.scale_x);
}

#[test]
fn a_locked_lane_is_the_stage_whatever_runs_the_rows_leave() {
    // The lane the sidebar fixed wins over the roomiest run the rows leave,
    // even one taller than it: the figure holds the lane's own top and bottom.
    let lane = (472., 632.);
    let held = stage_span_retaining_in(
        232.,
        PANEL.0,
        PANEL.1,
        &[(0., 100.), (200., 300.)],
        false,
        None,
        Some(lane),
    );
    assert_eq!((held.top, held.bottom, held.room), (472., 632., 160.));
    assert!(held.animate);
    let beaten = stage_span_retaining_in(
        232.,
        PANEL.0,
        PANEL.1,
        &[(0., 300.)],
        false,
        Some((0., 600.)),
        Some(lane),
    );
    assert_eq!((beaten.top, beaten.bottom), lane);
}

#[test]
fn a_lane_at_the_quiet_room_shows_the_floor_alone() {
    // The lane's room still drives the strength and the scales: at the quiet
    // threshold there is no figure to draw, whatever the width.
    let stage = stage_span_retaining_in(232., 232., 640., &[], false, None, Some((500., 556.)));
    assert_eq!(stage.room, QUIET_ROOM);
    assert_eq!(stage.kind, StageKind::Quiet);
    assert!(!stage.animate);
    assert_eq!(stage.strength, 0.);
    assert_eq!(stage.scale_x, 1.);
    assert!((stage.scale_y - QUIET_ROOM / 232.).abs() < 1e-6);
}

#[test]
fn the_beacon_lights_its_mark_in_the_locked_lane() {
    let stage =
        stage_beacon_retaining_in(232., 640., &[(0., 300.)], false, None, Some((500., 600.)));
    assert_eq!((stage.top, stage.bottom), (500., 600.));
    assert_eq!(stage.kind, StageKind::Lit);
    assert_eq!(stage.strength, 1.);
    assert!(stage.animate);
}
