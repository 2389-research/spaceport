//! What a search of a retained conversation finds, refuses and drops.

use super::{
    Answer, Job, MAX_HITS, MAX_PASSAGES, MAX_RETAINED_BYTES, MAX_TERM_CHARS, Owner, Refused,
    RetainedConversation, Search, Shared, State,
    matching::{EXCERPT_LEAD_CHARS, MAX_EXCERPT_CHARS, excerpt, find, lower},
    scan, take,
};
use spaceport_chat_protocol::{Entry, EntryId, EntryKind, Transcript, TurnEnd, TurnSummary};
use spaceport_client::{
    briefing_ranges::{Cutoff, Origin, Range, Refusal},
    session_key::{ConnectionGeneration, Location, SessionKey},
};
use std::{
    sync::{Arc, Mutex, atomic::AtomicBool},
    thread,
    time::{Duration, Instant},
};

type Key = SessionKey<&'static str, &'static str, &'static str>;
type OwnerOfConversation = Owner<&'static str, &'static str, &'static str>;
type Record = RetainedConversation<&'static str, &'static str, &'static str>;

/// The key one test conversation has: one pane of one daemon boot on one host.
fn key(conversation: &'static str) -> Key {
    let place = Location::herdr("host", "boot", "pane").expect("the fixture names a pane");
    SessionKey::new(place, Some(conversation)).expect("the fixture names a conversation")
}

/// The conversation `conversation`, read in `generation`.
fn owner(conversation: &'static str, generation: u64) -> OwnerOfConversation {
    Owner::new(key(conversation), ConnectionGeneration::new(generation))
}

fn said(id: u64, text: &str) -> Entry {
    Entry {
        id: EntryId(id),
        kind: EntryKind::User {
            text: text.to_owned(),
            files: 0,
        },
    }
}

fn replied(id: u64, text: &str) -> Entry {
    Entry {
        id: EntryId(id),
        kind: EntryKind::Agent {
            text: text.to_owned(),
        },
    }
}

/// A turn's summary, which carries wording a search must never read.
fn turned(id: u64) -> Entry {
    Entry {
        id: EntryId(id),
        kind: EntryKind::Turn(TurnSummary {
            duration_ms: 1_000,
            ended_ms: None,
            end: TurnEnd::Done,
            tokens: None,
        }),
    }
}

fn transcript(entries: Vec<Entry>) -> Transcript {
    Transcript {
        agent: "Claude".to_owned(),
        entries,
        ..Transcript::default()
    }
}

/// The copy one test searches, retained from `entries` for `conversation` and
/// read in generation one.
fn record(conversation: &'static str, entries: Vec<Entry>) -> Record {
    retain(
        owner(conversation, 1),
        Some("boot"),
        Origin::First,
        &transcript(entries),
    )
    .expect("the fixture transcript retains its wording")
}

/// The copy of `transcript` for `owner`, read at one observed time that answered
/// afresh.
fn retain(
    owner: OwnerOfConversation,
    boot: Option<&str>,
    origin: Origin,
    transcript: &Transcript,
) -> Option<Record> {
    RetainedConversation::read(owner, boot, origin, transcript, 1_000, true)
}

/// Polls `search` until it stops searching, and answers what it holds then.
///
/// The search completes on the worker's own answer rather than a wait; the
/// deadline only fails a worker that never answers.
fn settle(
    search: &mut Search<&'static str, &'static str, &'static str>,
    live: &OwnerOfConversation,
) -> State {
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        search.poll(live);
        if !search.is_searching() {
            return search.state().clone();
        }
        assert!(Instant::now() < deadline, "the search never answered");
        thread::yield_now();
    }
}

/// The answer one settled search holds.
fn answer(state: &State) -> &Answer {
    match state {
        State::Found(answer) => answer,
        other => panic!("the ask was not answered: {other:?}"),
    }
}

