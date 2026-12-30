//! Walking the entries a search found: where the first step lands, where the
//! ends are, and what a copy that lost an entry asks the person to do.

use super::*;
use matching::{excerpt, find, lower};
use spaceport_chat_protocol::{Entry, EntryId, EntryKind, Transcript};
use spaceport_client::{
    briefing_ranges::{Cutoff, Origin},
    session_key::{ConnectionGeneration, Location, SessionKey},
};

type Key = SessionKey<&'static str, &'static str, &'static str>;
type OwnerOfConversation = Owner<&'static str, &'static str, &'static str>;
type Record = RetainedConversation<&'static str, &'static str, &'static str>;
type Walking = Walk<&'static str, &'static str, &'static str>;

/// The conversation these tests search, as the key its copy was retained for.
fn key(conversation: &'static str) -> Key {
    let place = Location::herdr("host", "boot", "pane").expect("the fixture names a pane");
    SessionKey::new(place, Some(conversation)).expect("the fixture names a conversation")
}

/// The conversation `conversation`, read in `generation`.
fn owner(conversation: &'static str, generation: u64) -> OwnerOfConversation {
    Owner::new(key(conversation), ConnectionGeneration::new(generation))
}

/// A reply carrying `text`, which is wording a search reads.
fn replied(id: u64, text: &str) -> Entry {
    Entry {
        id: EntryId(id),
        kind: EntryKind::Agent {
            text: text.to_owned(),
        },
    }
}

/// The copy of `entries` this client retains for `conversation`, read in
/// generation one.
fn record(conversation: &'static str, entries: &[(u64, &str)]) -> Record {
    let transcript = Transcript {
        agent: "Claude".to_owned(),
        entries: entries
            .iter()
            .map(|&(id, text)| replied(id, text))
            .collect(),
        ..Transcript::default()
    };
    RetainedConversation::read(
        owner(conversation, 1),
        Some("boot"),
        Origin::First,
        &transcript,
        1_000,
        true,
    )
    .expect("the fixture transcript retains its wording")
}

/// The hit a scan of `record` makes for `term` in `entry`'s wording, named as
/// the scan itself names it.
fn hit(record: &Record, entry: u64, term: &str) -> Hit {
    let id = EntryId(entry);
    let wording = record
        .wording(id)
        .expect("the fixture keeps this entry's wording");
    let (start, end) = find(wording, &lower(term)).expect("the fixture writes this term");
    Hit {
        end,
        entry: id,
        excerpt: excerpt(wording, start),
        start,
    }
}

/// The answer a scan gives when it found `hits`, oldest first, and read the
/// whole stretch it was asked for.
fn found(hits: Vec<Hit>) -> Answer {
    Answer {
        clipped: false,
        cutoff: None,
        hits,
        no_answer: false,
    }
}

/// A walk over `answer`, begun while the list was reading `reading`'s entry at
/// its top, in the conversation and generation one.
fn begin(reading: u64, answer: Answer) -> Walking {
    Walk::start(owner("conversation", 1), EntryId(reading), answer)
}

/// The entry a step shows, or `None` when it shows no hit.
fn showing(step: &Step) -> Option<EntryId> {
    match step {
        Step::Show(hit) => Some(hit.entry()),
        Step::End | Step::Nothing | Step::Refresh(_) => None,
    }
}

#[test]
fn an_answer_that_found_nothing_has_nowhere_to_walk() {
    let copy = record("conversation", &[(1, "unrelated")]);
    let live = owner("conversation", 1);
    let mut walk = begin(1, found(Vec::new()));
    assert_eq!(walk.next(&live, &copy), Step::Nothing);
    assert_eq!(walk.previous(&live, &copy), Step::Nothing);
    assert_eq!(walk.place(&live, &copy), Step::Nothing);
    assert!(walk.answer().is_empty());
    assert_eq!(walk.answer().cutoff(), None);
}

#[test]
fn an_empty_answer_still_states_what_it_could_not_read() {
    let copy = record("conversation", &[(1, "unrelated")]);
    let live = owner("conversation", 1);
    let answer = Answer {
        clipped: true,
        cutoff: Some(Cutoff::Evicted),
        hits: Vec::new(),
        no_answer: true,
    };
    let mut walk = begin(1, answer);
    // Nothing to show, and the answer's own statement about the stretch it
    // could not read is still there to draw instead of "nothing matched".
    assert_eq!(walk.next(&live, &copy), Step::Nothing);
    assert_eq!(walk.answer().cutoff(), Some(Cutoff::Evicted));
    assert!(walk.answer().has_no_answer());
    assert!(walk.answer().is_clipped());
}

