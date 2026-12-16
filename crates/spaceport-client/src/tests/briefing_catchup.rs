// ABOUTME: Exercises one session's catch-up: label, times, changes and unknowns.
// ABOUTME: Pins that an empty, replaced, unread or unkept stretch never reads as quiet.
use super::*;

use crate::briefing_attention::{Attention, Failure};
use crate::briefing_catchup::{Catchup, Change, Unknown};
use crate::briefing_history::{History, MAX_BOOT_BYTES, MAX_EVENTS, Marker, Recorded};
use crate::briefing_observation::{Coverage, Observation, Reading, Report, Source};
use crate::briefing_review::{Marked, Review};

const OBSERVED_AT_MS: u64 = 1_766_016_000_000;
const LAST_SEEN_MS: u64 = OBSERVED_AT_MS - 600_000;
const BOOT: &str = "boot-v1";

fn reported(status: AgentStatus, last_seen_ms: u64) -> Reading {
    Reading::Reported(Report::new(status, last_seen_ms))
}

/// What the source said about one session, read at `observed_at_ms`.
fn observed(
    boot: &str,
    revision: u64,
    sequence: u64,
    reading: Reading,
    observed_at_ms: u64,
) -> Observation<&'static str, &'static str> {
    Observation::new(
        "session-one",
        Source::new(boot, revision, sequence).expect("a boot id names a daemon"),
        reading,
        observed_at_ms,
        Coverage::Retained,
        None,
    )
    .expect("a reading no later than the report it carries")
}

/// The source reporting `status` as the session's state change `sequence`, read
/// at `OBSERVED_AT_MS + sequence`.
fn reported_at(status: AgentStatus, sequence: u64) -> Observation<&'static str, &'static str> {
    observed(
        BOOT,
        sequence + 6,
        sequence,
        reported(status, LAST_SEEN_MS),
        OBSERVED_AT_MS + sequence,
    )
}

/// The source not answering, keeping `status` as its last report, read from
/// snapshot `revision` at state change `sequence`.
fn retained_at(
    status: AgentStatus,
    revision: u64,
    sequence: u64,
) -> Observation<&'static str, &'static str> {
    observed(
        BOOT,
        revision,
        sequence,
        Reading::Offline(Report::new(status, LAST_SEEN_MS)),
        OBSERVED_AT_MS + sequence,
    )
}

/// Records one reported `status` as a new state change.
fn record(history: &mut History, status: AgentStatus, sequence: u64) {
    let fact = reported_at(status, sequence);
    let expected = if history.events().len() == MAX_EVENTS {
        Recorded::AfterGap
    } else {
        Recorded::Appended
    };
    assert_eq!(history.record(&fact), expected);
}

/// A record of `count` facts reporting `Working`, one per state change.
fn history_of(count: u64) -> History {
    let mut history = History::new();
    for sequence in 1..=count {
        record(&mut history, AgentStatus::Working, sequence);
    }
    history
}

/// The position of the `nth` kept fact, counting from one.
fn marker_at(history: &History, nth: usize) -> Marker {
    history
        .events()
        .nth(nth - 1)
        .expect("a kept fact at that position")
        .marker()
}

fn listed_changes(catchup: &Catchup) -> Vec<Change> {
    catchup.changes().to_vec()
}

fn listed_unknowns(catchup: &Catchup) -> Vec<Unknown> {
    catchup.unknown().to_vec()
}

/// A client's word for a label, as the examples below show it.
fn label_word(label: Attention) -> &'static str {
    match label {
        Attention::Working => "working",
        Attention::Waiting => "waiting for you",
        Attention::Finished => "finished",
        Attention::Idle => "idle",
        Attention::Failed => "failed",
        Attention::Unknown => "status unknown",
        Attention::Offline => "not reachable",
        Attention::Absent => "not listed",
    }
}

/// A client's word for a status a change reports.
fn status_word(status: AgentStatus) -> &'static str {
    match status {
        AgentStatus::Working => "working",
        AgentStatus::Blocked => "waiting for you",
        AgentStatus::Done => "finished",
        AgentStatus::Idle => "idle",
        AgentStatus::Unknown => "unknown",
    }
}

