// ABOUTME: Pins one bounded record to each verified session a roster names.
// ABOUTME: Marks only the fact a detail showed, and states what a record lost.
#![allow(clippy::expect_used, clippy::unwrap_used)]
use super::*;
use crate::briefing::history::{MAX_SESSIONS, Records, Session};
use spaceport_client::{
    briefing_attention::Failure,
    briefing_catchup::{Change, Unknown},
    briefing_history::MAX_EVENTS,
    briefing_observation::Observation,
    briefing_review::Marked,
};
use std::convert::Infallible;

/// The roster `snapshot` publishes for `target`'s connection.
fn published(target: &ConnectTarget, snapshot: &ClientShellSnapshot) -> Roster {
    let mut roster = attached(target, 3);
    read(&mut roster, target, 3, snapshot);
    roster
}

/// The first row the roster in hand lists.
fn first(roster: &Roster) -> &Observation<Session, Infallible> {
    &roster.held().expect("the reading's roster").rows()[0]
}

/// Reads `snapshot` into `records` as the endpoint does, and answers the roster
/// the reading was kept from.
fn keep(records: &mut Records, target: &ConnectTarget, snapshot: &ClientShellSnapshot) -> Roster {
    let roster = published(target, snapshot);
    records.observe(roster.held());
    roster
}

/// The sessions one roster lists when it has one more than a connection keeps:
/// a pane, and the state change it reported, which stays with the pane wherever
/// a later roster puts it.
fn over_the_ceiling() -> Vec<(String, u64)> {
    (0..=MAX_SESSIONS)
        .map(|index| (format!("w1:p{index}"), index as u64))
        .collect()
}

/// Reads `sessions` into `records` as the endpoint does, in the order given, so a
/// poll that only reorders the roster reports the same sessions as before.
fn keep_sessions(
    records: &mut Records,
    target: &ConnectTarget,
    boot: &str,
    revision: u64,
    sessions: &[(String, u64)],
) -> Roster {
    let agents: Vec<(&str, AgentStatus, u64)> = sessions
        .iter()
        .map(|(pane, sequence)| (pane.as_str(), AgentStatus::Working, *sequence))
        .collect();
    keep(records, target, &listing(boot, revision, &agents))
}

/// The row `polls` lists for `session`.
fn row_of<'a>(polls: &'a Roster, session: &Session) -> &'a Observation<Session, Infallible> {
    polls
        .held()
        .expect("the reading's roster")
        .rows()
        .iter()
        .find(|row| row.session() == session)
        .expect("the roster lists the session")
}

/// Whether this connection keeps no fact of `session` as `polls` lists it.
fn recordless(records: &Records, polls: &Roster, session: &Session) -> bool {
    records
        .detail(row_of(polls, session), Failure::Unreported)
        .catchup()
        .unknown()
        .contains(&Unknown::NoRecord)
}

/// Every session `polls` lists that this connection keeps no fact of.
fn recordless_rows<'a>(records: &Records, polls: &'a Roster) -> Vec<&'a Session> {
    polls
        .held()
        .expect("the reading's roster")
        .rows()
        .iter()
        .filter(|row| {
            records
                .detail(row, Failure::Unreported)
                .catchup()
                .unknown()
                .contains(&Unknown::NoRecord)
        })
        .map(|row| row.session())
        .collect()
}

#[test]
fn a_reading_that_repeats_the_newest_fact_adds_no_fact() {
    let target = local();
    let mut records = Records::default();
    let early = keep(
        &mut records,
        &target,
        &listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]),
    );
    let shown = records.detail(first(&early), Failure::Unreported).shown();
    assert_eq!(
        records.mark_reviewed(first(&early).session(), shown),
        Marked::Advanced
    );

    // The same reading again, and a later revision that reports the same status
    // at the same state change, are one fact between them.
    records.observe(early.held());
    let later = keep(
        &mut records,
        &target,
        &listing("boot-v1", 9, &[("w1:p1", AgentStatus::Working, 4)]),
    );
    let detail = records.detail(first(&later), Failure::Unreported);

    assert!(
        detail.catchup().changes().is_empty(),
        "a repeated status is not a second change"
    );
    assert!(
        detail.catchup().unknown().is_empty(),
        "polling an unchanged session loses nothing"
    );
    assert!(detail.catchup().is_quiet());
}

