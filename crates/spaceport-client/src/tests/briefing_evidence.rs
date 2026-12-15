// ABOUTME: Exercises the evidence one Briefing summary may rest on.
// ABOUTME: Pins the identity refusals, every missing interval and both ceilings.
use super::*;

use crate::briefing_evidence::{
    Evidence, Item, Kept, MAX_EVIDENCE, MAX_EVIDENCE_BYTES, Unavailable,
};
use crate::briefing_history::{MAX_BOOT_BYTES, MAX_EVENTS, Marker, Recorded};
use crate::briefing_observation::{Coverage, Observation, Reading, Report, Source};
use crate::briefing_ranges::Refusal;
use crate::briefing_review::{Marked, Review};
use crate::session_key::{ConnectionGeneration, Location, SessionKey};
use std::mem::size_of;

type Key = SessionKey<&'static str, &'static str, &'static str>;
type Owner = Kept<&'static str, &'static str, &'static str>;

const HOST: &str = "host-a";
const BOOT: &str = "boot-v1";
const OTHER_BOOT: &str = "boot-v2";
const PANE: &str = "pane-1";
const OTHER_PANE: &str = "pane-2";
const SESSION: &str = "session-one";
const OTHER_SESSION: &str = "session-two";
const OBSERVED_AT_MS: u64 = 1_766_016_000_000;
const LAST_SEEN_MS: u64 = OBSERVED_AT_MS - 600_000;
const GENERATION: ConnectionGeneration = ConnectionGeneration::new(1);
const NEXT_GENERATION: ConnectionGeneration = ConnectionGeneration::new(2);

/// A daemon boot named the way untrusted text can be: a private path, a shell
/// expansion and a control sequence. A selection carries no boot id, so this is
/// never any part of what a caller renders, sends or words.
const HOSTILE_BOOT: &str = "$(rm -rf ~)/\u{1b}[2J../../.ssh/id_ed25519";

/// One reading of `conversation`, shown in `pane` of `boot` on `host`.
fn shown_in(
    host: &'static str,
    boot: &'static str,
    pane: &'static str,
    conversation: &'static str,
) -> Key {
    let place = Location::herdr(host, boot, pane).expect("a boot and a pane name a place");
    SessionKey::new(place, Some(conversation)).expect("a place names a session")
}

/// One reading of the session these tests follow, in `boot`.
fn key(boot: &'static str) -> Key {
    shown_in(HOST, boot, PANE, SESSION)
}

/// One reading of the same place, with no conversation identified there.
fn unidentified(boot: &'static str) -> Key {
    let place = Location::herdr(HOST, boot, PANE).expect("a boot and a pane name a place");
    SessionKey::new(place, None).expect("a place names a session")
}

/// One reading of a herdr-core terminal, which names no daemon boot.
fn terminal(conversation: &'static str) -> Key {
    SessionKey::new(Location::core(HOST, "terminal-1"), Some(conversation))
        .expect("a conversation names a session")
}

fn reported(status: AgentStatus, last_seen_ms: u64) -> Reading {
    Reading::Reported(Report::new(status, last_seen_ms))
}

/// What the source said about `session`, read under `boot` at
/// `observed_at_ms`.
///
/// The identity and the provenance are supplied apart, so a test can name a
/// reading whose source boot disagrees with the boot its place names, or one
/// about another session entirely.
fn observed_for(
    session: Key,
    boot: &'static str,
    revision: u64,
    sequence: u64,
    reading: Reading,
    observed_at_ms: u64,
) -> Observation<Key, &'static str> {
    Observation::new(
        session,
        Source::new(boot, revision, sequence).expect("a boot id names a daemon"),
        reading,
        observed_at_ms,
        Coverage::Retained,
        None,
    )
    .expect("a reading no later than the report it carries")
}

/// What the source said about the session these tests follow, in `boot`.
fn observed(
    boot: &'static str,
    revision: u64,
    sequence: u64,
    reading: Reading,
    observed_at_ms: u64,
) -> Observation<Key, &'static str> {
    observed_for(key(boot), boot, revision, sequence, reading, observed_at_ms)
}

/// An empty record of the session `key` names, read in [`GENERATION`].
///
/// The record is made for the key it will be asked about, so no test can hand a
/// selection one session's facts and another session's key.
fn owner_for(key: Key) -> Owner {
    Kept::new(key, GENERATION)
}