/// What one client says for a catch-up: the deterministic English examples this
/// suite pins for every typed value, in the order a client lists them. The
/// wording is the example's, not the crate's: a catch-up carries none, and each
/// client localizes its own.
fn english(catchup: &Catchup) -> Vec<String> {
    let mut lines = vec![
        format!("status: {}", label_word(catchup.label())),
        match catchup.last_seen_ms() {
            Some(last_seen_ms) => format!("last reported {last_seen_ms} ms"),
            None => "never reported".to_owned(),
        },
    ];
    for change in catchup.changes() {
        lines.push(match *change {
            Change::Status {
                observed_at_ms,
                status,
            } => format!(
                "changed to {} after {observed_at_ms} ms",
                status_word(status)
            ),
            Change::Unlisted { observed_at_ms } => {
                format!("no longer listed after {observed_at_ms} ms")
            }
        });
    }
    for unknown in catchup.unknown() {
        lines.push(
            match *unknown {
                Unknown::NoRecord => "nothing has been kept about this session yet",
                Unknown::Replaced => "the record this was measured against is gone",
                Unknown::Lost => "part of that time was not kept",
                Unknown::NoAnswer => "part of that time was read without a fresh answer",
                Unknown::Unrecorded => "the newest reading is not in the record",
            }
            .to_owned(),
        );
    }
    if catchup.is_quiet() {
        lines.push("nothing changed since you last checked".to_owned());
    }
    lines
}

#[test]
fn a_reviewed_session_with_nothing_new_is_quiet() {
    let history = history_of(1);
    let mut review = Review::new();
    let shown = marker_at(&history, 1);
    assert_eq!(review.mark_reviewed(&history, shown), Marked::Advanced);
    let catchup = Catchup::of(
        &reported_at(AgentStatus::Working, 1),
        &history,
        &review,
        Failure::Unreported,
    );
    assert_eq!(catchup.label(), Attention::Working);
    assert_eq!(catchup.observed_at_ms(), OBSERVED_AT_MS + 1);
    assert_eq!(catchup.last_seen_ms(), Some(LAST_SEEN_MS));
    assert!(listed_changes(&catchup).is_empty());
    assert!(listed_unknowns(&catchup).is_empty());
    assert!(catchup.is_quiet());
    assert_eq!(
        english(&catchup),
        vec![
            "status: working".to_owned(),
            format!("last reported {LAST_SEEN_MS} ms"),
            "nothing changed since you last checked".to_owned(),
        ]
    );
}

#[test]
fn an_empty_record_never_reads_as_nothing_happened() {
    let catchup = Catchup::of(
        &reported_at(AgentStatus::Working, 1),
        &History::new(),
        &Review::new(),
        Failure::Unreported,
    );
    assert_eq!(catchup.label(), Attention::Working);
    assert!(listed_changes(&catchup).is_empty());
    assert_eq!(listed_unknowns(&catchup), vec![Unknown::NoRecord]);
    assert!(!catchup.is_quiet());
    assert_eq!(
        english(&catchup),
        vec![
            "status: working".to_owned(),
            format!("last reported {LAST_SEEN_MS} ms"),
            "nothing has been kept about this session yet".to_owned(),
        ]
    );
}

#[test]
fn an_empty_record_read_without_a_fresh_answer_states_both_reasons() {
    let retained = retained_at(AgentStatus::Working, 9, 1);
    let catchup = Catchup::of(
        &retained,
        &History::new(),
        &Review::new(),
        Failure::Unreported,
    );
    assert_eq!(catchup.label(), Attention::Offline);
    assert!(listed_changes(&catchup).is_empty());
    // Nothing was ever kept, and the one reading there was carried no fresh
    // answer: both are reasons, and neither is a quiet interval.
    assert_eq!(
        listed_unknowns(&catchup),
        vec![Unknown::NoRecord, Unknown::NoAnswer]
    );
    assert!(!catchup.is_quiet());
    assert_eq!(
        english(&catchup),
        vec![
            "status: not reachable".to_owned(),
            format!("last reported {LAST_SEEN_MS} ms"),
            "nothing has been kept about this session yet".to_owned(),
            "part of that time was read without a fresh answer".to_owned(),
        ]
    );
}