#[test]
fn a_pane_reused_on_another_host_inherits_no_record() {
    let here = local();
    let studio = ssh("studio");
    let mut records = Records::default();
    let mine = keep(
        &mut records,
        &here,
        &listing("boot-v1", 7, &[("w1:p1", AgentStatus::Done, 4)]),
    );
    let shown = records.detail(first(&mine), Failure::Unreported).shown();
    assert_eq!(
        records.mark_reviewed(first(&mine).session(), shown),
        Marked::Advanced
    );

    // The other host's daemon lists the same pane id, which identifies nothing
    // on this one.
    let theirs = keep(
        &mut records,
        &studio,
        &listing("boot-v1", 7, &[("w1:p1", AgentStatus::Done, 4)]),
    );

    assert_eq!(
        records
            .detail(first(&theirs), Failure::Unreported)
            .catchup()
            .changes()
            .len(),
        1,
        "the other host's fact is new here, not one this person read"
    );
    assert_eq!(
        records.mark_reviewed(first(&theirs).session(), shown),
        Marked::Refused,
        "a marker made on the host that was left names no place here"
    );
}

#[test]
fn recording_one_session_leaves_another_alone() {
    let target = local();
    let mut records = Records::default();
    let early = keep(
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
    let rows = early.held().expect("the reading's roster").rows();
    let working = rows[0].session().clone();
    let waiting = rows[1].session().clone();
    let working_shown = records.detail(&rows[0], Failure::Unreported).shown();
    let waiting_shown = records.detail(&rows[1], Failure::Unreported).shown();
    assert_eq!(
        records.mark_reviewed(&working, working_shown),
        Marked::Advanced
    );
    assert_eq!(
        records.mark_reviewed(&waiting, waiting_shown),
        Marked::Advanced
    );

    // Only the waiting agent moves, at a newer revision.
    let later = keep(
        &mut records,
        &target,
        &listing(
            "boot-v1",
            8,
            &[
                ("w1:p1", AgentStatus::Working, 4),
                ("w1:p2", AgentStatus::Idle, 12),
            ],
        ),
    );
    let rows = later.held().expect("the newer reading's roster").rows();

    let unchanged = records.detail(&rows[0], Failure::Unreported);
    assert!(
        unchanged.catchup().is_quiet(),
        "another session's fact is not this one's change"
    );
    assert_eq!(
        unchanged.shown(),
        working_shown,
        "the fact that was shown is still the newest one this session has"
    );

    let moved = records.detail(&rows[1], Failure::Unreported);
    let changes = moved.catchup().changes();
    assert_eq!(changes.len(), 1);
    assert_eq!(
        changes[0],
        Change::Status {
            observed_at_ms: OBSERVED_MS,
            status: AgentStatus::Idle,
        }
    );
}

#[test]
fn a_fact_recorded_after_the_detail_was_shown_stays_unread() {
    let target = local();
    let mut records = Records::default();
    let opened = keep(
        &mut records,
        &target,
        &listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]),
    );
    let shown = records.detail(first(&opened), Failure::Unreported).shown();

    // The agent changes while the detail stays open.
    let changed = keep(
        &mut records,
        &target,
        &listing("boot-v1", 8, &[("w1:p1", AgentStatus::Blocked, 5)]),
    );

    // Marking what was shown stops at the fact that was shown.
    assert_eq!(
        records.mark_reviewed(first(&changed).session(), shown),
        Marked::Advanced,
        "the interval through the shown fact was kept whole"
    );
    let detail = records.detail(first(&changed), Failure::Unreported);
    let changes = detail.catchup().changes();
    assert_eq!(changes.len(), 1);
    assert_eq!(
        changes[0],
        Change::Status {
            observed_at_ms: OBSERVED_MS,
            status: AgentStatus::Blocked,
        }
    );
    assert_ne!(detail.shown(), shown, "the detail now shows the arrival");

    // Marking that one reads it, and the session is then quiet.
    assert_eq!(
        records.mark_reviewed(first(&changed).session(), detail.shown()),
        Marked::Advanced
    );
    assert!(
        records
            .detail(first(&changed), Failure::Unreported)
            .catchup()
            .is_quiet()
    );
}

#[test]
fn the_same_pane_in_a_new_daemon_boot_starts_a_new_record() {
    let target = local();
    let mut records = Records::default();
    let before = keep(
        &mut records,
        &target,
        &listing("boot-v1", 7, &[("w1:p1", AgentStatus::Done, 4)]),
    );
    let shown = records.detail(first(&before), Failure::Unreported).shown();
    assert_eq!(
        records.mark_reviewed(first(&before).session(), shown),
        Marked::Advanced
    );

    // The daemon restarted: a pane id belongs to the boot that issued it.
    let after = keep(
        &mut records,
        &target,
        &listing("boot-v2", 1, &[("w1:p1", AgentStatus::Working, 1)]),
    );
    let detail = records.detail(first(&after), Failure::Unreported);

    assert_eq!(
        detail.catchup().changes().len(),
        1,
        "the new boot's fact is new here, not one this person read"
    );
    assert_eq!(
        records.mark_reviewed(first(&after).session(), shown),
        Marked::Refused,
        "a marker made in the boot that is gone names no place here"
    );
}

