// ABOUTME: Proves one endpoint's list keys its rows by session and states each age.
// ABOUTME: Keeps duplicates, ambiguity, empty, stale, retained and unread apart.
#![allow(clippy::expect_used, clippy::unwrap_used)]
use super::*;
use crate::briefing::{
    list::{Chosen, Entry, Link, List},
    selection::Refusal,
};
use spaceport_client::{briefing_attention::Attention, briefing_status::Age};

/// The time these tests ask their ages at: one and a half minutes after the
/// reading every fixture takes, so no age here is a reading of a real clock.
const NOW_MS: u64 = OBSERVED_MS + 90_000;

/// The entries, counts, selection and link one reading's list states, or a
/// panic naming the state it holds instead.
fn drawn(list: &List) -> (&[Entry], usize, usize, &Chosen, Link) {
    match list {
        List::Unread => panic!("no reading arrived for this connection"),
        List::Read {
            ambiguous,
            chosen,
            entries,
            host: _,
            link,
            unidentified,
        } => (entries, *ambiguous, *unidentified, chosen, *link),
    }
}

/// The device the reading behind `list` came from, or `None` before any
/// reading has arrived.
fn host_of(list: &List) -> Option<&ConnectTarget> {
    match list {
        List::Unread => None,
        List::Read { host, .. } => Some(host),
    }
}

/// The panes `entries` name, in the order the list draws them.
fn panes_of(entries: &[Entry]) -> Vec<&str> {
    entries
        .iter()
        .map(|entry| match entry.key().location().place() {
            Some(Place::Herdr { pane, .. }) => pane.as_str(),
            _ => panic!("every entry names a Herdr 1 pane"),
        })
        .collect()
}

/// The one entry the person's selection is drawn at.
fn chosen_entry(entries: &[Entry]) -> &Entry {
    let marked: Vec<&Entry> = entries.iter().filter(|entry| entry.chosen()).collect();
    assert_eq!(marked.len(), 1, "exactly one entry is the person's own");
    marked[0]
}

#[test]
fn every_row_is_keyed_by_its_session_and_states_the_age_of_its_report() {
    let target = local();
    let roster = published(
        &target,
        &listing(
            "boot-v1",
            7,
            &[
                ("w1:p1", AgentStatus::Working, 4),
                ("w1:p2", AgentStatus::Blocked, 11),
            ],
        ),
    );
    let first = key_of(&roster, "w1:p1");
    let second = key_of(&roster, "w1:p2");

    let list = List::prepare(&roster, None, Link::Current, NOW_MS);
    let (entries, ambiguous, unidentified, chosen, link) = drawn(&list);

    assert_eq!(
        panes_of(entries),
        ["w1:p1", "w1:p2"],
        "the list keeps the daemon's order"
    );
    assert_eq!(
        entries.iter().map(Entry::key).collect::<Vec<_>>(),
        [&first, &second],
        "an entry is keyed by the session it names, not by where it was drawn"
    );
    assert_eq!(
        entries.iter().map(Entry::age).collect::<Vec<_>>(),
        [Age::Elapsed { ms: 90_000 }, Age::Elapsed { ms: 90_000 }],
        "an age is the caller's own clock, not a clock this module reads"
    );
    assert_eq!(entries[0].label(), Attention::Working);
    assert_eq!(entries[1].label(), Attention::Waiting);
    assert!(
        entries.iter().all(|entry| !entry.chosen()),
        "no session is selected, so no entry is drawn as the person's"
    );
    assert_eq!(chosen, &Chosen::Nothing);
    assert_eq!((ambiguous, unidentified), (0, 0));
    assert_eq!(link, Link::Current);
}

#[test]
fn a_replaced_roster_draws_each_session_under_its_own_key() {
    let target = local();
    let mut roster = attached(&target, 3);
    read(
        &mut roster,
        &target,
        3,
        &listing(
            "boot-v1",
            7,
            &[
                ("w1:p1", AgentStatus::Working, 4),
                ("w1:p2", AgentStatus::Blocked, 11),
            ],
        ),
    );
    let selected = selecting(&roster, "w1:p2");
    let before = List::prepare(&roster, None, Link::Current, NOW_MS);
    let (before, ..) = drawn(&before);

    // The same two sessions the other way round, as a newer reading may list
    // them: the place the older row was drawn in now holds another session.
    read(
        &mut roster,
        &target,
        3,
        &listing(
            "boot-v1",
            8,
            &[
                ("w1:p2", AgentStatus::Idle, 12),
                ("w1:p1", AgentStatus::Working, 13),
            ],
        ),
    );
    let after = List::prepare(&roster, Some(&selected), Link::Current, NOW_MS);
    let (after, ..) = drawn(&after);

    assert_eq!(panes_of(after), ["w1:p2", "w1:p1"]);
    assert_eq!(
        after[0].key(),
        before[1].key(),
        "the session keeps the key it was drawn under in the reading before"
    );
    assert_ne!(
        after[0].key(),
        after[1].key(),
        "no two entries name one session"
    );
    assert_eq!(
        chosen_entry(after).key(),
        after[0].key(),
        "the selection is resolved to the session, not to the place it held"
    );
    assert_eq!(after[0].label(), Attention::Idle);
}