#[test]
fn facts_after_the_reviewed_ones_are_the_changes_in_order() {
    let mut history = History::new();
    record(&mut history, AgentStatus::Working, 1);
    record(&mut history, AgentStatus::Blocked, 2);
    record(&mut history, AgentStatus::Done, 3);
    let mut review = Review::new();
    let shown = marker_at(&history, 1);
    assert_eq!(review.mark_reviewed(&history, shown), Marked::Advanced);
    let catchup = Catchup::of(
        &reported_at(AgentStatus::Done, 3),
        &history,
        &review,
        Failure::Unreported,
    );
    assert_eq!(catchup.label(), Attention::Finished);
    assert_eq!(
        listed_changes(&catchup),
        vec![
            Change::Status {
                observed_at_ms: OBSERVED_AT_MS + 2,
                status: AgentStatus::Blocked,
            },
            Change::Status {
                observed_at_ms: OBSERVED_AT_MS + 3,
                status: AgentStatus::Done,
            },
        ]
    );
    assert!(listed_unknowns(&catchup).is_empty());
    assert!(!catchup.is_quiet());
    assert_eq!(
        english(&catchup),
        vec![
            "status: finished".to_owned(),
            format!("last reported {LAST_SEEN_MS} ms"),
            format!("changed to waiting for you after {} ms", OBSERVED_AT_MS + 2),
            format!("changed to finished after {} ms", OBSERVED_AT_MS + 3),
        ]
    );
}

#[test]
fn a_reported_failure_is_the_label_and_never_a_change() {
    let mut history = History::new();
    record(&mut history, AgentStatus::Working, 1);
    record(&mut history, AgentStatus::Done, 2);
    let review = Review::new();
    let reported_failure = Catchup::of(
        &reported_at(AgentStatus::Done, 2),
        &history,
        &review,
        Failure::Reported,
    );
    assert_eq!(reported_failure.label(), Attention::Failed);
    // The label is the one thing a reported failure replaces: what was read,
    // and when, stays what it was.
    assert_eq!(
        listed_changes(&reported_failure),
        vec![
            Change::Status {
                observed_at_ms: OBSERVED_AT_MS + 1,
                status: AgentStatus::Working,
            },
            Change::Status {
                observed_at_ms: OBSERVED_AT_MS + 2,
                status: AgentStatus::Done,
            },
        ]
    );
    let unreported = Catchup::of(
        &reported_at(AgentStatus::Done, 2),
        &history,
        &review,
        Failure::Unreported,
    );
    assert_eq!(unreported.label(), Attention::Finished);
    assert_eq!(
        listed_changes(&unreported),
        listed_changes(&reported_failure)
    );
}

#[test]
fn a_record_that_dropped_facts_states_the_lost_interval() {
    let history = history_of(MAX_EVENTS as u64 + 1);
    let catchup = Catchup::of(
        &reported_at(AgentStatus::Working, MAX_EVENTS as u64 + 1),
        &history,
        &Review::new(),
        Failure::Unreported,
    );
    assert_eq!(listed_unknowns(&catchup), vec![Unknown::Lost]);
    assert!(!catchup.is_quiet());
    // The record lists what it still keeps, oldest first: the dropped fact is
    // the interval, not a row a client could draw.
    assert_eq!(catchup.changes().len(), MAX_EVENTS);
    assert_eq!(
        catchup.changes()[0],
        Change::Status {
            observed_at_ms: OBSERVED_AT_MS + 2,
            status: AgentStatus::Working,
        }
    );
    assert_eq!(
        english(&catchup).last().map(String::as_str),
        Some("part of that time was not kept")
    );
}