#[test]
fn the_first_step_lands_on_the_hit_nearest_where_the_person_was_reading() {
    let copy = record(
        "conversation",
        &[
            (1, "a needle"),
            (2, "b needle"),
            (3, "nothing"),
            (4, "c needle"),
            (5, "nothing either"),
        ],
    );
    let live = owner("conversation", 1);
    let answer = found(vec![
        hit(&copy, 1, "needle"),
        hit(&copy, 2, "needle"),
        hit(&copy, 4, "needle"),
    ]);
    // Reading between the second hit and the third: next goes on to the hit
    // below, previous back to the hit above.
    assert_eq!(
        showing(&begin(3, answer.clone()).next(&live, &copy)),
        Some(EntryId(4))
    );
    assert_eq!(
        showing(&begin(3, answer.clone()).previous(&live, &copy)),
        Some(EntryId(2))
    );
    // Reading past every hit, next lands on the nearest one the other way
    // rather than going nowhere.
    assert_eq!(
        showing(&begin(5, answer).next(&live, &copy)),
        Some(EntryId(4))
    );
}

#[test]
fn a_step_stops_at_the_end_it_walks_toward() {
    let copy = record(
        "conversation",
        &[
            (1, "a needle"),
            (2, "b needle"),
            (3, "nothing"),
            (4, "c needle"),
        ],
    );
    let live = owner("conversation", 1);
    let answer = found(vec![
        hit(&copy, 1, "needle"),
        hit(&copy, 2, "needle"),
        hit(&copy, 4, "needle"),
    ]);
    let mut walk = begin(1, answer);
    assert_eq!(showing(&walk.next(&live, &copy)), Some(EntryId(1)));
    assert_eq!(showing(&walk.next(&live, &copy)), Some(EntryId(2)));
    assert_eq!(showing(&walk.next(&live, &copy)), Some(EntryId(4)));
    // The newest hit is the end: nothing moves, and the place stays there.
    assert_eq!(walk.next(&live, &copy), Step::End);
    assert_eq!(showing(&walk.place(&live, &copy)), Some(EntryId(4)));
    assert_eq!(showing(&walk.previous(&live, &copy)), Some(EntryId(2)));
    assert_eq!(showing(&walk.previous(&live, &copy)), Some(EntryId(1)));
    assert_eq!(walk.previous(&live, &copy), Step::End);
    assert_eq!(showing(&walk.place(&live, &copy)), Some(EntryId(1)));
}

#[test]
fn an_answer_that_lists_the_same_entries_in_another_order_keeps_the_place() {
    let copy = record(
        "conversation",
        &[(1, "a needle"), (2, "b needle"), (3, "c needle")],
    );
    let live = owner("conversation", 1);
    let answer = found(vec![
        hit(&copy, 1, "needle"),
        hit(&copy, 2, "needle"),
        hit(&copy, 3, "needle"),
    ]);
    let mut walk = begin(1, answer);
    assert_eq!(showing(&walk.next(&live, &copy)), Some(EntryId(1)));
    assert_eq!(showing(&walk.next(&live, &copy)), Some(EntryId(2)));

    // The same entries again in another order: the place names the entry, so
    // the person stays at the second one although it now sits at the first
    // index of the hits.
    walk.replaced(found(vec![
        hit(&copy, 2, "needle"),
        hit(&copy, 3, "needle"),
        hit(&copy, 1, "needle"),
    ]));
    assert_eq!(showing(&walk.place(&live, &copy)), Some(EntryId(2)));
    assert_eq!(walk.previous(&live, &copy), Step::End);
    assert_eq!(showing(&walk.next(&live, &copy)), Some(EntryId(3)));
    assert_eq!(walk.reading(), EntryId(1));
}

#[test]
fn an_answer_that_no_longer_finds_the_place_moves_nowhere() {
    let copy = record(
        "conversation",
        &[
            (1, "a needle"),
            (2, "b needle"),
            (3, "c needle"),
            (4, "nothing"),
        ],
    );
    let live = owner("conversation", 1);
    let mut walk = begin(
        1,
        found(vec![hit(&copy, 1, "needle"), hit(&copy, 3, "needle")]),
    );
    assert_eq!(showing(&walk.next(&live, &copy)), Some(EntryId(1)));
    assert_eq!(showing(&walk.next(&live, &copy)), Some(EntryId(3)));

    // The newer answer does not find the entry the person is at. They are left
    // with no place rather than with the nearest hit of this answer.
    walk.replaced(found(vec![
        hit(&copy, 1, "needle"),
        hit(&copy, 2, "needle"),
    ]));
    assert_eq!(walk.place(&live, &copy), Step::Nothing);
    // Where they were reading before they asked is untouched either way.
    assert_eq!(walk.reading(), EntryId(1));
    // The next step starts again from the place they were reading.
    assert_eq!(showing(&walk.next(&live, &copy)), Some(EntryId(1)));
}