/// The entries one answer lists, in its own order.
fn entries(state: &State) -> Vec<EntryId> {
    answer(state).hits().iter().map(|hit| hit.entry()).collect()
}

/// Asks one fresh search for `term` over everything `record` retains, and
/// answers what it settled on.
fn search_all(record: &Record, live: &OwnerOfConversation, term: &str) -> State {
    let mut search = Search::default();
    search
        .ask(live, record, Range::Newest { facts: usize::MAX }, term)
        .expect("the ask is answered");
    settle(&mut search, live)
}

/// The slot one search and its worker share, with no ask waiting and no answer
/// waiting.
fn worker_shared() -> Shared {
    Shared {
        answered: Mutex::new(None),
        interrupt: AtomicBool::new(false),
        next: Mutex::new(None),
    }
}

/// One ask as [`Search::ask`] hands it over: everything `record` retains, read
/// for `term`.
fn job(ask: u64, record: &Record, term: &str) -> Job {
    Job {
        ask,
        cutoff: None,
        from: 0,
        needle: lower(term),
        no_answer: false,
        passages: record.passages(),
        to: record.len(),
    }
}

/// Poisons the slot `shared` hands asks through, with a thread that panics while
/// holding it, so no ask can be left for that worker again.
fn poison_ask_slot(shared: &Arc<Shared>) {
    let poisoning = Arc::clone(shared);
    let panicked = thread::spawn(move || {
        let _held = poisoning.next.lock().expect("the slot is not poisoned yet");
        panic!("the ask slot is poisoned deliberately");
    })
    .join();
    assert!(
        panicked.is_err(),
        "the poisoning thread panics holding the slot"
    );
}

#[test]
fn finds_the_entry_a_term_was_written_in() {
    let record = record(
        "conversation",
        vec![said(1, "unrelated"), replied(2, "the beta release")],
    );
    let live = owner("conversation", 1);
    let state = search_all(&record, &live, "beta");
    assert_eq!(entries(&state), vec![EntryId(2)]);
    let hit = &answer(&state).hits()[0];
    assert_eq!((hit.start(), hit.end()), (4, 8));
    assert_eq!(hit.excerpt(), "the beta release");
}

#[test]
fn a_term_matches_whatever_the_case_is() {
    let record = record("conversation", vec![replied(1, "The BETA Release")]);
    let live = owner("conversation", 1);
    assert_eq!(
        entries(&search_all(&record, &live, "beta")),
        vec![EntryId(1)]
    );
    assert_eq!(
        entries(&search_all(&record, &live, "BETA")),
        vec![EntryId(1)]
    );
}

#[test]
fn one_entry_lists_one_hit() {
    let record = record("conversation", vec![said(1, "beta and beta again")]);
    let live = owner("conversation", 1);
    let state = search_all(&record, &live, "beta");
    assert_eq!(entries(&state), vec![EntryId(1)]);
    assert_eq!(answer(&state).hits()[0].start(), 0);
}

#[test]
fn the_newest_range_reads_only_the_newest_passages() {
    let record = record(
        "conversation",
        vec![
            said(1, "beta one"),
            replied(2, "nothing here"),
            said(3, "beta three"),
        ],
    );
    let live = owner("conversation", 1);
    let mut search = Search::default();
    search
        .ask(&live, &record, Range::Newest { facts: 1 }, "beta")
        .expect("the ask is answered");
    assert_eq!(entries(&settle(&mut search, &live)), vec![EntryId(3)]);
}

#[test]
fn a_range_after_everything_retained_is_empty_without_a_cutoff() {
    let record = record("conversation", vec![said(1, "beta")]);
    let live = owner("conversation", 1);
    let mut search = Search::default();
    search
        .ask(&live, &record, Range::Since { from_ms: 1_001 }, "beta")
        .expect("the ask is answered");
    let state = settle(&mut search, &live);
    let answer = answer(&state);
    assert!(answer.is_empty());
    assert_eq!(answer.cutoff(), None);
}

