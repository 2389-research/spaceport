// ABOUTME: Exercises which stretch of one session's retained history a range may read.
// ABOUTME: Pins the identity refusals, both range kinds, every cutoff and the no-answer flag.
// No `use super::*;`: this model reads no other module, so a glob over the shared
// test imports would import nothing and fail the warnings gate.
use crate::briefing_ranges::{Cutoff, Kept, Origin, Range, Refusal, Retained, Window, window};
use crate::session_key::{ConnectionGeneration, Location, SessionKey};

type Key = SessionKey<&'static str, &'static str, &'static str>;

const HOST: &str = "host-a";
const BOOT: &str = "boot-v1";
const PANE: &str = "pane-1";
const SESSION: &str = "session-one";
const FIRST_MS: u64 = 1_766_016_000_000;
const GENERATION: ConnectionGeneration = ConnectionGeneration::new(1);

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

/// One reading of a herdr-core terminal, which names no daemon boot.
fn terminal() -> Key {
    let place = Location::core(HOST, "terminal-1");
    SessionKey::new(place, Some(SESSION)).expect("a place names a session")
}

/// A conversation with no pane of its own.
fn unplaced() -> Key {
    SessionKey::new(Location::unplaced(HOST), Some(SESSION))
        .expect("a conversation names a session")
}

/// What a record of `count` facts keeps: one second apart from [`FIRST_MS`],
/// each with a fresh answer.
fn kept(count: usize) -> Vec<Kept> {
    (0..count)
        .map(|index| Kept::new(FIRST_MS + 1_000 * index as u64, true))
        .collect()
}

/// The record one caller holds for the session, under [`BOOT`].
fn retained(origin: Origin, facts: Vec<Kept>) -> Retained {
    Retained::new(Some(BOOT), origin, facts).expect("one boot's facts, oldest first")
}

/// The newest `facts` kept facts.
fn newest(facts: usize) -> Range {
    Range::Newest { facts }
}

/// Every kept fact read at or after `from_ms`.
fn since(from_ms: u64) -> Range {
    Range::Since { from_ms }
}

/// What `range` may read from `record`, when `recorded` was read in the first
/// connection and `live` in the connection that started `read_now` times.
fn read_for(
    recorded: &Key,
    live: &Key,
    read_now: ConnectionGeneration,
    record: Option<&Retained>,
    range: Range,
) -> Result<Window, Refusal> {
    window(recorded, GENERATION, live, read_now, record, range)
}

/// What `range` may read from `record`, recorded and re-read in one connection.
fn read(record: &Retained, range: Range) -> Window {
    read_for(&key(BOOT), &key(BOOT), GENERATION, Some(record), range)
        .expect("one connection still reads the session it recorded")
}

/// The stretch a window covers, as its caller would slice its own record.
fn stretch(answer: &Window) -> (usize, usize) {
    (answer.start(), answer.end())
}

#[test]
fn newest_range_reads_the_newest_kept_facts() {
    let record = retained(Origin::First, kept(5));
    let answer = read(&record, newest(2));
    assert_eq!(stretch(&answer), (3, 5));
    assert!(!answer.is_empty());
    assert_eq!(answer.cutoff(), None);
    assert!(!answer.has_no_answer());
    assert_eq!(answer.boot(), Some(BOOT));
}

#[test]
fn newest_range_that_fills_the_record_states_no_cutoff() {
    let record = retained(Origin::Evicted, kept(3));
    let answer = read(&record, newest(3));
    assert_eq!(stretch(&answer), (0, 3));
    assert_eq!(answer.cutoff(), None);
}

#[test]
fn newest_range_past_the_record_states_why_the_record_starts_there() {
    for (origin, cutoff) in [
        (Origin::First, Cutoff::Unobserved),
        (Origin::Evicted, Cutoff::Evicted),
        (Origin::Restarted, Cutoff::Restarted),
    ] {
        let record = retained(origin, kept(3));
        let answer = read(&record, newest(40));
        assert_eq!(stretch(&answer), (0, 3), "{origin:?}");
        assert_eq!(answer.cutoff(), Some(cutoff), "{origin:?}");
    }
}

#[test]
fn since_range_reads_facts_read_from_that_time() {
    let record = retained(Origin::First, kept(4));
    let answer = read(&record, since(FIRST_MS + 1_000));
    assert_eq!(stretch(&answer), (1, 4));
    assert_eq!(answer.cutoff(), None);
}

