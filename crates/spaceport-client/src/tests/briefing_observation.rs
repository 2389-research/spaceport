// ABOUTME: Exercises the shared timestamped observation every client compares.
// ABOUTME: Pins the status-versus-request boundary, missing versus offline, and coverage.
use super::*;
use crate::briefing_observation::{Coverage, Observation, Reading, Report, Source};

const OBSERVED_AT_MS: u64 = 1_766_016_000_000;
const LAST_SEEN_MS: u64 = OBSERVED_AT_MS - 600_000;

fn source_at(revision: u64, sequence: u64) -> Source {
    Source::new("boot-v1", revision, sequence).unwrap()
}

fn source() -> Source {
    source_at(7, 3)
}

fn reported(status: AgentStatus) -> Reading {
    Reading::Reported(Report::new(status, LAST_SEEN_MS))
}

fn observation<R>(coverage: Coverage, request: Option<R>) -> Observation<&'static str, R> {
    Observation::new(
        "session-one",
        source(),
        reported(AgentStatus::Working),
        OBSERVED_AT_MS,
        coverage,
        request,
    )
    .unwrap()
}

/// Stands in for the caller's own session key: this module never looks inside
/// it, so two readings differ when the keys do.
#[derive(Clone, Debug, PartialEq, Eq)]
struct TestKey(&'static str);

#[test]
fn a_blocked_status_is_not_a_structured_request() {
    let blocked = Observation::new(
        "session-one",
        source(),
        reported(AgentStatus::Blocked),
        OBSERVED_AT_MS,
        Coverage::Retained,
        None::<&str>,
    )
    .unwrap();
    assert_eq!(blocked.reading(), &reported(AgentStatus::Blocked));
    assert_eq!(blocked.request(), None);
}

#[test]
fn a_request_the_source_supplied_is_independent_of_the_status() {
    let asked = Observation::new(
        "session-one",
        source(),
        reported(AgentStatus::Idle),
        OBSERVED_AT_MS,
        Coverage::Retained,
        Some("request-one"),
    )
    .unwrap();
    assert_eq!(asked.request(), Some(&"request-one"));
    assert_eq!(asked.reading(), &reported(AgentStatus::Idle));

    let blocked = Observation::new(
        "session-one",
        source(),
        reported(AgentStatus::Blocked),
        OBSERVED_AT_MS,
        Coverage::Retained,
        None::<&str>,
    )
    .unwrap();
    assert_eq!(blocked.request(), None);
}

#[test]
fn an_answering_source_without_the_session_is_not_offline() {
    let absent = Observation::new(
        "session-one",
        source(),
        Reading::Absent {
            last_seen_ms: Some(LAST_SEEN_MS),
        },
        OBSERVED_AT_MS,
        Coverage::Retained,
        None::<&str>,
    )
    .unwrap();
    let offline = Observation::new(
        "session-one",
        source(),
        Reading::Offline(Report::new(AgentStatus::Working, LAST_SEEN_MS)),
        OBSERVED_AT_MS,
        Coverage::Retained,
        None::<&str>,
    )
    .unwrap();
    assert!(matches!(absent.reading(), Reading::Absent { .. }));
    assert!(matches!(offline.reading(), Reading::Offline(_)));
    assert_ne!(absent.reading(), offline.reading());
    // A retained report is not the same observation as one read now.
    assert_ne!(absent, offline);
    assert_eq!(absent.last_seen_ms(), Some(LAST_SEEN_MS));
    assert_eq!(offline.last_seen_ms(), Some(LAST_SEEN_MS));
    assert_eq!(
        offline.reading(),
        &Reading::Offline(Report::new(AgentStatus::Working, LAST_SEEN_MS))
    );
}

#[test]
fn a_session_the_source_never_listed_has_no_last_seen() {
    let absent = Observation::new(
        "session-one",
        source(),
        Reading::Absent { last_seen_ms: None },
        OBSERVED_AT_MS,
        Coverage::Retained,
        None::<&str>,
    )
    .unwrap();
    assert_eq!(absent.last_seen_ms(), None);
}

#[test]
fn a_report_after_the_reading_is_refused() {
    let later = Report::new(AgentStatus::Working, OBSERVED_AT_MS + 1);
    for reading in [
        Reading::Reported(later),
        Reading::Offline(later),
        Reading::Absent {
            last_seen_ms: Some(OBSERVED_AT_MS + 1),
        },
    ] {
        assert_eq!(
            Observation::<&str, ()>::new(
                "session-one",
                source(),
                reading,
                OBSERVED_AT_MS,
                Coverage::Retained,
                None,
            ),
            None
        );
    }
    let exactly = Report::new(AgentStatus::Working, OBSERVED_AT_MS);
    assert!(
        Observation::<&str, ()>::new(
            "session-one",
            source(),
            Reading::Reported(exactly),
            OBSERVED_AT_MS,
            Coverage::Retained,
            None,
        )
        .is_some()
    );
}

#[test]
fn no_retained_coverage_is_a_gap_not_an_empty_change() {
    let retained = observation(Coverage::Retained, None::<&str>);
    let none = observation(Coverage::None, None::<&str>);
    assert_eq!(retained.coverage(), Coverage::Retained);
    assert_eq!(none.coverage(), Coverage::None);
    // Missing coverage changes what a caller may say about the interval, never
    // what the source reported in it.
    assert_eq!(retained.reading(), none.reading());
    assert_eq!(none.request(), None);
}

#[test]
fn a_status_change_adds_nothing_but_the_daemon_status() {
    let working = observation(Coverage::Retained, None::<&str>);
    let blocked = Observation::new(
        "session-one",
        source(),
        reported(AgentStatus::Blocked),
        OBSERVED_AT_MS,
        Coverage::Retained,
        None::<&str>,
    )
    .unwrap();
    assert_ne!(working, blocked);
    assert_eq!(working.coverage(), blocked.coverage());
    assert_eq!(working.request(), blocked.request());
    assert_eq!(working.last_seen_ms(), blocked.last_seen_ms());
    assert_eq!(working.source(), blocked.source());
    assert_eq!(working.observed_at_ms(), blocked.observed_at_ms());
}

#[test]
fn a_source_names_the_reading_and_refuses_an_empty_boot() {
    assert_eq!(Source::new("", 7, 3), None);
    let named = source();
    assert_eq!(named.boot_id(), "boot-v1");
    assert_eq!(named.revision(), 7);
    assert_eq!(named.sequence(), 3);
    let observation = observation(Coverage::Retained, None::<&str>);
    assert_eq!(observation.source(), &named);
    assert_eq!(observation.observed_at_ms(), OBSERVED_AT_MS);
}

#[test]
fn two_readers_compare_identity_reading_and_provenance() {
    let read = |session, source| {
        Observation::new(
            session,
            source,
            reported(AgentStatus::Working),
            OBSERVED_AT_MS,
            Coverage::Retained,
            None::<&str>,
        )
        .unwrap()
    };
    let one = read(TestKey("session-one"), source());
    assert_eq!(one, one.clone());
    assert_eq!(one.session(), &TestKey("session-one"));
    assert_ne!(one, read(TestKey("session-two"), source()));
    assert_ne!(one, read(TestKey("session-one"), source_at(8, 3)));
    assert_ne!(one, read(TestKey("session-one"), source_at(7, 4)));
}
