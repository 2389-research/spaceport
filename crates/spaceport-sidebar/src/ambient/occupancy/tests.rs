#![allow(clippy::expect_used)]
use super::*;
use gpui::{point, px, size};

/// A panel whose top edge is 40 pixels down the window, as a sidebar below a
/// title bar is.
fn panel() -> Bounds<Pixels> {
    Bounds::new(point(px(0.), px(40.)), size(px(232.), px(640.)))
}

/// The run a part laid out `top` pixels down the panel, `height` tall, makes.
fn run(top: f32, height: f32) -> Bounds<Pixels> {
    Bounds::new(point(px(0.), px(40. + top)), size(px(232.), px(height)))
}

/// An occupancy whose panel and parts have been reported once, as a laid-out
/// frame leaves it.
fn measured(runs: &[(f32, f32)]) -> Occupancy {
    let occupancy = Occupancy::new();
    occupancy.begin();
    occupancy.see_panel(panel());
    occupancy.see_all(
        &runs
            .iter()
            .map(|&(top, height)| run(top, height))
            .collect::<Vec<_>>(),
    );
    occupancy
}

#[test]
fn runs_are_sorted_and_merged_and_cut_to_the_panel() {
    // Out of order, overlapping, touching, and reaching past both edges.
    let runs = [
        (300., 400.),
        (100., 140.),
        (140., 160.),
        (-20., 30.),
        (600., 700.),
    ];
    assert_eq!(
        merge(&runs, 640.),
        vec![(0., 30.), (100., 160.), (300., 400.), (600., 640.)]
    );
}

#[test]
fn a_run_with_no_height_is_named_occupied_nowhere() {
    assert_eq!(merge(&[(100., 100.), (200., 150.)], 640.), Vec::new());
    assert_eq!(merge(&[], 640.), Vec::new());
}

#[test]
fn the_runs_are_read_against_the_panel_they_were_laid_out_in() {
    let occupancy = measured(&[(12., 24.), (48., 24.)]);
    occupancy.begin();
    let occupied = occupancy.occupied().expect("the panel was reported");
    assert_eq!((occupied.width, occupied.height), (232., 640.));
    assert_eq!(occupied.bands, vec![(12., 36.), (48., 72.)]);
}

#[test]
fn a_frame_reads_what_the_frame_before_reported() {
    let occupancy = measured(&[(12., 24.)]);
    // The parts of the next frame have not reported yet: it draws against the
    // measurement above.
    occupancy.begin();
    assert_eq!(
        occupancy.occupied().map(|occupied| occupied.bands),
        Some(vec![(12., 36.)])
    );
    // The parts that moved down report where they are now, and the next frame
    // reads that.
    occupancy.see(run(120., 24.));
    occupancy.begin();
    assert_eq!(
        occupancy.occupied().map(|occupied| occupied.bands),
        Some(vec![(120., 144.)])
    );
}

#[test]
fn the_gap_the_layer_drew_in_is_kept_and_shared() {
    let occupancy = Occupancy::new();
    assert_eq!(occupancy.retained_gap(&[]), None);
    occupancy.retain_gap((472., 640.));
    assert_eq!(occupancy.clone().retained_gap(&[]), Some((472., 640.)));
    occupancy.retain_gap((300., 400.));
    assert_eq!(occupancy.retained_gap(&[]), Some((300., 400.)));
}

#[test]
fn a_retained_gap_that_lost_its_clearance_is_refused() {
    // The moved-row regression: a drag brought the row below the figure up to
    // 368, so the gap the figure still holds stops four pixels short of the
    // twelve the rows keep clear of it.
    let occupancy = measured(&[(0., 188.), (368., 272.)]);
    occupancy.begin();
    let rows = occupancy.occupied().expect("the panel was reported").bands;
    occupancy.retain_gap((200., 364.));
    assert_eq!(occupancy.retained_gap(&rows), None);
    // The same gap twelve pixels clear is still offered: the guard is the rows'
    // own margin rather than a frame of slack either side of it.
    occupancy.retain_gap((200., 356.));
    assert_eq!(occupancy.retained_gap(&rows), Some((200., 356.)));
}

#[test]
fn a_retained_gap_a_row_reaches_into_is_refused() {
    // The agents list grew over the gap the figure held.
    let occupancy = measured(&[(0., 500.)]);
    occupancy.begin();
    let rows = occupancy.occupied().expect("the panel was reported").bands;
    occupancy.retain_gap((472., 640.));
    assert_eq!(occupancy.retained_gap(&rows), None);
}

#[test]
fn a_panel_not_painted_into_yet_has_nothing_measured() {
    let occupancy = Occupancy::new();
    occupancy.begin();
    occupancy.see(run(12., 24.));
    assert_eq!(occupancy.occupied(), None);
}

#[test]
fn a_part_that_stops_painting_stops_being_occupied() {
    let occupancy = measured(&[(12., 24.), (48., 24.)]);
    occupancy.begin();
    assert_eq!(occupancy.occupied().map(|o| o.bands.len()), Some(2));
    // Only the first part is drawn this frame.
    occupancy.see(run(12., 24.));
    occupancy.begin();
    assert_eq!(
        occupancy.occupied().map(|occupied| occupied.bands),
        Some(vec![(12., 36.)])
    );
}

#[test]
fn a_row_scrolled_past_its_lists_edge_is_not_occupied() {
    let occupancy = Occupancy::new();
    occupancy.begin();
    occupancy.see_panel(panel());
    // Two rows inside a list that shows the panel's first 100 pixels: the
    // second is laid out past the list's foot and paints nowhere.
    occupancy.see_within(
        Bounds::new(point(px(0.), px(40.)), size(px(232.), px(100.))),
        &[run(80., 24.), run(140., 24.)],
    );
    occupancy.begin();
    assert_eq!(
        occupancy.occupied().map(|occupied| occupied.bands),
        Some(vec![(80., 100.)])
    );
}

#[test]
fn a_lane_is_read_as_its_own_rect_and_never_as_a_band() {
    let occupancy = Occupancy::new();
    occupancy.begin();
    occupancy.see_panel(panel());
    occupancy.see_all(&[run(0., 200.), run(600., 40.)]);
    occupancy.see_lane(run(440., 160.));
    occupancy.begin();
    let occupied = occupancy.occupied().expect("the panel was reported");
    // The band above the lane and the footer below it, with the lane's own run
    // left free for the figure.
    assert_eq!(occupied.bands, vec![(0., 200.), (600., 640.)]);
    assert_eq!(occupied.lane, Some((440., 600.)));
}

#[test]
fn a_lane_the_frame_after_lays_out_no_longer_reports_one() {
    // The owner double-clicked the grip back to dynamic: the lane is reported
    // for one frame and then not at all, so the dynamic rule takes over.
    let occupancy = Occupancy::new();
    occupancy.begin();
    occupancy.see_panel(panel());
    occupancy.see_lane(run(440., 160.));
    occupancy.begin();
    assert_eq!(
        occupancy.occupied().expect("the panel was reported").lane,
        Some((440., 600.))
    );
    occupancy.see_panel(panel());
    occupancy.begin();
    assert_eq!(
        occupancy.occupied().expect("the panel was reported").lane,
        None
    );
}