/// An empty record of the session these tests follow, in `boot`.
fn owner(boot: &'static str) -> Owner {
    owner_for(key(boot))
}

/// Records one reported `status` about `session`, in `boot`, as a new state
/// change read in [`GENERATION`].
fn recorded_in(
    kept: &mut Owner,
    session: Key,
    boot: &'static str,
    status: AgentStatus,
    sequence: u64,
) {
    let fact = observed_for(
        session,
        boot,
        sequence + 6,
        sequence,
        reported(status, LAST_SEEN_MS),
        OBSERVED_AT_MS + sequence,
    );
    let expected = if kept.history().events().len() == MAX_EVENTS {
        Recorded::AfterGap
    } else {
        Recorded::Appended
    };
    assert_eq!(kept.record(&fact, GENERATION), expected);
}

/// Records one reported `status` about the session these tests follow, under
/// [`BOOT`], as a new state change.
fn record(kept: &mut Owner, status: AgentStatus, sequence: u64) {
    recorded_in(kept, key(BOOT), BOOT, status, sequence);
}

/// A record of `count` facts reporting `Working` under `boot`, one per state
/// change. What the observation names is the record's own business; the key it
/// was made with is what decides whose record it is.
fn owner_of_in(boot: &'static str, count: u64) -> Owner {
    let mut kept = owner(boot);
    for sequence in 1..=count {
        recorded_in(&mut kept, key(boot), boot, AgentStatus::Working, sequence);
    }
    kept
}

/// A record of `count` facts reporting `Working` under [`BOOT`].
fn owner_of(count: u64) -> Owner {
    owner_of_in(BOOT, count)
}

/// The position of the `nth` kept fact, counting from one.
fn marker_at(kept: &Owner, nth: usize) -> Marker {
    kept.history()
        .events()
        .nth(nth - 1)
        .expect("a kept fact at that position")
        .marker()
}

/// A review that has marked the `nth` kept fact of `kept` read.
fn reviewed(kept: &Owner, nth: usize) -> Review {
    let mut review = Review::new();
    assert_eq!(
        review.mark_reviewed(kept.history(), marker_at(kept, nth)),
        Marked::Advanced
    );
    review
}

/// What one summary of the session these tests follow may rest on, read again in
/// one connection under [`BOOT`].
fn offered(kept: &Owner, review: &Review) -> Result<Evidence, Unavailable> {
    kept.select(&key(BOOT), GENERATION, review)
}

/// What a record holds: the daemon boot it kept, if any, and the evidence it
/// offers. Captured before a reading is offered, so a refusal can be shown to
/// have changed neither.
fn unchanged(kept: &Owner) -> (Option<String>, Result<Evidence, Unavailable>) {
    (
        kept.history().boot_id().map(str::to_owned),
        offered(kept, &Review::new()),
    )
}

/// A client's word for a status an item reports.
fn status_word(status: AgentStatus) -> &'static str {
    match status {
        AgentStatus::Working => "working",
        AgentStatus::Blocked => "waiting for you",
        AgentStatus::Done => "finished",
        AgentStatus::Idle => "idle",
        AgentStatus::Unknown => "unknown",
    }
}

/// The facts a selection offers, as the typed values a client reads: when this
/// client read the fact, what the source said, and its revision and sequence.
fn cited(evidence: &Evidence) -> Vec<(u64, Reading, u64, u64)> {
    evidence
        .items()
        .iter()
        .map(|item| {
            (
                item.observed_at_ms(),
                item.reading(),
                item.revision(),
                item.sequence(),
            )
        })
        .collect()
}

/// What one client says for an item, as the examples below show it.
fn said(reading: Reading) -> String {
    match reading {
        Reading::Reported(report) => format!("{} reported", status_word(report.status())),
        Reading::Absent { .. } => "no longer listed".to_owned(),
        // A selection never carries one: a stretch read without a fresh answer
        // offers no evidence at all.
        Reading::Offline(_) => "not reachable".to_owned(),
    }
}

