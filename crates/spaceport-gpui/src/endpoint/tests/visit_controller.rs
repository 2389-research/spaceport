// ABOUTME: Proves a chosen row opens one exact visit and marks only its display.
// ABOUTME: Refuses another endpoint's visit and a selection the reading dropped.
#![allow(clippy::expect_used, clippy::unwrap_used)]
use super::{briefing::receive, visit::endpoint_of, *};
use crate::{
    briefing::{
        list::{Chosen, List},
        selection,
        tests::{key_of, listing, selecting},
        visit::Refusal,
    },
    connection::ConnectionBridge,
    endpoint::visit_controller::VisitController,
};
use spaceport_client::{
    briefing_attention::Attention, briefing_review::Marked, protocol::AgentStatus,
};
use std::rc::Rc;

/// The time these tests draw a list at. Only the row a person selected is
/// asserted, so no age in the list is.
const DRAWN_AT_MS: u64 = 1_766_016_000_000;

#[test]
fn a_restarted_daemons_equal_revision_does_not_draw_the_detail_before_it() {
    let mut endpoint = endpoint_of(
        "local",
        listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]),
    );
    let selection = selecting(&endpoint.briefing, "w1:p1");
    let mut controller = VisitController::default();
    controller
        .choose_row(&mut endpoint, selection)
        .expect("a named row");

    // Same connection, another boot whose first snapshot repeats revision 7.
    receive(
        &endpoint,
        listing("boot-v2", 7, &[("w2:p2", AgentStatus::Blocked, 12)]),
    );
    endpoint.poll(Instant::now());

    assert!(
        controller.detail(&endpoint).is_none(),
        "the boot the detail was prepared in no longer stands, whatever its revision says"
    );
    assert_eq!(
        controller.refresh(&endpoint),
        Err(Refusal::Unresolved(selection::Refusal::Missing)),
        "the pick is kept, and the reading in hand prepares nothing for it"
    );
    assert!(controller.selection().is_some());
}

#[test]
fn a_chosen_row_prepares_its_detail_and_marks_only_after_display() {
    let mut endpoint = endpoint_of(
        "local",
        listing("boot-v1", 7, &[("w1:p1", AgentStatus::Blocked, 4)]),
    );
    let selection = selecting(&endpoint.briefing, "w1:p1");
    let key = key_of(&endpoint.briefing, "w1:p1");
    let mut controller = VisitController::default();

    let detail = controller
        .choose_row(&mut endpoint, selection)
        .expect("a row this endpoint's reading names");
    assert_eq!(detail.catchup().label(), Attention::Waiting);
    assert_eq!(detail.catchup().changes().len(), 1);
    assert!(
        controller
            .detail(&endpoint)
            .is_some_and(|held| Rc::ptr_eq(held, &detail)),
        "the detail the row chose is the one this controller holds"
    );

    assert_eq!(
        controller.review(&mut endpoint),
        Err(Refusal::Undisplayed),
        "preparing a detail is not reading it"
    );

    let List::Read {
        chosen, entries, ..
    } = controller.list(&endpoint, DRAWN_AT_MS)
    else {
        panic!("a reading in hand draws a list");
    };
    assert_eq!(chosen, Chosen::Row);
    let named: Vec<_> = entries.iter().filter(|entry| entry.chosen()).collect();
    assert_eq!(named.len(), 1, "one row is the person's");
    assert_eq!(named[0].key(), &key, "and it is the session they picked");

    controller
        .display(&endpoint, &detail)
        .expect("the detail this visit prepared");

    assert_eq!(controller.review(&mut endpoint), Ok(Marked::Advanced));

    let again = selecting(&endpoint.briefing, "w1:p1");
    let quiet = controller
        .choose_row(&mut endpoint, again)
        .expect("the row still in the reading");
    assert!(
        quiet.catchup().is_quiet(),
        "only the explicit review read what the person saw"
    );
}

