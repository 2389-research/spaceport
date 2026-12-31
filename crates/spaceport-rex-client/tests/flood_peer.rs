// ABOUTME: Probe the live fixture: attach a quiet terminal and a flooding terminal.
#![cfg(any(target_os = "macos", target_os = "linux"))]
#![allow(clippy::unwrap_used, clippy::expect_used)]

#[allow(dead_code)] // 2026-12-31: the shared fixture module carries items this harness does not call.
#[path = "../../test-support/rex.rs"]
mod rex;

use rex::RexFixture;
use spaceport_backend::{ClientPaneInputEvent, SurfaceUpdate, Terminal as _};
use spaceport_rex_client::{
    control::{self, create_session},
    device, local,
};
use std::sync::Arc;
use std::time::{Duration, Instant};

fn painted_rows(updates: &[SurfaceUpdate]) -> usize {
    updates
        .iter()
        .map(|update| match update {
            SurfaceUpdate::Rows { rows, .. } => rows.len(),
            SurfaceUpdate::Frame(frame) => usize::from(frame.height),
            _ => 0,
        })
        .sum()
}

#[test]
#[ignore = "requires SPACEPORT_REX_TEST_BINARY naming a disposable rex server"]
fn probe_flood_and_quiet_terminal() {
    let mut fixture = RexFixture::new();
    fixture.start();
    let socket = fixture.socket();
    let pending = Arc::new(());
    let connection = device::connect_pending(&fixture.address(), Arc::downgrade(&pending)).unwrap();
    let pin = connection.pin.clone();
    drop(connection);

    let make = |key: &str| {
        create_session(
            local::connect(&socket).unwrap(),
            &pin,
            Some("measure"),
            Some(key),
            || false,
        )
        .unwrap()
    };
    let flood = make("flood");
    let quiet = make("quiet");
    eprintln!(
        "created flood={} block={} quiet={} block={}",
        flood.session_id, flood.block_id, quiet.session_id, quiet.block_id
    );
    let selection = Arc::new(());
    let open = |session: &str, block: &str| {
        control::Terminal::attach_shared(
            local::connect(&socket).unwrap(),
            local::connect(&socket).unwrap(),
            &pin,
            session,
            block,
            Arc::downgrade(&selection),
        )
        .unwrap()
    };
    let mut qterm = open(&quiet.session_id, &quiet.block_id);
    let restored = qterm.next(Duration::from_secs(2)).unwrap();
    eprintln!("quiet restored rows={}", painted_rows(&restored));
    qterm
        .input(&ClientPaneInputEvent::TextCommit("x".into()))
        .unwrap();
    let updates = qterm.next(Duration::from_secs(2)).unwrap();
    eprintln!(
        "quiet echo rows={} updates={}",
        painted_rows(&updates),
        updates.len()
    );

    let mut fterm = open(&flood.session_id, &flood.block_id);
    let restored = fterm.next(Duration::from_secs(2)).unwrap();
    eprintln!("flood restored rows={}", painted_rows(&restored));
    fterm
        .input(&ClientPaneInputEvent::TextCommit("seq 1 200\n".into()))
        .unwrap();
    let mut total_rows = 0;
    let mut batches = 0;
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(2) {
        let updates = fterm.next(Duration::from_millis(200)).unwrap();
        if !updates.is_empty() {
            batches += 1;
            total_rows += painted_rows(&updates);
        }
    }
    eprintln!("flood batches={batches} rows={total_rows}");
}
