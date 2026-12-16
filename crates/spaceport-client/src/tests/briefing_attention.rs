// ABOUTME: Exercises the closed attention label every Briefing reader derives.
// ABOUTME: Pins finished-is-reviewable, reported failure, unknown versus offline and absent.
use super::*;
use crate::{
    briefing_attention::{Attention, Failure, attention},
    briefing_observation::{Coverage, Observation, Reading, Report, Source},
};

const OBSERVED_AT_MS: u64 = 1_766_016_000_000;
const LAST_SEEN_MS: u64 = OBSERVED_AT_MS - 600_000;

fn source() -> Source {
    Source::new("boot-v1", 7, 3).unwrap()
}

fn observation(reading: Reading) -> Observation<&'static str, &'static str> {
    Observation::new(
        "session-one",
        source(),
        reading,
        OBSERVED_AT_MS,
        Coverage::Retained,
        None,
    )
    .unwrap()
}

fn reported(status: AgentStatus) -> Observation<&'static str, &'static str> {
    observation(Reading::Reported(Report::new(status, LAST_SEEN_MS)))
}

fn label(status: AgentStatus) -> Attention {
    attention(&reported(status), Failure::Unreported)
}

#[test]
fn every_daemon_status_gets_its_own_label() {
    let labels = [
        AgentStatus::Working,
        AgentStatus::Blocked,
        AgentStatus::Done,
        AgentStatus::Idle,
        AgentStatus::Unknown,
    ]
    .map(label);
    assert_eq!(
        labels,
        [
            Attention::Working,
            Attention::Waiting,
            Attention::Finished,
            Attention::Idle,
            Attention::Unknown,
        ]
    );
    for (index, one) in labels.iter().enumerate() {
        for other in &labels[index + 1..] {
            assert_ne!(one, other, "{one:?} is only one status's label");
        }
    }
}

#[test]
fn a_done_status_is_finished_work_a_person_can_review() {
    assert_eq!(label(AgentStatus::Done), Attention::Finished);
    for other in [
        Attention::Working,
        Attention::Waiting,
        Attention::Idle,
        Attention::Failed,
        Attention::Unknown,
        Attention::Offline,
        Attention::Absent,
    ] {
        assert_ne!(Attention::Finished, other);
    }
}

#[test]
fn a_reported_failure_is_never_finished_or_working() {
    for status in [
        AgentStatus::Working,
        AgentStatus::Blocked,
        AgentStatus::Done,
        AgentStatus::Idle,
        AgentStatus::Unknown,
    ] {
        let failed = attention(&reported(status), Failure::Reported);
        assert_eq!(failed, Attention::Failed, "{status:?} while failed");
        assert_ne!(failed, Attention::Finished);
        assert_ne!(failed, Attention::Working);
    }
}

#[test]
fn a_reported_failure_reaches_a_session_the_daemon_does_not_know() {
    // A conversation with no pane status has no `Done` to show, so the source's
    // failure is the only word there is, and it is not `Unknown`.
    let unknown = reported(AgentStatus::Unknown);
    assert_eq!(attention(&unknown, Failure::Unreported), Attention::Unknown);
    assert_eq!(attention(&unknown, Failure::Reported), Attention::Failed);
    assert_ne!(attention(&unknown, Failure::Reported), Attention::Offline);
}

#[test]
fn an_unknown_status_is_not_an_offline_reading() {
    assert_eq!(label(AgentStatus::Unknown), Attention::Unknown);
    let offline = observation(Reading::Offline(Report::new(
        AgentStatus::Working,
        LAST_SEEN_MS,
    )));
    assert_eq!(attention(&offline, Failure::Unreported), Attention::Offline);
    // The daemon answered without a status; the reader had no fresh answer at
    // all. The two are never the same row.
    assert_ne!(label(AgentStatus::Unknown), Attention::Offline);
    assert_ne!(
        label(AgentStatus::Unknown),
        attention(&offline, Failure::Unreported)
    );
}