#[test]
fn a_dropped_fact_states_its_gap_instead_of_a_quiet_stretch() {
    let target = local();
    let mut records = Records::default();
    let opened = keep(
        &mut records,
        &target,
        &listing("boot-v1", 1, &[("w1:p1", AgentStatus::Working, 1)]),
    );
    let session = first(&opened).session().clone();
    let shown = records.detail(first(&opened), Failure::Unreported).shown();

    // More readings than one record keeps, so the fact this detail showed is
    // dropped for room before anyone marks it.
    let mut last = opened;
    for revision in 2..=((MAX_EVENTS as u64) + 1) {
        last = keep(
            &mut records,
            &target,
            &listing(
                "boot-v1",
                revision,
                &[("w1:p1", AgentStatus::Working, revision)],
            ),
        );
    }

    let detail = records.detail(first(&last), Failure::Unreported);
    assert!(
        detail.catchup().unknown().contains(&Unknown::Lost),
        "a fact dropped for room is a gap, never a quiet stretch"
    );
    assert!(
        !detail.catchup().changes().is_empty(),
        "the facts the record still keeps are listed"
    );
    assert_eq!(
        records.mark_reviewed(&session, shown),
        Marked::AfterGap,
        "the mark covers an interval this record kept only part of"
    );

    let newest = records.detail(first(&last), Failure::Unreported).shown();
    assert_ne!(newest, shown, "the dropped fact is not the newest one");
    records.mark_reviewed(&session, newest);
    assert!(
        records
            .detail(first(&last), Failure::Unreported)
            .catchup()
            .is_quiet(),
        "a mark of the newest fact leaves nothing unread"
    );
}

