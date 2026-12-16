// ABOUTME: Exercises one session's bounded status: label, age, review and gaps.
// ABOUTME: Pins the three refusals and that no private fact reaches the status.
use super::*;
use crate::{
    briefing_attention::{Attention, Failure},
    briefing_catchup::{Catchup, Unknown},
    briefing_history::{History, MAX_EVENTS, Recorded},
    briefing_observation::{Coverage, Observation, Reading, Report, Source},
    briefing_review::{Marked, Review},
    briefing_roster::{Attachment, Roster, RosterReader},
    briefing_status::{Age, Refusal, Status},
    session_key::{ConnectionGeneration, Location, SessionKey},
};

/// Every test here reads plain strings as its host, terminal, conversation and
/// request, none of which a status inspects.
type Reader = RosterReader<&'static str, &'static str, &'static str, &'static str>;
type Shown = Roster<&'static str, &'static str, &'static str, &'static str>;
type Session = SessionKey<&'static str, &'static str, &'static str>;
type Row = Observation<Session, &'static str>;

/// The fixture's own daemon boot, revision and pane, named once here.
const BOOT: &str = "boot-v1";
const REVISION: u64 = 7;
const PANE: &str = "w1:p1";

/// The time every test reads its snapshot at, so each age is the test's own.
const OBSERVED_MS: u64 = 1_766_016_000_000;

/// The wording a caller must never read back out of a status, planted in a
/// request beside a session it belongs to.
const PRIVATE_REQUEST: &str = "deploy with the production secret";

/// The protocol's own snapshot: boot [`BOOT`], revision [`REVISION`], and one
/// agent in pane [`PANE`], waiting for the person.
fn fixture() -> ClientShellSnapshot {
    serde_json::from_str(SNAPSHOT).expect("the fixture snapshot")
}

/// One agent as the daemon lists it: the fixture's own row, reported again for
/// `pane` with the status and state-change sequence that reading gave it.
fn agent(pane: &str, status: AgentStatus, sequence: u64) -> ClientShellAgent {
    let mut agent = fixture()
        .agents
        .into_iter()
        .next()
        .expect("the fixture's agent");
    agent.pane_id = pane.to_owned();
    agent.agent_status = status;
    agent.state_change_seq = sequence;
    agent
}

/// The fixture's snapshot listing `agents` in the daemon's order.
fn snapshot(listed: &[(&str, AgentStatus, u64)]) -> ClientShellSnapshot {
    let mut snapshot = fixture();
    snapshot.agents = listed
        .iter()
        .map(|&(pane, status, sequence)| agent(pane, status, sequence))
        .collect();
    snapshot
}

/// Reads `snapshot` into the roster `host`'s connection `started` shows, at
/// [`OBSERVED_MS`].
fn read_roster(host: &'static str, started: u64, snapshot: &ClientShellSnapshot) -> Arc<Shown> {
    let attachment = Attachment::new(host, ConnectionGeneration::new(started));
    let mut reader = Reader::new(attachment.clone());
    reader
        .read(&attachment, snapshot, OBSERVED_MS)
        .expect("a reading from its own connection")
        .expect("a replaced roster")
}

/// The one row of the fixture's snapshot, for the tests that read it.
fn only_row(roster: &Shown) -> &Row {
    roster.rows().first().expect("the fixture's one agent")
}

/// Records `count` distinct readings of this client's own into `history`, each
/// the next state change of the one before it.
fn recorded(history: &mut History, count: u64) {
    for sequence in 1..=count {
        let status = if sequence % 2 == 0 {
            AgentStatus::Working
        } else {
            AgentStatus::Idle
        };
        let observation = Observation::new(
            "session-one",
            Source::new(BOOT, REVISION + sequence, sequence).expect("a boot id names a daemon"),
            Reading::Reported(Report::new(status, OBSERVED_MS - 1_000)),
            OBSERVED_MS + sequence,
            Coverage::Retained,
            None::<&'static str>,
        )
        .expect("a reading no later than the report it carries");
        assert_ne!(history.record(&observation), Recorded::Refused);
    }
}

#[test]
fn a_status_reports_the_label_its_age_and_what_is_unread() {
    let snapshot = fixture();
    let roster = read_roster("studio", 3, &snapshot);
    let row = only_row(&roster);
    let mut history = History::new();
    assert_eq!(history.record(row), Recorded::Appended);
    let catchup = Catchup::of(row, &history, &Review::new(), Failure::Unreported);

    let status = Status::of(true, &roster, row.session(), &catchup, OBSERVED_MS + 60_000)
        .expect("a session its own reading names");

    // The daemon's `blocked` is the person's turn, not a question.
    assert_eq!(status.label(), Attention::Waiting);
    assert_eq!(status.age(), Age::Elapsed { ms: 60_000 });
    assert_eq!(status.unread(), 1);
    assert!(status.gaps().is_empty());
}