#[test]
fn since_range_at_the_oldest_kept_fact_of_an_evicted_record_states_eviction() {
    let record = retained(Origin::Evicted, kept(4));
    let answer = read(&record, since(FIRST_MS));
    assert_eq!(stretch(&answer), (0, 4));
    assert_eq!(answer.cutoff(), Some(Cutoff::Evicted));
}

#[test]
fn since_range_at_the_oldest_kept_fact_covers_a_record_that_began_there() {
    for origin in [Origin::First, Origin::Restarted] {
        let record = retained(origin, kept(4));
        let answer = read(&record, since(FIRST_MS));
        assert_eq!(stretch(&answer), (0, 4), "{origin:?}");
        assert_eq!(answer.cutoff(), None, "{origin:?}");
    }
}

#[test]
fn since_range_at_the_oldest_of_two_facts_sharing_one_time_states_eviction() {
    let record = retained(
        Origin::Evicted,
        vec![
            Kept::new(FIRST_MS, true),
            Kept::new(FIRST_MS, false),
            Kept::new(FIRST_MS + 1_000, true),
        ],
    );
    let answer = read(&record, since(FIRST_MS));
    assert_eq!(stretch(&answer), (0, 3));
    assert_eq!(answer.cutoff(), Some(Cutoff::Evicted));
    assert_eq!(answer.boot(), Some(BOOT));
}

#[test]
fn since_range_before_the_record_states_why_the_record_starts_there() {
    for (origin, cutoff) in [
        (Origin::First, Cutoff::Unobserved),
        (Origin::Evicted, Cutoff::Evicted),
        (Origin::Restarted, Cutoff::Restarted),
    ] {
        let record = retained(origin, kept(2));
        let answer = read(&record, since(FIRST_MS - 60_000));
        assert_eq!(stretch(&answer), (0, 2), "{origin:?}");
        assert_eq!(answer.cutoff(), Some(cutoff), "{origin:?}");
    }
}

#[test]
fn since_range_between_two_kept_facts_starts_at_the_later_one() {
    let record = retained(Origin::First, kept(4));
    let answer = read(&record, since(FIRST_MS + 1_500));
    assert_eq!(stretch(&answer), (2, 4));
    assert_eq!(answer.cutoff(), None);
}

#[test]
fn since_range_at_the_newest_kept_fact_still_keeps_it() {
    let record = retained(Origin::Evicted, kept(3));
    let answer = read(&record, since(FIRST_MS + 2_000));
    assert_eq!(stretch(&answer), (2, 3));
    assert!(!answer.is_empty());
    assert_eq!(answer.cutoff(), None);
}

#[test]
fn since_range_after_the_newest_fact_is_empty_without_a_cutoff() {
    let record = retained(Origin::Evicted, kept(2));
    let answer = read(&record, since(FIRST_MS + 600_000));
    assert_eq!(stretch(&answer), (2, 2));
    assert!(answer.is_empty());
    assert_eq!(answer.cutoff(), None);
}

#[test]
fn a_search_with_nothing_retained_states_no_record() {
    let answer = read_for(&key(BOOT), &key(BOOT), GENERATION, None, newest(5))
        .expect("the same session, with no record kept");
    assert!(answer.is_empty());
    assert_eq!(answer.cutoff(), Some(Cutoff::NoRecord));
    assert_eq!(answer.boot(), None);
}

#[test]
fn an_empty_record_states_no_record_for_its_own_boot() {
    let record = retained(Origin::Restarted, Vec::new());
    let answer = read(&record, since(FIRST_MS));
    assert!(answer.is_empty());
    assert_eq!(answer.cutoff(), Some(Cutoff::NoRecord));
    assert_eq!(answer.boot(), Some(BOOT));
}

#[test]
fn an_empty_record_under_another_boot_is_refused_before_it_states_no_record() {
    let record = retained(Origin::Restarted, Vec::new());
    let live = key("boot-v2");
    let refusal = read_for(&live, &live, GENERATION, Some(&record), since(FIRST_MS));
    assert_eq!(refusal.err(), Some(Refusal::Boot));
}

#[test]
fn a_range_that_asks_for_no_fact_is_refused() {
    let record = retained(Origin::First, kept(2));
    let with_record = read_for(&key(BOOT), &key(BOOT), GENERATION, Some(&record), newest(0));
    assert_eq!(with_record.err(), Some(Refusal::EmptyRange));
    let without_record = read_for(&key(BOOT), &key(BOOT), GENERATION, None, newest(0));
    assert_eq!(without_record.err(), Some(Refusal::EmptyRange));
}

