// ABOUTME: Checks the read-only Briefing readings the phone publishes per agent session.
// ABOUTME: Drives them from the shared synthetic roster fixture and the daemon snapshot.
use super::*;
use crate::{
    MobileAgentObservation, MobileCoverage, MobileReading, controller::pane_tools::TrailHost,
};
use spaceport_client::session_key::{ConnectionGeneration, Location, Match, SessionKey};

/// One reading as the shared fixture records it, so a field added to the
/// published record fails here until the fixture is widened with it.
fn published(observation: &MobileAgentObservation) -> serde_json::Value {
    serde_json::json!({
        "pane": observation.pane_id,
        "status": observation.status,
        "state_change_seq": observation.state_change_seq,
        "revision": observation.revision,
        "reading": match observation.reading {
            MobileReading::Reported => "reported",
            MobileReading::Offline => "offline",
        },
        "coverage": match observation.coverage {
            MobileCoverage::Retained => "retained",
            MobileCoverage::None => "none",
        },
        "observed_at_ms": observation.observed_at_ms,
        "last_seen_ms": observation.last_seen_ms,
    })
}

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../../tests/fixtures/briefing-roster.json"))
        .expect("the synthetic roster fixture parses")
}

fn text<'a>(value: &'a serde_json::Value, key: &str) -> &'a str {
    value
        .get(key)
        .and_then(serde_json::Value::as_str)
        .unwrap_or_else(|| panic!("the fixture's {key} is missing"))
}

fn number(value: &serde_json::Value, key: &str) -> u64 {
    value
        .get(key)
        .and_then(serde_json::Value::as_u64)
        .unwrap_or_else(|| panic!("the fixture's {key} is missing"))
}

fn status(name: &str) -> AgentStatus {
    match name {
        "blocked" => AgentStatus::Blocked,
        "working" => AgentStatus::Working,
        other => panic!("the fixture names a status this test does not know: {other}"),
    }
}

/// A reader that names the connection key it is handed, or one opened without
/// a named connection at all.
fn reader(host: Option<&str>) -> Projection {
    let mut state = Projection::new(spaceport_client::ConnectOptions::default());
    state.host = host.map(str::to_owned);
    state
}

/// One saved connection as the phone saves it: an account, the port it answers
/// on and the host key it pinned.
fn connection(username: &str, hostname: &str, port: u16, pin: Option<&str>) -> SshHost {
    SshHost {
        hostname: hostname.to_owned(),
        port,
        username: username.to_owned(),
        fingerprint: pin.map(str::to_owned),
    }
}

/// The fixture's laptop account, which its cases were read over.
fn laptop() -> SshHost {
    connection(
        "fixture-pilot",
        "fixture-host-laptop",
        22,
        Some("SHA256:fixture-pin-laptop"),
    )
}

/// The host key a reading publishes for one saved connection, made by the seam
/// every entry path uses.
fn identity(host: &SshHost, session: &str) -> Option<String> {
    TrailHost::new(host, session)
        .as_ref()
        .and_then(TrailHost::identity)
}

/// A reader for one saved connection and its named Herdr session.
fn reader_over(host: &SshHost, session: &str) -> Projection {
    let mut state = Projection::new(spaceport_client::ConnectOptions::default());
    state.host = identity(host, session);
    state
}

/// The daemon's own snapshot, read once over one saved connection.
fn read_over(host: &SshHost, session: &str) -> MobileView {
    let mut state = reader_over(host, session);
    state.snapshot_at(Arc::new(snapshot()), 1_000);
    state.view()
}

/// One case: the shared snapshot fixture carrying the case's daemon boot,
/// revision and agent sessions, read once.
fn read(case: &serde_json::Value) -> MobileView {
    let mut snapshot = snapshot();
    snapshot.boot_id = text(case, "boot").to_owned();
    snapshot.revision = number(case, "revision");
    let template = snapshot.agents[0].clone();
    snapshot.agents = case["agents"]
        .as_array()
        .expect("a case lists its agent sessions")
        .iter()
        .map(|agent| ClientShellAgent {
            pane_id: text(agent, "pane").to_owned(),
            agent_status: status(text(agent, "status")),
            state_change_seq: number(agent, "state_change_seq"),
            ..template.clone()
        })
        .collect();
    let mut state = reader(case["host"].as_str());
    state.snapshot_at(Arc::new(snapshot), number(case, "observed_at_ms"));
    if case["disconnected"]
        .as_bool()
        .expect("a case says whether the connection ended")
    {
        state.end("peer closed".into());
    }
    state.view()
}