#[test]
fn a_transcript_of_no_wording_keeps_no_passage() {
    let record = record("conversation", vec![turned(1)]);
    assert!(record.is_empty());
    let live = owner("conversation", 1);
    let state = search_all(&record, &live, "beta");
    let answer = answer(&state);
    assert!(answer.is_empty());
    assert_eq!(answer.cutoff(), Some(Cutoff::NoRecord));
}

#[test]
fn a_turn_summary_carries_no_wording_to_search() {
    let record = record("conversation", vec![turned(1), said(2, "beta")]);
    assert_eq!(record.len(), 1);
    let live = owner("conversation", 1);
    assert_eq!(
        entries(&search_all(&record, &live, "beta")),
        vec![EntryId(2)]
    );
}

#[test]
fn a_copy_names_the_daemon_boot_it_was_read_under() {
    let wording = transcript(vec![said(1, "beta")]);
    let placed = retain(
        owner("conversation", 1),
        Some("boot"),
        Origin::First,
        &wording,
    )
    .expect("the fixture transcript retains its wording");
    assert_eq!(placed.boot(), Some("boot"));
    let unplaced = retain(owner("conversation", 1), None, Origin::First, &wording)
        .expect("a conversation with no daemon boot still retains its wording");
    assert_eq!(unplaced.boot(), None);
}

#[test]
fn a_copy_that_dropped_wording_states_the_cutoff() {
    let spoken: Vec<_> = (0..=MAX_PASSAGES as u64)
        .map(|id| said(id, "beta"))
        .collect();
    let record = record("conversation", spoken);
    assert_eq!(record.len(), MAX_PASSAGES);
    let live = owner("conversation", 1);
    let state = search_all(&record, &live, "beta");
    assert_eq!(answer(&state).cutoff(), Some(Cutoff::Evicted));
    // The oldest passage made room, so the wording read begins one past it.
    assert_eq!(entries(&state).first(), Some(&EntryId(1)));
}

#[test]
fn a_truncated_transcript_is_an_evicted_copy() {
    let truncated = Transcript {
        truncated: true,
        ..transcript(vec![said(1, "beta")])
    };
    let record = retain(
        owner("conversation", 1),
        Some("boot"),
        Origin::First,
        &truncated,
    )
    .expect("the fixture transcript retains its wording");
    let live = owner("conversation", 1);
    assert_eq!(
        answer(&search_all(&record, &live, "beta")).cutoff(),
        Some(Cutoff::Evicted)
    );
}

#[test]
fn the_bytes_ceiling_drops_the_oldest_wording() {
    let long = "b".repeat(MAX_RETAINED_BYTES / 2 + 1);
    let record = record(
        "conversation",
        vec![said(1, &long), replied(2, &long), replied(3, "keep me")],
    );
    assert_eq!(record.len(), 2);
    let live = owner("conversation", 1);
    assert_eq!(
        entries(&search_all(&record, &live, "keep")),
        vec![EntryId(3)]
    );
}

#[test]
fn wording_that_fills_the_bytes_ceiling_exactly_is_kept() {
    let half = "b".repeat(MAX_RETAINED_BYTES / 2);
    let record = record("conversation", vec![said(1, &half), replied(2, &half)]);
    assert_eq!(record.len(), 2);
}

#[test]
fn an_oversized_newest_passage_leaves_no_wording_to_search() {
    let oversized = "b".repeat(MAX_RETAINED_BYTES + 1);
    let record = record(
        "conversation",
        vec![said(1, "beta"), replied(2, &oversized)],
    );
    // The newest passage is never cut to fit, so it and every passage older
    // than it are left out rather than bridged over.
    assert!(record.is_empty());
    let live = owner("conversation", 1);
    let state = search_all(&record, &live, "beta");
    assert!(answer(&state).is_empty());
    // An empty answer states a cutoff, so it is never drawn as a search that
    // read the whole stretch and found nothing.
    assert!(answer(&state).cutoff().is_some());
}