#[test]
fn a_status_narrows_the_catch_up_its_window_prepared() {
    let snapshot = fixture();
    let roster = read_roster("studio", 3, &snapshot);
    let row = only_row(&roster);
    let mut history = History::new();
    history.record(row);
    let catchup = Catchup::of(row, &history, &Review::new(), Failure::Unreported);

    let status = Status::of(true, &roster, row.session(), &catchup, OBSERVED_MS)
        .expect("a session its own reading names");

    // The command and the detail read one prepared value, so they cannot drift.
    assert_eq!(status.label(), catchup.label());
    assert_eq!(status.gaps(), catchup.unknown());
    assert_eq!(status.unread(), catchup.changes().len());
}

#[test]
fn a_first_visit_states_a_gap_rather_than_a_quiet_status() {
    let snapshot = fixture();
    let roster = read_roster("studio", 3, &snapshot);
    let row = only_row(&roster);
    let catchup = Catchup::of(row, &History::new(), &Review::new(), Failure::Unreported);

    let status = Status::of(true, &roster, row.session(), &catchup, OBSERVED_MS)
        .expect("a session its own reading names");

    assert_eq!(status.unread(), 0);
    assert_eq!(status.gaps().to_vec(), [Unknown::NoRecord]);
}

#[test]
fn a_reviewed_session_reports_nothing_unread() {
    let snapshot = fixture();
    let roster = read_roster("studio", 3, &snapshot);
    let row = only_row(&roster);
    let mut history = History::new();
    history.record(row);
    let mut review = Review::new();
    assert_eq!(
        review.mark_reviewed(&history, history.latest_marker()),
        Marked::Advanced
    );
    let catchup = Catchup::of(row, &history, &review, Failure::Unreported);

    let status = Status::of(true, &roster, row.session(), &catchup, OBSERVED_MS)
        .expect("a session its own reading names");

    assert_eq!(status.unread(), 0);
    assert!(status.gaps().is_empty());
}

#[test]
fn an_interval_the_record_lost_is_a_gap() {
    // The newest reading is the one this window holds, and the facts before it
    // filled the record past its ceiling, so one stretch of the interval is
    // gone rather than quiet.
    let mut snapshot = snapshot(&[(PANE, AgentStatus::Blocked, 1_000)]);
    snapshot.revision = 100;
    let roster = read_roster("studio", 3, &snapshot);
    let row = only_row(&roster);
    let mut history = History::new();
    recorded(&mut history, MAX_EVENTS as u64 + 1);
    assert_eq!(history.record(row), Recorded::AfterGap);
    let catchup = Catchup::of(row, &history, &Review::new(), Failure::Unreported);

    let status = Status::of(true, &roster, row.session(), &catchup, OBSERVED_MS)
        .expect("a session its own reading names");

    // The count stops at one record's ceiling, and the drop is stated once.
    assert_eq!(status.unread(), MAX_EVENTS);
    assert_eq!(status.gaps().to_vec(), [Unknown::Lost]);
}

#[test]
fn each_unknown_stretch_is_named_once() {
    // Three stretches were read without a fresh answer, and the newest reading
    // is the one this window holds, so only the stretches are unknown.
    let mut snapshot = fixture();
    snapshot.revision = REVISION + 4;
    let roster = read_roster("studio", 3, &snapshot);
    let row = only_row(&roster);
    let mut history = History::new();
    for sequence in 1..=3 {
        let retained = Observation::new(
            "session-one",
            Source::new(BOOT, REVISION + sequence, sequence).expect("a boot id names a daemon"),
            Reading::Offline(Report::new(AgentStatus::Working, OBSERVED_MS - 1_000)),
            OBSERVED_MS + sequence,
            Coverage::Retained,
            None::<&'static str>,
        )
        .expect("a reading no later than the report it carries");
        history.record(&retained);
    }
    assert_eq!(history.record(row), Recorded::Appended);
    let catchup = Catchup::of(row, &history, &Review::new(), Failure::Unreported);

    let status = Status::of(true, &roster, row.session(), &catchup, OBSERVED_MS)
        .expect("a session its own reading names");

    assert_eq!(status.unread(), 1);
    assert_eq!(status.gaps().to_vec(), [Unknown::NoAnswer]);
}