#[test]
fn a_record_that_replaced_the_reviewed_one_lists_every_fact_as_unread() {
    let reviewed = history_of(3);
    let mut review = Review::new();
    let shown = marker_at(&reviewed, 3);
    assert_eq!(review.mark_reviewed(&reviewed, shown), Marked::Advanced);
    let fresh = history_of(2);
    let catchup = Catchup::of(
        &reported_at(AgentStatus::Working, 2),
        &fresh,
        &review,
        Failure::Unreported,
    );
    assert_eq!(listed_unknowns(&catchup), vec![Unknown::Replaced]);
    assert_eq!(catchup.changes().len(), 2);
    assert!(!catchup.is_quiet());
    assert_eq!(
        english(&catchup),
        vec![
            "status: working".to_owned(),
            format!("last reported {LAST_SEEN_MS} ms"),
            format!("changed to working after {} ms", OBSERVED_AT_MS + 1),
            format!("changed to working after {} ms", OBSERVED_AT_MS + 2),
            "the record this was measured against is gone".to_owned(),
        ]
    );
}

#[test]
fn a_stretch_read_without_a_fresh_answer_is_unknown_not_quiet() {
    let mut history = History::new();
    record(&mut history, AgentStatus::Working, 1);
    let retained = observed(
        BOOT,
        9,
        2,
        Reading::Offline(Report::new(AgentStatus::Working, LAST_SEEN_MS)),
        OBSERVED_AT_MS + 2,
    );
    assert_eq!(history.record(&retained), Recorded::Appended);
    let catchup = Catchup::of(&retained, &history, &Review::new(), Failure::Unreported);
    assert_eq!(catchup.label(), Attention::Offline);
    assert_eq!(
        listed_changes(&catchup),
        vec![Change::Status {
            observed_at_ms: OBSERVED_AT_MS + 1,
            status: AgentStatus::Working,
        }]
    );
    // The retained status it carries did not change anything; the fact is that
    // the stretch was not observed.
    assert_eq!(listed_unknowns(&catchup), vec![Unknown::NoAnswer]);
    assert!(!catchup.is_quiet());
}

#[test]
fn a_source_that_stopped_listing_the_session_is_a_change() {
    let mut history = History::new();
    record(&mut history, AgentStatus::Working, 1);
    let unlisted = observed(
        BOOT,
        9,
        1,
        Reading::Absent {
            last_seen_ms: Some(LAST_SEEN_MS),
        },
        OBSERVED_AT_MS + 2,
    );
    assert_eq!(history.record(&unlisted), Recorded::Appended);
    let catchup = Catchup::of(&unlisted, &history, &Review::new(), Failure::Unreported);
    assert_eq!(catchup.label(), Attention::Absent);
    assert_eq!(catchup.last_seen_ms(), Some(LAST_SEEN_MS));
    assert_eq!(
        listed_changes(&catchup),
        vec![
            Change::Status {
                observed_at_ms: OBSERVED_AT_MS + 1,
                status: AgentStatus::Working,
            },
            Change::Unlisted {
                observed_at_ms: OBSERVED_AT_MS + 2,
            },
        ]
    );
    assert!(listed_unknowns(&catchup).is_empty());
    assert_eq!(
        english(&catchup),
        vec![
            "status: not listed".to_owned(),
            format!("last reported {LAST_SEEN_MS} ms"),
            format!("changed to working after {} ms", OBSERVED_AT_MS + 1),
            format!("no longer listed after {} ms", OBSERVED_AT_MS + 2),
        ]
    );
}

#[test]
fn a_session_the_source_never_reported_has_no_last_observation() {
    let never = observed(
        BOOT,
        9,
        0,
        Reading::Absent { last_seen_ms: None },
        OBSERVED_AT_MS,
    );
    let catchup = Catchup::of(&never, &History::new(), &Review::new(), Failure::Unreported);
    assert_eq!(catchup.label(), Attention::Absent);
    assert_eq!(catchup.last_seen_ms(), None);
    assert_eq!(listed_unknowns(&catchup), vec![Unknown::NoRecord]);
    assert_eq!(
        english(&catchup),
        vec![
            "status: not listed".to_owned(),
            "never reported".to_owned(),
            "nothing has been kept about this session yet".to_owned(),
        ]
    );
}

