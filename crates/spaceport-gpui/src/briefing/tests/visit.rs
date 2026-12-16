// ABOUTME: Pins one open detail to the reading and session it was opened in.
// ABOUTME: Marks only the fact a display acknowledged, never one merely prepared.
#![allow(clippy::expect_used, clippy::unwrap_used)]
use super::*;
use crate::briefing::{
    history::{MAX_SESSIONS, Records},
    status,
    visit::{Refusal, Visit},
};
use spaceport_client::{
    briefing_attention::Failure,
    briefing_catchup::{Change, Unknown},
    briefing_review::Marked,
    briefing_status::Age,
};

/// One more session than a connection keeps a record of: a pane, and the state
/// change it reported, which stays with the pane wherever a later roster puts
/// it.
fn over_the_ceiling() -> Vec<(String, u64)> {
    (0..=MAX_SESSIONS)
        .map(|index| (format!("w1:p{index}"), index as u64))
        .collect()
}

/// Reads `sessions` into `records` as the endpoint does, each reporting that it
/// is working at the state change the list gives it.
fn keep_sessions(
    records: &mut Records,
    target: &ConnectTarget,
    revision: u64,
    sessions: &[(String, u64)],
) -> Roster {
    let agents: Vec<(&str, AgentStatus, u64)> = sessions
        .iter()
        .map(|(pane, sequence)| (pane.as_str(), AgentStatus::Working, *sequence))
        .collect();
    keep(records, target, &listing("boot-v1", revision, &agents))
}

/// How many facts of `session` the client's own detail for `roster` still lists
/// as unread, which is what a mark of the person's would have read.
fn unread(records: &Records, roster: &Roster, session: &Key) -> usize {
    let rows = roster.held().expect("the reading's roster").rows();
    let row = rows
        .iter()
        .find(|row| row.session() == session)
        .expect("a row naming the session");
    records
        .detail(row, Failure::Unreported)
        .catchup()
        .changes()
        .len()
}

/// Opens the visit of the one session `roster` names and displays its detail,
/// which is what a window does before the person marks anything.
fn opened_displayed(roster: &Roster, records: &mut Records, selection: &Selection) -> Visit {
    let mut visit = Visit::open(roster, records, selection, &std::sync::Arc::new(()))
        .expect("a session its reading names");
    let detail = visit
        .prepare(roster, records)
        .expect("the detail it opened");
    visit.display(&detail).expect("the detail it shows");
    visit
}

#[test]
fn opening_a_visit_keeps_its_record_at_the_ceiling() {
    let target = local();
    let mut records = Records::default();
    let sessions = over_the_ceiling();
    let roster = keep_sessions(&mut records, &target, 1, &sessions);
    let top = roster.held().expect("the reading's roster").rows()[0]
        .session()
        .clone();
    let selection = Selection::new(top);

    // A roster over the ceiling keeps nothing of its first row until a person
    // asks about it.
    let row = selection.resolve(&roster).expect("the row it selected");
    assert!(
        records
            .detail(row, Failure::Unreported)
            .catchup()
            .unknown()
            .contains(&Unknown::NoRecord)
    );

    // Opening the detail is the person's own act, and the place it gives the
    // record is what the next poll measures.
    let mut visit = Visit::open(&roster, &mut records, &selection, &std::sync::Arc::new(()))
        .expect("a session its reading names");
    let later = keep_sessions(&mut records, &target, 2, &sessions);
    let detail = visit
        .prepare(&later, &records)
        .expect("the detail it opened");

    assert!(
        !detail.catchup().unknown().contains(&Unknown::NoRecord),
        "the record the person opened is not the one the ceiling makes room with"
    );
    assert_eq!(detail.catchup().changes().len(), 1);
    visit.display(&detail).expect("the detail it shows");
    assert_eq!(visit.review(&later, &mut records), Ok(Marked::Advanced));
}