#[test]
fn an_answering_source_without_the_session_is_absent() {
    let never = observation(Reading::Absent { last_seen_ms: None });
    let once = observation(Reading::Absent {
        last_seen_ms: Some(LAST_SEEN_MS),
    });
    assert_eq!(attention(&never, Failure::Unreported), Attention::Absent);
    assert_eq!(attention(&once, Failure::Unreported), Attention::Absent);
    // The time of the last listing stays with the observation, not the label.
    assert_eq!(never.last_seen_ms(), None);
    assert_eq!(once.last_seen_ms(), Some(LAST_SEEN_MS));
    assert_ne!(attention(&once, Failure::Unreported), Attention::Offline);
    assert_ne!(attention(&once, Failure::Unreported), Attention::Unknown);
}

#[test]
fn waiting_is_not_a_request() {
    assert_eq!(label(AgentStatus::Blocked), Attention::Waiting);
    let unasked = reported(AgentStatus::Blocked);
    let asked = Observation::new(
        "session-one",
        source(),
        Reading::Reported(Report::new(AgentStatus::Blocked, LAST_SEEN_MS)),
        OBSERVED_AT_MS,
        Coverage::Retained,
        Some("request-one"),
    )
    .unwrap();
    assert_eq!(unasked.request(), None);
    assert_eq!(asked.request(), Some(&"request-one"));
    // A supplied request belongs to the observation; the label says only that
    // the agent waits, and invents no question when none was supplied.
    assert_eq!(attention(&asked, Failure::Unreported), Attention::Waiting);
    assert_eq!(
        attention(&asked, Failure::Unreported),
        attention(&unasked, Failure::Unreported)
    );
}

#[test]
fn a_reading_with_no_fresh_answer_decides_the_label_alone() {
    let offline = observation(Reading::Offline(Report::new(
        AgentStatus::Done,
        LAST_SEEN_MS,
    )));
    let absent = observation(Reading::Absent {
        last_seen_ms: Some(LAST_SEEN_MS),
    });
    // A retained report and a source's later failure both describe the session
    // as it was; the row still has no fresh answer.
    assert_eq!(attention(&offline, Failure::Unreported), Attention::Offline);
    assert_eq!(attention(&offline, Failure::Reported), Attention::Offline);
    assert_eq!(attention(&absent, Failure::Reported), Attention::Absent);
    // Retained work is not finished work now.
    assert_ne!(
        attention(&offline, Failure::Unreported),
        Attention::Finished
    );
}

#[test]
fn missing_coverage_is_the_observations_not_the_labels() {
    let read = |coverage| {
        Observation::new(
            "session-one",
            source(),
            Reading::Reported(Report::new(AgentStatus::Done, LAST_SEEN_MS)),
            OBSERVED_AT_MS,
            coverage,
            None::<&str>,
        )
        .unwrap()
    };
    let retained = read(Coverage::Retained);
    let gap = read(Coverage::None);
    assert_eq!(retained.coverage(), Coverage::Retained);
    assert_eq!(gap.coverage(), Coverage::None);
    // The gap is what a caller states about the interval. It changes neither
    // the word nor the source's report.
    assert_eq!(attention(&gap, Failure::Unreported), Attention::Finished);
    assert_eq!(
        attention(&retained, Failure::Unreported),
        attention(&gap, Failure::Unreported)
    );
}

#[test]
fn the_label_reads_the_status_not_the_session_or_its_provenance() {
    let one = Observation::new(
        "session-one",
        source(),
        Reading::Reported(Report::new(AgentStatus::Working, LAST_SEEN_MS)),
        OBSERVED_AT_MS,
        Coverage::Retained,
        None::<&str>,
    )
    .unwrap();
    let another = Observation::new(
        "session-two",
        Source::new("boot-v2", 9, 4).unwrap(),
        Reading::Reported(Report::new(AgentStatus::Working, OBSERVED_AT_MS - 1)),
        OBSERVED_AT_MS + 1,
        Coverage::None,
        None::<&str>,
    )
    .unwrap();
    assert_ne!(one, another);
    assert_eq!(
        attention(&one, Failure::Unreported),
        attention(&another, Failure::Unreported)
    );
}
