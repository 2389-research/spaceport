// ABOUTME: Exercise a soft wrap in a split terminal and its corresponding hard break.
// ABOUTME: Preserve the last cell and continuation without accepting malformed rows.
use super::*;

fn split(first: u8, second: u8) -> Vec<u8> {
    let mut bytes = with_state(b'A', |header, _, page| {
        header[0] = 70;
        header[2] = 54;
        header[14] = 53;
        header[18] = 69;
        header.resize(920, 0);
        page.truncate(20);
        page[0] = 70;
        page[2] = 54;
        page.extend([0; 28 * 3]);
        page.extend([first, 70, 0]);
        page.extend([b'A'; 70]);
        page.extend([second, 1, 0, b'B']);
        page.extend([0; 24 * 3 + 4]);
    });
    bytes.extend(b"\x1b_rex1;42;{\"type\":\"resize\",\"cols\":70,\"rows\":54}\x1b\\");
    bytes
}

#[test]
fn split_resizes_only_join_rows_that_wrapped() -> Result<()> {
    for (a, b, joined) in [(0, 0, false), (1, 2, true)] {
        let mut stream = Stream::new(42)?;
        stream.feed(&split(a, b))?;
        let term = stream.emulator().ok_or(Error::Invalid)?;
        let Damage::Full(frame) = term.take_damage() else {
            return Err(Error::Invalid);
        };
        assert_eq!(frame.cells[29 * 70 - 1].symbol, "A");
        assert_eq!(frame.cells[29 * 70].symbol, "B");
        term.resize(terminal_size(80, 54)?);
        let Damage::Full(frame) = term.take_damage() else {
            return Err(Error::Invalid);
        };
        let index = if joined { 28 * 80 + 70 } else { 29 * 80 };
        assert_eq!(frame.cells[index].symbol, "B");
    }
    Ok(())
}

#[test]
fn a_soft_wrap_crosses_a_page_boundary() -> Result<()> {
    let mut stream = Stream::new(42)?;
    let mut first = vec![0; 20];
    first[0] = 70;
    first[2] = 1;
    let mut next = first.clone();
    first.extend([1, 70, 0]);
    first.extend([b'A'; 70]);
    first.extend([0; 4]);
    next.extend([2, 1, 0, b'B', 0, 0, 0, 0]);
    let mut header = vec![0; 920];
    header[0] = 70;
    header[2] = 2;
    header[14] = 1;
    header[18] = 69;
    header[23] = 1;
    let mut screen = vec![0; 54];
    screen[2] = 2;
    stream.feed(b"GHOSTSNP\x01\x00")?;
    for (tag, bytes) in [
        (1, header.as_slice()),
        (2, &screen),
        (3, &first),
        (3, &next),
        (7, &[]),
        (5, &[]),
        (4, &[0; 6]),
        (6, &[]),
    ] {
        stream.feed(&record(tag, bytes))?;
    }
    stream.feed(b"\x1b_rex1;42;{\"type\":\"resize\",\"cols\":70,\"rows\":2}\x1b\\")?;
    let term = stream.emulator().ok_or(Error::Invalid)?;
    term.resize(terminal_size(80, 2)?);
    let Damage::Full(frame) = term.take_damage() else {
        return Err(Error::Invalid);
    };
    assert_eq!(frame.cells[70].symbol, "B");
    Ok(())
}

#[test]
fn inconsistent_wrap_flags_cannot_shift_the_grid() -> Result<()> {
    for (a, b) in [(1, 0), (0, 2), (1, 3), (0x80, 0)] {
        assert!(Stream::new(42)?.feed(&split(a, b)).is_err());
    }
    Ok(())
}