#[test]
fn preparing_shows_the_clients_detail_without_reading_it() {
    let target = local();
    let mut records = Records::default();
    let roster = keep(
        &mut records,
        &target,
        &listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]),
    );
    let selection = selecting(&roster, "w1:p1");
    let mut visit = Visit::open(&roster, &mut records, &selection, &std::sync::Arc::new(()))
        .expect("a session its reading names");

    let first = visit
        .prepare(&roster, &records)
        .expect("the detail it opened");
    let again = visit
        .prepare(&roster, &records)
        .expect("the same detail again");

    assert_eq!(again.shown(), first.shown());
    assert_eq!(
        again.catchup().changes().len(),
        1,
        "preparing reads nothing: the fact is still the person's to mark"
    );
    assert!(again.catchup().unknown().is_empty());
    assert_eq!(
        visit.review(&roster, &mut records),
        Err(Refusal::Undisplayed),
        "a detail prepared but never displayed is not one the person read"
    );

    // Displaying the detail, and then the person's own mark, is what reads it.
    visit.display(&again).expect("the detail it shows");
    assert_eq!(visit.review(&roster, &mut records), Ok(Marked::Advanced));
    assert!(
        visit
            .prepare(&roster, &records)
            .expect("the detail after the mark")
            .catchup()
            .is_quiet()
    );
}

#[test]
fn a_review_reaches_only_the_fact_the_detail_displayed() {
    let target = local();
    let mut records = Records::default();
    let roster = keep(
        &mut records,
        &target,
        &listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]),
    );
    let selection = selecting(&roster, "w1:p1");
    let mut visit = Visit::open(&roster, &mut records, &selection, &std::sync::Arc::new(()))
        .expect("a session its reading names");
    let first = visit
        .prepare(&roster, &records)
        .expect("the detail it opened");
    let shown = first.shown();
    visit.display(&first).expect("the detail it shows");

    // The agent changes while the detail stays open, so the record holds a fact
    // this visit never showed.
    let changed = keep(
        &mut records,
        &target,
        &listing("boot-v1", 8, &[("w1:p1", AgentStatus::Blocked, 5)]),
    );
    assert_eq!(
        visit.review(&changed, &mut records),
        Ok(Marked::Advanced),
        "the interval through the shown fact was kept whole"
    );

    // The arrival the detail never displayed is still unread.
    let detail = visit.prepare(&changed, &records).expect("the detail now");
    assert_eq!(detail.catchup().changes().len(), 1);
    assert_eq!(
        detail.catchup().changes()[0],
        Change::Status {
            observed_at_ms: OBSERVED_MS,
            status: AgentStatus::Blocked,
        }
    );
    assert_ne!(detail.shown(), shown, "the detail now shows the arrival");

    // Marking the fact this detail displays reads it.
    visit.display(&detail).expect("the detail it shows");
    assert_eq!(visit.review(&changed, &mut records), Ok(Marked::Advanced));
    assert!(
        visit
            .prepare(&changed, &records)
            .expect("the detail after the mark")
            .catchup()
            .is_quiet()
    );
}

#[test]
fn a_prepared_detail_never_advances_the_review() {
    let target = local();
    let mut records = Records::default();
    let roster = keep(
        &mut records,
        &target,
        &listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]),
    );
    let selection = selecting(&roster, "w1:p1");
    let mut visit = Visit::open(&roster, &mut records, &selection, &std::sync::Arc::new(()))
        .expect("a session its reading names");
    let first = visit
        .prepare(&roster, &records)
        .expect("the detail it opened");
    visit.display(&first).expect("the detail it shows");
    assert_eq!(visit.review(&roster, &mut records), Ok(Marked::Advanced));

    // The agent changes while the detail stays open, and the window prepares the
    // newer detail without the person having it on screen yet.
    let changed = keep(
        &mut records,
        &target,
        &listing("boot-v1", 8, &[("w1:p1", AgentStatus::Blocked, 5)]),
    );
    let newer = visit.prepare(&changed, &records).expect("the newer detail");
    assert_ne!(newer.shown(), first.shown());
    assert_eq!(
        visit.display(&first),
        Err(Refusal::Unprepared),
        "an acknowledgement names the detail this visit just prepared"
    );

    // A review reaches only the fact that was displayed, and repeating it marks
    // none of the arrival the newer, undisplayed detail shows.
    assert_eq!(
        visit.review(&changed, &mut records),
        Ok(Marked::Unchanged),
        "no fact is marked from a detail the person never saw"
    );
    let shown = visit
        .prepare(&changed, &records)
        .expect("the detail after the review");
    assert_eq!(shown.catchup().changes().len(), 1);
    assert_eq!(
        shown.catchup().changes()[0],
        Change::Status {
            observed_at_ms: OBSERVED_MS,
            status: AgentStatus::Blocked,
        },
        "the newer detail's fact is still the person's to read"
    );

    // Displaying the newer detail is what lets a review reach its fact.
    visit.display(&shown).expect("the newer detail on display");
    assert_eq!(visit.review(&changed, &mut records), Ok(Marked::Advanced));
}