#[test]
fn two_unknown_reasons_are_listed_in_one_order() {
    let reviewed = history_of(3);
    let mut review = Review::new();
    let shown = marker_at(&reviewed, 3);
    assert_eq!(review.mark_reviewed(&reviewed, shown), Marked::Advanced);
    let mut fresh = History::new();
    record(&mut fresh, AgentStatus::Working, 1);
    let retained = observed(
        BOOT,
        9,
        2,
        Reading::Offline(Report::new(AgentStatus::Working, LAST_SEEN_MS)),
        OBSERVED_AT_MS + 2,
    );
    assert_eq!(fresh.record(&retained), Recorded::Appended);
    let catchup = Catchup::of(&retained, &fresh, &review, Failure::Unreported);
    assert_eq!(
        listed_unknowns(&catchup),
        vec![Unknown::Replaced, Unknown::NoAnswer]
    );
}

#[test]
fn a_reason_is_listed_once_however_many_stretches_it_covers() {
    let mut history = History::new();
    record(&mut history, AgentStatus::Working, 1);
    for (sequence, status) in [(2, AgentStatus::Working), (3, AgentStatus::Blocked)] {
        let retained = observed(
            BOOT,
            sequence + 7,
            sequence,
            Reading::Offline(Report::new(status, LAST_SEEN_MS)),
            OBSERVED_AT_MS + sequence,
        );
        assert_eq!(history.record(&retained), Recorded::Appended);
    }
    let catchup = Catchup::of(
        &reported_at(AgentStatus::Blocked, 3),
        &history,
        &Review::new(),
        Failure::Unreported,
    );
    // Two stretches read without a fresh answer are one reason, stated once,
    // and the fresh reading that closed them is not a fact the record holds.
    assert_eq!(
        listed_unknowns(&catchup),
        vec![Unknown::NoAnswer, Unknown::Unrecorded]
    );
    assert_eq!(catchup.changes().len(), 1);
}

#[test]
fn every_status_is_its_own_label_and_its_own_word() {
    for (status, label, word) in [
        (AgentStatus::Working, Attention::Working, "working"),
        (AgentStatus::Blocked, Attention::Waiting, "waiting for you"),
        (AgentStatus::Done, Attention::Finished, "finished"),
        (AgentStatus::Idle, Attention::Idle, "idle"),
        (AgentStatus::Unknown, Attention::Unknown, "status unknown"),
    ] {
        let catchup = Catchup::of(
            &reported_at(status, 1),
            &History::new(),
            &Review::new(),
            Failure::Unreported,
        );
        assert_eq!(catchup.label(), label);
        assert_eq!(english(&catchup)[0], format!("status: {word}"));
    }
}

#[test]
fn a_reviewed_stretch_without_a_fresh_answer_is_never_quiet() {
    let mut history = History::new();
    record(&mut history, AgentStatus::Working, 1);
    let retained = retained_at(AgentStatus::Working, 9, 2);
    assert_eq!(history.record(&retained), Recorded::Appended);
    let mut review = Review::new();
    let shown = marker_at(&history, 2);
    assert_eq!(review.mark_reviewed(&history, shown), Marked::Advanced);
    let catchup = Catchup::of(&retained, &history, &review, Failure::Unreported);
    // The reviewed fact is the retained report itself: nothing arrived after
    // the review, and the latest reading still read no fresh answer.
    assert_eq!(catchup.label(), Attention::Offline);
    assert!(listed_changes(&catchup).is_empty());
    assert_eq!(listed_unknowns(&catchup), vec![Unknown::NoAnswer]);
    assert!(!catchup.is_quiet());
}

