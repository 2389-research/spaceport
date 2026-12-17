// ABOUTME: Proves a mark reaches the boundary a caller observed and nothing newer.
// ABOUTME: Pins the two refusals a boundary adds, and the reading's own five.
#![allow(clippy::expect_used, clippy::unwrap_used)]
use super::*;
use crate::briefing::{
    history::Records,
    mark::{Refusal, mark_of_pane},
    status::{Refusal as StatusRefusal, status_of_pane},
};
use spaceport_client::{
    briefing_attention::Failure, briefing_catchup::Unknown, briefing_history::Marker,
    briefing_review::Marked,
};
use std::str::FromStr;

/// The boundary a status of `pane` reports in the reading `records` were kept
/// from, as the text a caller would hold.
fn boundary(roster: &Roster, records: &Records, pane: &str) -> String {
    status_of_pane(true, roster, pane, records, OBSERVED_MS)
        .expect("a pane its reading lists once")
        .through()
        .to_string()
}

/// `through`, with its position moved forward by one: a place this record has
/// not observed.
fn ahead(through: &str) -> String {
    let (issuer, ordinal) = through.split_once(':').expect("a record and a position");
    let ordinal: u64 = ordinal.parse().expect("a counted position");
    format!("{issuer}:{}", ordinal + 1)
}

/// How many changes the reading still holds unread for `pane`.
fn unread(roster: &Roster, records: &Records, pane: &str) -> usize {
    status_of_pane(true, roster, pane, records, OBSERVED_MS)
        .expect("a pane its reading lists once")
        .status()
        .unread()
}

#[test]
fn a_mark_reaches_the_boundary_a_status_reported_and_no_further() {
    let target = local();
    let mut records = Records::default();
    let roster = keep(
        &mut records,
        &target,
        &listing("boot-v1", 7, &[("w1:p1", AgentStatus::Blocked, 4)]),
    );
    let through = boundary(&roster, &records, "w1:p1");
    assert_eq!(unread(&roster, &records, "w1:p1"), 1);

    assert_eq!(
        mark_of_pane(true, &roster, "w1:p1", &through, &mut records),
        Ok(Marked::Advanced)
    );
    assert_eq!(
        unread(&roster, &records, "w1:p1"),
        0,
        "what the boundary covered is read"
    );
}

#[test]
fn a_change_that_arrives_after_the_boundary_stays_unread() {
    let target = local();
    let mut records = Records::default();
    let roster = keep(
        &mut records,
        &target,
        &listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]),
    );
    let through = boundary(&roster, &records, "w1:p1");

    // Another fact is kept before the mark, as a reading that arrives while a
    // caller is reading does.
    let newer = keep(
        &mut records,
        &target,
        &listing("boot-v1", 8, &[("w1:p1", AgentStatus::Blocked, 5)]),
    );

    assert_eq!(
        mark_of_pane(true, &newer, "w1:p1", &through, &mut records),
        Ok(Marked::Advanced)
    );
    assert_eq!(
        unread(&newer, &records, "w1:p1"),
        1,
        "the fact after the boundary was not read on the caller's behalf"
    );
}

#[test]
fn marking_one_interval_twice_moves_nothing() {
    let target = local();
    let mut records = Records::default();
    let roster = keep(
        &mut records,
        &target,
        &listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]),
    );
    let through = boundary(&roster, &records, "w1:p1");

    assert_eq!(
        mark_of_pane(true, &roster, "w1:p1", &through, &mut records),
        Ok(Marked::Advanced)
    );
    assert_eq!(
        mark_of_pane(true, &roster, "w1:p1", &through, &mut records),
        Ok(Marked::Unchanged)
    );
    assert_eq!(unread(&roster, &records, "w1:p1"), 0);
}

#[test]
fn a_boundary_another_record_issued_is_elsewhere() {
    let target = local();
    let mut mine = Records::default();
    let roster = keep(
        &mut mine,
        &target,
        &listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]),
    );
    // Another set of records read the same session: it numbers itself, so a
    // position it issued is no place in this one.
    let mut theirs = Records::default();
    let displayed = keep(
        &mut theirs,
        &target,
        &listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]),
    );
    let other = boundary(&displayed, &theirs, "w1:p1");
    assert_ne!(other, boundary(&roster, &mine, "w1:p1"));

    assert_eq!(
        mark_of_pane(true, &roster, "w1:p1", &other, &mut mine),
        Err(Refusal::Elsewhere)
    );
    assert_eq!(
        unread(&roster, &mine, "w1:p1"),
        1,
        "the refused mark read nothing"
    );
}

