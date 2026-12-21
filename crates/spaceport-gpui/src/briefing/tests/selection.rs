// ABOUTME: Proves a selected session resolves by key through a whole replacement.
// ABOUTME: Covers every refusal the roster in hand can answer a selection with.
#![allow(clippy::expect_used, clippy::unwrap_used)]
use super::*;
use crate::briefing::selection::{Key, Refusal, Row, Selection};
use spaceport_client::briefing_observation::{Observation, Source};

/// One row naming `key` at `sequence`: what a roster that listed one session
/// twice would hold.
fn row(key: &Key, sequence: u64) -> Row {
    Observation::new(
        key.clone(),
        Source::new("boot-v1", 7, sequence).expect("a boot id"),
        Reading::Reported(Report::new(AgentStatus::Working, OBSERVED_MS)),
        OBSERVED_MS,
        Coverage::None,
        None,
    )
    .expect("a reading no later than its observation")
}

#[test]
fn a_selection_resolves_the_one_row_naming_its_session() {
    let mut roster = attached(&local(), 3);
    read(
        &mut roster,
        &local(),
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
    let row = selection.resolve(&roster).expect("the row it selected");

    assert_eq!(row.session(), selection.key());
    assert_eq!(row.source().sequence(), 11);
    assert_eq!(row.reading(), &reported(AgentStatus::Blocked));
}

#[test]
fn a_replacement_resolves_the_same_session_at_its_new_row() {
    let mut roster = attached(&local(), 3);
    read(
        &mut roster,
        &local(),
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
    // The same two sessions the other way round, as a newer reading may list
    // them: the row the selection was made in now holds another session.
    read(
        &mut roster,
        &local(),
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
    let row = selection.resolve(&roster).expect("the session it selected");

    assert_eq!(roster.held().expect("the newer roster").revision(), 8);
    assert_eq!(row.session(), selection.key());
    assert_eq!(
        row.source().sequence(),
        12,
        "the newer reading's row, not the one the old index held"
    );
    assert_eq!(row.reading(), &reported(AgentStatus::Idle));
}

#[test]
fn a_session_the_roster_stops_listing_is_missing() {
    let mut roster = attached(&local(), 3);
    read(
        &mut roster,
        &local(),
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
    let key = key_of(&roster, "w1:p2");
    let selection = Selection::new(key.clone());
    read(
        &mut roster,
        &local(),
        3,
        &listing("boot-v1", 8, &[("w1:p1", AgentStatus::Working, 5)]),
    );

    let why = selection
        .resolve(&roster)
        .expect_err("the session the newer reading leaves out");
    assert_eq!(why, Refusal::Missing);
    assert_eq!(
        selection.key(),
        &key,
        "a refusal keeps the session the person picked rather than clearing it"
    );
}

#[test]
fn a_pane_id_reused_in_another_boot_is_another_session() {
    let mut roster = attached(&local(), 3);
    read(
        &mut roster,
        &local(),
        3,
        &listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]),
    );
    let selection = selecting(&roster, "w1:p1");
    // The daemon restarted: its new boot lists the same pane id for another
    // session.
    read(
        &mut roster,
        &local(),
        3,
        &listing("boot-v2", 1, &[("w1:p1", AgentStatus::Idle, 2)]),
    );

    let why = selection.resolve(&roster).expect_err("another boot's pane");
    assert_eq!(why, Refusal::Missing);
}

#[test]
fn a_selection_survives_a_connection_that_has_not_read_yet() {
    let mut roster = attached(&local(), 3);
    read(
        &mut roster,
        &local(),
        3,
        &listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]),
    );
    let selection = selecting(&roster, "w1:p1");

    // The endpoint retargeted, so nothing has been read for this connection yet.
    roster.read(&ssh("studio"), 4, None, OBSERVED_MS);

    let why = selection.resolve(&roster).expect_err("no reading yet");
    assert_eq!(
        why,
        Refusal::Unavailable,
        "a reading that has not arrived cannot have removed the session"
    );
}

#[test]
fn a_roster_read_on_another_host_refuses_the_selection() {
    let mut roster = attached(&local(), 3);
    read(
        &mut roster,
        &local(),
        3,
        &listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]),
    );
    let selection = selecting(&roster, "w1:p1");
    // Another host lists the same pane id in a boot of the same name: a pane id
    // exists on every host, so this row is a different session.
    let studio = ssh("studio");
    read(
        &mut roster,
        &studio,
        3,
        &listing("boot-v1", 7, &[("w1:p1", AgentStatus::Blocked, 9)]),
    );

    let why = selection
        .resolve(&roster)
        .expect_err("another host's roster");
    assert_eq!(why, Refusal::WrongHost);
}

#[test]
fn a_roster_listing_no_session_is_empty() {
    let mut roster = attached(&local(), 3);
    read(
        &mut roster,
        &local(),
        3,
        &listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]),
    );
    let selection = selecting(&roster, "w1:p1");
    read(&mut roster, &local(), 3, &listing("boot-v1", 8, &[]));

    let why = selection
        .resolve(&roster)
        .expect_err("a reading of no sessions");
    assert_eq!(
        why,
        Refusal::Empty,
        "the person is told the list is empty, not that their session went away"
    );
}