#[test]
fn a_newer_reading_the_record_has_not_kept_is_never_quiet() {
    let mut history = History::new();
    record(&mut history, AgentStatus::Working, 1);
    let mut review = Review::new();
    let shown = marker_at(&history, 1);
    assert_eq!(review.mark_reviewed(&history, shown), Marked::Advanced);
    // The agent waits for the person at its next state change, and this client
    // read that before it recorded it.
    let waiting = reported_at(AgentStatus::Blocked, 2);
    let unrecorded = Catchup::of(&waiting, &history, &review, Failure::Unreported);
    assert_eq!(unrecorded.label(), Attention::Waiting);
    assert!(listed_changes(&unrecorded).is_empty());
    assert_eq!(listed_unknowns(&unrecorded), vec![Unknown::Unrecorded]);
    assert!(!unrecorded.is_quiet());
    // Recording the reading is what lets the record answer for it; the person
    // then sees it as the change it is.
    assert_eq!(history.record(&waiting), Recorded::Appended);
    let recorded = Catchup::of(&waiting, &history, &review, Failure::Unreported);
    assert_eq!(
        listed_changes(&recorded),
        vec![Change::Status {
            observed_at_ms: OBSERVED_AT_MS + 2,
            status: AgentStatus::Blocked,
        }]
    );
    assert!(recorded.unknown().is_empty());
}

#[test]
fn a_new_state_change_under_the_same_status_is_never_quiet() {
    let mut history = History::new();
    record(&mut history, AgentStatus::Working, 1);
    let mut review = Review::new();
    let shown = marker_at(&history, 1);
    assert_eq!(review.mark_reviewed(&history, shown), Marked::Advanced);
    // The daemon moved the agent on to another state change that reports the
    // same status: that is a different fact, not the one the record keeps.
    let moved_on = reported_at(AgentStatus::Working, 2);
    let catchup = Catchup::of(&moved_on, &history, &review, Failure::Unreported);
    assert_eq!(catchup.label(), Attention::Working);
    assert!(listed_changes(&catchup).is_empty());
    assert_eq!(listed_unknowns(&catchup), vec![Unknown::Unrecorded]);
    assert!(!catchup.is_quiet());
}

#[test]
fn a_reading_repeated_at_a_newer_revision_is_still_quiet() {
    let mut history = History::new();
    record(&mut history, AgentStatus::Working, 1);
    let mut review = Review::new();
    let shown = marker_at(&history, 1);
    assert_eq!(review.mark_reviewed(&history, shown), Marked::Advanced);
    // The same state change, read again from a later snapshot after the source
    // reported the session more recently.
    let again = observed(
        BOOT,
        11,
        1,
        reported(AgentStatus::Working, LAST_SEEN_MS + 1),
        OBSERVED_AT_MS + 6,
    );
    assert_eq!(history.record(&again), Recorded::Repeated);
    let catchup = Catchup::of(&again, &history, &review, Failure::Unreported);
    assert_eq!(catchup.last_seen_ms(), Some(LAST_SEEN_MS + 1));
    assert!(listed_changes(&catchup).is_empty());
    assert!(listed_unknowns(&catchup).is_empty());
    assert!(catchup.is_quiet());
}

#[test]
fn a_stale_reading_the_record_refused_is_never_quiet() {
    let mut history = History::new();
    record(&mut history, AgentStatus::Working, 1);
    record(&mut history, AgentStatus::Blocked, 2);
    let mut review = Review::new();
    let shown = marker_at(&history, 2);
    assert_eq!(review.mark_reviewed(&history, shown), Marked::Advanced);
    // An older snapshot's reading arrives after the record already holds the
    // state change it is behind, so nothing of it is kept.
    let stale = reported_at(AgentStatus::Working, 1);
    assert_eq!(history.record(&stale), Recorded::Refused);
    let catchup = Catchup::of(&stale, &history, &review, Failure::Unreported);
    assert_eq!(catchup.label(), Attention::Working);
    assert!(listed_changes(&catchup).is_empty());
    assert_eq!(listed_unknowns(&catchup), vec![Unknown::Unrecorded]);
    assert!(!catchup.is_quiet());
}