#[test]
fn a_connection_that_has_published_no_reading_claims_nothing() {
    let target = local();
    let mut roster = attached(&target, 3);
    read(
        &mut roster,
        &target,
        3,
        &listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]),
    );
    let selection = selecting(&roster, "w1:p1");
    // The endpoint retargeted, so nothing has been read for this connection yet.
    roster.read(&ssh("studio"), 4, None, OBSERVED_MS);

    let list = List::prepare(&roster, Some(&selection), Link::Current, NOW_MS);

    assert!(
        matches!(list, List::Unread),
        "a reading that has not arrived states no row and no selection"
    );
}

#[test]
fn a_reading_that_lists_no_session_is_an_empty_list() {
    let target = local();
    let mut roster = attached(&target, 3);
    read(
        &mut roster,
        &target,
        3,
        &listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]),
    );
    let selection = selecting(&roster, "w1:p1");
    read(&mut roster, &target, 3, &listing("boot-v1", 8, &[]));

    let list = List::prepare(&roster, Some(&selection), Link::Current, NOW_MS);
    let (entries, ambiguous, unidentified, chosen, _) = drawn(&list);

    assert!(entries.is_empty());
    assert_eq!(
        (ambiguous, unidentified),
        (0, 0),
        "the daemon listed nothing, so nothing was left unplaced"
    );
    assert_eq!(
        chosen,
        &Chosen::Refused(Refusal::Empty),
        "an empty list is not a session that left"
    );
}

#[test]
fn an_empty_list_states_the_device_its_reading_came_from() {
    let studio = ssh("studio");
    let here = published(&local(), &listing("boot-v1", 7, &[]));
    let there = published(&studio, &listing("boot-v2", 1, &[]));

    let list = List::prepare(&here, None, Link::Current, NOW_MS);
    assert_eq!(
        host_of(&list),
        Some(&local()),
        "a list names the device its own reading came from"
    );
    let list = List::prepare(&there, None, Link::Current, NOW_MS);
    assert_eq!(
        host_of(&list),
        Some(&studio),
        "another device's reading names that device, never this machine"
    );
}

#[test]
fn a_connection_that_has_no_reading_names_no_device() {
    let roster = attached(&local(), 3);

    let list = List::prepare(&roster, None, Link::Current, NOW_MS);

    assert_eq!(
        host_of(&list),
        None,
        "a list that read nothing names no machine at all"
    );
}

#[test]
fn a_reading_that_named_no_place_is_not_an_empty_list() {
    let target = local();
    let mut roster = attached(&target, 3);
    read(
        &mut roster,
        &target,
        3,
        &listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]),
    );
    let selection = selecting(&roster, "w1:p1");
    // The newer reading lists two agents and names a place for neither, so no
    // row of it can hold either one.
    read(
        &mut roster,
        &target,
        3,
        &listing(
            "boot-v1",
            8,
            &[("", AgentStatus::Working, 5), ("", AgentStatus::Blocked, 6)],
        ),
    );

    let list = List::prepare(&roster, Some(&selection), Link::Current, NOW_MS);
    let (entries, ambiguous, unidentified, chosen, _) = drawn(&list);

    assert!(entries.is_empty());
    assert_eq!(
        (ambiguous, unidentified),
        (0, 2),
        "two listings named no place, which is not the daemon listing nothing"
    );
    assert_eq!(
        chosen,
        &Chosen::Refused(Refusal::Unidentified),
        "the daemon did list sessions, so the person is not told the list is empty"
    );
}

#[test]
fn a_pane_the_daemon_listed_twice_is_stated_beside_the_rows_it_kept() {
    let target = local();
    let mut roster = attached(&target, 3);
    read(
        &mut roster,
        &target,
        3,
        &listing("boot-v1", 7, &[("w1:p1", AgentStatus::Blocked, 9)]),
    );
    let duplicated = selecting(&roster, "w1:p1");
    // The next reading lists this pane twice and another pane once, so one row
    // is made of the entry that names one session.
    read(
        &mut roster,
        &target,
        3,
        &listing(
            "boot-v1",
            8,
            &[
                ("w1:p1", AgentStatus::Working, 10),
                ("w1:p2", AgentStatus::Done, 4),
                ("w1:p1", AgentStatus::Blocked, 12),
            ],
        ),
    );
    let neighbor = selecting(&roster, "w1:p2");
    let neighbor_key = neighbor.key().clone();

    let list = List::prepare(&roster, Some(&duplicated), Link::Current, NOW_MS);
    let (entries, ambiguous, unidentified, chosen, _) = drawn(&list);

    assert_eq!(
        panes_of(entries),
        ["w1:p2"],
        "the pane listed twice gets no row, and the entry naming one session keeps its own"
    );
    assert_eq!((ambiguous, unidentified), (2, 0));
    assert_eq!(
        chosen,
        &Chosen::Refused(Refusal::Unidentified),
        "two readings of one pane identify no single row, so neither is drawn"
    );
    assert!(
        entries.iter().all(|entry| !entry.chosen()),
        "the surviving entry is not chosen as a substitute"
    );

    // A list states the dropped listing beside the rows it holds: the entry the
    // reading could attribute is still the person's when they pick it.
    let neighbor = List::prepare(&roster, Some(&neighbor), Link::Current, NOW_MS);
    let (entries, _, _, chosen, _) = drawn(&neighbor);
    assert_eq!(chosen, &Chosen::Row);
    assert_eq!(chosen_entry(entries).key(), &neighbor_key);
}

