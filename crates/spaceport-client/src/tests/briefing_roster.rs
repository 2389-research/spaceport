// ABOUTME: Exercises the desktop snapshot reader that builds one Briefing roster.
// ABOUTME: Pins the whole replacement per host and the refusal of a crossed reading.
use super::*;
use crate::{
    briefing_observation::{Coverage, Reading, Report},
    briefing_roster::{Attachment, Refusal, Roster, RosterReader},
    session_key::{ConnectionGeneration, Place},
};

/// Every test here reads plain strings as its host, terminal, conversation and
/// request, none of which this reader inspects.
type Reader = RosterReader<&'static str, &'static str, &'static str, &'static str>;
type Shown = Roster<&'static str, &'static str, &'static str, &'static str>;

const OBSERVED_MS: u64 = 1_766_016_000_000;

/// The protocol's own snapshot: boot `boot-v1`, revision 7, and one agent in
/// pane `w1:p1`, waiting for the person.
fn fixture() -> ClientShellSnapshot {
    serde_json::from_str(SNAPSHOT).expect("the fixture snapshot")
}

/// One agent as the daemon lists it: the fixture's own row, reported again for
/// `pane` with the status and sequence that reading gave it.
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

fn attached(host: &'static str, started: u64) -> Attachment<&'static str> {
    Attachment::new(host, ConnectionGeneration::new(started))
}

fn reader(host: &'static str, started: u64) -> Reader {
    Reader::new(attached(host, started))
}

/// The pane `pane` of the fixture's boot, as one host names it.
fn place(pane: &str) -> Place<&'static str> {
    Place::Herdr {
        boot: "boot-v1".to_owned(),
        pane: pane.to_owned(),
    }
}

/// The reading a snapshot takes of one status, at the one time these tests use.
fn reading(status: AgentStatus) -> Reading {
    Reading::Reported(Report::new(status, OBSERVED_MS))
}

/// Reads `snapshot` into `reader` and answers the roster it replaced, which
/// every call here expects to be adopted whole.
fn shown(reader: &mut Reader, snapshot: &ClientShellSnapshot, at: u64) -> Arc<Shown> {
    let from = reader.attachment().clone();
    reader
        .read(&from, snapshot, at)
        .expect("a reading from its own connection")
        .expect("a replaced roster")
}

#[test]
fn one_row_per_listed_session_in_the_daemons_order() {
    // Declared once: what the daemon listed, and what the roster reports back.
    let listed = [
        ("w1:p1", AgentStatus::Working, 4),
        ("w1:p2", AgentStatus::Blocked, 11),
    ];
    let mut snapshot = fixture();
    snapshot.agents = listed
        .iter()
        .map(|&(pane, status, sequence)| agent(pane, status, sequence))
        .collect();
    let mut reader = reader("studio", 3);
    let roster = shown(&mut reader, &snapshot, OBSERVED_MS);

    assert_eq!(roster.attachment(), &attached("studio", 3));
    assert_eq!(roster.boot(), "boot-v1");
    assert_eq!(roster.revision(), 7);
    assert_eq!(roster.observed_at_ms(), OBSERVED_MS);
    assert_eq!(roster.unidentified(), 0);
    assert_eq!(roster.ambiguous(), 0);

    let panes: Vec<&str> = roster
        .rows()
        .iter()
        .map(|row| match row.session().location().place() {
            Some(Place::Herdr { pane, .. }) => pane.as_str(),
            _ => panic!("every row names a Herdr 1 pane"),
        })
        .collect();
    assert_eq!(panes, listed.map(|(pane, ..)| pane));

    let first = &roster.rows()[0];
    assert_eq!(first.session().location().host(), &"studio");
    assert_eq!(first.session().location().place(), Some(&place("w1:p1")));
    assert_eq!(
        first.session().conversation(),
        None,
        "a snapshot identifies no provider conversation"
    );
    assert_eq!(first.reading(), &reading(AgentStatus::Working));
    assert_eq!(first.observed_at_ms(), OBSERVED_MS);
    assert_eq!(first.coverage(), Coverage::None);
    assert_eq!(first.source().boot_id(), "boot-v1");
    assert_eq!(first.source().revision(), 7);
    assert_eq!(first.source().sequence(), 4);
    assert_eq!(roster.rows()[1].source().sequence(), 11);
}

#[test]
fn a_reading_from_another_host_never_reaches_the_roster() {
    let mut reader = reader("studio", 3);
    assert_eq!(
        reader
            .read(&attached("laptop", 3), &fixture(), OBSERVED_MS)
            .err(),
        Some(Refusal::Host)
    );
    assert!(
        reader.roster().is_none(),
        "nothing is shown for a host this reader does not read"
    );

    let held = shown(&mut reader, &fixture(), OBSERVED_MS);
    assert_eq!(
        reader
            .read(&attached("laptop", 3), &fixture(), OBSERVED_MS + 1)
            .err(),
        Some(Refusal::Host)
    );
    assert_eq!(
        reader.roster().map(|roster| roster.revision()),
        Some(held.revision())
    );
}