/// What one client says for a selection: the deterministic English examples
/// this suite pins for every typed value. The wording is the example's, not the
/// crate's: evidence carries none, and each client localizes its own.
fn english(evidence: &Evidence) -> Vec<String> {
    evidence
        .items()
        .iter()
        .map(|item| {
            format!(
                "{} after {} ms (revision {}, sequence {})",
                said(item.reading()),
                item.observed_at_ms(),
                item.revision(),
                item.sequence(),
            )
        })
        .collect()
}

#[test]
fn every_unread_fact_is_offered_with_the_provenance_that_supports_it() {
    let mut kept = owner(BOOT);
    record(&mut kept, AgentStatus::Working, 1);
    record(&mut kept, AgentStatus::Blocked, 2);
    record(&mut kept, AgentStatus::Done, 3);
    let evidence = offered(&kept, &reviewed(&kept, 1)).expect("three facts, one read");
    assert_eq!(
        cited(&evidence),
        vec![
            (
                OBSERVED_AT_MS + 2,
                reported(AgentStatus::Blocked, LAST_SEEN_MS),
                8,
                2,
            ),
            (
                OBSERVED_AT_MS + 3,
                reported(AgentStatus::Done, LAST_SEEN_MS),
                9,
                3,
            ),
        ]
    );
    assert_eq!(
        english(&evidence),
        vec![
            format!(
                "waiting for you reported after {} ms (revision 8, sequence 2)",
                OBSERVED_AT_MS + 2
            ),
            format!(
                "finished reported after {} ms (revision 9, sequence 3)",
                OBSERVED_AT_MS + 3
            ),
        ]
    );
}

#[test]
fn a_person_who_read_every_fact_leaves_nothing_to_summarize() {
    let kept = owner_of(2);
    let review = reviewed(&kept, 2);
    assert_eq!(offered(&kept, &review), Err(Unavailable::NoFact));
}

#[test]
fn a_record_with_no_fact_offers_nothing() {
    assert_eq!(
        offered(&owner(BOOT), &Review::new()),
        Err(Unavailable::NoFact)
    );
}

#[test]
fn a_record_that_dropped_facts_offers_none() {
    let kept = owner_of(MAX_EVENTS as u64 + 1);
    assert_eq!(offered(&kept, &Review::new()), Err(Unavailable::Lost));
}

#[test]
fn a_record_that_replaced_the_reviewed_one_offers_none() {
    let reviewed_kept = owner_of(3);
    let review = reviewed(&reviewed_kept, 3);
    let fresh = owner_of(2);
    assert_eq!(offered(&fresh, &review), Err(Unavailable::Replaced));
}

#[test]
fn a_stretch_read_without_a_fresh_answer_offers_none() {
    let mut kept = owner(BOOT);
    record(&mut kept, AgentStatus::Working, 1);
    for (sequence, status) in [(2, AgentStatus::Working), (3, AgentStatus::Blocked)] {
        let retained = observed(
            BOOT,
            sequence + 7,
            sequence,
            Reading::Offline(Report::new(status, LAST_SEEN_MS)),
            OBSERVED_AT_MS + sequence,
        );
        assert_eq!(kept.record(&retained, GENERATION), Recorded::Appended);
    }
    // The status a retained report carries did not change anything, so the
    // interval is not observed rather than partly summarized.
    assert_eq!(offered(&kept, &Review::new()), Err(Unavailable::NoAnswer));
}

#[test]
fn the_source_stopping_to_list_the_session_is_evidence() {
    let mut kept = owner(BOOT);
    record(&mut kept, AgentStatus::Working, 1);
    let unlisted = observed(
        BOOT,
        9,
        1,
        Reading::Absent {
            last_seen_ms: Some(LAST_SEEN_MS),
        },
        OBSERVED_AT_MS + 2,
    );
    assert_eq!(kept.record(&unlisted, GENERATION), Recorded::Appended);
    let evidence = offered(&kept, &reviewed(&kept, 1)).expect("one unread fact");
    assert_eq!(
        cited(&evidence),
        vec![(
            OBSERVED_AT_MS + 2,
            Reading::Absent {
                last_seen_ms: Some(LAST_SEEN_MS),
            },
            9,
            1,
        )]
    );
    assert_eq!(
        english(&evidence),
        vec![format!(
            "no longer listed after {} ms (revision 9, sequence 1)",
            OBSERVED_AT_MS + 2
        )]
    );
}