#[test]
fn a_reading_that_no_longer_lists_a_session_drops_its_record() {
    let target = local();
    let mut records = Records::default();
    let both = keep(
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
    let gone = first(&both).session().clone();
    let shown = records.detail(first(&both), Failure::Unreported).shown();
    assert_eq!(records.mark_reviewed(&gone, shown), Marked::Advanced);

    keep(
        &mut records,
        &target,
        &listing("boot-v1", 8, &[("w1:p2", AgentStatus::Idle, 5)]),
    );

    assert!(
        records
            .detail(first(&both), Failure::Unreported)
            .catchup()
            .unknown()
            .contains(&Unknown::NoRecord),
        "a session the roster replaced has no interval to report"
    );
    assert_eq!(
        records.mark_reviewed(&gone, shown),
        Marked::Refused,
        "the marker went with the record it was measured against"
    );
}

#[test]
fn a_connection_that_has_published_nothing_keeps_no_record() {
    let target = local();
    let mut records = Records::default();
    let roster = keep(
        &mut records,
        &target,
        &listing("boot-v1", 7, &[("w1:p1", AgentStatus::Done, 4)]),
    );
    let session = first(&roster).session().clone();
    let shown = records.detail(first(&roster), Failure::Unreported).shown();
    assert_eq!(records.mark_reviewed(&session, shown), Marked::Advanced);

    // Another connection start has published no reading yet.
    records.observe(None);

    assert!(
        records
            .detail(first(&roster), Failure::Unreported)
            .catchup()
            .unknown()
            .contains(&Unknown::NoRecord)
    );
    assert_eq!(
        records.mark_reviewed(&session, shown),
        Marked::Refused,
        "a marker of the connection that was left names no place here"
    );
}

#[test]
fn the_record_nobody_opened_makes_room_for_a_new_one() {
    let target = local();
    let mut records = Records::default();
    let sessions = over_the_ceiling();
    let roster = keep_sessions(&mut records, &target, "boot-v1", 1, &sessions);
    let rows = roster.held().expect("the reading's roster").rows();

    assert!(
        recordless(&records, &roster, rows[0].session()),
        "one record over the ceiling is dropped rather than kept unbounded"
    );
    let newest = rows.last().expect("the newest row");
    let shown = records.detail(newest, Failure::Unreported).shown();
    assert_eq!(
        records.mark_reviewed(newest.session(), shown),
        Marked::Advanced,
        "the record listed last is the one kept"
    );
}

#[test]
fn a_record_a_person_opened_survives_a_roster_at_the_ceiling() {
    let target = local();
    let mut records = Records::default();
    let sessions = over_the_ceiling();
    let first_poll = keep_sessions(&mut records, &target, "boot-v1", 1, &sessions);
    // The session at the head of the roster is one nobody opened, so the ceiling
    // keeps no record of it.
    let watched = first_poll.held().expect("the reading's roster").rows()[0]
        .session()
        .clone();
    assert!(
        recordless(&records, &first_poll, &watched),
        "a roster over the ceiling keeps nothing of its first row until a person asks"
    );

    // Opening the detail is the person's own act, and the place it gives the
    // record is what the next poll measures.
    records.open(&first_poll, &watched);
    let filled = keep_sessions(&mut records, &target, "boot-v1", 2, &sessions);
    let shown = records
        .detail(row_of(&filled, &watched), Failure::Unreported)
        .shown();
    assert_eq!(records.mark_reviewed(&watched, shown), Marked::Advanced);

    // Repeated polls, each in another order: the mark the person made stays the
    // newest fact their detail shows, and a row nobody opened makes room.
    let mut reordered = sessions.clone();
    reordered.reverse();
    for revision in 3..=6u64 {
        let polled = if revision % 2 == 0 {
            &reordered
        } else {
            &sessions
        };
        let polls = keep_sessions(&mut records, &target, "boot-v1", revision, polled);
        let detail = records.detail(row_of(&polls, &watched), Failure::Unreported);
        assert_eq!(
            detail.shown(),
            shown,
            "a poll of the roster does not move the fact the person read"
        );
        assert!(
            detail.catchup().is_quiet(),
            "a roster that only reorders itself reads nothing new"
        );
        assert_eq!(
            recordless_rows(&records, &polls).len(),
            1,
            "one record over the ceiling is dropped, however often the roster is read"
        );
        assert!(
            !recordless(&records, &polls, &watched),
            "the record a person opened is not the one that makes room"
        );
    }
}

#[test]
fn a_person_opening_a_detail_outranks_the_rosters_order() {
    let target = local();
    let mut records = Records::default();
    let sessions: Vec<(String, u64)> = (0..MAX_SESSIONS)
        .map(|index| (format!("w1:p{index}"), index as u64))
        .collect();
    let opened = keep_sessions(&mut records, &target, "boot-v1", 1, &sessions);
    let watched = opened.held().expect("the reading's roster").rows()[0]
        .session()
        .clone();
    records.open(&opened, &watched);
    let shown = records
        .detail(row_of(&opened, &watched), Failure::Unreported)
        .shown();
    assert_eq!(records.mark_reviewed(&watched, shown), Marked::Advanced);

    // A session nobody opened arrives, and the roster puts it ahead of the one
    // the person read: roster order alone turns out the session at the top.
    let mut grown = vec![("w1:new".to_owned(), 99_u64)];
    grown.extend(sessions.clone());
    let polls = keep_sessions(&mut records, &target, "boot-v1", 2, &grown);

    let detail = records.detail(row_of(&polls, &watched), Failure::Unreported);
    assert_eq!(
        detail.shown(),
        shown,
        "the fact a person read is still the newest one their detail shows"
    );
    assert!(detail.catchup().is_quiet());
    assert!(
        !recordless(&records, &polls, &watched),
        "the row a roster lists first does not outrank a person's read"
    );
    assert_eq!(
        recordless_rows(&records, &polls).len(),
        1,
        "the newcomer is the row left without a record, not one the person read"
    );
}

#[test]
fn a_daemon_boot_that_started_again_keeps_none_of_what_a_person_opened() {
    let target = local();
    let mut records = Records::default();
    let sessions = over_the_ceiling();
    let before = keep_sessions(&mut records, &target, "boot-v1", 1, &sessions);
    let watched = before.held().expect("the reading's roster").rows()[0]
        .session()
        .clone();
    records.open(&before, &watched);
    let filled = keep_sessions(&mut records, &target, "boot-v1", 2, &sessions);
    let shown = records
        .detail(row_of(&filled, &watched), Failure::Unreported)
        .shown();
    assert_eq!(records.mark_reviewed(&watched, shown), Marked::Advanced);

    // The daemon restarts: the pane ids the person opened belong to the boot that
    // issued them, so the place that read held goes with it.
    let restarted = keep_sessions(&mut records, &target, "boot-v2", 1, &sessions);
    // An old click delivered after restart must not displace another row.
    records.open(&restarted, &watched);
    let renewed = restarted.held().expect("the restarted roster").rows()[0]
        .session()
        .clone();
    assert!(
        recordless(&records, &restarted, &renewed),
        "the new boot's first row holds nothing, as a fresh start does"
    );
    assert_eq!(
        records.mark_reviewed(&renewed, shown),
        Marked::Refused,
        "a marker made in the boot that is gone names no place here"
    );
    assert_eq!(
        recordless_rows(&records, &restarted).len(),
        1,
        "the new boot fills the ceiling from its own roster alone"
    );
}