#[test]
fn an_oversized_passage_ends_the_copy_at_the_wording_newer_than_it() {
    let oversized = "b".repeat(MAX_RETAINED_BYTES + 1);
    let record = record(
        "conversation",
        vec![
            said(1, "beta oldest"),
            replied(2, &oversized),
            replied(3, "beta newest"),
        ],
    );
    // The wording newer than the passage that did not fit stays, and nothing
    // older than that passage is kept.
    assert_eq!(record.len(), 1);
    let live = owner("conversation", 1);
    let state = search_all(&record, &live, "beta");
    assert_eq!(entries(&state), vec![EntryId(3)]);
    assert_eq!(answer(&state).cutoff(), Some(Cutoff::Evicted));
}

#[test]
fn a_copy_with_no_daemon_boot_is_refused() {
    assert!(
        retain(
            owner("conversation", 1),
            Some(""),
            Origin::First,
            &transcript(vec![said(1, "beta")])
        )
        .is_none()
    );
}

#[test]
fn the_match_ceiling_stops_the_scan() {
    let spoken: Vec<_> = (0..=MAX_HITS as u64).map(|id| said(id, "beta")).collect();
    let record = record("conversation", spoken);
    let live = owner("conversation", 1);
    let state = search_all(&record, &live, "beta");
    let answer = answer(&state);
    assert_eq!(answer.hits().len(), MAX_HITS);
    assert!(answer.is_clipped());
}

#[test]
fn a_later_ask_replaces_the_one_before_it() {
    let record = record("conversation", vec![said(1, "alpha"), replied(2, "beta")]);
    let live = owner("conversation", 1);
    let mut search = Search::default();
    search
        .ask(&live, &record, Range::Newest { facts: usize::MAX }, "alpha")
        .expect("the first ask is answered");
    search
        .ask(&live, &record, Range::Newest { facts: usize::MAX }, "beta")
        .expect("the second ask is answered");
    assert_eq!(entries(&settle(&mut search, &live)), vec![EntryId(2)]);
}

#[test]
fn a_burst_of_asks_is_answered_for_the_newest_term_only() {
    let record = record(
        "conversation",
        vec![said(1, "alpha"), replied(2, "beta"), replied(3, "gamma")],
    );
    let live = owner("conversation", 1);
    let mut search = Search::default();
    for term in ["a", "al", "alp", "alph", "alpha"] {
        search
            .ask(&live, &record, Range::Newest { facts: usize::MAX }, term)
            .expect("each ask is answered");
    }
    // The shorter terms a person typed past are never drawn: the newest term's
    // answer is the one shown.
    assert_eq!(entries(&settle(&mut search, &live)), vec![EntryId(1)]);
}

#[test]
fn the_newest_ask_is_answered_without_a_poll_between_asks() {
    let record = record("conversation", vec![said(1, "alpha"), replied(2, "beta")]);
    let live = owner("conversation", 1);
    let mut search = Search::default();
    search
        .ask(&live, &record, Range::Newest { facts: usize::MAX }, "alpha")
        .expect("the first ask is answered");
    // No poll reads the first ask's answer, so only the newest ask's answer is
    // ever drawn.
    search
        .ask(&live, &record, Range::Newest { facts: usize::MAX }, "beta")
        .expect("the second ask is answered");
    let state = settle(&mut search, &live);
    assert_eq!(entries(&state), vec![EntryId(2)]);
    // The answer the first ask was replaced by never arrives late.
    assert!(!search.poll(&live));
    assert_eq!(entries(search.state()), vec![EntryId(2)]);
}

#[test]
fn a_refused_ask_holds_nothing() {
    let record = record("conversation", vec![said(1, "beta")]);
    let live = owner("conversation", 1);
    let mut search = Search::default();
    search
        .ask(&live, &record, Range::Newest { facts: usize::MAX }, "beta")
        .expect("the first ask is answered");
    settle(&mut search, &live);
    let refused = search.ask(&live, &record, Range::Newest { facts: 0 }, "beta");
    assert_eq!(refused, Err(Refused::Range(Refusal::EmptyRange)));
    assert_eq!(search.state(), &State::Idle);
    assert!(search.answer().is_none());
}