/// The daemon's own snapshot listing these agent sessions, in this order, over
/// the fixture's laptop connection.
fn listing(agents: &[(&str, AgentStatus, u64)]) -> ClientShellSnapshot {
    let mut snapshot = snapshot();
    let template = snapshot.agents[0].clone();
    snapshot.agents = agents
        .iter()
        .map(|(pane, status, state_change_seq)| ClientShellAgent {
            pane_id: (*pane).to_owned(),
            agent_status: *status,
            state_change_seq: *state_change_seq,
            ..template.clone()
        })
        .collect();
    snapshot
}

/// One reading of the sessions the daemon listed, taken at `read_at`.
fn read_listing(agents: &[(&str, AgentStatus, u64)], read_at: u64) -> MobileView {
    let mut state = reader_over(&laptop(), "fixture-session-default");
    state.snapshot_at(Arc::new(listing(agents)), read_at);
    state.view()
}

/// The key the phone rebuilds from a published reading before it opens a
/// terminal.
fn key(observation: &MobileAgentObservation) -> SessionKey<String, (), ()> {
    let location = Location::herdr(
        observation.host.clone(),
        observation.boot_id.clone(),
        observation.pane_id.clone(),
    )
    .expect("a published reading names its place");
    SessionKey::new(location, None).expect("a published reading names a session")
}

fn revalidated(
    recorded: &MobileAgentObservation,
    live: &MobileAgentObservation,
    read_in: u64,
    now: u64,
) -> Match {
    key(recorded).revalidate(
        ConnectionGeneration::new(read_in),
        &key(live),
        ConnectionGeneration::new(now),
    )
}

#[test]
fn every_recorded_case_publishes_the_readings_the_fixture_expects() {
    let fixture = fixture();
    let cases = fixture["cases"]
        .as_array()
        .expect("the fixture lists cases");
    assert_eq!(number(&fixture["limits"], "cases"), cases.len() as u64);
    for case in cases {
        let id = text(case, "id");
        assert!(
            id.len() <= number(&fixture["limits"], "id_chars") as usize,
            "{id}: past the fixture's own bound"
        );
        let view = read(case);
        let expected = case["expect"]
            .as_array()
            .expect("a case records what it expects");
        assert!(
            expected.len() <= number(&fixture["limits"], "agents_per_case") as usize,
            "{id}: past the fixture's own bound"
        );
        assert_eq!(view.observations.len(), expected.len(), "{id}");
        for (observation, expected) in view.observations.iter().zip(expected) {
            assert_eq!(&published(observation), expected, "{id}");
            assert_eq!(
                Some(observation.host.as_str()),
                case["host"].as_str(),
                "{id}"
            );
            assert_eq!(observation.boot_id, text(case, "boot"), "{id}");
        }
        // A reading attaches no terminal and authorizes no input.
        assert!(view.terminal.is_none(), "{id}");
        assert!(view.input_target.is_none(), "{id}");
    }
}