#[test]
fn an_age_is_unstated_when_the_callers_clock_reads_earlier() {
    let snapshot = fixture();
    let roster = read_roster("studio", 3, &snapshot);
    let row = only_row(&roster);
    let catchup = Catchup::of(row, &History::new(), &Review::new(), Failure::Unreported);

    let now = Status::of(true, &roster, row.session(), &catchup, OBSERVED_MS)
        .expect("a session its own reading names");
    let earlier = Status::of(true, &roster, row.session(), &catchup, OBSERVED_MS - 1)
        .expect("a session its own reading names");

    assert_eq!(now.age(), Age::Elapsed { ms: 0 });
    assert_eq!(earlier.age(), Age::Unstated);
}

#[test]
fn briefing_turned_off_reports_no_status() {
    let snapshot = fixture();
    let roster = read_roster("studio", 3, &snapshot);
    let row = only_row(&roster);
    let catchup = Catchup::of(row, &History::new(), &Review::new(), Failure::Unreported);

    assert_eq!(
        Status::of(false, &roster, row.session(), &catchup, OBSERVED_MS).err(),
        Some(Refusal::Disabled)
    );
}

#[test]
fn a_session_this_reading_does_not_name_is_stale() {
    let snapshot = fixture();
    let roster = read_roster("studio", 3, &snapshot);
    let row = only_row(&roster);
    let catchup = Catchup::of(row, &History::new(), &Review::new(), Failure::Unreported);

    // A pane this reading never listed, in the same host and daemon boot.
    let unlisted = SessionKey::new(
        Location::herdr("studio", BOOT, "w1:p9").expect("a pane names a place"),
        None::<&'static str>,
    )
    .expect("a place identifies a session");
    assert_eq!(
        Status::of(true, &roster, &unlisted, &catchup, OBSERVED_MS).err(),
        Some(Refusal::Stale)
    );

    // The same pane, read in another connection: this window holds no row for
    // it, because a row belongs to the connection that read it.
    let elsewhere = read_roster("laptop", 3, &snapshot);
    assert_eq!(
        Status::of(true, &elsewhere, row.session(), &catchup, OBSERVED_MS).err(),
        Some(Refusal::Stale)
    );
}

#[test]
fn a_listing_the_reading_could_not_attribute_is_ambiguous() {
    // The daemon listed one pane twice, so neither of those entries gets a row
    // and the other entry keeps its own.
    let snapshot = snapshot(&[
        (PANE, AgentStatus::Blocked, 9),
        (PANE, AgentStatus::Working, 12),
        ("w1:p2", AgentStatus::Done, 4),
    ]);
    let roster = read_roster("studio", 3, &snapshot);
    assert_eq!(roster.ambiguous(), 2);
    let row = only_row(&roster);
    let catchup = Catchup::of(row, &History::new(), &Review::new(), Failure::Unreported);

    assert_eq!(
        Status::of(true, &roster, row.session(), &catchup, OBSERVED_MS).err(),
        Some(Refusal::Ambiguous),
        "a reading that dropped a listing reports nothing, even for the row it kept"
    );
}

#[test]
fn no_private_fact_reaches_the_status() {
    let snapshot = fixture();
    let roster = read_roster("studio", 3, &snapshot);
    let row = only_row(&roster);
    // The same reading of the same session, once carrying the request a source
    // supplied and once without one.
    let plain = Observation::new(
        row.session().clone(),
        row.source().clone(),
        *row.reading(),
        row.observed_at_ms(),
        row.coverage(),
        None::<&'static str>,
    )
    .expect("a reading no later than the report it carries");
    let surveyed = Observation::new(
        row.session().clone(),
        row.source().clone(),
        *row.reading(),
        row.observed_at_ms(),
        row.coverage(),
        Some(PRIVATE_REQUEST),
    )
    .expect("a reading no later than the report it carries");
    let mut history = History::new();
    assert_eq!(history.record(&plain), Recorded::Appended);
    let review = Review::new();
    let asked = OBSERVED_MS + 1_000;

    let with_request = Status::of(
        true,
        &roster,
        row.session(),
        &Catchup::of(&surveyed, &history, &review, Failure::Unreported),
        asked,
    )
    .expect("a session its own reading names");
    let without_request = Status::of(
        true,
        &roster,
        row.session(),
        &Catchup::of(&plain, &history, &review, Failure::Unreported),
        asked,
    )
    .expect("a session its own reading names");

    // The request changes nothing a status reports...
    assert_eq!(with_request, without_request);
    // ...and its own fields are the whole of it, so none of the private facts a
    // caller could otherwise quote is reachable from the value.
    let printed = format!("{with_request:?}");
    for private in [PRIVATE_REQUEST, PANE, BOOT, "studio"] {
        assert!(
            !printed.contains(private),
            "a status printed {private:?}: {printed}"
        );
    }
}
