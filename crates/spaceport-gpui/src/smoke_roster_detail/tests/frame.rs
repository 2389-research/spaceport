// ABOUTME: Pins the roster detail frame to one reading and one exact session.
// ABOUTME: Pins that a frame which drew a detail never acknowledged or marked it.
#![allow(clippy::expect_used, clippy::unwrap_used)]

use super::*;

#[::std::prelude::v1::test]
fn the_frame_draws_the_chosen_row_and_the_detail_of_that_exact_session() {
    let shot = RosterDetailShot::new().expect("the frame's synthetic reading");
    let List::Read {
        chosen,
        entries,
        link,
        ..
    } = shot.prepared()
    else {
        panic!("the frame draws a reading");
    };
    assert_eq!(link, Link::Retained);
    assert_eq!(chosen, Chosen::Row);
    assert_eq!(
        entries.iter().filter(|entry| entry.chosen()).count(),
        1,
        "the frame marks exactly one row as the person's"
    );
    let key = key_of(&shot.roster, SELECTED_PANE).expect("the selected pane's row");
    let selected = entries
        .iter()
        .find(|entry| entry.chosen())
        .expect("one chosen row");
    assert_eq!(
        selected.key(),
        &key,
        "the chosen row is the session the frame selected"
    );
    assert_eq!(
        shot.selection.key(),
        &key,
        "the frame selects that exact session"
    );
    let row = shot
        .selection
        .resolve(&shot.roster)
        .expect("the selected session's row");
    assert_eq!(row.session(), &key);
    // The detail states the chosen row's own label at the reading's own time, so
    // the frame's list and its detail cannot disagree about one session.
    let catchup = shot.detail.catchup();
    assert_eq!(
        catchup.label(),
        selected.label(),
        "the detail states its row's label"
    );
    assert_eq!(
        catchup.observed_at_ms(),
        row.observed_at_ms(),
        "the detail is the frame's own reading"
    );
}

#[::std::prelude::v1::test]
fn the_frame_does_not_acknowledge_the_detail_it_draws() {
    let mut shot = RosterDetailShot::new().expect("the frame's synthetic reading");
    assert!(
        matches!(
            shot.visit.review(&shot.roster, &mut shot.records),
            Err(Refusal::Undisplayed)
        ),
        "a frame that drew a detail never displayed it, so a review reaches no mark"
    );
}
