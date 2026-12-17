// ABOUTME: Proves one selected session's status is the window's own reading.
// ABOUTME: Pins the five refusals, and that asking keeps no record or marker.
#![allow(clippy::expect_used, clippy::unwrap_used)]
use super::*;
use crate::briefing::{
    history::Records,
    status::{Refusal, status_of, status_of_pane},
};
use spaceport_client::{
    briefing_attention::{Attention, Failure},
    briefing_catchup::Unknown,
    briefing_review::Marked,
    briefing_status::Age,
};

#[test]
fn a_status_reports_the_label_its_age_and_what_the_detail_shows() {
    let target = local();
    let mut records = Records::default();
    let roster = keep(
        &mut records,
        &target,
        &listing("boot-v1", 7, &[("w1:p1", AgentStatus::Blocked, 4)]),
    );
    let selection = selecting(&roster, "w1:p1");

    let status = status_of(true, &roster, &selection, &records, OBSERVED_MS + 60_000)
        .expect("a session its own reading names");
    let row = selection.resolve(&roster).expect("the row it selected");
    let detail = records.detail(row, Failure::Unreported);

    // The daemon's `blocked` is the person's turn, not a question.
    assert_eq!(status.label(), Attention::Waiting);
    assert_eq!(
        status.label(),
        detail.catchup().label(),
        "the status is the label the detail shows, not a second reading"
    );
    assert_eq!(status.age(), Age::Elapsed { ms: 60_000 });
    assert_eq!(status.unread(), detail.catchup().changes().len());
    assert_eq!(status.unread(), 1, "the reading's one fact is unread");
    assert_eq!(status.gaps(), detail.catchup().unknown());
    assert!(status.gaps().is_empty());
}

#[test]
fn a_session_this_connection_kept_nothing_of_states_its_gap() {
    // A reading is in hand, but nothing of it has been kept yet, so the session
    // has no interval to report: a first visit is not a quiet one.
    let target = local();
    let roster = published(
        &target,
        &listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]),
    );
    let records = Records::default();
    let selection = selecting(&roster, "w1:p1");

    let status = status_of(true, &roster, &selection, &records, OBSERVED_MS)
        .expect("a session its own reading names");

    assert_eq!(status.unread(), 0);
    assert_eq!(status.gaps().to_vec(), [Unknown::NoRecord]);
    // Asking is not a visit, so the records still keep nothing of the session.
    let row = selection.resolve(&roster).expect("the row it selected");
    assert!(
        records
            .detail(row, Failure::Unreported)
            .catchup()
            .unknown()
            .contains(&Unknown::NoRecord),
        "asking for a status keeps no record"
    );
}

#[test]
fn asking_for_a_status_marks_nothing_reviewed() {
    let target = local();
    let mut records = Records::default();
    let roster = keep(
        &mut records,
        &target,
        &listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]),
    );
    let selection = selecting(&roster, "w1:p1");

    let asked = status_of(true, &roster, &selection, &records, OBSERVED_MS)
        .expect("a session its own reading names");
    let again = status_of(true, &roster, &selection, &records, OBSERVED_MS)
        .expect("a session its own reading names");

    assert_eq!(asked.unread(), 1);
    assert_eq!(
        again, asked,
        "asking twice reads nothing and moves no marker"
    );

    // The person's own mark is still the one that reads the fact, so asking did
    // not mark it on their behalf.
    let row = selection.resolve(&roster).expect("the row it selected");
    let shown = records.detail(row, Failure::Unreported).shown();
    assert_eq!(
        records.mark_reviewed(selection.key(), shown),
        Marked::Advanced
    );
    let after = status_of(true, &roster, &selection, &records, OBSERVED_MS)
        .expect("a session its own reading names");
    assert_eq!(after.unread(), 0);
    assert!(after.gaps().is_empty());
}

