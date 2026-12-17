//! What reading one Rex roster costs the observer on the deterministic harness:
//! no socket, process or clock wait.
//!
//! The `PERF` lines these tests print are the numbers
//! `docs/spaceport/evidence/rex-p1-perf-baselines.md` records. A roster is read
//! again on every observation epoch and after every moving layout, so its decode
//! is the traffic cost the observer pays for each settled scan.
use super::*;
use crate::tests::perf::{Samples, budget_micros, report_size};
use serde_json::json;
use std::time::Instant;

/// The fleet the sample roster describes: ten workspaces of five panes each.
const SESSIONS: usize = 10;
const BLOCKS: usize = 5;

/// Roster reads per measured cell.
const READS: usize = 64;

/// One roster as the server publishes it: revision 31, a verified local peer and
/// only editor blocks, so it decodes whole.
fn roster() -> Result<Vec<u8>> {
    let sessions: Vec<serde_json::Value> = (0..SESSIONS)
        .map(|session| {
            let blocks: Vec<serde_json::Value> = (0..BLOCKS)
                .map(|block| {
                    json!({
                        "block_id": format!("block:{session}-{block}"),
                        "creator_name": "com.superlogical.editor",
                        "label": format!("pane {block}"),
                    })
                })
                .collect();
            json!({
                "blocks": blocks,
                "label": format!("workspace {session}"),
                "member_count": 2,
                "revision": 8,
                "session_id": format!("session:{session}"),
            })
        })
        .collect();
    serde_json::to_vec(&json!({
        "account": "account",
        "api_revision": 31,
        "endpoint": "unix:///run/user/1000/rex/server.sock",
        "host_id": "host",
        "instance_id": "instance",
        "principal": {"gid": 1000, "kind": "peer", "transport": "unix", "uid": 1000},
        "rex_version": "1.0.1",
        "sessions": sessions,
    }))
    .map_err(Error::Malformed)
}

/// Roster traffic: the bytes one scan carries and what decoding them costs.
#[test]
fn roster_decode_is_measured() -> Result<()> {
    let bytes = roster()?;
    report_size("roster reply", bytes.len());
    // One warm-up read, so no sample pays for a first allocation.
    let warm = Roster::decode(&bytes)?;
    assert_eq!(warm.sessions.len(), SESSIONS);
    let mut decode = Samples::new("roster decode", READS);
    for _ in 0..READS {
        let start = Instant::now();
        let read = Roster::decode(&bytes)?;
        decode.push(start.elapsed());
        assert_eq!(
            read.sessions.iter().map(|s| s.blocks.len()).sum::<usize>(),
            SESSIONS * BLOCKS
        );
    }
    let p95 = decode.report();
    eprintln!("PERF rex roster sessions={SESSIONS} blocks={BLOCKS} reads={READS}");
    let Some(budget) = budget_micros("SPACEPORT_REX_PERF_ROSTER_US") else {
        return Ok(());
    };
    assert!(
        p95 <= budget,
        "decoding a roster costs {p95:.1} us at p95, over the {budget:.1} us budget"
    );
    eprintln!("PERF rex PASS roster budget_us={budget:.1}");
    Ok(())
}