#[test]
fn a_reading_behind_the_newest_accepted_revision_is_never_quiet() {
    let mut history = History::new();
    record(&mut history, AgentStatus::Working, 1);
    let mut review = Review::new();
    let shown = marker_at(&history, 1);
    assert_eq!(review.mark_reviewed(&history, shown), Marked::Advanced);
    // The same status at the same state change, read again from a later
    // snapshot: the record keeps no second fact but counts revision 9 as
    // reached.
    let again = observed(
        BOOT,
        9,
        1,
        reported(AgentStatus::Working, LAST_SEEN_MS),
        OBSERVED_AT_MS + 2,
    );
    assert_eq!(history.record(&again), Recorded::Repeated);
    let quiet = Catchup::of(&again, &history, &review, Failure::Unreported);
    assert!(quiet.is_quiet());
    // Snapshot 8 says the same thing, and the newest fact alone would read it as
    // reachable: only the revision the record accepted shows it was already
    // reported past.
    let behind = observed(
        BOOT,
        8,
        1,
        reported(AgentStatus::Working, LAST_SEEN_MS),
        OBSERVED_AT_MS + 3,
    );
    assert_eq!(history.record(&behind), Recorded::Refused);
    let catchup = Catchup::of(&behind, &history, &review, Failure::Unreported);
    assert_eq!(catchup.label(), Attention::Working);
    assert!(listed_changes(&catchup).is_empty());
    assert_eq!(listed_unknowns(&catchup), vec![Unknown::Unrecorded]);
    assert!(!catchup.is_quiet());
}

#[test]
fn a_reading_under_a_boot_the_record_cannot_keep_is_never_quiet() {
    let mut history = History::new();
    record(&mut history, AgentStatus::Working, 1);
    let mut review = Review::new();
    let shown = marker_at(&history, 1);
    assert_eq!(review.mark_reviewed(&history, shown), Marked::Advanced);
    // A daemon that names itself in more than a record may keep is one no fact
    // here can be compared against, so the reading is kept out.
    let long_boot = "b".repeat(MAX_BOOT_BYTES + 1);
    let unrecordable = observed(
        &long_boot,
        12,
        1,
        reported(AgentStatus::Blocked, LAST_SEEN_MS),
        OBSERVED_AT_MS + 4,
    );
    assert_eq!(history.record(&unrecordable), Recorded::Refused);
    let catchup = Catchup::of(&unrecordable, &history, &review, Failure::Unreported);
    assert_eq!(catchup.label(), Attention::Waiting);
    assert!(listed_changes(&catchup).is_empty());
    assert_eq!(listed_unknowns(&catchup), vec![Unknown::Unrecorded]);
    assert!(!catchup.is_quiet());
}

#[test]
fn a_restarted_daemon_is_never_quiet_over_the_old_record() {
    let mut history = History::new();
    record(&mut history, AgentStatus::Working, 1);
    let mut review = Review::new();
    let shown = marker_at(&history, 1);
    assert_eq!(review.mark_reviewed(&history, shown), Marked::Advanced);
    // The daemon started again, so its sequence counts from the new boot's
    // start and nothing the old record holds is about this reading.
    let restarted = observed(
        "boot-v2",
        1,
        1,
        reported(AgentStatus::Working, LAST_SEEN_MS),
        OBSERVED_AT_MS + 3,
    );
    let before = Catchup::of(&restarted, &history, &review, Failure::Unreported);
    assert!(listed_changes(&before).is_empty());
    assert_eq!(listed_unknowns(&before), vec![Unknown::Unrecorded]);
    assert!(!before.is_quiet());
    // Recording it starts the record again, and states the interval lost.
    assert_eq!(history.record(&restarted), Recorded::AfterGap);
    let after = Catchup::of(&restarted, &history, &review, Failure::Unreported);
    assert_eq!(listed_unknowns(&after), vec![Unknown::Lost]);
    assert!(!after.is_quiet());
}
