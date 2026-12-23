// ABOUTME: Check which agent events the inbox keeps, settles and holds back.
// ABOUTME: Keep a reconnect, a clock change, a restart and shared IDs apart.
#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    reason = "2026-12-13: fixtures and assertions must fail on unexpected errors"
)]
use super::*;
use crate::rex::Health;

mod acknowledge;
mod dedup;
mod filter;
mod gap;
mod persisted;
mod retention;
mod snooze;
mod when;

/// The reading every fixture event happens at, so nothing here waits on a
/// clock.
const NOW: u64 = 1_700_000_000;

/// One verified device under its own saved target.
fn device(target: &str, agents: Vec<Agent>) -> Device {
    Device {
        target: Some(target.into()),
        state: Health::Live,
        failure: None,
        observed_at: Some(NOW),
        sessions: 1,
        agents,
    }
}

/// One agent block reporting `reports`, most urgent first.
fn agent(block: &str, reports: Vec<fleet::Report>) -> Agent {
    Agent {
        session_id: "s".into(),
        block_id: block.into(),
        name: None,
        label: "build".into(),
        session: "web".into(),
        state: reports.first().map_or(State::Idle, |report| report.state),
        reported: !reports.is_empty(),
        detached: false,
        updated_at: reports.iter().filter_map(|report| report.updated_at).max(),
        reports,
    }
}

/// One status record, as the server sends it.
fn report(id: &str, state: State, at: u64, reason: &str) -> fleet::Report {
    fleet::Report {
        id: id.into(),
        kind: None,
        state,
        title: None,
        reason: Some(reason.into()),
        updated_at: Some(at),
        app: None,
        owner: None,
        progress: None,
        unknown: Default::default(),
    }
}

/// One device whose one block reports one blocked child.
fn blocked(target: &str, at: u64) -> Device {
    device(
        target,
        vec![agent(
            "a",
            vec![report("build/approve", State::Blocked, at, "waiting")],
        )],
    )
}
