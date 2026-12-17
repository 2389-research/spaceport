//! What restoring a Rex pane and painting it costs on the deterministic
//! decoder: no socket, process or clock wait.
//!
//! The `PERF` lines these tests print are the numbers
//! `docs/spaceport/evidence/rex-p1-perf-baselines.md` records. The shapes match
//! `crates/spaceport-acp/src/session/tests/performance.rs`, which reports the
//! chat's costs the same way. No budget is recorded in the tree yet, so a run
//! only reports: a budget is asserted when one is given, exactly as the native
//! benchmark reads `HERDR_PERF_P95_MS`.
use super::*;
use crate::tests::perf::{Samples, budget_micros, report_size};
use std::time::Instant;

/// The restored grid: 200 columns by 50 rows, the pane a full-screen window
/// opens at before the display scales it.
const COLS: u16 = 200;
const ROWS: u16 = 50;

/// The scrollback a reconnect restores: the newest rows of a shell that has
/// been printing for a while, in equal pages.
const HISTORY_ROWS: u16 = 2000;
const HISTORY_PAGES: u16 = 4;

/// Restores and paints per measured cell. Few enough that the whole file runs
/// in well under a second of test-profile time, enough for a p95 to mean
/// something.
const PAINTS: usize = 64;

/// Reconnects measured. One recovery restores ten times the cells a first paint
/// does, so this cell carries fewer samples.
const RECOVERIES: usize = 16;

/// Live batches fed while the connection is busy: more output than one grid
/// holds, so the pane scrolls while it paints.
const CHUNKS: usize = 64;

/// The bytes one live batch carries: a line of test output as a shell writes it.
const CHUNK: &[u8] =
    b"  test result: ok. 159 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out\r\n";

/// The characters the fixture grid holds. Narrow, printable and never a control
/// byte, so a restored cell is the cell the server sent.
const PRINTABLE: &[u8] = b" .:-=+*#%@|";

const NONCE: u64 = 42;

/// The cells one full paint carries.
fn cells() -> usize {
    usize::from(COLS) * usize::from(ROWS)
}

/// One page of the grid: `height` rows of one-byte cells, each row starting
/// with no soft wrap and carrying no continuation.
fn page(height: u16, seed: usize) -> Vec<u8> {
    let mut page = vec![0; 20];
    page[0..2].copy_from_slice(&COLS.to_le_bytes());
    page[2..4].copy_from_slice(&height.to_le_bytes());
    for row in 0..usize::from(height) {
        page.push(0);
        page.extend_from_slice(&COLS.to_le_bytes());
        for column in 0..usize::from(COLS) {
            page.push(PRINTABLE[(seed + row + column) % PRINTABLE.len()]);
        }
    }
    page.extend([0; 4]);
    record(3, &page)
}

/// One snapshot: the visible grid, and `history` rows of scrollback before it
/// when a reconnect restores the shell's older output.
fn frame(history: u16) -> Vec<u8> {
    let older = if history == 0 {
        Vec::new()
    } else {
        vec![history / HISTORY_PAGES; usize::from(HISTORY_PAGES)]
    };
    let declared: u64 = older.iter().map(|rows| u64::from(*rows)).sum();
    let mut header = vec![0; 103 + usize::from(COLS).div_ceil(8) + 768 + 32 + 8];
    header[0..2].copy_from_slice(&COLS.to_le_bytes());
    header[2..4].copy_from_slice(&ROWS.to_le_bytes());
    header[14..16].copy_from_slice(&(ROWS - 1).to_le_bytes());
    header[18..20].copy_from_slice(&(COLS - 1).to_le_bytes());
    // A primary screen, not the alternate grid a TUI leaves behind.
    header[23] = 1;
    // Wrap and cursor visible, as the fixture server sets them.
    header[40] = 0x22;
    let mut screen = vec![0; 54];
    screen[2..4].copy_from_slice(&1u16.to_le_bytes());
    screen[4..12].copy_from_slice(&declared.to_le_bytes());
    screen[12..14].copy_from_slice(&1u16.to_le_bytes());
    screen[14..16].copy_from_slice(&(ROWS - 1).to_le_bytes());
    let mut history_record = [0; 6];
    history_record[2..4].copy_from_slice(&(older.len() as u16).to_le_bytes());
    let mut data = [
        b"GHOSTSNP\x01\x00".to_vec(),
        record(1, &header),
        record(2, &screen),
        page(ROWS, 0),
        record(7, &[]),
        record(5, &[]),
        record(4, &history_record),
    ]
    .concat();
    for (index, rows) in older.iter().enumerate() {
        data.extend(page(*rows, index * 7));
    }
    data.extend(record(6, &[]));
    data
}

/// The resize Rex sends once the ticket's grid is negotiated. It carries the
/// snapshot's own size, so the decoder goes live without a second grid.
fn resize() -> Vec<u8> {
    format!("\x1b_rex1;{NONCE};{{\"type\":\"resize\",\"cols\":{COLS},\"rows\":{ROWS}}}\x1b\\")
        .into_bytes()
}