#[test]
fn briefing_turned_off_answers_before_the_reading_is_asked_about() {
    let target = local();
    let mut roster = attached(&target, 3);
    read(
        &mut roster,
        &target,
        3,
        &listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]),
    );
    let selection = selecting(&roster, "w1:p1");
    // The endpoint retargeted, so no reading has arrived for this connection.
    roster.read(&ssh("studio"), 4, None, OBSERVED_MS);
    let records = Records::default();

    assert_eq!(
        status_of(false, &roster, &selection, &records, OBSERVED_MS).err(),
        Some(Refusal::Disabled),
        "a disabled entry reports nothing, whatever the list holds"
    );
    assert_eq!(
        status_of(true, &roster, &selection, &records, OBSERVED_MS).err(),
        Some(Refusal::Absent),
        "the same reading, asked with Briefing on, states only what is missing"
    );
}

#[test]
fn a_connection_that_has_not_read_yet_is_absent() {
    let target = local();
    let mut roster = attached(&target, 3);
    read(
        &mut roster,
        &target,
        3,
        &listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]),
    );
    let selection = selecting(&roster, "w1:p1");
    // A new connection start has published no reading, so nothing has removed
    // the session: the caller waits rather than being told it went away.
    roster.read(&target, 4, None, OBSERVED_MS);

    assert_eq!(
        status_of(true, &roster, &selection, &Records::default(), OBSERVED_MS).err(),
        Some(Refusal::Absent)
    );
}

#[test]
fn a_reading_that_lists_no_session_is_absent() {
    let target = local();
    let mut records = Records::default();
    let roster = keep(
        &mut records,
        &target,
        &listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]),
    );
    let selection = selecting(&roster, "w1:p1");
    let empty = keep(&mut records, &target, &listing("boot-v1", 8, &[]));
    assert!(empty.held().expect("the newer roster").rows().is_empty());

    assert_eq!(
        status_of(true, &empty, &selection, &records, OBSERVED_MS).err(),
        Some(Refusal::Absent)
    );
}

#[test]
fn a_session_the_newer_reading_stops_listing_is_stale() {
    let target = local();
    let mut records = Records::default();
    let roster = keep(
        &mut records,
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
    // The agent left, so the newer reading lists only the other session.
    let narrowed = keep(
        &mut records,
        &target,
        &listing("boot-v1", 8, &[("w1:p1", AgentStatus::Working, 5)]),
    );

    assert_eq!(
        status_of(true, &narrowed, &selection, &records, OBSERVED_MS).err(),
        Some(Refusal::Stale),
        "no status is reported for the row that now holds its place"
    );
}

#[test]
fn a_status_reports_nothing_from_another_connections_records() {
    let target = local();
    let mut records = Records::default();
    let roster = keep(
        &mut records,
        &target,
        &listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]),
    );
    let selection = selecting(&roster, "w1:p1");

    // The link starts again over the same daemon boot and names the same pane,
    // so the session key is the one the records already hold and only the
    // counted connection start differs.
    let mut restarted = attached(&target, 4);
    read(
        &mut restarted,
        &target,
        4,
        &listing("boot-v1", 1, &[("w1:p1", AgentStatus::Blocked, 9)]),
    );

    assert_eq!(
        status_of(true, &restarted, &selection, &records, OBSERVED_MS).err(),
        Some(Refusal::Detached),
        "another connection's facts and marker are not this reading's"
    );

    // Followed into the new connection, the record is the one this reading
    // started, so the status states the fact it reported rather than the one the
    // connection that was left kept.
    records.observe(restarted.held());
    let status = status_of(true, &restarted, &selection, &records, OBSERVED_MS)
        .expect("a session its own reading names");
    assert_eq!(status.label(), Attention::Waiting);
    assert_eq!(status.unread(), 1);
    assert!(
        status.gaps().is_empty(),
        "a record kept from this reading states no gap"
    );
}