#[test]
fn another_connection_generation_is_refused() {
    let kept = owner_of(1);
    assert_eq!(
        kept.select(&key(BOOT), NEXT_GENERATION, &Review::new()),
        Err(Unavailable::Refused(Refusal::Generation))
    );
}

#[test]
fn another_host_is_refused() {
    let kept = owner_of(1);
    let elsewhere = shown_in("host-b", BOOT, PANE, SESSION);
    assert_eq!(
        kept.select(&elsewhere, GENERATION, &Review::new()),
        Err(Unavailable::Refused(Refusal::Elsewhere))
    );
}

#[test]
fn a_place_that_no_longer_proves_the_conversation_is_refused() {
    let kept = owner_of(1);
    assert_eq!(
        kept.select(&unidentified(BOOT), GENERATION, &Review::new()),
        Err(Unavailable::Refused(Refusal::Conversation))
    );
}

#[test]
fn another_sessions_record_is_refused_before_anything_was_read() {
    // Another conversation in this very pane, and another pane's conversation,
    // both in this record's daemon boot and both kept by a record of their own.
    // A review that has read nothing lists every fact its record keeps, so the
    // pairing is what refuses them: never this session's facts to summarize.
    let other_conversation_key = shown_in(HOST, BOOT, PANE, OTHER_SESSION);
    let mut other_conversation = owner_for(other_conversation_key.clone());
    recorded_in(
        &mut other_conversation,
        other_conversation_key,
        BOOT,
        AgentStatus::Blocked,
        1,
    );
    assert_eq!(
        other_conversation.select(&key(BOOT), GENERATION, &Review::new()),
        Err(Unavailable::Refused(Refusal::Conversation))
    );
    let other_pane_key = shown_in(HOST, BOOT, OTHER_PANE, OTHER_SESSION);
    let mut other_pane = owner_for(other_pane_key.clone());
    recorded_in(
        &mut other_pane,
        other_pane_key,
        BOOT,
        AgentStatus::Blocked,
        1,
    );
    assert_eq!(
        other_pane.select(&key(BOOT), GENERATION, &Review::new()),
        Err(Unavailable::Refused(Refusal::Elsewhere))
    );
}

#[test]
fn a_fact_about_another_host_never_enters_the_record() {
    let mut kept = owner_of(1);
    let before = unchanged(&kept);
    let foreign = observed_for(
        shown_in("host-b", BOOT, PANE, SESSION),
        BOOT,
        8,
        2,
        reported(AgentStatus::Done, LAST_SEEN_MS),
        OBSERVED_AT_MS + 2,
    );
    assert_eq!(kept.record(&foreign, GENERATION), Recorded::Refused);
    assert_eq!(unchanged(&kept), before);
}

#[test]
fn a_fact_about_another_pane_never_enters_the_record() {
    let mut kept = owner_of(1);
    let before = unchanged(&kept);
    let foreign = observed_for(
        shown_in(HOST, BOOT, OTHER_PANE, SESSION),
        BOOT,
        8,
        2,
        reported(AgentStatus::Done, LAST_SEEN_MS),
        OBSERVED_AT_MS + 2,
    );
    assert_eq!(kept.record(&foreign, GENERATION), Recorded::Refused);
    assert_eq!(unchanged(&kept), before);
}

#[test]
fn a_fact_read_in_another_connection_generation_never_enters_the_record() {
    // The same session, read again after the connection restarted: the facts
    // kept before the restart are not joined to a reading the record was not
    // made in.
    let mut kept = owner_of(1);
    let before = unchanged(&kept);
    let later = observed_for(
        key(BOOT),
        BOOT,
        8,
        2,
        reported(AgentStatus::Done, LAST_SEEN_MS),
        OBSERVED_AT_MS + 2,
    );
    assert_eq!(kept.record(&later, NEXT_GENERATION), Recorded::Refused);
    assert_eq!(unchanged(&kept), before);
}

#[test]
fn a_fact_about_another_conversation_never_enters_the_record() {
    let mut kept = owner_of(1);
    let before = unchanged(&kept);
    let foreign = observed_for(
        shown_in(HOST, BOOT, PANE, OTHER_SESSION),
        BOOT,
        8,
        2,
        reported(AgentStatus::Done, LAST_SEEN_MS),
        OBSERVED_AT_MS + 2,
    );
    assert_eq!(kept.record(&foreign, GENERATION), Recorded::Refused);
    assert_eq!(unchanged(&kept), before);
}