#[test]
fn a_review_before_a_detail_was_displayed_marks_nothing() {
    let target = local();
    let mut records = Records::default();
    let roster = keep(
        &mut records,
        &target,
        &listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]),
    );
    let selection = selecting(&roster, "w1:p1");
    let mut visit = Visit::open(&roster, &mut records, &selection, &std::sync::Arc::new(()))
        .expect("a session its reading names");

    assert_eq!(
        visit.review(&roster, &mut records),
        Err(Refusal::Undisplayed),
        "a visit that showed nothing has read nothing"
    );
    assert_eq!(
        unread(&records, &roster, selection.key()),
        1,
        "no fact was read on the person's behalf"
    );
}

#[test]
fn another_visits_display_reaches_no_mark() {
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
                ("w1:p2", AgentStatus::Idle, 5),
            ],
        ),
    );
    let mut first = Visit::open(
        &roster,
        &mut records,
        &selecting(&roster, "w1:p1"),
        &std::sync::Arc::new(()),
    )
    .expect("a session its reading names");
    let other = selecting(&roster, "w1:p2");
    let mut second = Visit::open(&roster, &mut records, &other, &std::sync::Arc::new(()))
        .expect("a session its reading names");

    let theirs = first
        .prepare(&roster, &records)
        .expect("the first visit's detail");
    first
        .display(&theirs)
        .expect("the first visit's own detail");

    assert_eq!(
        second.display(&theirs),
        Err(Refusal::Unprepared),
        "a detail is displayed only by the visit that prepared it"
    );
    assert_eq!(
        second.review(&roster, &mut records),
        Err(Refusal::Undisplayed),
        "no display is carried from one visit to another"
    );
    assert_eq!(
        unread(&records, &roster, other.key()),
        1,
        "the other session's fact is still unread"
    );
    assert_eq!(
        first.review(&roster, &mut records),
        Ok(Marked::Advanced),
        "the visit that displayed its own detail still marks it"
    );
}

#[test]
fn a_reopened_visit_marks_nothing_until_its_own_display() {
    let target = local();
    let mut records = Records::default();
    let roster = keep(
        &mut records,
        &target,
        &listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]),
    );
    let selection = selecting(&roster, "w1:p1");
    let mut first = opened_displayed(&roster, &mut records, &selection);
    let shown = first
        .prepare(&roster, &records)
        .expect("the detail it shows");
    first
        .review(&roster, &mut records)
        .expect("the person's mark");

    // The person leaves the detail and comes back: the visit they open next
    // starts with nothing displayed, even for the same session and record.
    let mut again = Visit::open(&roster, &mut records, &selection, &std::sync::Arc::new(()))
        .expect("the session again");
    assert_eq!(
        again.display(&shown),
        Err(Refusal::Unprepared),
        "no display carries over from the visit before it"
    );
    assert_eq!(
        again.review(&roster, &mut records),
        Err(Refusal::Undisplayed)
    );

    // Its own detail, once displayed, marks nothing the earlier visit read.
    let detail = again
        .prepare(&roster, &records)
        .expect("the detail it opened");
    assert!(
        detail.catchup().is_quiet(),
        "the fact the first visit read is still read"
    );
    assert_eq!(detail.shown(), shown.shown());
    assert_eq!(again.display(&shown), Err(Refusal::Unprepared));
    assert_eq!(
        again.review(&roster, &mut records),
        Err(Refusal::Undisplayed)
    );
    again.display(&detail).expect("the detail it shows");
    assert_eq!(
        again.review(&roster, &mut records),
        Ok(Marked::Unchanged),
        "nothing is marked twice"
    );
}

#[test]
fn a_visit_is_not_opened_onto_another_connections_records() {
    let target = local();
    let mut records = Records::default();
    let roster = keep(
        &mut records,
        &target,
        &listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]),
    );
    let selection = selecting(&roster, "w1:p1");

    // The link starts again over the same daemon boot and names the same pane,
    // so only the counted connection start tells the two readings apart.
    let mut restarted = attached(&target, 4);
    read(
        &mut restarted,
        &target,
        4,
        &listing("boot-v1", 1, &[("w1:p1", AgentStatus::Working, 4)]),
    );

    assert_eq!(
        Visit::open(
            &restarted,
            &mut records,
            &selection,
            &std::sync::Arc::new(())
        )
        .err(),
        Some(Refusal::Detached),
        "the records in hand are the connection that was left"
    );
    assert_eq!(
        unread(&records, &roster, selection.key()),
        1,
        "no record is kept from the reading the visit was refused in"
    );
}