#[test]
fn a_hit_the_copy_dropped_asks_again_rather_than_the_nearest_one() {
    let searched = record(
        "conversation",
        &[
            (1, "a needle"),
            (2, "b needle"),
            (3, "c needle"),
            (4, "d needle"),
        ],
    );
    let live = owner("conversation", 1);
    let answer = found(vec![
        hit(&searched, 1, "needle"),
        hit(&searched, 2, "needle"),
        hit(&searched, 4, "needle"),
    ]);
    // The copy at hand no longer keeps the older entries: the program truncated
    // them, so the hits the answer found there are gone with them.
    let kept = record("conversation", &[(4, "d needle")]);

    let mut walk = begin(1, answer);
    // The step lands on the first hit, which this copy cannot show: it is
    // refused rather than walked past for a hit further on.
    assert_eq!(
        walk.next(&live, &kept),
        Step::Refresh(Refresh::Evicted(EntryId(1)))
    );
    assert_eq!(walk.place(&live, &kept), Step::Nothing);
    // Asking again refuses the same hit, so the nearest hit that survives is
    // never substituted for it.
    assert_eq!(
        walk.next(&live, &kept),
        Step::Refresh(Refresh::Evicted(EntryId(1)))
    );
    assert_eq!(
        walk.next(&live, &kept),
        Step::Refresh(Refresh::Evicted(EntryId(1)))
    );
}

#[test]
fn a_refused_step_leaves_the_place_where_it_was() {
    let searched = record("conversation", &[(1, "a needle"), (2, "b needle")]);
    let live = owner("conversation", 1);
    let answer = found(vec![
        hit(&searched, 1, "needle"),
        hit(&searched, 2, "needle"),
    ]);
    // The second entry was rewritten shorter since the search read it, while
    // the first still says what it said.
    let rewritten = record("conversation", &[(1, "a needle"), (2, "b")]);
    let mut walk = begin(1, answer);
    assert_eq!(showing(&walk.next(&live, &rewritten)), Some(EntryId(1)));

    // The step onto the rewritten entry is refused, and the person is still
    // where they were rather than at the nearest hit that survives.
    assert_eq!(
        walk.next(&live, &rewritten),
        Step::Refresh(Refresh::Rewritten(EntryId(2)))
    );
    assert_eq!(showing(&walk.place(&live, &rewritten)), Some(EntryId(1)));
}

#[test]
fn a_hit_whose_wording_was_rewritten_to_the_same_length_asks_again() {
    let searched = record("conversation", &[(1, "the beta release")]);
    let live = owner("conversation", 1);
    let mut walk = begin(1, found(vec![hit(&searched, 1, "beta")]));
    // The same entry, rewritten since the search read it, to wording of the
    // same length that still holds the bytes the hit names. The offsets still
    // index the entry, but the line the hit would draw is not the line the
    // search read.
    let rewritten = record("conversation", &[(1, "the beta releasX")]);
    assert_eq!(
        walk.next(&live, &rewritten),
        Step::Refresh(Refresh::Rewritten(EntryId(1)))
    );
    assert_eq!(walk.place(&live, &rewritten), Step::Nothing);
}

#[test]
fn a_hit_whose_wording_changed_under_it_asks_again() {
    let searched = record("conversation", &[(1, "the beta release")]);
    let live = owner("conversation", 1);
    let mut walk = begin(1, found(vec![hit(&searched, 1, "beta")]));
    // The same entry, rewritten shorter since the search read it, so the
    // offsets the hit names no longer fall inside its wording.
    let rewritten = record("conversation", &[(1, "the b")]);
    assert_eq!(
        walk.next(&live, &rewritten),
        Step::Refresh(Refresh::Rewritten(EntryId(1)))
    );
    assert_eq!(walk.place(&live, &rewritten), Step::Nothing);
}