#[test]
fn a_fact_about_another_daemon_boot_never_enters_the_record() {
    // The identity names a pane of another boot, and its source names that boot
    // too: what is refused is the session, not the provenance.
    let mut kept = owner_of(1);
    let before = unchanged(&kept);
    let foreign = observed_for(
        key(OTHER_BOOT),
        OTHER_BOOT,
        8,
        2,
        reported(AgentStatus::Done, LAST_SEEN_MS),
        OBSERVED_AT_MS + 2,
    );
    assert_eq!(kept.record(&foreign, GENERATION), Recorded::Refused);
    assert_eq!(unchanged(&kept), before);
}

#[test]
fn a_fact_about_an_unidentified_session_never_enters_the_record() {
    let mut kept = owner_of(1);
    let before = unchanged(&kept);
    let foreign = observed_for(
        unidentified(BOOT),
        BOOT,
        8,
        2,
        reported(AgentStatus::Done, LAST_SEEN_MS),
        OBSERVED_AT_MS + 2,
    );
    assert_eq!(kept.record(&foreign, GENERATION), Recorded::Refused);
    assert_eq!(unchanged(&kept), before);
}

#[test]
fn a_record_of_an_unidentified_session_admits_no_fact() {
    // A record whose own key names no conversation has nothing to offer a
    // summary, so no reading becomes its fact: not another unidentified one,
    // and not one that arrives with a conversation.
    let mut kept = owner_for(unidentified(BOOT));
    for session in [unidentified(BOOT), key(BOOT)] {
        let fact = observed_for(
            session,
            BOOT,
            8,
            2,
            reported(AgentStatus::Done, LAST_SEEN_MS),
            OBSERVED_AT_MS + 2,
        );
        assert_eq!(kept.record(&fact, GENERATION), Recorded::Refused);
    }
    assert_eq!(kept.history().boot_id(), None);
    assert!(kept.history().events().next().is_none());
}

#[test]
fn a_fact_whose_source_names_another_daemon_boot_never_enters_the_record() {
    let mut kept = owner_of(1);
    let before = unchanged(&kept);
    let restarted = observed_for(
        key(BOOT),
        OTHER_BOOT,
        8,
        2,
        reported(AgentStatus::Done, LAST_SEEN_MS),
        OBSERVED_AT_MS + 2,
    );
    assert_eq!(kept.record(&restarted, GENERATION), Recorded::Refused);
    assert_eq!(unchanged(&kept), before);
}

#[test]
fn a_record_never_adopts_a_restart_from_an_empty_state() {
    let mut kept = owner(BOOT);
    let restarted = observed_for(
        key(BOOT),
        OTHER_BOOT,
        7,
        1,
        reported(AgentStatus::Done, LAST_SEEN_MS),
        OBSERVED_AT_MS + 1,
    );
    assert_eq!(kept.record(&restarted, GENERATION), Recorded::Refused);
    assert_eq!(kept.history().boot_id(), None);
    assert!(kept.history().events().next().is_none());
    // Nothing was lost by keeping the restart out, so the session's own first
    // fact is still an append rather than a fact after a lost interval.
    record(&mut kept, AgentStatus::Working, 1);
}

#[test]
fn a_refused_reading_does_not_advance_the_record() {
    let mut kept = owner_of(1);
    let before = unchanged(&kept);
    let foreign = observed_for(
        shown_in(HOST, BOOT, OTHER_PANE, SESSION),
        BOOT,
        9,
        2,
        reported(AgentStatus::Done, LAST_SEEN_MS),
        OBSERVED_AT_MS + 2,
    );
    assert_eq!(kept.record(&foreign, GENERATION), Recorded::Refused);
    assert_eq!(unchanged(&kept), before);
    // The refusal wrote nothing, so this session's next reading is still the
    // next fact rather than one the record had already counted past.
    record(&mut kept, AgentStatus::Blocked, 2);
    assert_eq!(kept.history().events().count(), 2);
}

