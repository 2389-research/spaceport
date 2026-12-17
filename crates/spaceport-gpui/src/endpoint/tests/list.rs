// ABOUTME: Proves an endpoint's list is drawn from the roster that endpoint read.
// ABOUTME: States a link that stopped answering as retained, and marks nothing.
#![allow(clippy::expect_used, clippy::unwrap_used)]
use super::visit::endpoint_of;
use super::*;
use crate::briefing::{
    list::{Chosen, Link, List},
    tests::{listing, selecting},
};
use spaceport_client::{
    briefing_attention::{Attention, Failure},
    protocol::AgentStatus,
};

/// `endpoint` with a link that answers, as a connected poll leaves it.
fn online(endpoint: &mut Endpoint) {
    endpoint.live_mut().status = ConnectionStatus::Connected;
}

/// The time a list of `endpoint`'s reading is asked for its ages at: a minute
/// after the poll that took it.
fn asked_at(endpoint: &Endpoint) -> u64 {
    endpoint
        .briefing
        .held()
        .expect("the polled reading")
        .observed_at_ms()
        + 60_000
}

#[test]
fn an_endpoints_list_draws_the_roster_this_endpoint_read() {
    let mut endpoint = endpoint_of(
        "local",
        listing(
            "boot-v1",
            7,
            &[
                ("w1:p1", AgentStatus::Working, 4),
                ("w1:p2", AgentStatus::Blocked, 11),
            ],
        ),
    );
    online(&mut endpoint);
    let selection = selecting(&endpoint.briefing, "w1:p2");
    let now_ms = asked_at(&endpoint);

    let list = endpoint.briefing_list(Some(&selection), now_ms);
    // Another endpoint read another snapshot; nothing of it reaches this list.
    let other = endpoint_of(
        "studio",
        listing("boot-v2", 3, &[("w9:p9", AgentStatus::Done, 1)]),
    );
    let theirs = other.briefing_list(None, now_ms);

    match (list, theirs) {
        (
            List::Read {
                ambiguous,
                chosen,
                entries,
                host: _,
                link,
                unidentified,
            },
            List::Read {
                entries: foreign, ..
            },
        ) => {
            assert_eq!((ambiguous, unidentified), (0, 0));
            assert_eq!(link, Link::Current, "the link this endpoint holds answers");
            assert_eq!(chosen, Chosen::Row);
            assert_eq!(
                entries.len(),
                2,
                "one entry per session this endpoint's own reading lists"
            );
            assert_eq!(foreign.len(), 1);
            assert!(
                entries.iter().all(|entry| entry.key() != foreign[0].key()),
                "another endpoint's session is never one of these rows"
            );
            assert_eq!(
                entries
                    .iter()
                    .filter(|entry| entry.chosen())
                    .map(|entry| entry.label())
                    .collect::<Vec<_>>(),
                [Attention::Waiting],
                "the row the person selected is the blocked session they picked"
            );
        }
        _ => panic!("a list with a reading in hand on both endpoints"),
    }
}

#[test]
fn a_link_that_stopped_answering_states_the_list_as_retained() {
    let mut endpoint = endpoint_of(
        "local",
        listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]),
    );
    // The synthetic poll connected. Lose that link without dropping its last reading.
    endpoint.live_mut().status = ConnectionStatus::Disconnected;
    let now_ms = asked_at(&endpoint);
    match endpoint.briefing_list(None, now_ms) {
        List::Read { entries, link, .. } => {
            assert_eq!(link, Link::Retained);
            assert_eq!(
                entries.len(),
                1,
                "the rows it holds are still what the daemon reported"
            );
        }
        List::Unread => panic!("a polled reading is in hand"),
    }

    endpoint.live_mut().status = ConnectionStatus::AwaitingSnapshot;
    assert!(matches!(
        endpoint.briefing_list(None, now_ms),
        List::Read {
            link: Link::Retained,
            ..
        }
    ));
    online(&mut endpoint);
    match endpoint.briefing_list(None, now_ms) {
        List::Read { link, .. } => assert_eq!(
            link,
            Link::Current,
            "the same reading under a link that answers is current"
        ),
        List::Unread => panic!("a polled reading is in hand"),
    }
}

#[test]
fn drawing_a_list_keeps_no_record_and_marks_nothing_read() {
    let mut endpoint = endpoint_of(
        "local",
        listing("boot-v1", 7, &[("w1:p1", AgentStatus::Blocked, 4)]),
    );
    online(&mut endpoint);
    let selection = selecting(&endpoint.briefing, "w1:p1");
    let now_ms = asked_at(&endpoint);

    let list = endpoint.briefing_list(Some(&selection), now_ms);
    let row = selection
        .resolve(&endpoint.briefing)
        .expect("the row it selected");

    assert!(matches!(list, List::Read { .. }));
    assert_eq!(
        endpoint
            .briefing_records
            .detail(row, Failure::Unreported)
            .catchup()
            .changes()
            .len(),
        1,
        "drawing a list reads nothing, so the fact its detail shows is unread"
    );
}