#[test]
fn a_reading_from_another_connection_is_refused() {
    let mut reader = reader("studio", 3);
    for started in [2, 4] {
        assert_eq!(
            reader
                .read(&attached("studio", started), &fixture(), OBSERVED_MS)
                .err(),
            Some(Refusal::Connection),
            "generation {started} is not this reader's connection"
        );
    }
    assert!(reader.roster().is_none());
}

#[test]
fn another_daemon_boot_never_joins_the_roster() {
    let mut reader = reader("studio", 3);
    shown(&mut reader, &fixture(), OBSERVED_MS);

    let mut restarted = fixture();
    restarted.boot_id = "boot-v2".to_owned();
    restarted.revision += 1;
    assert_eq!(
        reader
            .read(&attached("studio", 3), &restarted, OBSERVED_MS + 1_000)
            .err(),
        Some(Refusal::Boot)
    );
    assert_eq!(
        reader.roster().map(|roster| roster.boot().to_owned()),
        Some("boot-v1".to_owned())
    );
}

#[test]
fn a_snapshot_naming_no_daemon_boot_is_refused() {
    let mut nameless = fixture();
    nameless.boot_id.clear();
    let mut reader = reader("studio", 3);
    assert_eq!(
        reader
            .read(&attached("studio", 3), &nameless, OBSERVED_MS)
            .err(),
        Some(Refusal::Boot)
    );
    assert!(reader.roster().is_none());
}

#[test]
fn an_older_snapshot_cannot_undo_a_newer_roster() {
    let mut staged = fixture();
    let mut reader = reader("studio", 3);
    shown(&mut reader, &staged, OBSERVED_MS);

    staged.revision = 6;
    staged.agents[0].agent_status = AgentStatus::Idle;
    assert_eq!(
        reader
            .read(&attached("studio", 3), &staged, OBSERVED_MS + 500)
            .err(),
        Some(Refusal::Revision)
    );
    let held = reader.roster().expect("the newer roster");
    assert_eq!(held.revision(), 7);
    assert_eq!(held.rows()[0].reading(), &reading(AgentStatus::Blocked));
}

#[test]
fn the_same_revision_read_again_changes_nothing() {
    let mut reader = reader("studio", 3);
    shown(&mut reader, &fixture(), OBSERVED_MS);

    assert!(
        reader
            .read(&attached("studio", 3), &fixture(), OBSERVED_MS + 5_000)
            .expect("a duplicate delivery is harmless")
            .is_none(),
        "the roster in hand holds this reading already"
    );
    assert_eq!(
        reader.roster().map(|roster| roster.observed_at_ms()),
        Some(OBSERVED_MS),
        "a duplicate reading does not move the time the roster was read at"
    );
}

#[test]
fn a_host_switch_replaces_the_roster_whole() {
    let mut studio = reader("studio", 3);
    let left = shown(&mut studio, &fixture(), OBSERVED_MS);
    assert_eq!(left.rows().len(), 1);

    // The same pane id exists on the other host, so only the host tells the two
    // apart: a reading of the host the person left lands nowhere.
    let mut laptop = reader("laptop", 1);
    assert_eq!(
        laptop
            .read(&attached("studio", 3), &fixture(), OBSERVED_MS)
            .err(),
        Some(Refusal::Host)
    );
    let adopted = shown(&mut laptop, &fixture(), OBSERVED_MS);
    assert_eq!(adopted.rows().len(), 1);
    assert_eq!(adopted.attachment().host(), &"laptop");
    assert!(
        adopted
            .rows()
            .iter()
            .all(|row| row.session().location().host() == &"laptop"),
        "no row of the host the person left appears under the new one"
    );
    assert_ne!(adopted.rows()[0].session(), left.rows()[0].session());
}

#[test]
fn a_listed_session_without_a_place_gets_no_row() {
    let mut snapshot = fixture();
    snapshot.agents = vec![
        agent("", AgentStatus::Working, 4),
        agent("w1:p1", AgentStatus::Idle, 5),
    ];
    let mut reader = reader("studio", 3);
    let roster = shown(&mut reader, &snapshot, OBSERVED_MS);

    assert_eq!(roster.rows().len(), 1);
    assert_eq!(roster.unidentified(), 1);
    assert_eq!(
        roster.rows()[0].session().location().place(),
        Some(&place("w1:p1"))
    );
}

#[test]
fn a_snapshot_listing_no_agents_still_names_its_boot() {
    let mut snapshot = fixture();
    snapshot.agents.clear();
    let mut reader = reader("studio", 3);
    let roster = shown(&mut reader, &snapshot, OBSERVED_MS);

    assert!(roster.rows().is_empty());
    assert_eq!(roster.unidentified(), 0);
    assert_eq!(roster.boot(), "boot-v1");
}