/// Restores a snapshot into a fresh decoder, goes live and takes the first
/// paint, answering how many cells that paint carried.
fn paint(frame: &[u8], resize: &[u8]) -> Result<usize> {
    let mut stream = Stream::new(NONCE)?;
    stream.feed(frame)?;
    stream.feed(resize)?;
    let term = stream.emulator().ok_or(Error::Invalid)?;
    let Damage::Full(painted) = term.take_damage() else {
        return Err(Error::Invalid);
    };
    let cells = painted.cells.len();
    stream.finish()?;
    Ok(cells)
}

/// First paint: what opening a pane costs from the snapshot's first byte to the
/// whole grid handed to the painter.
#[test]
fn first_paint_is_measured() -> Result<()> {
    let visible = frame(0);
    let resize = resize();
    report_size("snapshot frame", visible.len());
    // One warm-up restore, so no sample pays for a first allocation.
    assert_eq!(paint(&visible, &resize)?, cells());
    let mut first = Samples::new("first paint", PAINTS);
    for _ in 0..PAINTS {
        let start = Instant::now();
        assert_eq!(paint(&visible, &resize)?, cells());
        first.push(start.elapsed());
    }
    let p95 = first.report();
    eprintln!("PERF rex first paint grid cols={COLS} rows={ROWS} paints={PAINTS}");
    let Some(budget) = budget_micros("SPACEPORT_REX_PERF_FIRST_PAINT_US") else {
        return Ok(());
    };
    assert!(
        p95 <= budget,
        "a first paint costs {p95:.1} us at p95, over the {budget:.1} us budget"
    );
    eprintln!("PERF rex PASS first paint budget_us={budget:.1}");
    Ok(())
}

/// Recovery: what a reconnect costs when the server sends a whole new snapshot,
/// scrollback included, because a Rex attachment has no cursor to replay from.
#[test]
fn reconnect_recovery_is_measured() -> Result<()> {
    let restored = frame(HISTORY_ROWS);
    let resize = resize();
    report_size("reconnect frame", restored.len());
    assert_eq!(paint(&restored, &resize)?, cells());
    let mut recovery = Samples::new("reconnect recovery", RECOVERIES);
    for _ in 0..RECOVERIES {
        let start = Instant::now();
        assert_eq!(paint(&restored, &resize)?, cells());
        recovery.push(start.elapsed());
    }
    let p95 = recovery.report();
    eprintln!(
        "PERF rex reconnect history={HISTORY_ROWS} pages={HISTORY_PAGES} \
         reconnects={RECOVERIES}"
    );
    let Some(budget) = budget_micros("SPACEPORT_REX_PERF_RECOVERY_US") else {
        return Ok(());
    };
    assert!(
        p95 <= budget,
        "a reconnect costs {p95:.1} us at p95, over the {budget:.1} us budget"
    );
    eprintln!("PERF rex PASS reconnect budget_us={budget:.1}");
    Ok(())
}

/// The busy path: what one live batch of shell output costs to decode and paint
/// while the pane keeps up with it.
///
/// The batch ends with a newline on the bottom row, so the pane scrolls and the
/// damage is the whole visible frame. That is the ordinary case for a shell that
/// is printing; a batch that only rewrites its own row damages less and is not
/// measured here.
#[test]
fn live_paint_per_batch_is_measured() -> Result<()> {
    let mut stream = Stream::new(NONCE)?;
    stream.feed(&frame(0))?;
    stream.feed(&resize())?;
    let term = stream.emulator().ok_or(Error::Invalid)?;
    assert!(
        matches!(term.take_damage(), Damage::Full(_)),
        "a restored pane paints whole first"
    );
    // One warm-up batch, so no sample pays for a first allocation.
    stream.feed(CHUNK)?;
    stream.emulator().ok_or(Error::Invalid)?.take_damage();
    let mut live = Samples::new("live paint", CHUNKS);
    let mut rows = 0;
    let mut full = 0;
    for _ in 0..CHUNKS {
        let start = Instant::now();
        stream.feed(CHUNK)?;
        let damaged = stream.emulator().ok_or(Error::Invalid)?.take_damage();
        live.push(start.elapsed());
        match damaged {
            Damage::Rows { rows: painted, .. } => rows += painted.len(),
            Damage::Full(painted) => {
                full += 1;
                rows += painted.cells.len() / usize::from(COLS);
            }
        }
    }
    stream.finish()?;
    assert!(rows > 0, "the batches changed no rows");
    let p95 = live.report();
    eprintln!(
        "PERF rex live batches={CHUNKS} rows={rows} full={full} bytes={}",
        CHUNK.len()
    );
    let Some(budget) = budget_micros("SPACEPORT_REX_PERF_LIVE_PAINT_US") else {
        return Ok(());
    };
    assert!(
        p95 <= budget,
        "a live batch costs {p95:.1} us at p95, over the {budget:.1} us budget"
    );
    eprintln!("PERF rex PASS live paint budget_us={budget:.1}");
    Ok(())
}
