// ABOUTME: Proves a visit's status is the detail its own endpoint shows.
// ABOUTME: Reports nothing from another endpoint's reading or another connection.
#![allow(clippy::expect_used, clippy::unwrap_used)]
use super::*;
use super::{briefing::receive, visit::endpoint_of};
use crate::briefing::{
    StatusRefusal,
    tests::{listing, selecting},
    visit::Refusal as VisitRefusal,
};
use spaceport_client::{
    agent_idle::now_ms, briefing_attention::Attention, briefing_review::Marked,
    briefing_status::Age, protocol::AgentStatus,
};
use std::time::Instant;

/// The target these tests move an endpoint to when its reading must move on.
fn studio() -> ConnectTarget {
    ConnectTarget::Ssh {
        target: "studio".into(),
        session: "default".into(),
    }
}

#[test]
fn a_visit_status_is_the_detail_its_endpoint_shows() {
    let mut endpoint = endpoint_of(
        "local",
        listing("boot-v1", 7, &[("w1:p1", AgentStatus::Blocked, 4)]),
    );
    let selection = selecting(&endpoint.briefing, "w1:p1");
    let mut visit = endpoint
        .open_visit(&selection)
        .expect("a session its reading names");
    let detail = endpoint
        .prepare_visit(&mut visit)
        .expect("the detail it opened");

    let status = endpoint
        .visit_status(&visit, true, now_ms())
        .expect("the status of the visit it opened");

    // The daemon's `blocked` is the person's turn, not a question.
    assert_eq!(status.label(), Attention::Waiting);
    assert_eq!(status.label(), detail.catchup().label());
    assert_eq!(status.unread(), detail.catchup().changes().len());
    assert_eq!(status.unread(), 1, "the reading's one fact is unread");
    assert_eq!(status.gaps(), detail.catchup().unknown());
    assert!(status.gaps().is_empty());
    // The exact age is the reading's own business, asked of the caller's clock.
    assert!(
        matches!(status.age(), Age::Elapsed { .. }),
        "the status is as old as the reading it narrows"
    );
}

#[test]
fn asking_for_a_visit_status_displays_and_marks_nothing() {
    let mut endpoint = endpoint_of(
        "local",
        listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]),
    );
    let selection = selecting(&endpoint.briefing, "w1:p1");
    let mut visit = endpoint
        .open_visit(&selection)
        .expect("a session its reading names");

    // One time for both questions, so the two statuses are asked of one clock.
    let asked_at = now_ms();
    let asked = endpoint
        .visit_status(&visit, true, asked_at)
        .expect("the status of the visit it opened");
    let again = endpoint
        .visit_status(&visit, true, asked_at)
        .expect("the status again");

    assert_eq!(
        again, asked,
        "asking twice reads nothing and moves no marker"
    );
    assert_eq!(asked.unread(), 1, "the fact is still the person's to read");
    assert_eq!(
        endpoint.review_visit(&mut visit),
        Err(VisitRefusal::Undisplayed),
        "asking for a status acknowledges no detail"
    );
    assert_eq!(
        endpoint
            .prepare_visit(&mut visit)
            .expect("the detail it opened")
            .catchup()
            .changes()
            .len(),
        1,
        "no fact was marked on the person's behalf"
    );
}

/// Two endpoints read one host and counted connection start, and each keeps its
/// own records of it, so a status is reported only by the one that opened the
/// visit.
#[test]
fn another_endpoints_visit_reports_no_status() {
    let snapshot = listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]);
    let mut here = endpoint_of("local", snapshot.clone());
    let elsewhere = endpoint_of("other", snapshot.clone());
    // Catalog reconciliation can recreate the same ID with a fresh generation counter.
    let recreated = endpoint_of("local", snapshot);

    let selection = selecting(&here.briefing, "w1:p1");
    let mut visit = here
        .open_visit(&selection)
        .expect("a session its reading names");
    let detail = here
        .prepare_visit(&mut visit)
        .expect("the detail it opened");
    here.display_visit(&mut visit, &detail)
        .expect("the detail it shows");

    for other in [&elsewhere, &recreated] {
        assert_eq!(
            other
                .briefing
                .held()
                .expect("the other endpoint's reading")
                .rows()
                .len(),
            1,
            "the other endpoint read a row for the very same pane"
        );
        assert_eq!(
            other.visit_status(&visit, true, now_ms()).err(),
            Some(VisitRefusal::Elsewhere),
            "another endpoint's records report nothing about this visit"
        );
    }

    // The refusal left the visit as it was, so its own endpoint still reports it.
    assert_eq!(
        here.visit_status(&visit, true, now_ms())
            .expect("the status of its own visit")
            .unread(),
        1
    );
    assert_eq!(
        here.review_visit(&mut visit),
        Ok(Marked::Advanced),
        "the display the other endpoints refused still stands"
    );
}

#[test]
fn a_visit_whose_reading_moved_on_reports_no_status() {
    let mut endpoint = endpoint_of(
        "local",
        listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]),
    );
    let selection = selecting(&endpoint.briefing, "w1:p1");
    let visit = endpoint
        .open_visit(&selection)
        .expect("a session its reading names");

    // The endpoint points at another host, and its next reading names the very
    // pane id the visit's did, in a boot of the same name, so only the counted
    // connection start and the host tell the two readings apart.
    endpoint.retarget(studio(), true);
    receive(
        &endpoint,
        listing("boot-v1", 1, &[("w1:p1", AgentStatus::Blocked, 9)]),
    );
    endpoint.poll(Instant::now());
    assert_eq!(
        endpoint
            .briefing
            .held()
            .expect("the new connection's reading")
            .rows()
            .len(),
        1,
        "the replacement reading holds a row the visit could be answered from"
    );

    assert_eq!(
        endpoint.visit_status(&visit, false, now_ms()).err(),
        Some(VisitRefusal::Status(StatusRefusal::Disabled)),
        "a disabled entry answers before the visit's binding is examined"
    );
    assert_eq!(
        endpoint.visit_status(&visit, true, now_ms()).err(),
        Some(VisitRefusal::Status(StatusRefusal::Detached)),
        "no status is reported from the connection that replaced the visit's"
    );
}

#[test]
fn briefing_turned_off_reports_no_status_for_a_visit_that_is_still_open() {
    let mut endpoint = endpoint_of(
        "local",
        listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]),
    );
    let selection = selecting(&endpoint.briefing, "w1:p1");
    let visit = endpoint
        .open_visit(&selection)
        .expect("a session its reading names");

    assert_eq!(
        endpoint.visit_status(&visit, false, now_ms()).err(),
        Some(VisitRefusal::Status(StatusRefusal::Disabled)),
        "a disabled entry reports nothing, whatever the reading holds"
    );
    assert_eq!(
        endpoint
            .visit_status(&visit, true, now_ms())
            .expect("the same visit, asked with Briefing on")
            .unread(),
        1,
        "the reading itself still holds the fact"
    );
}

#[test]
fn a_visit_whose_session_left_the_reading_reports_no_status() {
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
    let selection = selecting(&endpoint.briefing, "w1:p1");
    let visit = endpoint
        .open_visit(&selection)
        .expect("a session its reading names");

    // The agent leaves, so the newer reading on the same connection lists only
    // the other session.
    receive(
        &endpoint,
        listing("boot-v1", 8, &[("w1:p2", AgentStatus::Idle, 5)]),
    );
    endpoint.poll(Instant::now());

    assert_eq!(
        endpoint.visit_status(&visit, true, now_ms()).err(),
        Some(VisitRefusal::Status(StatusRefusal::Stale)),
        "no status is reported for the row that now holds its place"
    );
}