#[test]
fn a_waiting_status_is_neither_a_request_nor_an_action() {
    let mut reader = reader("studio", 3);
    let roster = shown(&mut reader, &fixture(), OBSERVED_MS);
    let row = &roster.rows()[0];

    assert_eq!(row.reading(), &reading(AgentStatus::Blocked));
    assert!(
        row.request().is_none(),
        "a status supplies no question, fields or reply route"
    );
}

#[test]
fn a_display_name_never_enters_the_row_identity() {
    let mut renamed = fixture();
    renamed.revision += 1;
    renamed.agents[0].name = Some("someone-else".to_owned());
    renamed.agents[0].display_agent = Some("Other".to_owned());
    renamed.agents[0].title = Some("Another title".to_owned());

    let mut reader = reader("studio", 3);
    let before = shown(&mut reader, &fixture(), OBSERVED_MS);
    let after = shown(&mut reader, &renamed, OBSERVED_MS + 1_000);

    assert_eq!(before.rows()[0].session(), after.rows()[0].session());
    assert_eq!(
        after.rows()[0].session().location().place(),
        Some(&place("w1:p1"))
    );
}

/// The panes each row of `roster` names, in the roster's own order.
fn panes(roster: &Shown) -> Vec<&str> {
    roster
        .rows()
        .iter()
        .map(|row| match row.session().location().place() {
            Some(Place::Herdr { pane, .. }) => pane.as_str(),
            _ => panic!("every row names a Herdr 1 pane"),
        })
        .collect()
}

#[test]
fn a_pane_listed_twice_chooses_neither_reading_and_spares_other_rows() {
    // The daemon listed `w1:p1` twice, with conflicting readings, and `w1:p2`
    // once. An absent id sits beside them: it names no pane, so it is not a
    // repeated one.
    let listed = [
        ("w1:p1", AgentStatus::Working, 4),
        ("w1:p1", AgentStatus::Blocked, 9),
        ("", AgentStatus::Working, 10),
        ("w1:p2", AgentStatus::Idle, 12),
    ];
    let mut snapshot = fixture();
    snapshot.agents = listed
        .iter()
        .map(|&(pane, status, sequence)| agent(pane, status, sequence))
        .collect();
    let mut reader = reader("studio", 3);
    let roster = shown(&mut reader, &snapshot, OBSERVED_MS);

    assert_eq!(
        roster.ambiguous(),
        2,
        "both entries for the repeated pane are omitted and counted"
    );
    assert_eq!(
        roster.unidentified(),
        1,
        "an absent pane id is unidentified, not repeated"
    );
    assert_eq!(
        panes(&roster),
        ["w1:p2"],
        "the unambiguous row keeps the daemon's order"
    );
    assert_eq!(roster.rows()[0].reading(), &reading(AgentStatus::Idle));
    assert_eq!(roster.rows()[0].source().sequence(), 12);
}

#[test]
fn a_repeated_pane_chooses_nothing_in_reverse_order_either() {
    // The same two readings, listed later status first: a reader that took the
    // first or the last entry would show one status here, and it shows neither.
    let listed = [
        ("w1:p1", AgentStatus::Blocked, 9),
        ("w1:p1", AgentStatus::Working, 4),
    ];
    let mut snapshot = fixture();
    snapshot.agents = listed
        .iter()
        .map(|&(pane, status, sequence)| agent(pane, status, sequence))
        .collect();
    let mut reader = reader("studio", 3);
    let roster = shown(&mut reader, &snapshot, OBSERVED_MS);

    assert_eq!(roster.ambiguous(), 2);
    assert_eq!(roster.unidentified(), 0);
    assert!(
        roster.rows().is_empty(),
        "no reading of a repeated pane reaches a row"
    );
    assert_eq!(roster.boot(), "boot-v1");
    assert_eq!(roster.revision(), 7);
}

#[test]
fn a_newer_revision_replaces_a_populated_roster_with_no_rows() {
    let mut emptied = fixture();
    emptied.revision = 8;
    emptied.agents.clear();
    let mut reader = reader("studio", 3);
    let before = shown(&mut reader, &fixture(), OBSERVED_MS);
    assert_eq!(panes(&before), ["w1:p1"]);

    let after = shown(&mut reader, &emptied, OBSERVED_MS + 1_000);
    assert!(
        after.rows().is_empty(),
        "a later snapshot that lists no agent leaves no row of the earlier one"
    );
    assert_eq!(after.revision(), 8);
    assert_eq!(after.observed_at_ms(), OBSERVED_MS + 1_000);
    assert_eq!(after.unidentified(), 0);
    assert_eq!(after.ambiguous(), 0);
    assert_eq!(
        reader.roster().map(|roster| roster.rows().len()),
        Some(0),
        "the emptied roster is the one in hand"
    );
}
