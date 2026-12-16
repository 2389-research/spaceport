// ABOUTME: Proves a visit is opened, displayed and marked by its own endpoint.
// ABOUTME: Refuses another endpoint's visit even on one host and connection.
#![allow(clippy::expect_used, clippy::unwrap_used)]
use super::{briefing::receive, *};
use crate::briefing::{
    selection,
    tests::{listing, selecting},
    visit::Refusal,
};
use spaceport_client::{
    briefing_attention::Attention,
    briefing_review::Marked,
    protocol::{AgentStatus, ClientShellSnapshot},
    session_key::ConnectionGeneration,
};

/// An endpoint that never dials, holding `snapshot` as the poll before a person
/// picks a row leaves it. The visit status tests read through it too.
pub(super) fn endpoint_of(id: &str, snapshot: ClientShellSnapshot) -> Endpoint {
    let mut endpoint = Endpoint::new(id.into(), id.into(), ConnectTarget::Local, true);
    endpoint.never_connect();
    receive(&endpoint, snapshot);
    endpoint.poll(Instant::now());
    endpoint
}

#[test]
fn a_polled_roster_opens_a_visit_this_endpoint_displays_and_marks() {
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
    assert_eq!(detail.catchup().label(), Attention::Waiting);
    assert_eq!(detail.catchup().changes().len(), 1);

    endpoint
        .display_visit(&mut visit, &detail)
        .expect("the detail it shows");
    assert_eq!(endpoint.review_visit(&mut visit), Ok(Marked::Advanced));
    assert!(
        endpoint
            .prepare_visit(&mut visit)
            .expect("the detail after the mark")
            .catchup()
            .is_quiet(),
        "what the person read is read, in this endpoint's own record"
    );
}

#[test]
fn a_review_before_a_displayed_detail_marks_nothing() {
    let mut endpoint = endpoint_of(
        "local",
        listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]),
    );
    let selection = selecting(&endpoint.briefing, "w1:p1");
    let mut visit = endpoint
        .open_visit(&selection)
        .expect("a session its reading names");

    assert_eq!(
        endpoint.review_visit(&mut visit),
        Err(Refusal::Undisplayed),
        "a visit that displayed nothing has read nothing"
    );
    assert_eq!(
        endpoint
            .prepare_visit(&mut visit)
            .expect("the detail it opened")
            .catchup()
            .changes()
            .len(),
        1,
        "no fact was read on the person's behalf"
    );
}

/// Two endpoints can read one host and counted connection start, and each keeps
/// its own records of it, so a visit is that endpoint's own and no other's.
#[test]
fn another_endpoints_visit_is_refused_and_left_as_it_was() {
    let snapshot = listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]);
    let mut here = endpoint_of("local", snapshot.clone());
    let mut elsewhere = endpoint_of("other", snapshot.clone());
    // Catalog reconciliation can recreate the same ID with a fresh generation counter.
    let mut recreated = endpoint_of("local", snapshot);
    for endpoint in [&here, &elsewhere] {
        let held = endpoint.briefing.held().expect("the reading's roster");
        assert_eq!(held.attachment().host(), &ConnectTarget::Local);
        assert_eq!(
            held.attachment().generation(),
            ConnectionGeneration::new(0),
            "both endpoints counted one connection start"
        );
    }

    let selection = selecting(&here.briefing, "w1:p1");
    let mut visit = here
        .open_visit(&selection)
        .expect("a session its reading names");
    let detail = here
        .prepare_visit(&mut visit)
        .expect("the detail it opened");
    here.display_visit(&mut visit, &detail)
        .expect("the detail it shows");

    assert_eq!(
        recreated.prepare_visit(&mut visit).err(),
        Some(Refusal::Elsewhere)
    );
    assert_eq!(
        recreated.display_visit(&mut visit, &detail),
        Err(Refusal::Elsewhere)
    );
    assert_eq!(recreated.review_visit(&mut visit), Err(Refusal::Elsewhere));
    assert_eq!(
        elsewhere.prepare_visit(&mut visit).err(),
        Some(Refusal::Elsewhere),
        "another endpoint's reading is no place this visit prepares a detail"
    );
    assert_eq!(
        elsewhere.display_visit(&mut visit, &detail),
        Err(Refusal::Elsewhere)
    );
    assert_eq!(
        elsewhere.review_visit(&mut visit),
        Err(Refusal::Elsewhere),
        "a mark is never made in an endpoint the visit was not opened on"
    );

    let mut theirs = elsewhere
        .open_visit(&selection)
        .expect("a session its reading names");
    assert_eq!(
        elsewhere
            .prepare_visit(&mut theirs)
            .expect("the detail it opened")
            .catchup()
            .changes()
            .len(),
        1,
        "the other endpoint's own record still holds its fact unread"
    );
    assert_eq!(
        here.review_visit(&mut visit),
        Ok(Marked::Advanced),
        "the refusal left the visit as it was, so its endpoint still marks it"
    );
}

#[test]
fn a_visit_opens_only_from_the_reading_its_endpoint_polled() {
    let reader = endpoint_of(
        "local",
        listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]),
    );
    let selected = selecting(&reader.briefing, "w1:p1");

    let mut silent = Endpoint::new("other".into(), "Other".into(), ConnectTarget::Local, true);
    silent.never_connect();

    assert_eq!(
        silent.open_visit(&selected).err(),
        Some(Refusal::Unresolved(selection::Refusal::Unavailable)),
        "an endpoint that has published no reading has nothing to open"
    );
}

#[test]
fn a_retargeted_endpoint_detaches_the_visit_it_opened_before() {
    let mut endpoint = endpoint_of(
        "local",
        listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]),
    );
    let selection = selecting(&endpoint.briefing, "w1:p1");
    let mut visit = endpoint
        .open_visit(&selection)
        .expect("a session its reading names");
    let detail = endpoint
        .prepare_visit(&mut visit)
        .expect("the detail it opened");
    endpoint
        .display_visit(&mut visit, &detail)
        .expect("the detail it shows");

    // The endpoint points at another host and has published no reading of it
    // yet, so the roster in its hand is the new connection's.
    endpoint.retarget(
        ConnectTarget::Ssh {
            target: "studio".into(),
            session: "default".into(),
        },
        true,
    );

    assert_eq!(
        endpoint.prepare_visit(&mut visit).err(),
        Some(Refusal::Detached),
        "a detail is never prepared from the connection the endpoint left"
    );
    assert_eq!(
        endpoint.review_visit(&mut visit),
        Err(Refusal::Detached),
        "and the fact it displayed is forgotten with that reading"
    );
}