#[test]
fn a_visit_whose_records_left_its_connection_shows_and_marks_nothing() {
    let target = local();
    let mut records = Records::default();
    let roster = keep(
        &mut records,
        &target,
        &listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]),
    );
    let selection = selecting(&roster, "w1:p1");
    let mut visit = opened_displayed(&roster, &mut records, &selection);
    let shown = visit
        .prepare(&roster, &records)
        .expect("the detail it shows");

    // The link starts again and the records in hand follow the new connection,
    // while the visit still holds the roster it was opened from. The pane id and
    // the daemon boot are the same, so only the records say the two readings are
    // different.
    let mut restarted = attached(&target, 4);
    read(
        &mut restarted,
        &target,
        4,
        &listing("boot-v1", 1, &[("w1:p1", AgentStatus::Working, 4)]),
    );
    records.observe(restarted.held());

    assert_eq!(
        visit.prepare(&roster, &records).err(),
        Some(Refusal::Detached),
        "a detail is never prepared from another connection's record"
    );
    assert_eq!(
        visit.display(&shown),
        Err(Refusal::Unprepared),
        "a detail shown against records that moved on is forgotten"
    );
    assert_eq!(
        visit.review(&roster, &mut records),
        Err(Refusal::Detached),
        "a mark is never made in another connection's records"
    );
    assert_eq!(
        unread(&records, &restarted, selection.key()),
        1,
        "the new connection's fact is still unread"
    );
}

#[test]
fn a_roster_read_on_another_host_ends_the_visit() {
    let here = local();
    let mut records = Records::default();
    let roster = keep(
        &mut records,
        &here,
        &listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]),
    );
    let selection = selecting(&roster, "w1:p1");
    let mut visit = Visit::open(&roster, &mut records, &selection, &std::sync::Arc::new(()))
        .expect("a session its reading names");
    let detail = visit
        .prepare(&roster, &records)
        .expect("the detail it showed");
    visit.display(&detail).expect("the detail it shows");

    // Another host lists the same pane id in a boot of the same name: a pane id
    // exists on every host, so that reading is another set of records.
    let elsewhere = published(
        &ssh("studio"),
        &listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]),
    );

    assert_eq!(
        visit.prepare(&elsewhere, &records).err(),
        Some(Refusal::Detached)
    );
    assert_eq!(
        visit.display(&detail),
        Err(Refusal::Unprepared),
        "a detail shown in one connection is not acknowledged in another"
    );
    assert_eq!(
        visit.review(&elsewhere, &mut records),
        Err(Refusal::Detached),
        "a mark is never carried to another host"
    );
    assert_eq!(
        unread(&records, &roster, selection.key()),
        1,
        "nothing was marked in the record the visit was opened in"
    );
    assert_eq!(
        visit.review(&roster, &mut records),
        Err(Refusal::Undisplayed),
        "the visit forgot what it showed rather than resuming it"
    );
}

#[test]
fn a_connection_restart_ends_the_visit() {
    let target = local();
    let mut records = Records::default();
    let roster = keep(
        &mut records,
        &target,
        &listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]),
    );
    let selection = selecting(&roster, "w1:p1");
    let mut visit = Visit::open(&roster, &mut records, &selection, &std::sync::Arc::new(()))
        .expect("a session its reading names");
    let detail = visit
        .prepare(&roster, &records)
        .expect("the detail it showed");
    visit.display(&detail).expect("the detail it shows");

    // The link starts again over the same daemon boot and lists the same row.
    let mut restarted = attached(&target, 4);
    read(
        &mut restarted,
        &target,
        4,
        &listing("boot-v1", 1, &[("w1:p1", AgentStatus::Working, 4)]),
    );

    assert_eq!(
        visit.prepare(&restarted, &records).err(),
        Some(Refusal::Detached)
    );
    assert_eq!(
        visit.review(&restarted, &mut records),
        Err(Refusal::Detached),
        "a detail opened in one connection is not reviewed in the next"
    );
    assert_eq!(
        unread(&records, &roster, selection.key()),
        1,
        "nothing was marked in the record the visit was opened in"
    );
}