#[test]
fn a_session_the_reading_stops_listing_is_stated_as_gone() {
    let target = local();
    let mut roster = attached(&target, 3);
    read(
        &mut roster,
        &target,
        3,
        &listing(
            "boot-v1",
            7,
            &[
                ("w1:p1", AgentStatus::Working, 4),
                ("w1:p2", AgentStatus::Blocked, 11),
            ],
        ),
    );
    let selection = selecting(&roster, "w1:p2");
    read(
        &mut roster,
        &target,
        3,
        &listing("boot-v1", 8, &[("w1:p1", AgentStatus::Working, 5)]),
    );

    let list = List::prepare(&roster, Some(&selection), Link::Current, NOW_MS);
    let (entries, ambiguous, _, chosen, _) = drawn(&list);

    assert_eq!(
        panes_of(entries),
        ["w1:p1"],
        "the row that now holds the old place is another session"
    );
    assert_eq!(ambiguous, 0);
    assert_eq!(
        chosen,
        &Chosen::Refused(Refusal::Missing),
        "no row of this reading is the session the person picked"
    );
    assert!(entries.iter().all(|entry| !entry.chosen()));
}

#[test]
fn only_the_row_the_selection_resolves_is_marked() {
    let target = local();
    let roster = published(
        &target,
        &listing(
            "boot-v1",
            7,
            &[
                ("w1:p1", AgentStatus::Working, 4),
                ("w1:p2", AgentStatus::Blocked, 11),
            ],
        ),
    );
    let selection = selecting(&roster, "w1:p2");
    let selected = key_of(&roster, "w1:p2");

    let list = List::prepare(&roster, Some(&selection), Link::Current, NOW_MS);
    let (entries, _, _, chosen, _) = drawn(&list);

    assert_eq!(chosen, &Chosen::Row);
    assert_eq!(chosen_entry(entries).key(), &selected);
}

#[test]
fn a_selection_on_another_host_is_stated_as_elsewhere() {
    let here = local();
    let mut roster = attached(&here, 3);
    read(
        &mut roster,
        &here,
        3,
        &listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]),
    );
    let selection = selecting(&roster, "w1:p1");
    // Another host lists the same pane id in a boot of the same name: a pane id
    // exists on every host, so that entry is a different session.
    let studio = ssh("studio");
    read(
        &mut roster,
        &studio,
        3,
        &listing("boot-v1", 7, &[("w1:p1", AgentStatus::Blocked, 9)]),
    );

    let list = List::prepare(&roster, Some(&selection), Link::Current, NOW_MS);
    let (entries, _, _, chosen, _) = drawn(&list);

    assert_eq!(panes_of(entries), ["w1:p1"]);
    assert_eq!(chosen, &Chosen::Refused(Refusal::WrongHost));
    assert!(entries.iter().all(|entry| !entry.chosen()));
}

#[test]
fn a_reading_the_link_stopped_refreshing_is_stated_as_retained() {
    let target = local();
    let roster = published(
        &target,
        &listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]),
    );

    let list = List::prepare(&roster, None, Link::Retained, NOW_MS);
    let (entries, _, _, _, link) = drawn(&list);

    assert_eq!(link, Link::Retained);
    assert_eq!(
        entries[0].age(),
        Age::Elapsed { ms: 90_000 },
        "a retained row still states how long ago its report was made"
    );
    assert_eq!(
        entries[0].label(),
        Attention::Working,
        "the label is what the daemon last said, stated as retained"
    );
}

#[test]
fn a_clock_that_reads_before_the_report_states_no_age() {
    let target = local();
    let roster = published(
        &target,
        &listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]),
    );

    let list = List::prepare(&roster, None, Link::Current, OBSERVED_MS - 1);
    let (entries, ..) = drawn(&list);

    assert_eq!(
        entries[0].age(),
        Age::Unstated,
        "no age is stated rather than a report claimed fresh"
    );
}
