// ABOUTME: Exercises one session's review marker against the record it measures.
// ABOUTME: Pins explicit marking, arrivals, refused and replaced records, and gaps.
use super::*;

use crate::briefing_history::{History, MAX_EVENTS, Marker, Recorded};
use crate::briefing_observation::{Coverage, Observation, Reading, Report, Source};
use crate::briefing_review::{Marked, Review};

const OBSERVED_AT_MS: u64 = 1_766_016_000_000;
const LAST_SEEN_MS: u64 = OBSERVED_AT_MS - 600_000;
const BOOT: &str = "boot-v1";

fn reported(status: AgentStatus, last_seen_ms: u64) -> Reading {
    Reading::Reported(Report::new(status, last_seen_ms))
}

/// What the source said about one session, read at `observed_at_ms`.
fn observation(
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

/// A record of `count` distinct facts under one daemon boot, oldest first.
fn history_of(boot: &str, count: u64) -> History {
    let mut history = History::new();
    for sequence in 1..=count {
        let fact = observation(
            boot,
            sequence + 6,
            sequence,
            reported(AgentStatus::Working, LAST_SEEN_MS),
            OBSERVED_AT_MS + sequence,
        );
        assert_eq!(history.record(&fact), Recorded::Appended);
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

/// Records `count` more facts under [`BOOT`], each making room by dropping the
/// oldest kept fact once the record is full.
fn record_past_the_ceiling(history: &mut History, count: u64) {
    for sequence in 1..=count {
        let fact = observation(
            BOOT,
            MAX_EVENTS as u64 + 6 + sequence,
            MAX_EVENTS as u64 + sequence,
            reported(AgentStatus::Working, LAST_SEEN_MS),
            OBSERVED_AT_MS + MAX_EVENTS as u64 + sequence,
        );
        assert_eq!(history.record(&fact), Recorded::AfterGap);
    }
}

#[test]
fn a_new_review_has_read_nothing() {
    let history = history_of(BOOT, 3);
    let review = Review::new();
    assert_eq!(review.marker(), Marker::NONE);
    let unread = review.since(&history);
    assert_eq!(unread.events().count(), 3);
    assert!(!unread.gap());
    assert!(!unread.replaced());
    assert!(!unread.is_empty());
    // A record that kept no fact has nothing to add either.
    assert!(review.since(&History::new()).is_empty());
}

#[test]
fn an_explicit_mark_reads_up_to_the_fact_that_was_shown() {
    let history = history_of(BOOT, 3);
    let mut review = Review::new();
    let shown = marker_at(&history, 2);
    assert_eq!(review.mark_reviewed(&history, shown), Marked::Advanced);
    assert_eq!(review.marker(), shown);
    let unread = review.since(&history);
    assert!(!unread.gap());
    assert_eq!(unread.events().count(), 1);
    assert_eq!(
        unread.events().next().expect("the last fact").marker(),
        marker_at(&history, 3)
    );
    // The rest of what was shown reads like the rest of the record.
    assert_eq!(
        review.mark_reviewed(&history, history.latest_marker()),
        Marked::Advanced
    );
    assert!(review.since(&history).is_empty());
}

#[test]
fn a_fact_that_arrives_during_review_stays_unread() {
    let mut history = history_of(BOOT, 2);
    let mut review = Review::new();
    // The detail is open on what this record held at that moment.
    let shown = history.latest_marker();
    let arrival = observation(
        BOOT,
        20,
        3,
        reported(AgentStatus::Blocked, LAST_SEEN_MS + 1_000),
        OBSERVED_AT_MS + 1_000,
    );
    assert_eq!(history.record(&arrival), Recorded::Appended);
    // Marking what the person read does not reach the change they never saw.
    assert_eq!(review.mark_reviewed(&history, shown), Marked::Advanced);
    let unread = review.since(&history);
    assert!(!unread.gap());
    assert_eq!(unread.events().count(), 1);
    assert_eq!(unread.events().next().expect("the arrival").sequence(), 3);
}

#[test]
fn marking_one_session_leaves_the_other_unread() {
    let first_history = history_of(BOOT, 2);
    let second_history = history_of("boot-v2", 2);
    let mut first = Review::new();
    let second = Review::new();
    assert_eq!(
        first.mark_reviewed(&first_history, first_history.latest_marker()),
        Marked::Advanced
    );
    assert!(first.since(&first_history).is_empty());
    // One session's marker says nothing about the row beside it.
    assert_eq!(second.marker(), Marker::NONE);
    assert_eq!(second.since(&second_history).events().count(), 2);
}

#[test]
fn marking_the_same_interval_twice_moves_nothing() {
    let mut history = history_of(BOOT, 2);
    let mut review = Review::new();
    let shown = history.latest_marker();
    assert_eq!(review.mark_reviewed(&history, shown), Marked::Advanced);
    assert_eq!(review.mark_reviewed(&history, shown), Marked::Unchanged);
    // Nor does an older position unread what the marker already covers.
    assert_eq!(
        review.mark_reviewed(&history, marker_at(&history, 1)),
        Marked::Unchanged
    );
    assert_eq!(review.marker(), shown);
    assert!(review.since(&history).is_empty());
    // A duplicate delivery adds no fact, so the same mark stays harmless.
    let duplicate = observation(
        BOOT,
        9,
        2,
        reported(AgentStatus::Working, LAST_SEEN_MS),
        OBSERVED_AT_MS + 5_000,
    );
    assert_eq!(history.record(&duplicate), Recorded::Repeated);
    assert_eq!(
        review.mark_reviewed(&history, history.latest_marker()),
        Marked::Unchanged
    );
    assert!(review.since(&history).is_empty());
}

#[test]
fn a_position_this_record_never_issued_is_refused() {
    let longer = history_of(BOOT, 5);
    let history = history_of(BOOT, 2);
    let mut review = Review::new();
    assert_eq!(
        review.mark_reviewed(&history, longer.latest_marker()),
        Marked::Refused
    );
    assert_eq!(review.marker(), Marker::NONE);
    assert_eq!(review.since(&history).events().count(), 2);
}

#[test]
fn a_mark_at_a_position_another_record_issued_is_refused() {
    // Both records counted to the same place, so the ordinal alone would accept
    // this position and read this record's first fact as shown.
    let other = history_of(BOOT, 3);
    let history = history_of(BOOT, 3);
    let mut review = Review::new();
    assert_eq!(
        review.mark_reviewed(&history, marker_at(&other, 1)),
        Marked::Refused
    );
    assert_eq!(review.marker(), Marker::NONE);
    let unread = review.since(&history);
    assert!(!unread.replaced());
    assert_eq!(unread.events().count(), 3);
}

#[test]
fn a_review_of_another_record_leaves_this_one_whole_unread() {
    let original = history_of(BOOT, 4);
    let mut review = Review::new();
    assert_eq!(
        review.mark_reviewed(&original, marker_at(&original, 3)),
        Marked::Advanced
    );
    // The caller dropped that record and another counted to the same place: the
    // ordinal alone would call this one's first three facts read.
    let replacement = history_of(BOOT, 4);
    let unread = review.since(&replacement);
    assert!(unread.replaced());
    assert!(unread.gap());
    assert_eq!(unread.events().count(), 4);
    // Only a position the replacement issued starts the marker again.
    assert_eq!(
        review.mark_reviewed(&replacement, replacement.latest_marker()),
        Marked::AfterGap
    );
    assert_eq!(review.marker(), replacement.latest_marker());
    assert!(review.since(&replacement).is_empty());
}

#[test]
fn a_replaced_record_lists_every_fact_it_holds() {
    let replaced = history_of(BOOT, 4);
    let mut review = Review::new();
    assert_eq!(
        review.mark_reviewed(&replaced, marker_at(&replaced, 3)),
        Marked::Advanced
    );
    // The caller dropped the record: nothing it counted survives to the new one.
    let replacement = history_of(BOOT, 2);
    let unread = review.since(&replacement);
    assert!(unread.replaced());
    assert!(unread.gap());
    assert_eq!(unread.events().count(), 2);
    // A mark at a position this record did issue starts the marker again, and
    // says the interval it covers includes the replacement's loss.
    assert_eq!(
        review.mark_reviewed(&replacement, marker_at(&replacement, 1)),
        Marked::AfterGap
    );
    assert_eq!(review.marker(), marker_at(&replacement, 1));
    let unread = review.since(&replacement);
    assert!(!unread.replaced());
    assert!(!unread.gap());
    assert_eq!(unread.events().count(), 1);
}

#[test]
fn a_daemon_that_starts_again_leaves_the_interval_lost() {
    let mut history = history_of(BOOT, 2);
    let mut review = Review::new();
    assert_eq!(
        review.mark_reviewed(&history, history.latest_marker()),
        Marked::Advanced
    );
    let restarted = observation(
        "boot-v2",
        1,
        0,
        reported(AgentStatus::Idle, LAST_SEEN_MS),
        OBSERVED_AT_MS + 60_000,
    );
    assert_eq!(history.record(&restarted), Recorded::AfterGap);
    // The marker still points where it did, and the record states what it lost.
    let unread = review.since(&history);
    assert!(unread.gap());
    assert!(!unread.replaced());
    assert_eq!(unread.events().count(), 1);
    assert_eq!(
        review.mark_reviewed(&history, history.latest_marker()),
        Marked::AfterGap
    );
    assert!(review.since(&history).is_empty());
}

#[test]
fn facts_dropped_to_stay_within_the_ceiling_are_stated_as_lost() {
    let mut history = history_of(BOOT, MAX_EVENTS as u64);
    let mut review = Review::new();
    assert_eq!(
        review.mark_reviewed(&history, marker_at(&history, 2)),
        Marked::Advanced
    );
    // Each of three more facts makes room by dropping the oldest, so the
    // positions the marker covers stop being kept above it.
    record_past_the_ceiling(&mut history, 3);
    // The reviewed position survives the facts that issued it being dropped,
    // and the interval it opened is drawn as lost rather than quiet.
    let unread = review.since(&history);
    assert!(unread.gap());
    assert!(!unread.replaced());
    assert_eq!(unread.events().count(), MAX_EVENTS);
    assert_eq!(
        review.mark_reviewed(&history, history.latest_marker()),
        Marked::AfterGap
    );
    assert!(review.since(&history).is_empty());
}

#[test]
fn a_mark_of_a_fact_dropped_for_room_states_the_loss() {
    let mut history = history_of(BOOT, MAX_EVENTS as u64);
    // The person was shown the second fact, and three more facts then made room
    // by dropping the oldest three, that one among them.
    let shown = marker_at(&history, 2);
    record_past_the_ceiling(&mut history, 3);
    let mut review = Review::new();
    // The loss that took the shown fact lies inside the interval the mark
    // covers, so the mark states it rather than reading past it.
    assert_eq!(review.mark_reviewed(&history, shown), Marked::AfterGap);
}

#[test]
fn a_gap_after_the_fact_that_was_shown_stays_unread() {
    let mut history = history_of(BOOT, 1);
    let mut review = Review::new();
    let shown = history.latest_marker();
    let restarted = observation(
        "boot-v2",
        1,
        0,
        reported(AgentStatus::Idle, LAST_SEEN_MS),
        OBSERVED_AT_MS + 60_000,
    );
    assert_eq!(history.record(&restarted), Recorded::AfterGap);
    // The restart lies after the fact that was shown, so no part of the interval
    // this mark covers was lost.
    assert_eq!(review.mark_reviewed(&history, shown), Marked::Advanced);
    // The loss is still stated for the interval nobody has read yet.
    let unread = review.since(&history);
    assert!(unread.gap());
    assert!(!unread.replaced());
    assert_eq!(unread.events().count(), 1);
    assert_eq!(
        review.mark_reviewed(&history, history.latest_marker()),
        Marked::AfterGap
    );
    assert!(review.since(&history).is_empty());
}

#[test]
fn a_restart_after_what_was_shown_does_not_hide_the_drops_before_it() {
    let mut history = history_of(BOOT, MAX_EVENTS as u64);
    // Three more facts drop the oldest three, so the interval from the review's
    // start through the fact that was shown has already lost something.
    record_past_the_ceiling(&mut history, 3);
    let shown = marker_at(&history, 4);
    let restarted = observation(
        "boot-v2",
        1,
        0,
        reported(AgentStatus::Idle, LAST_SEEN_MS),
        OBSERVED_AT_MS + 60_000,
    );
    assert_eq!(history.record(&restarted), Recorded::AfterGap);
    let mut review = Review::new();
    // The restart's own loss comes after what was shown, which must not hide the
    // drops inside the interval the mark covers.
    assert_eq!(review.mark_reviewed(&history, shown), Marked::AfterGap);
}

#[test]
fn a_clock_that_steps_backwards_changes_nothing() {
    let mut history = history_of(BOOT, 2);
    let mut review = Review::new();
    assert_eq!(
        review.mark_reviewed(&history, history.latest_marker()),
        Marked::Advanced
    );
    let reviewed = review.marker();
    let stepped = observation(
        BOOT,
        20,
        3,
        reported(AgentStatus::Blocked, LAST_SEEN_MS - 60_000),
        OBSERVED_AT_MS - 30_000,
    );
    assert_eq!(history.record(&stepped), Recorded::Appended);
    // A review is a position, not a moment, so the stepped time reads nothing
    // and expires nothing.
    assert_eq!(review.marker(), reviewed);
    let unread = review.since(&history);
    assert_eq!(unread.events().count(), 1);
    assert_eq!(
        unread
            .events()
            .next()
            .expect("the stepped fact")
            .observed_at_ms(),
        OBSERVED_AT_MS - 30_000
    );
    assert_eq!(
        review.mark_reviewed(&history, history.latest_marker()),
        Marked::Advanced
    );
    assert!(review.since(&history).is_empty());
}

#[test]
fn only_an_explicit_mark_moves_the_marker() {
    let mut history = history_of(BOOT, 1);
    let mut review = Review::new();
    assert_eq!(
        review.mark_reviewed(&history, history.latest_marker()),
        Marked::Advanced
    );
    let reviewed = review.marker();
    // Showing rows, hiding one or opening the terminal asks the review a
    // question and nothing else.
    for _ in 0..3 {
        let unread = review.since(&history);
        assert!(unread.is_empty());
        assert!(!unread.gap());
    }
    assert_eq!(review.marker(), reviewed);
    // A fact recorded while the detail is open is added to the record, not read.
    let arrival = observation(
        BOOT,
        8,
        2,
        reported(AgentStatus::Idle, LAST_SEEN_MS),
        OBSERVED_AT_MS + 1_000,
    );
    assert_eq!(history.record(&arrival), Recorded::Appended);
    assert_eq!(review.marker(), reviewed);
    assert_eq!(review.since(&history).events().count(), 1);
}