#[test]
fn another_connection_generation_is_refused() {
    let record = retained(Origin::First, kept(2));
    let refusal = read_for(
        &key(BOOT),
        &key(BOOT),
        ConnectionGeneration::new(2),
        Some(&record),
        newest(2),
    );
    assert_eq!(refusal.err(), Some(Refusal::Generation));
}

#[test]
fn another_place_is_refused() {
    let record = retained(Origin::First, kept(2));
    let elsewhere = shown_in(HOST, BOOT, "pane-2", SESSION);
    let refusal = read_for(&key(BOOT), &elsewhere, GENERATION, Some(&record), newest(2));
    assert_eq!(refusal.err(), Some(Refusal::Elsewhere));
}

#[test]
fn a_replaced_conversation_is_refused() {
    let record = retained(Origin::First, kept(2));
    let replacement = shown_in(HOST, BOOT, PANE, "session-two");
    let refusal = read_for(
        &key(BOOT),
        &replacement,
        GENERATION,
        Some(&record),
        newest(2),
    );
    assert_eq!(refusal.err(), Some(Refusal::Conversation));
}

#[test]
fn a_place_without_a_conversation_is_refused() {
    let record = retained(Origin::First, kept(2));
    let place: Location<&'static str, &'static str> =
        Location::herdr(HOST, BOOT, PANE).expect("a boot and a pane name a place");
    let anonymous: Key = SessionKey::new(place, None).expect("a place names a session");
    let refusal = read_for(&anonymous, &anonymous, GENERATION, Some(&record), newest(2));
    assert_eq!(refusal.err(), Some(Refusal::Conversation));
}

#[test]
fn facts_from_another_daemon_boot_are_refused() {
    let record = retained(Origin::First, kept(2));
    let live = key("boot-v2");
    let refusal = read_for(&live, &live, GENERATION, Some(&record), newest(2));
    assert_eq!(refusal.err(), Some(Refusal::Boot));
}

#[test]
fn a_place_that_names_no_boot_is_not_compared() {
    let record = retained(Origin::First, kept(2));
    let core = terminal();
    let answer = read_for(&core, &core, GENERATION, Some(&record), newest(2))
        .expect("a herdr-core terminal names no daemon boot");
    assert_eq!(stretch(&answer), (0, 2));
    assert_eq!(answer.boot(), Some(BOOT));
    let conversation = unplaced();
    let answer = read_for(
        &conversation,
        &conversation,
        GENERATION,
        Some(&record),
        newest(1),
    )
    .expect("a conversation with no pane names no daemon boot");
    assert_eq!(stretch(&answer), (1, 2));
}

#[test]
fn a_stretch_read_without_a_fresh_answer_is_stated() {
    let mut facts = kept(4);
    facts[2] = Kept::new(FIRST_MS + 2_000, false);
    let record = retained(Origin::First, facts);
    let covers_it = read(&record, newest(2));
    assert_eq!(stretch(&covers_it), (2, 4));
    assert!(covers_it.has_no_answer());
    let skips_it = read(&record, newest(1));
    assert_eq!(stretch(&skips_it), (3, 4));
    assert!(!skips_it.has_no_answer());
}

#[test]
fn facts_out_of_order_are_refused() {
    let mut facts = kept(3);
    facts.swap(0, 2);
    assert!(Retained::new(Some(BOOT), Origin::First, facts).is_none());
}

#[test]
fn a_newest_fact_older_than_the_one_before_it_is_refused() {
    let facts = vec![
        Kept::new(FIRST_MS, true),
        Kept::new(FIRST_MS + 2_000, true),
        Kept::new(FIRST_MS + 1_000, true),
    ];
    assert!(Retained::new(Some(BOOT), Origin::First, facts).is_none());
}

#[test]
fn two_facts_may_share_one_time() {
    let record = Retained::new(
        Some(BOOT),
        Origin::First,
        vec![Kept::new(FIRST_MS, true), Kept::new(FIRST_MS, true)],
    );
    assert!(record.is_some());
}

#[test]
fn an_empty_boot_id_names_no_daemon() {
    assert!(Retained::new(Some(""), Origin::First, kept(1)).is_none());
    assert!(Retained::new(None, Origin::First, kept(1)).is_some());
}