#[test]
fn the_fixtures_repeated_pane_publishes_nothing_and_never_reorders_the_rest() {
    let fixture = fixture();
    let case = fixture["cases"]
        .as_array()
        .expect("the fixture lists cases")
        .iter()
        .find(|case| text(case, "id") == "a-repeated-pane-names-no-session")
        .expect("the fixture records a case for a repeated pane");
    let listed: Vec<&str> = case["agents"]
        .as_array()
        .expect("a case lists its agent sessions")
        .iter()
        .map(|agent| text(agent, "pane"))
        .collect();
    // The case is about ambiguity only while it really lists one pane twice:
    // otherwise the omission the Apple and Android readers must copy from it
    // goes unchecked.
    let mut distinct = listed.clone();
    distinct.sort_unstable();
    distinct.dedup();
    assert_eq!(
        distinct.len() + 1,
        listed.len(),
        "the case lists one pane twice"
    );
    let view = read(case);
    let published: Vec<&str> = view
        .observations
        .iter()
        .map(|observation| observation.pane_id.as_str())
        .collect();
    // Neither listing of the repeated pane publishes a reading, and the
    // sessions listed once keep the daemon's order around it.
    let once: Vec<&str> = listed
        .iter()
        .copied()
        .filter(|pane| listed.iter().filter(|other| **other == *pane).count() == 1)
        .collect();
    assert_eq!(published, once);
}

#[test]
fn the_fixtures_empty_pane_publishes_nothing_and_never_reorders_the_rest() {
    let fixture = fixture();
    let case = fixture["cases"]
        .as_array()
        .expect("the fixture lists cases")
        .iter()
        .find(|case| text(case, "id") == "an-empty-pane-names-no-session")
        .expect("the fixture records a case for an empty pane");
    let listed: Vec<&str> = case["agents"]
        .as_array()
        .expect("a case lists its agent sessions")
        .iter()
        .map(|agent| text(agent, "pane"))
        .collect();
    // The case is about an unnamed pane only while it really lists one:
    // otherwise the omission the Apple and Android readers must copy from it
    // goes unchecked.
    assert!(
        listed.iter().any(|pane| pane.is_empty()),
        "the case lists an empty pane"
    );
    let view = read(case);
    let published: Vec<&str> = view
        .observations
        .iter()
        .map(|observation| observation.pane_id.as_str())
        .collect();
    // An entry that named no pane publishes no reading, and the sessions that
    // named one keep the daemon's order around it.
    let named: Vec<&str> = listed
        .iter()
        .copied()
        .filter(|pane| !pane.is_empty())
        .collect();
    assert_eq!(published, named);
    // A pane named twice stays omitted beside an unnamed entry: neither reason
    // to omit reaches the other, and the rest keep the daemon's order.
    let both = read_listing(
        &[
            ("", AgentStatus::Working, 4),
            ("fixture-pane-1", AgentStatus::Blocked, 9),
            ("fixture-pane-7", AgentStatus::Working, 4),
            ("fixture-pane-7", AgentStatus::Done, 8),
            ("fixture-pane-2", AgentStatus::Working, 3),
        ],
        1_000,
    );
    let panes: Vec<&str> = both
        .observations
        .iter()
        .map(|observation| observation.pane_id.as_str())
        .collect();
    assert_eq!(panes, ["fixture-pane-1", "fixture-pane-2"]);
}

#[test]
fn a_published_identity_is_one_pane_of_one_boot_on_one_connection() {
    let fixture = fixture();
    let view = read(&fixture["cases"][0]);
    let observation = view.observations[0].clone();
    assert_eq!(
        revalidated(&observation, &observation, 2, 2),
        Match::Terminal
    );
    // The counter is counted beside the key: a restarted connection read the
    // pane and the boot again before anything is carried.
    assert_eq!(revalidated(&observation, &observation, 2, 3), Match::Stale);
    let mut elsewhere = observation.clone();
    elsewhere.host = text(&fixture["cases"][1], "host").to_owned();
    assert_eq!(revalidated(&observation, &elsewhere, 2, 2), Match::Stale);
    let mut rebooted = observation.clone();
    rebooted.boot_id = "fixture-boot-b".into();
    assert_eq!(revalidated(&observation, &rebooted, 2, 2), Match::Stale);
    let mut replaced = observation.clone();
    replaced.pane_id = "fixture-pane-9".into();
    assert_eq!(revalidated(&observation, &replaced, 2, 2), Match::Stale);
}