#[test]
fn a_refused_ask_leaves_the_worker_no_ask_to_start() {
    let record = record("conversation", vec![said(1, "beta")]);
    let live = owner("conversation", 1);
    let mut search = Search::default();
    search
        .ask(&live, &record, Range::Newest { facts: usize::MAX }, "beta")
        .expect("the first ask is answered");
    // A term that names no wording replaces the ask still waiting, so nothing
    // of the replaced ask is read or drawn later.
    assert_eq!(
        search.ask(&live, &record, Range::Newest { facts: usize::MAX }, ""),
        Err(Refused::EmptyTerm)
    );
    let worker = search
        .worker
        .as_ref()
        .expect("the first ask started a worker");
    let waiting = worker
        .shared
        .next
        .lock()
        .expect("the slot is not poisoned")
        .is_some();
    assert!(!waiting, "a refused ask leaves the worker nothing to start");
    assert_eq!(search.state(), &State::Idle);
    assert!(!search.poll(&live));
    assert!(!search.poll(&live));
    assert_eq!(search.state(), &State::Idle);
}

#[test]
fn an_ask_a_poisoned_worker_cannot_take_is_never_handed_over() {
    let record = record(
        "conversation",
        vec![said(1, "beta"), replied(2, "beta again")],
    );
    let live = owner("conversation", 1);
    let mut search = Search::default();
    search
        .ask(&live, &record, Range::Newest { facts: usize::MAX }, "beta")
        .expect("the first ask is answered");
    settle(&mut search, &live);
    let shared = Arc::clone(
        &search
            .worker
            .as_ref()
            .expect("the first ask started a worker")
            .shared,
    );
    poison_ask_slot(&shared);
    search
        .ask(&live, &record, Range::Newest { facts: usize::MAX }, "beta")
        .expect("the ask is refused for neither its term nor its range");
    // No scan can read the ask the slot could not take, so the search states no
    // answer at all rather than a search no worker will finish.
    assert_eq!(search.state(), &State::Stopped);
    assert!(!search.is_searching());
    assert!(search.answer().is_none());
    assert!(!search.poll(&live));
    assert_eq!(search.state(), &State::Stopped);
    // The worker that could not take an ask is done with, so a later ask reads on
    // a new one and this search is never left standing at the old.
    search
        .ask(
            &live,
            &record,
            Range::Newest { facts: usize::MAX },
            "beta again",
        )
        .expect("the later ask is answered");
    let fresh = search
        .worker
        .as_ref()
        .expect("the later ask started a worker");
    assert!(!Arc::ptr_eq(&fresh.shared, &shared));
    assert!(search.is_searching());
}

#[test]
fn a_scan_a_newer_ask_interrupted_stops_at_its_next_passage() {
    let record = record(
        "conversation",
        vec![
            said(1, "beta one"),
            replied(2, "beta two"),
            replied(3, "beta three"),
        ],
    );
    let shared = worker_shared();
    // The worker takes the first ask, which clears the flag a replaced scan
    // leaves: the scan below is the one running, and only the newer ask stops it.
    assert!(shared.leave(job(1, &record, "beta")));
    let reading = take(&shared).expect("the first ask waits for the worker");
    // A newer ask arrives while that scan reads its record, which stops it at its
    // next passage instead of reading the rest for a term nobody asks for now.
    assert!(shared.leave(job(2, &record, "beta three")));
    let stopped = scan(&reading, &shared);
    assert!(
        stopped.hits().is_empty(),
        "a replaced scan reads no further passage"
    );
    assert!(!stopped.is_clipped());
    // The ask that replaced it is read next, and answers for its own term.
    let newest = take(&shared).expect("the newest ask waits for the worker");
    assert_eq!(newest.ask, 2);
    let found: Vec<EntryId> = scan(&newest, &shared)
        .hits()
        .iter()
        .map(|hit| hit.entry())
        .collect();
    assert_eq!(found, vec![EntryId(3)]);
}

