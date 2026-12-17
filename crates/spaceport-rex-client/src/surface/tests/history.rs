// ABOUTME: Restore the newest complete pages after long bursts of shell output.
// ABOUTME: Reproduce the 80 by 24 remote grid without keeping terminal contents.
use super::*;

fn page(height: u16, cell: u8) -> Vec<u8> {
    let mut page = vec![0; 20];
    page[0] = 80;
    page[2..4].copy_from_slice(&height.to_le_bytes());
    for _ in 0..height {
        page.extend([0, 1, 0, cell]);
    }
    page.extend([0; 4]);
    record(3, &page)
}

fn history(pages: u8, declared: u64) -> Vec<u8> {
    let mut header = vec![0; 921];
    header[0] = 80;
    header[2] = 24;
    header[14] = 23;
    header[18] = 79;
    header[23] = 1;
    let mut screen = vec![0; 54];
    screen[2] = 1;
    screen[4..12].copy_from_slice(&declared.to_le_bytes());
    let mut data = [
        b"GHOSTSNP\x01\x00".to_vec(),
        record(1, &header),
        record(2, &screen),
        page(319, b'A'),
        record(7, &[]),
        record(5, &[]),
        record(4, &[0, 0, pages, 0, 0, 0]),
    ]
    .concat();
    for i in 0..pages {
        data.extend(page(573, b'B' + i));
    }
    data.extend(record(6, &[]));
    data.extend(b"\x1b_rex1;42;{\"type\":\"resize\",\"cols\":80,\"rows\":24}\x1b\\");
    data
}

#[test]
fn long_history_keeps_recent_pages_and_the_live_grid() -> Result<()> {
    // A gap marker costs one history row, so only a trimmed snapshot spends it.
    for (pages, declared, kept, marker) in [(1, 868, 1, 0), (52, 30_091, 16, 1)] {
        let mut stream = Stream::new(42)?;
        stream.feed(&history(pages, declared))?;
        let term = stream.emulator().ok_or(Error::Invalid)?;
        assert_eq!(term.scroll_metrics().history, 295 + kept * 573 + marker);
        let Damage::Full(frame) = term.take_damage() else {
            return Err(Error::Invalid);
        };
        assert_eq!(frame.cells[0].symbol, "A");
        term.scroll(spaceport_terminal::Scroll::Lines(296));
        let Damage::Full(frame) = term.take_damage() else {
            return Err(Error::Invalid);
        };
        assert_eq!(frame.cells[0].symbol, "B");
    }
    Ok(())
}

/// The two oldest history rows, scrolled into the top of the view.
fn oldest_rows(term: &mut Emulator) -> Result<(String, String)> {
    term.scroll(spaceport_terminal::Scroll::Top);
    let Damage::Full(frame) = term.take_damage() else {
        return Err(Error::Invalid);
    };
    let cols = usize::from(term.size().cols());
    let row = |index: usize| {
        frame.cells[index * cols..][..cols]
            .iter()
            .map(|cell| cell.symbol.as_str())
            .collect::<String>()
            .trim_end()
            .to_owned()
    };
    Ok((row(0), row(1)))
}

#[test]
fn a_trimmed_snapshot_names_the_history_it_dropped() -> Result<()> {
    // 52 pages of 573 rows drop the 36 oldest, 20,628 rows, past both
    // budgets. The newest 16 pages remain, so the marker sits directly above
    // the oldest of them, page 'B' + 15.
    let mut stream = Stream::new(42)?;
    stream.feed(&history(52, 30_091))?;
    let rows = oldest_rows(stream.emulator().ok_or(Error::Invalid)?)?;
    assert_eq!(rows.0, "--- 20628 earlier lines dropped ---");
    assert_eq!(rows.1, "Q");
    // A snapshot inside the budget keeps its oldest row and names no gap.
    let mut whole = Stream::new(42)?;
    whole.feed(&history(1, 868))?;
    let rows = oldest_rows(whole.emulator().ok_or(Error::Invalid)?)?;
    assert_eq!(rows.0, "B");
    assert_eq!(rows.1, "B");
    Ok(())
}

#[test]
fn a_gap_row_never_wraps_a_narrow_grid() -> Result<()> {
    // The count alone is wider than this grid, so the row is cut to fit and
    // stays one line above the history it marks.
    let mut term = Emulator::new(Size::new(12, 2).map_err(|_| Error::Invalid)?, 10);
    snapshot::gap_row(&mut term, 20_628);
    assert_eq!(term.scroll_metrics().history, 0);
    let Damage::Full(frame) = term.take_damage() else {
        return Err(Error::Invalid);
    };
    let row: String = frame.cells[..12]
        .iter()
        .map(|cell| cell.symbol.as_str())
        .collect();
    assert_eq!(row.trim_end(), "--- 20628 ea");
    Ok(())
}

#[test]
fn bad_history_counts_still_reject_the_snapshot() -> Result<()> {
    for declared in [30_090, 30_092, u64::MAX] {
        let mut stream = Stream::new(42)?;
        assert!(stream.feed(&history(52, declared)).is_err());
        assert!(stream.emulator().is_none());
    }
    Ok(())
}