#[test]
fn a_reading_names_one_account_one_port_one_session_and_one_pin() {
    let base = read_over(&laptop(), "fixture-session-default");
    assert_eq!(base.observations.len(), 1);
    let observation = base.observations[0].clone();
    assert_eq!(
        Some(observation.host.as_str()),
        identity(&laptop(), "fixture-session-default").as_deref()
    );
    assert_eq!(
        revalidated(&observation, &observation, 2, 2),
        Match::Terminal
    );
    // A hostname is shared by every account and port on a machine, and a
    // session names one of the daemons a login runs, so a reading taken over
    // one connection is not a reading of another.
    let elsewhere = [
        (
            connection(
                "fixture-deploy",
                "fixture-host-laptop",
                22,
                Some("SHA256:fixture-pin-laptop"),
            ),
            "fixture-session-default",
        ),
        (
            connection(
                "fixture-pilot",
                "fixture-host-laptop",
                2222,
                Some("SHA256:fixture-pin-laptop"),
            ),
            "fixture-session-default",
        ),
        (
            connection(
                "fixture-pilot",
                "fixture-host-laptop",
                22,
                Some("SHA256:fixture-pin-laptop"),
            ),
            "fixture-session-lab",
        ),
        (
            connection(
                "fixture-pilot",
                "fixture-host-laptop",
                22,
                Some("SHA256:fixture-pin-other"),
            ),
            "fixture-session-default",
        ),
        (
            connection(
                "fixture-pilot",
                "fixture-host-other",
                22,
                Some("SHA256:fixture-pin-laptop"),
            ),
            "fixture-session-default",
        ),
    ];
    for (host, session) in &elsewhere {
        let view = read_over(host, session);
        assert_eq!(view.observations.len(), 1);
        let other = &view.observations[0];
        assert_ne!(other.host, observation.host);
        assert_eq!(revalidated(&observation, other, 2, 2), Match::Stale);
    }
}

#[test]
fn a_connection_that_names_no_account_port_session_or_pin_publishes_no_reading() {
    let unpinned = connection("fixture-pilot", "fixture-host-laptop", 22, None);
    assert_eq!(identity(&unpinned, "fixture-session-default"), None);
    let view = read_over(&unpinned, "fixture-session-default");
    assert!(!view.panes.is_empty());
    assert!(view.observations.is_empty());
    for unnamed in [
        connection("", "fixture-host-laptop", 22, Some("SHA256:pin")),
        connection("fixture-pilot", "", 22, Some("SHA256:pin")),
        connection("fixture-pilot", "fixture-host-laptop", 22, Some("")),
    ] {
        assert_eq!(identity(&unnamed, "fixture-session-default"), None);
    }
    assert_eq!(identity(&laptop(), ""), None);
    // A projection handed an empty key names nothing either.
    let mut state = reader(Some(""));
    state.snapshot_at(Arc::new(snapshot()), 1_000);
    let view = state.view();
    assert!(!view.panes.is_empty());
    assert!(view.observations.is_empty());
}

#[test]
fn a_renamed_agent_keeps_its_session_and_its_status() {
    let mut state = reader_over(&laptop(), "fixture-session-default");
    let mut snapshot = snapshot();
    state.snapshot_at(Arc::new(snapshot.clone()), 1_000);
    let before = state.view().observations;
    snapshot.agents[0].name = Some("renamed".into());
    snapshot.agents[0].display_agent = Some("Renamed Agent".into());
    snapshot.agents[0].title = Some("Renamed title".into());
    snapshot.revision += 1;
    state.snapshot_at(Arc::new(snapshot), 2_000);
    let after = state.view().observations;
    assert_eq!(after.len(), 1);
    assert_eq!(after[0].pane_id, before[0].pane_id);
    assert_eq!(after[0].state_change_seq, before[0].state_change_seq);
    assert_eq!(after[0].status, before[0].status);
    assert_eq!(after[0].observed_at_ms, 2_000);
    assert_eq!(revalidated(&before[0], &after[0], 2, 2), Match::Terminal);
}

#[test]
fn a_pane_with_no_agent_session_publishes_no_reading() {
    let mut state = reader_over(&laptop(), "fixture-session-default");
    let mut snapshot = snapshot();
    snapshot.agents.clear();
    state.snapshot_at(Arc::new(snapshot), 1_000);
    let view = state.view();
    assert!(!view.panes.is_empty());
    assert!(view.observations.is_empty());
}