#[test]
fn the_first_previous_step_lands_on_the_nearest_hit_the_other_way() {
    let copy = record(
        "conversation",
        &[(1, "nothing"), (2, "a needle"), (3, "b needle")],
    );
    let live = owner("conversation", 1);
    let answer = found(vec![hit(&copy, 2, "needle"), hit(&copy, 3, "needle")]);
    // Reading above every hit: previous finds none before it, so the first step
    // lands on the nearest hit the other way rather than going nowhere, and
    // next lands on that same nearest hit.
    assert_eq!(
        showing(&begin(1, answer.clone()).previous(&live, &copy)),
        Some(EntryId(2))
    );
    assert_eq!(
        showing(&begin(1, answer.clone()).next(&live, &copy)),
        Some(EntryId(2))
    );
    // Reading the oldest hit's own entry has nothing before it either, so the
    // first previous step lands on that hit, and the step after it stops at the
    // oldest end rather than walking to another hit.
    let mut at_the_oldest_hit = begin(2, answer);
    assert_eq!(
        showing(&at_the_oldest_hit.previous(&live, &copy)),
        Some(EntryId(2))
    );
    assert_eq!(at_the_oldest_hit.previous(&live, &copy), Step::End);
    assert_eq!(
        showing(&at_the_oldest_hit.place(&live, &copy)),
        Some(EntryId(2))
    );
}

#[test]
fn a_copy_of_another_conversation_is_never_read_though_its_entries_share_ids() {
    let searched = record(
        "conversation",
        &[(1, "a needle"), (2, "b needle"), (3, "c needle")],
    );
    let live = owner("conversation", 1);
    let answer = found(vec![
        hit(&searched, 1, "needle"),
        hit(&searched, 2, "needle"),
        hit(&searched, 3, "needle"),
    ]);
    // Another conversation's copy keeps entries with the same ids at the same
    // offsets, so a hit's entry and offsets alone still name wording in it.
    let elsewhere = record(
        "another conversation",
        &[(1, "a needle"), (2, "b needle"), (3, "c needle")],
    );
    let mut walk = begin(2, answer);
    assert_eq!(
        walk.next(&live, &elsewhere),
        Step::Refresh(Refresh::Conversation)
    );
    assert_eq!(
        walk.place(&live, &elsewhere),
        Step::Refresh(Refresh::Conversation)
    );
    assert_eq!(
        walk.previous(&live, &elsewhere),
        Step::Refresh(Refresh::Conversation)
    );
    // The refused steps moved nothing, and the copy the search read still walks
    // from the place the person was reading, which their steps never left.
    assert_eq!(walk.place(&live, &searched), Step::Nothing);
    assert_eq!(showing(&walk.next(&live, &searched)), Some(EntryId(2)));
    assert_eq!(showing(&walk.next(&live, &searched)), Some(EntryId(3)));
}

#[test]
fn another_connection_or_conversation_makes_every_hit_stale() {
    let copy = record("conversation", &[(1, "a needle")]);
    let answer = found(vec![hit(&copy, 1, "needle")]);
    let mut walk = begin(1, answer);

    let later = owner("conversation", 2);
    assert_eq!(
        walk.next(&later, &copy),
        Step::Refresh(Refresh::Conversation)
    );
    assert_eq!(
        walk.place(&later, &copy),
        Step::Refresh(Refresh::Conversation)
    );

    let elsewhere = owner("another conversation", 1);
    assert_eq!(
        walk.next(&elsewhere, &copy),
        Step::Refresh(Refresh::Conversation)
    );
    // The place the person started from is still theirs to Escape to.
    assert_eq!(walk.reading(), EntryId(1));
}

#[test]
fn a_bounded_answer_is_walked_without_keeping_more_than_it_found() {
    let wording: Vec<String> = (1..=MAX_HITS as u64)
        .map(|id| format!("needle {id}"))
        .collect();
    let entries: Vec<(u64, &str)> = (1..=MAX_HITS as u64)
        .zip(&wording)
        .map(|(id, text)| (id, text.as_str()))
        .collect();
    let copy = record("conversation", &entries);
    let live = owner("conversation", 1);
    let hits: Vec<Hit> = (1..=MAX_HITS as u64)
        .map(|id| hit(&copy, id, "needle"))
        .collect();
    let mut walk = begin(1, found(hits));

    let mut walked = 0_usize;
    loop {
        match walk.next(&live, &copy) {
            Step::Show(_) => walked += 1,
            Step::End => break,
            other => panic!("the walk stopped at {other:?}"),
        }
    }
    assert_eq!(walked, MAX_HITS);
    assert_eq!(walk.answer().hits().len(), MAX_HITS);

    // A newer ask replaces the hits it walks rather than adding to them, and
    // the place it can no longer find is dropped.
    walk.replaced(found(vec![hit(&copy, 1, "needle")]));
    assert_eq!(walk.answer().hits().len(), 1);
    assert_eq!(walk.place(&live, &copy), Step::Nothing);
    assert_eq!(walk.reading(), EntryId(1));
}