#[test]
fn a_daemon_boot_name_never_reaches_the_evidence() {
    assert!(
        HOSTILE_BOOT.len() <= MAX_BOOT_BYTES,
        "the record keeps this boot"
    );
    // A record whose daemon names itself in a path, an expansion and a control
    // sequence offers exactly what one with a plain name offers: the boot is
    // compared on the way in and never copied out, so no summary, request or
    // wording of a client can carry it.
    let plain = owner_of_in(BOOT, 2)
        .select(&key(BOOT), GENERATION, &Review::new())
        .expect("two unread facts");
    let hostile = owner_of_in(HOSTILE_BOOT, 2)
        .select(&key(HOSTILE_BOOT), GENERATION, &Review::new())
        .expect("two unread facts");
    assert_eq!(hostile, plain);
}

#[test]
fn a_herdr_core_terminal_has_no_boot_to_compare() {
    let mut kept = owner_for(terminal(SESSION));
    recorded_in(&mut kept, terminal(SESSION), BOOT, AgentStatus::Working, 1);
    let evidence = kept
        .select(&terminal(SESSION), GENERATION, &Review::new())
        .expect("a store's own boot is not this crate's to compare");
    assert_eq!(evidence.items().len(), 1);
}

#[test]
fn a_reading_the_daemon_already_reported_past_never_becomes_evidence() {
    let mut kept = owner(BOOT);
    record(&mut kept, AgentStatus::Working, 3);
    let superseded = observed(
        BOOT,
        2,
        2,
        reported(AgentStatus::Done, LAST_SEEN_MS),
        OBSERVED_AT_MS + 4,
    );
    assert_eq!(kept.record(&superseded, GENERATION), Recorded::Refused);
    let evidence = offered(&kept, &Review::new()).expect("the one fact it kept");
    assert_eq!(
        cited(&evidence),
        vec![(
            OBSERVED_AT_MS + 3,
            reported(AgentStatus::Working, LAST_SEEN_MS),
            9,
            3,
        )]
    );
}

#[test]
fn more_facts_than_a_summary_may_rest_on_offer_none() {
    let at_the_ceiling = owner_of(MAX_EVIDENCE as u64);
    let evidence = offered(&at_the_ceiling, &Review::new()).expect("as many as a summary may cite");
    assert_eq!(evidence.items().len(), MAX_EVIDENCE);
    assert_eq!(
        evidence.items()[MAX_EVIDENCE - 1].observed_at_ms(),
        OBSERVED_AT_MS + MAX_EVIDENCE as u64
    );
    let past_the_ceiling = owner_of(MAX_EVIDENCE as u64 + 1);
    assert_eq!(
        offered(&past_the_ceiling, &Review::new()),
        Err(Unavailable::OverLimit)
    );
}

#[test]
fn no_selection_owns_more_bytes_than_it_may() {
    // A selection carries only its facts, so the count is the ceiling that
    // binds first and a full selection still fits the bytes it may own.
    assert!(
        MAX_EVIDENCE * size_of::<Item>() <= MAX_EVIDENCE_BYTES,
        "a selection at the count ceiling fits the byte ceiling"
    );
    let kept = owner_of(MAX_EVIDENCE as u64);
    let evidence = offered(&kept, &Review::new()).expect("as many as a summary may cite");
    assert!(evidence.items().len() * size_of::<Item>() <= MAX_EVIDENCE_BYTES);
}

#[test]
fn no_name_a_session_is_given_reaches_the_evidence() {
    let plain = owner_of(2);
    let review = Review::new();
    let plain_evidence = plain
        .select(&key(BOOT), GENERATION, &review)
        .expect("two unread facts");
    // A conversation named by a private path, and one named by something a
    // shell would run, select exactly what a plain name selects: a selection
    // carries no name at all.
    for private in ["../../.ssh/id_ed25519", "$(rm -rf ~)"] {
        let named_key = shown_in(HOST, BOOT, PANE, private);
        let mut named = owner_for(named_key.clone());
        recorded_in(&mut named, named_key.clone(), BOOT, AgentStatus::Working, 1);
        recorded_in(&mut named, named_key.clone(), BOOT, AgentStatus::Working, 2);
        let evidence = named
            .select(&named_key, GENERATION, &review)
            .expect("the same facts");
        assert_eq!(evidence, plain_evidence);
    }
}
