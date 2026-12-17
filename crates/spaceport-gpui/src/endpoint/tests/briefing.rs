// ABOUTME: Proves a polled snapshot becomes the endpoint's Briefing roster.
// ABOUTME: Drives the real mailbox and poll, with no daemon and no clock wait.
#![allow(clippy::expect_used, clippy::unwrap_used)]
use super::*;
use crate::briefing::tests::listing;
use spaceport_client::{
    briefing_attention::{Attention, Failure},
    briefing_review::Marked,
    protocol::{AgentStatus, ClientShellSnapshot},
    session_key::ConnectionGeneration,
};

/// Applies `snapshot` to `endpoint`'s mailbox, as its event reader does; a test
/// that needs a reading then polls it. The visit tests read through it too.
pub(super) fn receive(endpoint: &Endpoint, snapshot: ClientShellSnapshot) {
    let mut state = endpoint.connection.inbox.lock().unwrap();
    state.apply(
        ClientEvent::Snapshot(Arc::new(snapshot)),
        crate::state::describe,
        crate::state::localize,
    );
}

/// Reads `snapshot` into `endpoint` and polls it, so the reading is in hand: a
/// second reading, for a test that already has one and wants a newer one.
pub(crate) fn reread(endpoint: &mut Endpoint, snapshot: ClientShellSnapshot) {
    receive(endpoint, snapshot);
    endpoint.poll(Instant::now());
}

/// An endpoint that has read `snapshot` into its Briefing roster, for a test
/// that needs a reading without a daemon, a window or a connection.
pub(crate) fn endpoint_with_reading(snapshot: ClientShellSnapshot) -> Endpoint {
    let mut endpoint = Endpoint::new("local".into(), "Local".into(), ConnectTarget::Local, true);
    endpoint.never_connect();
    receive(&endpoint, snapshot);
    endpoint.poll(Instant::now());
    endpoint
}

#[test]
fn a_polled_snapshot_becomes_the_endpoints_briefing_roster() {
    let mut endpoint = Endpoint::new("local".into(), "Local".into(), ConnectTarget::Local, true);
    endpoint.never_connect();
    receive(
        &endpoint,
        listing("boot-v1", 7, &[("w1:p1", AgentStatus::Blocked, 4)]),
    );
    endpoint.poll(Instant::now());

    let roster = endpoint
        .briefing
        .held()
        .expect("the snapshot the poll took");
    assert_eq!(roster.attachment().host(), &ConnectTarget::Local);
    assert_eq!(
        roster.attachment().generation(),
        ConnectionGeneration::new(0)
    );
    assert_eq!(roster.boot(), "boot-v1");
    assert_eq!(roster.revision(), 7);
    assert_eq!(roster.rows().len(), 1);
    assert_eq!(roster.rows()[0].source().sequence(), 4);
    assert_eq!(
        roster.rows()[0].last_seen_ms(),
        Some(roster.observed_at_ms()),
        "the row names the time this client took the snapshot"
    );
}

#[test]
fn a_newer_snapshot_replaces_the_roster_whole() {
    let mut endpoint = Endpoint::new("local".into(), "Local".into(), ConnectTarget::Local, true);
    endpoint.never_connect();
    receive(
        &endpoint,
        listing(
            "boot-v1",
            7,
            &[
                ("w1:p1", AgentStatus::Working, 4),
                ("w1:p2", AgentStatus::Blocked, 11),
            ],
        ),
    );
    endpoint.poll(Instant::now());
    receive(
        &endpoint,
        listing("boot-v1", 8, &[("w1:p2", AgentStatus::Idle, 12)]),
    );
    endpoint.poll(Instant::now());

    let roster = endpoint.briefing.held().expect("the newer roster");
    assert_eq!(roster.revision(), 8);
    assert_eq!(
        roster.rows().len(),
        1,
        "no row of the older revision is kept"
    );
    assert_eq!(roster.rows()[0].source().sequence(), 12);
}