#[test]
fn a_boundary_ahead_of_every_observed_fact_is_a_future_one() {
    let target = local();
    let mut records = Records::default();
    let roster = keep(
        &mut records,
        &target,
        &listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]),
    );
    let through = boundary(&roster, &records, "w1:p1");

    assert_eq!(
        mark_of_pane(true, &roster, "w1:p1", &ahead(&through), &mut records),
        Err(Refusal::Ahead),
        "a fact nobody has seen has nothing to read up to it"
    );
    assert_eq!(unread(&roster, &records, "w1:p1"), 1);
}

#[test]
fn text_that_names_no_position_is_unreadable() {
    let target = local();
    let mut records = Records::default();
    let roster = keep(
        &mut records,
        &target,
        &listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]),
    );

    for text in ["", "w1:p1", "3", "3:", ":", "0:1", "a:b", "1:2:3"] {
        assert_eq!(
            mark_of_pane(true, &roster, "w1:p1", text, &mut records),
            Err(Refusal::Unreadable),
            "{text:?}"
        );
    }
}

#[test]
fn a_session_this_connection_kept_nothing_of_holds_only_its_start() {
    let target = local();
    let mut records = Records::default();
    // A reading is in hand and nothing of it has been kept, so the only place
    // the session has is the start every record shares.
    let roster = published(
        &target,
        &listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]),
    );
    let through = boundary(&roster, &records, "w1:p1");
    assert_eq!(
        Marker::from_str(&through),
        Ok(Marker::NONE),
        "a record with no fact reports the start of the stream"
    );

    assert_eq!(
        mark_of_pane(true, &roster, "w1:p1", &through, &mut records),
        Ok(Marked::Unchanged),
        "there is nothing kept to read"
    );
    assert_eq!(
        mark_of_pane(true, &roster, "w1:p1", "9:9", &mut records),
        Err(Refusal::Elsewhere),
        "and no other position is a place here"
    );
    let row = selecting(&roster, "w1:p1")
        .resolve(&roster)
        .expect("the row it named");
    assert!(
        records
            .detail(row, Failure::Unreported)
            .catchup()
            .unknown()
            .contains(&Unknown::NoRecord),
        "a refused mark keeps no record either"
    );
}

#[test]
fn a_mark_is_refused_for_the_reasons_a_status_reports_none() {
    let target = local();
    let mut records = Records::default();
    let roster = keep(
        &mut records,
        &target,
        &listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]),
    );
    let through = boundary(&roster, &records, "w1:p1");

    assert_eq!(
        mark_of_pane(false, &roster, "w1:p1", &through, &mut records),
        Err(Refusal::Reading(StatusRefusal::Disabled)),
        "a disabled entry marks nothing, whatever the boundary names"
    );
    assert_eq!(
        mark_of_pane(true, &roster, "w1:p9", &through, &mut records),
        Err(Refusal::Reading(StatusRefusal::Stale)),
        "a pane the reading does not list is no substitute for one it does"
    );
    let twice = keep(
        &mut records,
        &target,
        &listing(
            "boot-v1",
            8,
            &[
                ("w1:p1", AgentStatus::Working, 4),
                ("w1:p1", AgentStatus::Blocked, 9),
            ],
        ),
    );
    assert_eq!(
        mark_of_pane(true, &twice, "w1:p1", &through, &mut records),
        Err(Refusal::Reading(StatusRefusal::Ambiguous)),
        "two readings of one session identify no single one of them to mark"
    );
}

#[test]
fn a_connection_that_has_read_nothing_marks_nothing() {
    let target = local();
    let mut roster = attached(&target, 3);
    read(
        &mut roster,
        &target,
        3,
        &listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]),
    );
    // A new connection start has published no reading.
    roster.read(&target, 4, None, OBSERVED_MS);

    assert_eq!(
        mark_of_pane(true, &roster, "w1:p1", "0:0", &mut Records::default()),
        Err(Refusal::Reading(StatusRefusal::Absent))
    );
}

#[test]
fn records_kept_in_another_connection_mark_nothing() {
    let target = local();
    let mut records = Records::default();
    let roster = keep(
        &mut records,
        &target,
        &listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]),
    );
    let through = boundary(&roster, &records, "w1:p1");

    // The link starts again over the same daemon boot and names the same pane,
    // so only the counted connection start differs.
    let mut restarted = attached(&target, 4);
    read(
        &mut restarted,
        &target,
        4,
        &listing("boot-v1", 1, &[("w1:p1", AgentStatus::Blocked, 9)]),
    );

    assert_eq!(
        mark_of_pane(true, &restarted, "w1:p1", &through, &mut records),
        Err(Refusal::Reading(StatusRefusal::Detached)),
        "another connection's marker is not this reading's"
    );
}