#[test]
fn a_reading_that_no_longer_shows_the_session_forgets_its_display() {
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
                ("w1:p2", AgentStatus::Idle, 5),
            ],
        ),
    );
    let selection = selecting(&roster, "w1:p1");
    let mut visit = opened_displayed(&roster, &mut records, &selection);

    // The agent leaves, and the reading in hand lists only the other session.
    let narrowed = published(
        &target,
        &listing("boot-v1", 8, &[("w1:p2", AgentStatus::Idle, 5)]),
    );
    let why = selection
        .resolve(&narrowed)
        .expect_err("the session the newer reading leaves out");

    assert_eq!(
        visit.prepare(&narrowed, &records).err(),
        Some(Refusal::Unresolved(why))
    );
    assert_eq!(
        visit.review(&narrowed, &mut records),
        Err(Refusal::Unresolved(why)),
        "no mark is made for a session the reading in hand does not name"
    );
    assert_eq!(
        unread(&records, &roster, selection.key()),
        1,
        "nothing was marked in the record the visit was opened in"
    );
    assert_eq!(
        visit.review(&roster, &mut records),
        Err(Refusal::Undisplayed),
        "a display shown against a reading that stopped naming the session is forgotten"
    );

    // The person opens the detail again and reads the fact themselves.
    let shown = visit.prepare(&roster, &records).expect("the detail again");
    visit.display(&shown).expect("the detail on display");
    assert_eq!(visit.review(&roster, &mut records), Ok(Marked::Advanced));
}

#[test]
fn a_reading_that_cannot_identify_the_session_forgets_its_display() {
    let target = local();
    let mut records = Records::default();
    let roster = keep(
        &mut records,
        &target,
        &listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]),
    );
    let selection = selecting(&roster, "w1:p1");
    let mut visit = opened_displayed(&roster, &mut records, &selection);

    // The daemon lists the pane twice, so neither entry is the session.
    let doubled = published(
        &target,
        &listing(
            "boot-v1",
            8,
            &[
                ("w1:p1", AgentStatus::Working, 4),
                ("w1:p1", AgentStatus::Blocked, 5),
            ],
        ),
    );
    let why = selection
        .resolve(&doubled)
        .expect_err("a pane the reading lists twice");

    assert_eq!(
        visit.prepare(&doubled, &records).err(),
        Some(Refusal::Unresolved(why))
    );
    assert_eq!(
        visit.review(&roster, &mut records),
        Err(Refusal::Undisplayed),
        "a display shown against an ambiguous reading is forgotten"
    );
    assert_eq!(
        unread(&records, &roster, selection.key()),
        1,
        "nothing was marked in the record the visit was opened in"
    );
}

/// A status is the detail's own facts, and only the reading the visit was opened
/// in may report it: the connection that replaced that reading says nothing.
#[test]
fn a_visit_reports_no_status_from_another_connections_records() {
    let target = local();
    let mut records = Records::default();
    let roster = keep(
        &mut records,
        &target,
        &listing("boot-v1", 7, &[("w1:p1", AgentStatus::Blocked, 4)]),
    );
    let selection = selecting(&roster, "w1:p1");
    let visit = Visit::open(&roster, &mut records, &selection, &std::sync::Arc::new(()))
        .expect("a session its reading names");

    // The status is the catch-up the detail shows, asked at the caller's time.
    let reported = visit
        .status(&roster, &records, true, OBSERVED_MS + 60_000)
        .expect("a session its own reading names");
    let row = selection.resolve(&roster).expect("the row it selected");
    let detail = records.detail(row, Failure::Unreported);
    assert_eq!(reported.label(), detail.catchup().label());
    assert_eq!(reported.unread(), detail.catchup().changes().len());
    assert_eq!(reported.gaps(), detail.catchup().unknown());
    assert_eq!(reported.age(), Age::Elapsed { ms: 60_000 });

    // The link starts again over the same daemon boot and names the same pane,
    // so only the counted connection start tells the two readings apart.
    let mut restarted = attached(&target, 4);
    read(
        &mut restarted,
        &target,
        4,
        &listing("boot-v1", 1, &[("w1:p1", AgentStatus::Blocked, 9)]),
    );
    records.observe(restarted.held());

    assert_eq!(
        visit.status(&restarted, &records, true, OBSERVED_MS).err(),
        Some(status::Refusal::Detached),
        "a status is never reported from the connection that replaced the visit's"
    );
    assert_eq!(
        visit.status(&roster, &records, true, OBSERVED_MS).err(),
        Some(status::Refusal::Detached),
        "and the reading the visit was opened in has no records here any more"
    );
}