#[test]
fn a_detail_this_controller_did_not_prepare_is_refused_as_a_display() {
    let mut endpoint = endpoint_of(
        "local",
        listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]),
    );
    let selection = selecting(&endpoint.briefing, "w1:p1");
    let mut mine = VisitController::default();
    let mut theirs = VisitController::default();
    let mine_detail = mine
        .choose_row(&mut endpoint, selection.clone())
        .expect("the row this controller chose");
    let theirs_detail = theirs
        .choose_row(&mut endpoint, selection)
        .expect("the row the other controller chose");

    assert_eq!(
        mine.display(&endpoint, &theirs_detail),
        Err(Refusal::Unprepared),
        "another visit's detail is not the one this visit prepared"
    );
    assert_eq!(
        mine.review(&mut endpoint),
        Err(Refusal::Undisplayed),
        "a refused acknowledgement reads nothing"
    );

    mine.display(&endpoint, &mine_detail)
        .expect("the detail this visit prepared");
    assert_eq!(mine.review(&mut endpoint), Ok(Marked::Advanced));
}

#[test]
fn a_detail_a_later_choice_replaced_is_refused_as_a_display() {
    let mut endpoint = endpoint_of(
        "local",
        listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]),
    );
    let selection = selecting(&endpoint.briefing, "w1:p1");
    let mut controller = VisitController::default();
    let first = controller
        .choose_row(&mut endpoint, selection.clone())
        .expect("a row this endpoint's reading names");
    let second = controller
        .choose_row(&mut endpoint, selection)
        .expect("the row still in the reading");

    assert_eq!(
        controller.display(&endpoint, &first),
        Err(Refusal::Unprepared),
        "a detail a later choice replaced is not the one this visit prepared"
    );
    assert_eq!(
        controller.review(&mut endpoint),
        Err(Refusal::Undisplayed),
        "a later choice displays nothing by itself"
    );

    controller
        .display(&endpoint, &second)
        .expect("the detail this choice prepared");
    assert_eq!(controller.review(&mut endpoint), Ok(Marked::Advanced));
}

#[test]
fn another_endpoints_reading_refuses_this_visit_and_leaves_it_its_own() {
    let snapshot = listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]);
    let mut here = endpoint_of("local", snapshot.clone());
    let mut elsewhere = endpoint_of("other", snapshot);
    let selection = selecting(&here.briefing, "w1:p1");
    let mut controller = VisitController::default();
    let detail = controller
        .choose_row(&mut here, selection)
        .expect("a row this endpoint's reading names");
    controller
        .display(&here, &detail)
        .expect("the detail it prepared");

    assert_eq!(
        controller.display(&elsewhere, &detail),
        Err(Refusal::Elsewhere),
        "a detail is displayed only on the endpoint that opened its visit"
    );
    assert_eq!(
        controller.review(&mut elsewhere),
        Err(Refusal::Elsewhere),
        "a mark is never made in another endpoint's records"
    );
    assert_eq!(
        controller.review(&mut here),
        Ok(Marked::Advanced),
        "the refusals left the visit as it was, so its own endpoint still marks it"
    );

    let their_selection = selecting(&elsewhere.briefing, "w1:p1");
    let mut their_visit = elsewhere
        .open_visit(&their_selection)
        .expect("a session that endpoint's reading names");
    assert_eq!(
        elsewhere
            .prepare_visit(&mut their_visit)
            .expect("the detail it opened")
            .catchup()
            .changes()
            .len(),
        1,
        "the other endpoint's own record still holds its fact unread"
    );
}