#[test]
fn a_term_that_names_no_wording_is_refused() {
    let record = record("conversation", vec![said(1, "beta")]);
    let live = owner("conversation", 1);
    let mut search = Search::default();
    assert_eq!(
        search.ask(&live, &record, Range::Newest { facts: 1 }, ""),
        Err(Refused::EmptyTerm)
    );
}

#[test]
fn a_term_past_the_ceiling_is_refused_whole() {
    let record = record("conversation", vec![said(1, "beta")]);
    let live = owner("conversation", 1);
    let mut search = Search::default();
    let term = "b".repeat(MAX_TERM_CHARS + 1);
    assert_eq!(
        search.ask(&live, &record, Range::Newest { facts: 1 }, &term),
        Err(Refused::LongTerm {
            chars: MAX_TERM_CHARS + 1
        })
    );
}

#[test]
fn another_conversations_wording_is_refused() {
    let record = record("conversation", vec![said(1, "beta")]);
    let mut search = Search::default();
    assert_eq!(
        search.ask(
            &owner("replacement", 1),
            &record,
            Range::Newest { facts: usize::MAX },
            "beta"
        ),
        Err(Refused::Range(Refusal::Conversation))
    );
}

#[test]
fn another_host_is_refused() {
    let record = record("conversation", vec![said(1, "beta")]);
    let elsewhere =
        Location::herdr("other-host", "boot", "pane").expect("the fixture names a pane");
    let live = Owner::new(
        SessionKey::new(elsewhere, Some("conversation")).expect("the fixture names a conversation"),
        ConnectionGeneration::new(1),
    );
    let mut search = Search::default();
    assert_eq!(
        search.ask(&live, &record, Range::Newest { facts: usize::MAX }, "beta"),
        Err(Refused::Range(Refusal::Elsewhere))
    );
}

#[test]
fn another_generation_drops_what_the_search_found() {
    let record = record("conversation", vec![said(1, "beta")]);
    let live = owner("conversation", 1);
    let mut search = Search::default();
    search
        .ask(&live, &record, Range::Newest { facts: usize::MAX }, "beta")
        .expect("the ask is answered");
    assert_eq!(entries(&settle(&mut search, &live)), vec![EntryId(1)]);
    // The link started again, so what this search found is not this reading's.
    assert!(search.poll(&owner("conversation", 2)));
    assert_eq!(search.state(), &State::Idle);
    assert!(search.answer().is_none());
}

#[test]
fn a_replacement_agent_in_the_same_pane_drops_what_the_search_found() {
    let record = record("conversation", vec![said(1, "beta")]);
    let live = owner("conversation", 1);
    let mut search = Search::default();
    search
        .ask(&live, &record, Range::Newest { facts: usize::MAX }, "beta")
        .expect("the ask is answered");
    assert_eq!(entries(&settle(&mut search, &live)), vec![EntryId(1)]);
    // The same pane now runs another conversation: the place agrees and the
    // conversation does not.
    assert!(search.poll(&owner("replacement", 1)));
    assert_eq!(search.state(), &State::Idle);
}

#[test]
fn an_answer_that_arrives_after_the_link_restarted_is_never_published() {
    let record = record("conversation", vec![said(1, "beta")]);
    let live = owner("conversation", 1);
    let mut search = Search::default();
    search
        .ask(&live, &record, Range::Newest { facts: usize::MAX }, "beta")
        .expect("the ask is answered");
    // The link started again before the worker answered, so the slot its answer
    // would have gone to is gone with the worker.
    assert!(search.poll(&owner("conversation", 2)));
    assert!(!search.is_searching());
    assert!(!search.poll(&owner("conversation", 2)));
    assert_eq!(search.state(), &State::Idle);
    assert!(search.answer().is_none());
}