#[test]
fn a_roster_listing_only_sessions_it_cannot_place_is_unidentified() {
    let mut roster = attached(&local(), 3);
    read(
        &mut roster,
        &local(),
        3,
        &listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]),
    );
    let key = key_of(&roster, "w1:p1");
    let selection = Selection::new(key.clone());
    // The newer reading lists two agents and names a place for neither, so no
    // row of it can hold either one.
    read(
        &mut roster,
        &local(),
        3,
        &listing(
            "boot-v1",
            8,
            &[("", AgentStatus::Working, 5), ("", AgentStatus::Blocked, 6)],
        ),
    );
    let held = roster.held().expect("the newer roster");
    assert_eq!(held.unidentified(), 2);
    assert!(
        held.rows().is_empty(),
        "an absent place is never filled from another listing"
    );

    let why = selection
        .resolve(&roster)
        .expect_err("a reading that named no place for what it listed");
    assert_eq!(
        why,
        Refusal::Unidentified,
        "the daemon listed sessions, so the person is not told the list is empty"
    );
    assert_eq!(
        selection.key(),
        &key,
        "a refusal keeps the session the person picked"
    );
}

#[test]
fn a_roster_listing_one_pane_twice_is_unidentified() {
    let mut roster = attached(&local(), 3);
    read(
        &mut roster,
        &local(),
        3,
        &listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]),
    );
    let key = key_of(&roster, "w1:p1");
    let selection = Selection::new(key.clone());
    // The newer reading lists this pane twice with different readings, so
    // neither entry gets a row and the roster holds none.
    read(
        &mut roster,
        &local(),
        3,
        &listing(
            "boot-v1",
            8,
            &[
                ("w1:p1", AgentStatus::Working, 5),
                ("w1:p1", AgentStatus::Idle, 6),
            ],
        ),
    );
    let held = roster.held().expect("the newer roster");
    assert_eq!(held.ambiguous(), 2);
    assert!(held.rows().is_empty());

    let why = selection
        .resolve(&roster)
        .expect_err("a pane the daemon listed twice");
    assert_eq!(
        why,
        Refusal::Unidentified,
        "a pane listed twice identifies no row either, so neither reading is chosen"
    );
    assert_eq!(selection.key(), &key);
}

#[test]
fn a_missing_selection_beside_an_unplaced_entry_is_unidentified() {
    let mut roster = attached(&local(), 3);
    read(
        &mut roster,
        &local(),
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
    // The newer reading places one session and lists another that names no
    // place, so it cannot say whether the selected session is the one it could
    // not put in a row.
    read(
        &mut roster,
        &local(),
        3,
        &listing(
            "boot-v1",
            8,
            &[
                ("w1:p1", AgentStatus::Working, 5),
                ("", AgentStatus::Idle, 6),
            ],
        ),
    );
    let held = roster.held().expect("the newer roster");
    assert_eq!(held.unidentified(), 1);
    assert_eq!(held.ambiguous(), 0);

    let why = selection
        .drawn(&roster)
        .expect_err("a selection the reading no longer places");
    assert_eq!(
        why,
        Refusal::Unidentified,
        "a list cannot say the session went away while an entry in it named no place"
    );
}

#[test]
fn a_missing_selection_when_every_entry_is_placed_is_missing() {
    let mut roster = attached(&local(), 3);
    read(
        &mut roster,
        &local(),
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
    // The same shape as the reading above, with every entry placed: the list
    // can say the selected session is gone.
    read(
        &mut roster,
        &local(),
        3,
        &listing("boot-v1", 8, &[("w1:p1", AgentStatus::Working, 5)]),
    );
    let held = roster.held().expect("the newer roster");
    assert_eq!(held.unidentified(), 0);
    assert_eq!(held.ambiguous(), 0);

    let why = selection
        .drawn(&roster)
        .expect_err("a selection a placed reading leaves out");
    assert_eq!(why, Refusal::Missing);
}

#[test]
fn a_pane_absent_from_a_roster_with_an_unplaced_entry_is_unidentified() {
    let mut roster = attached(&local(), 3);
    read(
        &mut roster,
        &local(),
        3,
        &listing(
            "boot-v1",
            8,
            &[
                ("w1:p1", AgentStatus::Working, 5),
                ("", AgentStatus::Idle, 6),
            ],
        ),
    );
    let held = roster.held().expect("the roster");
    assert_eq!(held.unidentified(), 1);
    assert_eq!(held.ambiguous(), 0);

    let why = Selection::of_pane(&roster, "w1:p2")
        .expect_err("a pane no row names while an entry names no place");
    assert_eq!(
        why,
        Refusal::Unidentified,
        "the reading cannot say whether the pane it did not place is the entry it could not put in a row"
    );
}

#[test]
fn a_pane_absent_from_a_fully_placed_roster_is_missing() {
    let mut roster = attached(&local(), 3);
    read(
        &mut roster,
        &local(),
        3,
        &listing(
            "boot-v1",
            8,
            &[
                ("w1:p1", AgentStatus::Working, 5),
                ("w1:p2", AgentStatus::Blocked, 11),
            ],
        ),
    );
    let held = roster.held().expect("the roster");
    assert_eq!(held.unidentified(), 0);
    assert_eq!(held.ambiguous(), 0);

    let why =
        Selection::of_pane(&roster, "w1:p9").expect_err("a pane a fully placed reading leaves out");
    assert_eq!(why, Refusal::Missing);
}

#[test]
fn a_roster_that_names_one_session_twice_resolves_no_row() {
    let mut roster = attached(&local(), 3);
    read(
        &mut roster,
        &local(),
        3,
        &listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]),
    );
    let selection = selecting(&roster, "w1:p1");

    // The reader gives a pane listed twice no row at all, so two rows naming
    // one session is a shape only a later reader can produce; no rule here may
    // choose between them even then.
    let rows = [row(selection.key(), 4), row(selection.key(), 5)];
    let why = selection
        .row_named(&rows)
        .expect_err("one session named twice");
    assert_eq!(why, Refusal::Duplicate);
}