#[test]
fn a_reading_from_another_host_is_stale() {
    let here = local();
    let mut records = Records::default();
    let roster = keep(
        &mut records,
        &here,
        &listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]),
    );
    let selection = selecting(&roster, "w1:p1");
    // Another host lists the same pane id in a boot of the same name: a pane id
    // exists on every host, so that row is a different session.
    let elsewhere = keep(
        &mut records,
        &ssh("studio"),
        &listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]),
    );

    assert_eq!(
        status_of(true, &elsewhere, &selection, &records, OBSERVED_MS).err(),
        Some(Refusal::Stale)
    );
}

#[test]
fn a_selected_pane_listed_twice_is_ambiguous_even_with_a_surviving_neighbor() {
    let target = local();
    let mut records = Records::default();
    let first = keep(
        &mut records,
        &target,
        &listing("boot-v1", 6, &[("w1:p1", AgentStatus::Working, 8)]),
    );
    let selection = selecting(&first, "w1:p1");
    let next = keep(
        &mut records,
        &target,
        &listing(
            "boot-v1",
            7,
            &[
                ("w1:p1", AgentStatus::Working, 9),
                ("w1:p2", AgentStatus::Done, 4),
                ("w1:p1", AgentStatus::Blocked, 12),
            ],
        ),
    );
    assert_eq!(
        status_of(true, &next, &selection, &records, OBSERVED_MS).err(),
        Some(Refusal::Ambiguous)
    );
}

#[test]
fn a_reading_that_could_not_attribute_a_listing_is_ambiguous() {
    let target = local();
    let mut records = Records::default();
    // The daemon listed one pane twice, so neither of those entries gets a row
    // and the other entry keeps its own.
    let roster = keep(
        &mut records,
        &target,
        &listing(
            "boot-v1",
            7,
            &[
                ("w1:p1", AgentStatus::Blocked, 9),
                ("w1:p1", AgentStatus::Working, 12),
                ("w1:p2", AgentStatus::Done, 4),
            ],
        ),
    );
    assert_eq!(roster.held().expect("the reading's roster").ambiguous(), 2);
    let selection = selecting(&roster, "w1:p2");

    assert_eq!(
        status_of(true, &roster, &selection, &records, OBSERVED_MS).err(),
        Some(Refusal::Ambiguous),
        "a reading that dropped a listing reports nothing, even for the row it kept"
    );
}

#[test]
fn a_reading_that_named_no_place_is_ambiguous() {
    let target = local();
    let mut records = Records::default();
    let roster = keep(
        &mut records,
        &target,
        &listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]),
    );
    let selection = selecting(&roster, "w1:p1");
    // The newer reading lists two agents and names a place for neither, so no
    // row of it can hold either one.
    let unplaced = keep(
        &mut records,
        &target,
        &listing(
            "boot-v1",
            8,
            &[("", AgentStatus::Working, 5), ("", AgentStatus::Blocked, 6)],
        ),
    );
    let held = unplaced.held().expect("the newer roster");
    assert_eq!(held.unidentified(), 2);
    assert!(held.rows().is_empty());

    assert_eq!(
        status_of(true, &unplaced, &selection, &records, OBSERVED_MS).err(),
        Some(Refusal::Ambiguous),
        "the daemon listed sessions it could not place, so the answer is neither absent nor stale"
    );
}

#[test]
fn no_private_fact_reaches_the_status() {
    let target = ssh("studio");
    let mut records = Records::default();
    let roster = keep(
        &mut records,
        &target,
        &listing("boot-v1", 7, &[("w1:p1", AgentStatus::Blocked, 4)]),
    );
    let selection = selecting(&roster, "w1:p1");

    let status = status_of(true, &roster, &selection, &records, OBSERVED_MS)
        .expect("a session its own reading names");

    // The four facts are the whole of it, so no identifier a caller could
    // otherwise quote is reachable from the value.
    let printed = format!("{status:?}");
    for private in ["w1:p1", "boot-v1", "studio"] {
        assert!(
            !printed.contains(private),
            "a status printed {private:?}: {printed}"
        );
    }
}