#[test]
fn a_reader_that_has_read_no_snapshot_publishes_nothing() {
    assert!(reader(None).view().observations.is_empty());
    assert!(
        reader_over(&laptop(), "fixture-session-default")
            .view()
            .observations
            .is_empty()
    );
}

#[test]
fn a_pane_listed_twice_publishes_no_reading_in_either_order() {
    // Two sessions the daemon named once, one of them between the two
    // listings of a pane it named twice with a different status and sequence
    // in each: no rule here may choose one of them, whatever order they arrive
    // in.
    let mut agents = [
        ("fixture-pane-1", AgentStatus::Blocked, 9),
        ("fixture-pane-7", AgentStatus::Working, 4),
        ("fixture-pane-2", AgentStatus::Working, 3),
        ("fixture-pane-7", AgentStatus::Done, 8),
    ];
    let forward = read_listing(&agents, 1_000);
    agents.swap(1, 3);
    let backward = read_listing(&agents, 1_000);
    for view in [&forward, &backward] {
        assert_eq!(view.observations.len(), 2);
        let panes: Vec<&str> = view
            .observations
            .iter()
            .map(|observation| observation.pane_id.as_str())
            .collect();
        assert_eq!(panes, ["fixture-pane-1", "fixture-pane-2"]);
        assert_eq!(view.observations[0].status, "blocked");
        assert_eq!(view.observations[0].state_change_seq, 9);
        assert_eq!(view.observations[1].status, "working");
        assert_eq!(view.observations[1].state_change_seq, 3);
        for observation in &view.observations {
            assert_eq!(observation.revision, 7);
            assert_eq!(observation.reading, MobileReading::Reported);
            assert_eq!(observation.coverage, MobileCoverage::None);
            assert_eq!(observation.observed_at_ms, 1_000);
            assert_eq!(observation.last_seen_ms, 1_000);
        }
    }
    // Swapping the two listings changes nothing at all: neither becomes a
    // reading, and the sessions that named one pane keep theirs in the
    // daemon's order.
    assert_eq!(forward.observations, backward.observations);
}

#[test]
fn any_count_above_one_omits_the_pane_even_where_the_listings_agree() {
    // The two listings agree on the pane and everything above it. They are
    // still two readings of one session, so neither is published.
    let agreeing = read_listing(
        &[
            ("fixture-pane-2", AgentStatus::Blocked, 9),
            ("fixture-pane-2", AgentStatus::Blocked, 9),
        ],
        1_000,
    );
    assert!(agreeing.observations.is_empty());
    // A pane named three times names no one session either: the count decides,
    // not the disagreement between the listings.
    let thrice = read_listing(
        &[
            ("fixture-pane-3", AgentStatus::Working, 1),
            ("fixture-pane-3", AgentStatus::Blocked, 2),
            ("fixture-pane-3", AgentStatus::Done, 3),
        ],
        1_000,
    );
    assert!(thrice.observations.is_empty());
}

#[test]
fn an_ambiguous_pane_stays_omitted_once_the_connection_ends() {
    let agents = [
        ("fixture-pane-1", AgentStatus::Blocked, 9),
        ("fixture-pane-7", AgentStatus::Working, 4),
        ("fixture-pane-7", AgentStatus::Done, 8),
    ];
    let mut state = reader_over(&laptop(), "fixture-session-default");
    state.snapshot_at(Arc::new(listing(&agents)), 1_000);
    state.end("peer closed".into());
    let view = state.view();
    assert_eq!(view.observations.len(), 1);
    let observation = &view.observations[0];
    assert_eq!(observation.pane_id, "fixture-pane-1");
    // The retained report is the last one read, at the time it was read, and
    // the duplicate pane is not revived by the connection ending.
    assert_eq!(observation.reading, MobileReading::Offline);
    assert_eq!(observation.coverage, MobileCoverage::None);
    assert_eq!(observation.observed_at_ms, 1_000);
    assert_eq!(observation.last_seen_ms, 1_000);
}