#[test]
fn a_selection_a_later_reading_dropped_opens_nothing_and_marks_nothing() {
    let mut endpoint = endpoint_of(
        "local",
        listing(
            "boot-v1",
            7,
            &[
                ("w1:p1", AgentStatus::Working, 4),
                ("w1:p2", AgentStatus::Idle, 5),
            ],
        ),
    );
    let stale = selecting(&endpoint.briefing, "w1:p1");
    let mut controller = VisitController::default();
    let detail = controller
        .choose_row(&mut endpoint, stale.clone())
        .expect("a row this endpoint's reading names");
    controller
        .display(&endpoint, &detail)
        .expect("the detail it prepared");

    receive(
        &endpoint,
        listing("boot-v1", 8, &[("w1:p2", AgentStatus::Idle, 5)]),
    );
    endpoint.poll(Instant::now());

    assert_eq!(
        controller.review(&mut endpoint),
        Err(Refusal::Unresolved(selection::Refusal::Missing)),
        "a reading that stopped naming the session marks nothing"
    );
    assert_eq!(
        controller.choose_row(&mut endpoint, stale).err(),
        Some(Refusal::Unresolved(selection::Refusal::Missing)),
        "a delayed click on a row this reading dropped opens nothing"
    );
    assert!(
        controller.detail(&endpoint).is_none(),
        "no detail is prepared for a row the reading dropped"
    );
    assert!(
        controller.selection().is_some(),
        "the pick is kept even when no row of the reading is it"
    );

    let List::Read {
        chosen, entries, ..
    } = controller.list(&endpoint, DRAWN_AT_MS)
    else {
        panic!("a reading in hand draws a list");
    };
    assert_eq!(chosen, Chosen::Refused(selection::Refusal::Missing));
    assert!(
        entries.iter().all(|entry| !entry.chosen()),
        "no neighbour is chosen in the session's place"
    );
}

#[test]
fn a_choice_the_endpoint_refuses_leaves_the_visit_in_hand_standing() {
    let mut endpoint = endpoint_of(
        "local",
        listing(
            "boot-v1",
            7,
            &[
                ("w1:p1", AgentStatus::Working, 4),
                ("w1:p2", AgentStatus::Idle, 5),
            ],
        ),
    );
    let kept = selecting(&endpoint.briefing, "w1:p1");
    let kept_key = key_of(&endpoint.briefing, "w1:p1");
    let dropped = selecting(&endpoint.briefing, "w1:p2");
    let mut controller = VisitController::default();
    let detail = controller
        .choose_row(&mut endpoint, kept)
        .expect("a row this endpoint's reading names");
    controller
        .display(&endpoint, &detail)
        .expect("the detail it prepared");

    // A later reading stopped naming the second row, so a click on it opens no
    // visit.
    receive(
        &endpoint,
        listing("boot-v1", 8, &[("w1:p1", AgentStatus::Working, 4)]),
    );
    endpoint.poll(Instant::now());

    assert_eq!(
        controller.choose_row(&mut endpoint, dropped).err(),
        Some(Refusal::Unresolved(selection::Refusal::Missing)),
        "a click on a row the reading dropped opens nothing"
    );
    assert!(
        controller.detail(&endpoint).is_none(),
        "the older detail is hidden while the newer reading is prepared"
    );
    assert_eq!(
        controller.selection().map(|held| held.key()),
        Some(&kept_key),
        "a refused choice moves no selection"
    );
    controller
        .refresh(&endpoint)
        .expect("the visit in hand still prepares its kept row from the newer reading");
    let fresh = controller
        .detail(&endpoint)
        .cloned()
        .expect("the refreshed visit has a detail to draw");
    controller
        .display(&endpoint, &fresh)
        .expect("the refreshed detail is the one shown now");
    assert!(
        controller.review(&mut endpoint).is_ok(),
        "the visit the person is reading still marks what it displayed"
    );
}

#[test]
fn a_traded_connection_leaves_the_visit_it_opened_nothing_to_mark() {
    let mut endpoint = endpoint_of(
        "local",
        listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]),
    );
    let selection = selecting(&endpoint.briefing, "w1:p1");
    let mut controller = VisitController::default();
    let detail = controller
        .choose_row(&mut endpoint, selection)
        .expect("a row this endpoint's reading names");
    controller
        .display(&endpoint, &detail)
        .expect("the detail it prepared");

    // The window trades this endpoint's connection for a group's own client of
    // the same daemon: another connection start, so the reading, the records and
    // the visit opened on the connection before it are not this one's.
    let mut connection = ConnectionBridge::new(endpoint.connection.target.clone());
    let mut live = LiveState::default();
    endpoint.trade_connection(&mut connection, &mut live);

    assert_eq!(
        controller.review(&mut endpoint),
        Err(Refusal::Detached),
        "a connection traded in marks nothing the one before it read"
    );
    assert!(
        controller.detail(&endpoint).is_none(),
        "the traded connection left no detail standing"
    );
}