#[test]
fn a_pane_a_caller_names_reports_the_status_of_its_row() {
    let target = local();
    let mut records = Records::default();
    let roster = keep(
        &mut records,
        &target,
        &listing("boot-v1", 7, &[("w1:p1", AgentStatus::Blocked, 4)]),
    );

    let by_pane = status_of_pane(true, &roster, "w1:p1", &records, OBSERVED_MS + 60_000)
        .expect("a pane its reading lists once");
    let by_selection = status_of(
        true,
        &roster,
        &selecting(&roster, "w1:p1"),
        &records,
        OBSERVED_MS + 60_000,
    )
    .expect("a session its own reading names");

    assert_eq!(
        by_pane.status(),
        &by_selection,
        "the command's answer is the one the roster draws"
    );
    assert_eq!(by_pane.status().label(), Attention::Waiting);
    assert_eq!(by_pane.status().age(), Age::Elapsed { ms: 60_000 });
    let row = selecting(&roster, "w1:p1")
        .resolve(&roster)
        .expect("the row it named");
    assert_eq!(
        by_pane.through(),
        records.detail(row, Failure::Unreported).shown(),
        "the boundary is the newest fact the record kept for that session"
    );
}

#[test]
fn a_pane_no_row_names_is_stale() {
    let target = local();
    let mut records = Records::default();
    let roster = keep(
        &mut records,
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

    assert_eq!(
        status_of_pane(true, &roster, "w1:p9", &records, OBSERVED_MS).err(),
        Some(Refusal::Stale),
        "a pane the reading does not list is no substitute for one it does"
    );
}

#[test]
fn a_pane_a_caller_names_twice_is_ambiguous() {
    let target = local();
    let mut records = Records::default();
    let roster = keep(
        &mut records,
        &target,
        &listing(
            "boot-v1",
            7,
            &[
                ("w1:p1", AgentStatus::Working, 4),
                ("w1:p1", AgentStatus::Blocked, 9),
            ],
        ),
    );

    assert_eq!(
        status_of_pane(true, &roster, "w1:p1", &records, OBSERVED_MS).err(),
        Some(Refusal::Ambiguous),
        "two readings of one pane identify no single session"
    );
}

#[test]
fn a_reading_with_no_rows_at_all_is_absent_for_a_named_pane() {
    let target = local();
    let mut records = Records::default();
    let roster = keep(&mut records, &target, &listing("boot-v1", 7, &[]));

    assert_eq!(
        status_of_pane(true, &roster, "w1:p1", &records, OBSERVED_MS).err(),
        Some(Refusal::Absent),
        "a reading that lists nothing has not removed the pane"
    );
}

#[test]
fn a_pane_in_a_connection_that_has_read_nothing_is_absent() {
    let target = local();
    let mut roster = attached(&target, 3);
    read(
        &mut roster,
        &target,
        3,
        &listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]),
    );
    // Another connection start has published no reading yet.
    roster.read(&target, 4, None, OBSERVED_MS);

    assert_eq!(
        status_of_pane(true, &roster, "w1:p1", &Records::default(), OBSERVED_MS).err(),
        Some(Refusal::Absent)
    );
}

#[test]
fn briefing_turned_off_answers_before_the_pane_is_resolved() {
    let target = local();
    let mut records = Records::default();
    // A reading whose pane this window could not single out, so a refusal that
    // read the roster first would answer `Ambiguous` instead.
    let roster = keep(
        &mut records,
        &target,
        &listing(
            "boot-v1",
            7,
            &[
                ("w1:p1", AgentStatus::Working, 4),
                ("w1:p1", AgentStatus::Blocked, 9),
            ],
        ),
    );

    assert_eq!(
        status_of_pane(false, &roster, "w1:p1", &records, OBSERVED_MS).err(),
        Some(Refusal::Disabled)
    );
}
