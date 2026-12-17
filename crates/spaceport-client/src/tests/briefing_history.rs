// ABOUTME: Exercises one session's bounded record of the changes it observed.
// ABOUTME: Pins its ceilings, its dedup, its lost intervals and refused provenance.
use super::*;

use crate::briefing_history::{
    Event, History, MAX_BOOT_BYTES, MAX_EVENTS, MAX_OWNED_BYTES, Marker, Recorded, Standing,
};
use crate::briefing_observation::{Coverage, Observation, Reading, Report, Source};
use std::mem::size_of;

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

/// The session working, read at the time these tests start from.
fn working(boot: &str, revision: u64, sequence: u64) -> Observation<&'static str, &'static str> {
    observation(
        boot,
        revision,
        sequence,
        reported(AgentStatus::Working, LAST_SEEN_MS),
        OBSERVED_AT_MS,
    )
}

/// The state-change sequence of each kept fact, which names a fact within one
/// boot.
fn sequences(history: &History) -> Vec<u64> {
    history.events().map(Event::sequence).collect()
}

/// A record of `count` distinct facts under one daemon boot, oldest first.
fn history_of(count: u64) -> History {
    let mut history = History::new();
    for sequence in 1..=count {
        let fact = observation(
            BOOT,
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

/// The status of each kept fact, in the order the record lists them; a session
/// the source did not list has none.
fn statuses(history: &History) -> Vec<Option<AgentStatus>> {
    history
        .events()
        .map(|event| match event.reading() {
            Reading::Reported(report) | Reading::Offline(report) => Some(report.status()),
            Reading::Absent { .. } => None,
        })
        .collect()
}

#[test]
fn a_first_report_is_kept_with_its_time_and_provenance() {
    let mut history = History::new();
    assert_eq!(history.record(&working(BOOT, 7, 3)), Recorded::Appended);
    let kept = history.latest().expect("one fact");
    assert_eq!(kept.marker(), history.latest_marker());
    assert_eq!(kept.observed_at_ms(), OBSERVED_AT_MS);
    assert_eq!(kept.revision(), 7);
    assert_eq!(kept.sequence(), 3);
    assert_eq!(kept.reading(), reported(AgentStatus::Working, LAST_SEEN_MS));
    assert_eq!(history.boot_id(), Some(BOOT));
    assert_eq!(history.events().count(), 1);
    assert!(!history.since(Marker::NONE).gap());
}

#[test]
fn the_same_report_read_again_adds_nothing() {
    let mut history = History::new();
    history.record(&working(BOOT, 7, 3));
    // A poll at a newer snapshot says what the record already ends with.
    let polled = observation(
        BOOT,
        8,
        3,
        reported(AgentStatus::Working, LAST_SEEN_MS),
        OBSERVED_AT_MS + 5_000,
    );
    assert_eq!(history.record(&polled), Recorded::Repeated);
    // A report the daemon refreshed says it too: the newer last-seen time
    // belongs to this reading, not to a fact the person already saw.
    let refreshed = observation(
        BOOT,
        9,
        3,
        reported(AgentStatus::Working, LAST_SEEN_MS + 60_000),
        OBSERVED_AT_MS + 65_000,
    );
    assert_eq!(history.record(&refreshed), Recorded::Repeated);
    assert_eq!(history.events().count(), 1);
    assert_eq!(
        history.latest().expect("one fact").observed_at_ms(),
        OBSERVED_AT_MS
    );
    assert!(!history.since(Marker::NONE).gap());
}

#[test]
fn a_repeated_poll_still_counts_the_revision_it_carried() {
    let mut history = History::new();
    assert_eq!(history.record(&working(BOOT, 7, 3)), Recorded::Appended);
    // The status and its state change are unchanged, so no fact is added; the
    // revision the poll carried is still one the daemon has reported at.
    assert_eq!(history.record(&working(BOOT, 9, 3)), Recorded::Repeated);
    assert_eq!(history.latest().expect("one fact").revision(), 7);
    let stale = observation(
        BOOT,
        8,
        3,
        Reading::Absent {
            last_seen_ms: Some(LAST_SEEN_MS),
        },
        OBSERVED_AT_MS + 1_000,
    );
    // A session the source listed as absent carries no state change of its own
    // to compare, so only the revision says this reading is one it counted past.
    assert_eq!(history.record(&stale), Recorded::Refused);
    assert_eq!(statuses(&history), [Some(AgentStatus::Working)]);
    // Refusing it loses nothing: the interval was never reported as missed.
    assert!(!history.since(Marker::NONE).gap());
}

#[test]
fn a_new_boot_does_not_inherit_the_revision_the_old_one_reached() {
    let mut history = History::new();
    assert_eq!(history.record(&working(BOOT, 20, 3)), Recorded::Appended);
    assert_eq!(history.record(&working(BOOT, 21, 3)), Recorded::Repeated);
    // A daemon that started again counts its revisions from its own beginning,
    // below the one the boot that is gone reached.
    let restarted = observation(
        "boot-v2",
        1,
        0,
        reported(AgentStatus::Idle, LAST_SEEN_MS),
        OBSERVED_AT_MS + 60_000,
    );
    assert_eq!(history.record(&restarted), Recorded::AfterGap);
    assert_eq!(statuses(&history), [Some(AgentStatus::Idle)]);
}

#[test]
fn a_state_change_is_listed_in_the_order_it_was_read() {
    let mut history = History::new();
    history.record(&working(BOOT, 7, 3));
    let seen = history.latest_marker();
    let blocked = observation(
        BOOT,
        9,
        4,
        reported(AgentStatus::Blocked, LAST_SEEN_MS + 1_000),
        OBSERVED_AT_MS + 1_000,
    );
    assert_eq!(history.record(&blocked), Recorded::Appended);
    assert_eq!(sequences(&history), [3, 4]);
    assert_eq!(
        statuses(&history),
        [Some(AgentStatus::Working), Some(AgentStatus::Blocked)]
    );
    let since = history.since(seen);
    assert!(!since.gap());
    assert_eq!(since.events().count(), 1);
    assert_eq!(
        since.events().next().expect("the blocked fact").sequence(),
        4
    );
    // Everything shown up to the newest fact leaves nothing to list.
    assert_eq!(history.since(history.latest_marker()).events().count(), 0);
}

#[test]
fn neither_a_request_nor_its_wording_is_kept() {
    let mut history = History::new();
    let request = "appoint a reviewer for the release checklist ".repeat(64);
    let asked = Observation::new(
        "session-one",
        Source::new(BOOT, 7, 3).expect("a boot id names a daemon"),
        reported(AgentStatus::Blocked, LAST_SEEN_MS),
        OBSERVED_AT_MS,
        Coverage::Retained,
        Some(request.as_str()),
    )
    .expect("a reading no later than the report it carries");
    assert_eq!(history.record(&asked), Recorded::Appended);
    // The record owns its boot id and one slot per fact, and no byte of the
    // request that came with it.
    assert_eq!(history.owned_bytes(), BOOT.len() + size_of::<Event>());
    assert_eq!(
        history.latest().expect("one fact").reading(),
        reported(AgentStatus::Blocked, LAST_SEEN_MS)
    );
    assert!(history.owned_bytes() <= MAX_OWNED_BYTES);
}

#[test]
fn a_full_record_drops_the_oldest_fact_and_marks_the_interval_lost() {
    let mut history = History::new();
    for sequence in 1..=MAX_EVENTS as u64 {
        let fact = observation(
            BOOT,
            sequence + 6,
            sequence,
            reported(AgentStatus::Working, LAST_SEEN_MS),
            OBSERVED_AT_MS + sequence,
        );
        assert_eq!(history.record(&fact), Recorded::Appended);
    }
    let seen = history.latest_marker();
    assert_eq!(history.events().count(), MAX_EVENTS);
    // One more fact has to make room for itself.
    let overflow = observation(
        BOOT,
        MAX_EVENTS as u64 + 7,
        MAX_EVENTS as u64 + 1,
        reported(AgentStatus::Working, LAST_SEEN_MS),
        OBSERVED_AT_MS + MAX_EVENTS as u64 + 1,
    );
    assert_eq!(history.record(&overflow), Recorded::AfterGap);
    assert_eq!(history.events().count(), MAX_EVENTS);
    assert_eq!(
        sequences(&history),
        (2..=MAX_EVENTS as u64 + 1).collect::<Vec<_>>()
    );
    // A person who had shown everything keeps an intact interval; one who had
    // shown nothing is told the first fact is gone rather than nothing happened.
    assert!(!history.since(seen).gap());
    assert_eq!(history.since(seen).events().count(), 1);
    assert!(history.since(Marker::NONE).gap());
    assert!(!history.since(history.latest_marker()).gap());
    assert!(history.owned_bytes() <= MAX_OWNED_BYTES);
}

#[test]
fn another_daemon_boot_starts_the_record_again() {
    let mut history = History::new();
    history.record(&working(BOOT, 7, 3));
    history.record(&observation(
        BOOT,
        9,
        4,
        reported(AgentStatus::Blocked, LAST_SEEN_MS),
        OBSERVED_AT_MS + 1_000,
    ));
    let seen = history.latest_marker();
    let restarted = observation(
        "boot-v2",
        1,
        0,
        reported(AgentStatus::Idle, LAST_SEEN_MS),
        OBSERVED_AT_MS + 60_000,
    );
    assert_eq!(history.record(&restarted), Recorded::AfterGap);
    assert_eq!(history.boot_id(), Some("boot-v2"));
    // What the daemon that is gone reported is not restated under the new one.
    assert_eq!(statuses(&history), [Some(AgentStatus::Idle)]);
    assert_ne!(history.latest_marker(), seen);
    assert_eq!(
        history.latest_marker(),
        history.latest().expect("one fact").marker()
    );
    assert!(history.since(seen).gap());
    assert!(!history.since(history.latest_marker()).gap());
}

#[test]
fn a_boot_id_past_the_cap_is_refused() {
    let longest = "b".repeat(MAX_BOOT_BYTES);
    let mut history = History::new();
    assert_eq!(history.record(&working(&longest, 7, 3)), Recorded::Appended);
    assert_eq!(history.boot_id(), Some(longest.as_str()));

    let mut refused = History::new();
    let too_long = "b".repeat(MAX_BOOT_BYTES + 1);
    assert_eq!(refused.record(&working(&too_long, 7, 3)), Recorded::Refused);
    assert_eq!(refused.boot_id(), None);
    assert_eq!(refused.events().count(), 0);
    assert_eq!(refused.owned_bytes(), 0);
    // Refusing the id does not pretend an interval was lost.
    assert!(!refused.since(Marker::NONE).gap());
}

#[test]
fn a_reading_the_daemon_counted_past_is_refused() {
    let mut history = History::new();
    history.record(&working(BOOT, 9, 3));
    let older_revision = observation(
        BOOT,
        8,
        3,
        reported(AgentStatus::Blocked, LAST_SEEN_MS),
        OBSERVED_AT_MS + 1_000,
    );
    assert_eq!(history.record(&older_revision), Recorded::Refused);
    let older_sequence = observation(
        BOOT,
        9,
        2,
        reported(AgentStatus::Blocked, LAST_SEEN_MS),
        OBSERVED_AT_MS + 2_000,
    );
    assert_eq!(history.record(&older_sequence), Recorded::Refused);
    // A reading the daemon had already reported past carries no interval that
    // was missed.
    assert_eq!(history.events().count(), 1);
    assert!(!history.since(Marker::NONE).gap());
    assert_eq!(history.latest().expect("one fact").sequence(), 3);
}

#[test]
fn a_session_the_source_stopped_listing_is_one_fact_while_it_stays_absent() {
    let mut history = History::new();
    history.record(&working(BOOT, 9, 3));
    let absent = observation(
        BOOT,
        10,
        0,
        Reading::Absent {
            last_seen_ms: Some(LAST_SEEN_MS),
        },
        OBSERVED_AT_MS + 1_000,
    );
    // An absent reading has no state-change sequence of its own, so the 0 it
    // carries is not a rewind.
    assert_eq!(history.record(&absent), Recorded::Appended);
    let still_absent = observation(
        BOOT,
        12,
        0,
        Reading::Absent { last_seen_ms: None },
        OBSERVED_AT_MS + 2_000,
    );
    assert_eq!(history.record(&still_absent), Recorded::Repeated);
    assert_eq!(history.events().count(), 2);
    let listed_again = observation(
        BOOT,
        13,
        4,
        reported(AgentStatus::Idle, LAST_SEEN_MS + 3_000),
        OBSERVED_AT_MS + 3_000,
    );
    assert_eq!(history.record(&listed_again), Recorded::Appended);
    assert_eq!(history.events().count(), 3);
    assert_eq!(
        statuses(&history),
        [Some(AgentStatus::Working), None, Some(AgentStatus::Idle)]
    );
}

#[test]
fn a_retained_report_is_not_the_fresh_one_it_carries() {
    let mut history = History::new();
    history.record(&working(BOOT, 9, 3));
    let retained = observation(
        BOOT,
        9,
        3,
        Reading::Offline(Report::new(AgentStatus::Working, LAST_SEEN_MS)),
        OBSERVED_AT_MS + 1_000,
    );
    assert_eq!(history.record(&retained), Recorded::Appended);
    assert_eq!(history.events().count(), 2);
    assert_eq!(
        history.latest().expect("the newest fact").reading(),
        Reading::Offline(Report::new(AgentStatus::Working, LAST_SEEN_MS))
    );
}

#[test]
fn a_marker_from_another_record_past_this_records_newest_lists_every_fact() {
    let longer = history_of(4);
    let mut shorter = History::new();
    shorter.record(&working(BOOT, 7, 1));
    let asked = shorter.since(longer.latest_marker());
    assert!(asked.gap());
    assert_eq!(asked.events().count(), 1);
}

#[test]
fn a_marker_from_another_record_is_never_a_position_in_this_one() {
    // The two records counted to the same place, so the ordinal alone would
    // read this record's facts as already shown.
    let first = history_of(3);
    let second = history_of(3);
    let at_the_same_place = second.since(first.latest_marker());
    assert!(at_the_same_place.gap());
    assert_eq!(at_the_same_place.events().count(), 3);
    // Nor does an ordinal below this record's newest name a place here: the
    // facts before it are this record's own and none of them was shown.
    let below = second.since(marker_at(&first, 1));
    assert!(below.gap());
    assert_eq!(below.events().count(), 3);
}

#[test]
fn two_records_of_the_same_readings_issue_different_markers() {
    // A record is not `Clone`, since a copy would count one issuer over two
    // streams. A second record built from the same readings numbers itself, so
    // neither accepts the other's positions.
    let first = history_of(2);
    let second = history_of(2);
    assert_ne!(first.latest_marker(), second.latest_marker());
    let asked_of_first = first.since(second.latest_marker());
    let asked_of_second = second.since(first.latest_marker());
    assert!(asked_of_first.gap());
    assert!(asked_of_second.gap());
    assert_eq!(asked_of_first.events().count(), 2);
    assert_eq!(asked_of_second.events().count(), 2);
}

#[test]
fn a_marker_this_record_issued_still_asks_a_real_question() {
    let history = history_of(3);
    let asked = history.since(marker_at(&history, 1));
    assert!(!asked.gap());
    assert_eq!(asked.events().count(), 2);
}

#[test]
fn a_fresh_record_states_no_gap_and_keeps_nothing() {
    let history = History::new();
    assert_eq!(history.boot_id(), None);
    assert_eq!(history.latest(), None);
    assert_eq!(history.latest_marker(), Marker::NONE);
    assert_eq!(history.events().count(), 0);
    assert_eq!(history.owned_bytes(), 0);
    let since = history.since(Marker::NONE);
    assert_eq!(since.events().count(), 0);
    assert!(!since.gap());
}

#[test]
fn a_clock_that_steps_backwards_does_not_reorder_the_record() {
    let mut history = History::new();
    history.record(&working(BOOT, 7, 3));
    let earlier = observation(
        BOOT,
        9,
        4,
        reported(AgentStatus::Blocked, LAST_SEEN_MS - 60_000),
        OBSERVED_AT_MS - 30_000,
    );
    assert_eq!(history.record(&earlier), Recorded::Appended);
    // Facts stay in the order they were read; a time that stepped is evidence,
    // not an order.
    let times: Vec<u64> = history.events().map(Event::observed_at_ms).collect();
    assert_eq!(times, [OBSERVED_AT_MS, OBSERVED_AT_MS - 30_000]);
}

#[test]
fn two_readings_that_disagree_under_one_state_change_are_both_kept() {
    let mut history = History::new();
    history.record(&working(BOOT, 7, 3));
    let changed = observation(
        BOOT,
        7,
        3,
        reported(AgentStatus::Blocked, LAST_SEEN_MS),
        OBSERVED_AT_MS + 1,
    );
    // A source that changes its answer under one state change is recorded as
    // it was read; the record does not pick a winner.
    assert_eq!(history.record(&changed), Recorded::Appended);
    assert_eq!(
        statuses(&history),
        [Some(AgentStatus::Working), Some(AgentStatus::Blocked)]
    );
    assert!(!history.since(Marker::NONE).gap());
}

#[test]
fn the_ceilings_are_pinned_to_this_record() {
    assert_eq!(MAX_EVENTS, 32);
    assert_eq!(MAX_BOOT_BYTES, 128);
    assert_eq!(MAX_OWNED_BYTES, 4 * 1024);
    // A boot id the cap allows, and the facts the count allows, fit inside the
    // byte ceiling: it is the hard bound, and the count is the one that binds.
    assert!(MAX_BOOT_BYTES + MAX_EVENTS * size_of::<Event>() <= MAX_OWNED_BYTES);
}

#[test]
fn a_position_is_written_and_read_back_as_one_text() {
    let history = history_of(2);
    let newest = history.latest_marker();
    assert_eq!(
        newest.to_string().parse::<Marker>(),
        Ok(newest),
        "the text of a position is the position itself"
    );
    assert_eq!(
        marker_at(&history, 1).to_string().parse::<Marker>(),
        Ok(marker_at(&history, 1)),
        "an older position reads back too"
    );
    assert_eq!(
        Marker::NONE.to_string(),
        "0:0",
        "the start every record shares names no record"
    );
    assert_eq!("0:0".parse::<Marker>(), Ok(Marker::NONE));
}

#[test]
fn text_that_names_no_position_is_refused() {
    let reference = history_of(1);
    let issuer = issuer_of(&reference);
    for invalid in [
        "", ":", "0", "1", "1:", ":1", "1:x", "x:1", "-1:2", "0:5", "1:2:3", " 1:2", "1:2 ",
    ] {
        assert!(invalid.parse::<Marker>().is_err(), "{invalid:?}");
    }
    // The record's own numbering is a position; nothing else about the text is.
    assert_eq!(
        format!("{issuer}:1").parse::<Marker>(),
        Ok(marker_at(&reference, 1))
    );
}

#[test]
fn a_boundary_is_a_place_only_in_the_record_that_issued_it() {
    let history = history_of(3);
    let other = history_of(3);
    assert_eq!(
        history.standing(Marker::NONE),
        Standing::Issued,
        "the start of the stream is every record's own"
    );
    for nth in 1..=3 {
        assert_eq!(history.standing(marker_at(&history, nth)), Standing::Issued);
    }
    assert_eq!(
        history.standing(other.latest_marker()),
        Standing::Elsewhere,
        "two records count from the same first position, and neither accepts the other's"
    );
}

#[test]
fn a_boundary_ahead_of_every_kept_fact_is_a_future_one() {
    let history = history_of(2);
    let ahead = format!("{issuer}:3", issuer = issuer_of(&history))
        .parse::<Marker>()
        .expect("a position this record's numbering could reach");
    assert_eq!(
        history.standing(ahead),
        Standing::Ahead,
        "a fact this record has not observed has no place to mark"
    );
    assert_eq!(
        history.standing(history.latest_marker()),
        Standing::Issued,
        "the newest fact it has observed does"
    );
}

/// The number that names `history` among the records this process made.
fn issuer_of(history: &History) -> String {
    history
        .latest_marker()
        .to_string()
        .split_once(':')
        .expect("a position names its record")
        .0
        .to_owned()
}

#[test]
fn the_byte_ceiling_counts_each_fact_and_the_boot_it_kept() {
    let boot = "b".repeat(MAX_BOOT_BYTES);
    let mut history = History::new();
    for sequence in 1..=MAX_EVENTS as u64 {
        let fact = observation(
            &boot,
            sequence + 6,
            sequence,
            reported(AgentStatus::Working, LAST_SEEN_MS),
            OBSERVED_AT_MS + sequence,
        );
        assert_eq!(history.record(&fact), Recorded::Appended);
    }
    assert_eq!(history.boot_id(), Some(boot.as_str()));
    assert_eq!(history.events().count(), MAX_EVENTS);
    assert_eq!(
        history.owned_bytes(),
        MAX_BOOT_BYTES + MAX_EVENTS * size_of::<Event>()
    );
    assert!(history.owned_bytes() <= MAX_OWNED_BYTES);
}
