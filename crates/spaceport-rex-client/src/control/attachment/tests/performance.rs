//! What one keystroke costs to reach the painter through the Rex attachment:
//! a real exchange over paired Unix streams, no server and no window.
//!
//! The `PERF` line this test prints is the cell
//! `docs/spaceport/evidence/rex-p1-perf-baselines.md` records. No budget is
//! recorded in the tree; a run asserts one only when
//! `SPACEPORT_REX_PERF_KEY_TO_PAINT_US` names it.
use super::*;
use crate::tests::perf::{Samples, budget_micros};
use spaceport_backend::{ClientPaneInputEvent, SurfaceUpdate};
use std::time::Instant;

/// Keystrokes measured, after one warm-up key so no sample pays for a first
/// allocation or a first socket wake-up.
const KEYS: usize = 64;

/// What the fixture shell writes back for each key: the byte it echoes, which
/// damages its row on the data stream.
const ECHO: &[u8] = b"x";

fn keystroke() -> ClientPaneInputEvent {
    ClientPaneInputEvent::TextCommit("x".into())
}

/// The rows the painter receives in one update list, whether the attachment
/// sent the damaged rows or a whole frame.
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

#[::std::prelude::v1::test]
fn key_to_paint_through_the_attachment_is_measured() -> Result<()> {
    let (mut term, mut control, mut data) = connection()?;
    // Shared input is the path a key takes: one membership-checked action per
    // write, and the paint on the data stream, with no size request in front.
    let selection = std::sync::Arc::new(());
    term.target.access = Access::Shared(std::sync::Arc::downgrade(&selection));
    // Consume the restore's own paint, so no sample carries its damage.
    let restored = term.next(Duration::ZERO)?;
    assert!(
        painted_rows(&restored) > 0,
        "the fixture's restore paints before the first key"
    );

    let server = std::thread::spawn(move || -> Result<()> {
        // One warm-up echo and one per measured key: the action reply, then the
        // bytes the shell writes back on the data stream.
        for _ in 0..=KEYS {
            shared::expect_write(&mut control, "x", json!({"bytes_written":1}))?;
            data.send(Message::binary(ECHO.to_vec()))
                .map_err(Error::from)?;
        }
        expect_detach(&mut control)?;
        expect_close(&mut control);
        Ok(())
    });

    let mut samples = Samples::new("key to paint", KEYS);
    let mut rows = 0;
    for index in 0..=KEYS {
        let start = Instant::now();
        term.input(&keystroke())?;
        // The timeout bounds a stuck run. The reply is already written, so the
        // read returns at once and no sample sits on the clock.
        let updates = term.next(Duration::from_secs(1))?;
        let elapsed = start.elapsed();
        let painted = painted_rows(&updates);
        assert!(painted > 0, "key {index} painted no row: {updates:?}");
        if index > 0 {
            rows += painted;
            samples.push(elapsed);
        }
    }
    drop(term);
    assert!(
        server.join().is_ok_and(|result| result.is_ok()),
        "the echo server failed"
    );
    let p95 = samples.report();
    eprintln!(
        "PERF rex key to paint replies={KEYS} bytes={} rows={rows}",
        ECHO.len()
    );
    let Some(budget) = budget_micros("SPACEPORT_REX_PERF_KEY_TO_PAINT_US") else {
        return Ok(());
    };
    assert!(
        p95 <= budget,
        "a key to paint costs {p95:.1} us at p95, over the {budget:.1} us budget"
    );
    eprintln!("PERF rex PASS key to paint budget_us={budget:.1}");
    Ok(())
}