#[test]
fn dropping_a_search_ends_its_worker() {
    let record = record("conversation", vec![said(1, "beta")]);
    let live = owner("conversation", 1);
    let mut search = Search::default();
    search
        .ask(&live, &record, Range::Newest { facts: usize::MAX }, "beta")
        .expect("the ask is answered");
    let worker = search.worker.as_ref().expect("the ask started a worker");
    let shared = Arc::downgrade(&worker.shared);
    // Dropping the search stops the scan, drops the ask no scan took and closes
    // the wake channel, so the worker ends without anything joining it.
    drop(search);
    let deadline = Instant::now() + Duration::from_secs(5);
    while shared.upgrade().is_some() {
        assert!(Instant::now() < deadline, "the worker never ended");
        thread::yield_now();
    }
}

#[test]
fn a_still_holding_reading_keeps_what_the_search_found() {
    let record = record("conversation", vec![said(1, "beta")]);
    let live = owner("conversation", 1);
    let mut search = Search::default();
    search
        .ask(&live, &record, Range::Newest { facts: usize::MAX }, "beta")
        .expect("the ask is answered");
    settle(&mut search, &live);
    assert!(!search.poll(&live));
    assert_eq!(entries(search.state()), vec![EntryId(1)]);
}

#[test]
fn a_match_names_whole_characters() {
    // `İ` lowers to `i` and a combining dot, so a match for `i` widens to the
    // whole character rather than splitting it.
    assert_eq!(find("İstanbul", &lower("i")), Some((0, 2)));
    // Offsets are bytes of the entry's own wording, on character boundaries.
    assert_eq!(find("αβγ", &lower("β")), Some((2, 4)));
    assert_eq!(find("İstanbul", &lower("tanbul")), Some((3, 9)));
}

#[test]
fn a_term_is_lowered_on_both_sides() {
    assert_eq!(find("CAFÉ", &lower("café")), Some((0, 5)));
    assert_eq!(find("straße", &lower("STRAßE")), Some((0, 7)));
    assert_eq!(find("no match here", &lower("absent")), None);
    assert_eq!(find("anything", &lower("")), None);
}

#[test]
fn a_case_difference_is_lowered_per_character_rather_than_folded() {
    // Each character is lowered on its own, which is not full case folding: a
    // capital sigma lowers to `σ`, while a final sigma keeps `ς`, so the two
    // spellings of the same word are different wording here.
    assert_eq!(find("ΟΔΟΣ", &lower("οδοσ")), Some((0, 8)));
    assert_eq!(find("ΟΔΟΣ", &lower("οδος")), None);
    assert_eq!(find("οδος", &lower("οδος")), Some((0, 8)));
    // Case folding would also make `ß` and `ss` one shape, and this comparison
    // does not.
    assert_eq!(find("straße", &lower("strasse")), None);
}

#[test]
fn the_excerpt_is_the_line_the_match_sits_on() {
    let text = "first line\nsecond beta line\nthird line";
    let (start, _) = find(text, &lower("beta")).expect("the fixture matches");
    assert_eq!(excerpt(text, start), "second beta line");
}

#[test]
fn the_excerpt_is_cut_around_the_match() {
    let before = "a".repeat(EXCERPT_LEAD_CHARS * 4);
    let text = format!("{before}beta{}", "c".repeat(MAX_EXCERPT_CHARS));
    let (start, _) = find(&text, &lower("beta")).expect("the fixture matches");
    let shown = excerpt(&text, start);
    assert_eq!(shown.chars().count(), MAX_EXCERPT_CHARS);
    let lead = shown
        .chars()
        .take_while(|character| *character == 'a')
        .count();
    assert_eq!(lead, EXCERPT_LEAD_CHARS);
    assert!(shown.contains("beta"));
}