/// A daemon that restarts under the connection a roster was read on reports
/// another boot, and its first snapshot can carry a revision below the one the
/// roster in hand holds. The mailbox takes it, because a boot is another daemon
/// rather than an older reading, and the roster replaces itself whole while the
/// connection it was read on stays the same.
#[test]
fn a_restart_at_one_connection_replaces_the_roster_whole() {
    let mut endpoint = Endpoint::new("local".into(), "Local".into(), ConnectTarget::Local, true);
    endpoint.never_connect();
    receive(
        &endpoint,
        listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]),
    );
    endpoint.poll(Instant::now());
    assert_eq!(
        endpoint.briefing.held().expect("the first roster").boot(),
        "boot-v1"
    );

    receive(
        &endpoint,
        listing("boot-v2", 1, &[("w2:p2", AgentStatus::Blocked, 2)]),
    );
    endpoint.poll(Instant::now());

    assert_eq!(
        endpoint
            .live()
            .snapshot
            .as_ref()
            .map(|snapshot| snapshot.boot_id.as_str()),
        Some("boot-v2"),
        "the mailbox takes another boot even below the revision it holds"
    );
    let roster = endpoint
        .briefing
        .held()
        .expect("the restarted daemon's roster");
    assert_eq!(
        roster.attachment().host(),
        &ConnectTarget::Local,
        "a restart is still the host this roster was read on"
    );
    assert_eq!(
        roster.attachment().generation(),
        ConnectionGeneration::new(0),
        "a daemon restart counts no new connection"
    );
    assert_eq!(roster.boot(), "boot-v2");
    assert_eq!(roster.revision(), 1);
    assert_eq!(
        roster.rows().len(),
        1,
        "no row of the boot it replaced is kept"
    );
    assert_eq!(roster.rows()[0].source().boot_id(), "boot-v2");
    assert_eq!(roster.rows()[0].source().sequence(), 2);
}

#[test]
fn a_retargeted_endpoint_shows_no_row_of_the_host_it_left() {
    let mut endpoint = Endpoint::new("local".into(), "Local".into(), ConnectTarget::Local, true);
    endpoint.never_connect();
    receive(
        &endpoint,
        listing("boot-v1", 7, &[("w1:p1", AgentStatus::Working, 4)]),
    );
    endpoint.poll(Instant::now());
    assert!(endpoint.briefing.held().is_some());

    let studio = ConnectTarget::Ssh {
        target: "studio".into(),
        session: "default".into(),
    };
    endpoint.retarget(studio.clone(), true);
    assert!(
        endpoint.briefing.held().is_none(),
        "the retired connection's rows are not shown under the new target"
    );

    receive(
        &endpoint,
        listing("boot-v2", 1, &[("w1:p2", AgentStatus::Idle, 1)]),
    );
    endpoint.poll(Instant::now());
    let roster = endpoint.briefing.held().expect("the new host's roster");
    assert_eq!(roster.attachment().host(), &studio);
    assert_eq!(
        roster.attachment().generation(),
        ConnectionGeneration::new(1),
        "the endpoint counted the connection it started"
    );
    assert_eq!(roster.boot(), "boot-v2");
    assert_eq!(roster.rows()[0].source().sequence(), 1);
}

/// The session records follow the same roster the window draws, so the detail a
/// person opens and the marker they mark are positions in one record.
#[test]
fn a_polled_snapshot_is_kept_as_a_record_this_connection_marks() {
    let mut endpoint = Endpoint::new("local".into(), "Local".into(), ConnectTarget::Local, true);
    endpoint.never_connect();
    receive(
        &endpoint,
        listing("boot-v1", 7, &[("w1:p1", AgentStatus::Blocked, 4)]),
    );
    endpoint.poll(Instant::now());

    let roster = endpoint
        .briefing
        .held()
        .expect("the snapshot the poll took");
    let row = &roster.rows()[0];
    let session = row.session().clone();
    let detail = endpoint.briefing_records.detail(row, Failure::Unreported);
    assert_eq!(
        detail.catchup().label(),
        Attention::Waiting,
        "a blocked agent waits for the person, with no request claimed"
    );
    assert_eq!(detail.catchup().changes().len(), 1);
    let shown = detail.shown();

    assert_eq!(
        endpoint.briefing_records.mark_reviewed(&session, shown),
        Marked::Advanced
    );
    assert!(
        endpoint
            .briefing_records
            .detail(row, Failure::Unreported)
            .catchup()
            .is_quiet(),
        "what the detail showed is read, and nothing else arrived"
    );
}