#[test]
fn a_retargeted_endpoint_refuses_to_mark_the_visit_it_opened() {
    let mut endpoint = endpoint_of(
        "local",
        listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]),
    );
    let selection = selecting(&endpoint.briefing, "w1:p1");
    let mut controller = VisitController::default();
    let detail = controller
        .choose_row(&mut endpoint, selection)
        .expect("a row this endpoint's reading names");
    controller
        .display(&endpoint, &detail)
        .expect("the detail it prepared");

    endpoint.retarget(
        ConnectTarget::Ssh {
            target: "studio".into(),
            session: "default".into(),
        },
        true,
    );

    assert_eq!(
        controller.review(&mut endpoint),
        Err(Refusal::Detached),
        "the connection the visit was opened in is gone"
    );
    assert!(
        controller.detail(&endpoint).is_none(),
        "the old detail is no longer valid"
    );
}

#[test]
fn a_newer_reading_suppresses_the_detail_and_preparing_again_marks_nothing() {
    let mut endpoint = endpoint_of(
        "local",
        listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]),
    );
    let selection = selecting(&endpoint.briefing, "w1:p1");
    let mut controller = VisitController::default();
    let before = controller
        .choose_row(&mut endpoint, selection)
        .expect("a row this endpoint's reading names");
    assert_eq!(before.catchup().label(), Attention::Working);
    assert!(
        controller.detail(&endpoint).is_some(),
        "the detail speaks for the reading it was prepared from"
    );

    receive(
        &endpoint,
        listing("boot-v1", 8, &[("w1:p1", AgentStatus::Blocked, 12)]),
    );
    endpoint.poll(Instant::now());

    assert!(
        controller.detail(&endpoint).is_none(),
        "a newer reading is another answer about the session, so the detail prepared before it is not drawn as that answer"
    );
    assert!(
        controller.selection().is_some(),
        "the row the person picked stands"
    );

    controller
        .refresh(&endpoint)
        .expect("the visit still stands, so the reading in hand prepares its detail");

    let after = controller
        .detail(&endpoint)
        .cloned()
        .expect("the detail of the reading in hand");
    assert_eq!(
        after.catchup().label(),
        Attention::Waiting,
        "the detail prepared again states the newer reading's status"
    );
    assert!(
        !Rc::ptr_eq(&after, &before),
        "a newer reading is prepared again instead of drawn from the reading before"
    );
    assert_eq!(
        controller.review(&mut endpoint),
        Err(Refusal::Undisplayed),
        "preparing a newer detail is not reading it"
    );
    assert_eq!(
        controller.display(&endpoint, &before),
        Err(Refusal::Unprepared),
        "the detail of the reading before is not the one this visit prepared last"
    );
    controller
        .display(&endpoint, &after)
        .expect("the detail this visit prepared last");
    assert_eq!(controller.review(&mut endpoint), Ok(Marked::Advanced));
}

#[test]
fn refreshing_without_a_standing_visit_prepares_nothing_and_keeps_the_pick() {
    let mut endpoint = endpoint_of(
        "local",
        listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]),
    );
    let mut controller = VisitController::default();
    assert_eq!(
        controller.refresh(&endpoint),
        Ok(()),
        "a controller with no visit open has nothing to prepare again"
    );
    assert!(controller.detail(&endpoint).is_none());

    let selection = selecting(&endpoint.briefing, "w1:p1");
    controller
        .choose_row(&mut endpoint, selection)
        .expect("a row this endpoint's reading names");
    receive(
        &endpoint,
        listing("boot-v1", 8, &[("w1:p2", AgentStatus::Idle, 13)]),
    );
    endpoint.poll(Instant::now());

    assert_eq!(
        controller.refresh(&endpoint),
        Err(Refusal::Unresolved(selection::Refusal::Missing)),
        "a reading that stopped naming the row prepares nothing"
    );
    assert!(
        controller.detail(&endpoint).is_none(),
        "and no detail of the reading before is left to draw"
    );
    assert!(
        controller.selection().is_some(),
        "the pick stands so the list states why no row is the person's"
    );
}
