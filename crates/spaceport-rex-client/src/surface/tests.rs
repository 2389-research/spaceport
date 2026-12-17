// ABOUTME: Exercise Ghostty record boundaries and nonce-bound Rex resize events.
// ABOUTME: Keep damaged, incomplete or unsupported snapshots off the terminal.
use super::*;
use spaceport_terminal::Damage;

mod performance;
mod primary;

fn record(tag: u16, data: &[u8]) -> Vec<u8> {
    let mut v = tag.to_le_bytes().to_vec();
    v.extend((data.len() as u32).to_le_bytes());
    let check = crc32c::crc32c_append(crc32c::crc32c(&v), data);
    v.extend(check.to_le_bytes());
    v.extend(data);
    v
}

pub(crate) fn snapshot(cell: u8) -> Vec<u8> {
    with_state(cell, |_, _, _| {})
}

fn with_state(cell: u8, change: impl FnOnce(&mut Vec<u8>, &mut Vec<u8>, &mut Vec<u8>)) -> Vec<u8> {
    let mut header = vec![0u8; 103 + 1 + 768 + 32 + 8];
    header[0] = 5;
    header[2] = 2;
    header[14] = 1;
    header[18] = 4;
    header[23] = 1;
    header[40] = 0x22;
    let mut screen = vec![0u8; 54];
    screen[2] = 1;
    screen[12] = 1;
    let mut page = vec![0u8; 20];
    page[0] = 5;
    page[2] = 2;
    page.extend([0, 1, 0, cell, 0, 0, 0, 0, 0, 0, 0]);
    change(&mut header, &mut screen, &mut page);
    [
        b"GHOSTSNP\x01\x00".to_vec(),
        record(1, &header),
        record(2, &screen),
        record(3, &page),
        record(7, &[]),
        record(5, &[]),
        record(4, &[0; 6]),
        record(6, &[]),
    ]
    .concat()
}

#[test]
fn checks_structure_even_when_the_checksum_is_valid() -> Result<()> {
    for bad in [
        with_state(b'A', |h, _, _| h.truncate(103)),
        with_state(b'A', |h, _, _| h[904..908].fill(255)),
        with_state(b'A', |h, _, _| h[872] = 1),
        with_state(b'A', |_, s, _| s[52] = 1),
        with_state(b'A', |_, s, _| s[53] = 1),
        with_state(b'A', |_, s, _| s[2] = 0),
        with_state(b'A', |_, _, p| p[21] = 6),
        with_state(b'A', |_, _, p| p[20] = 1),
    ] {
        let mut stream = Stream::new(42)?;
        assert!(matches!(
            stream.feed(&bad),
            Err(Error::Invalid | Error::Unsupported)
        ));
        assert!(stream.emulator().is_none());
    }
    Ok(())
}

#[test]
fn live_output_inherits_the_cursor_pen() -> Result<()> {
    let mut stream = Stream::new(42)?;
    stream.feed(&with_state(b'A', |_, s, _| {
        s[18] = 1;
        s[19] = 1;
        s[30] = 1;
    }))?;
    stream.feed(RESIZE)?;
    stream.feed(b"B")?;
    let Damage::Full(frame) = stream.emulator().ok_or(Error::Invalid)?.take_damage() else {
        panic!("missing paint")
    };
    assert_eq!(frame.cells[0].modifier, 0);
    assert_eq!(
        (frame.cells[1].fg, frame.cells[1].modifier),
        (2, spaceport_terminal::BOLD)
    );
    stream.finish()
}

#[test]
fn bounds_control_payloads_and_requires_matching_initial_size() -> Result<()> {
    for data in [
        b"plain".to_vec(),
        b"\x1b_rex1;42;{\"type\":\"resize\",\"cols\":9,\"rows\":3}\x1b\\".to_vec(),
    ] {
        let mut stream = Stream::new(42)?;
        stream.feed(&snapshot(b'A'))?;
        assert_eq!(stream.feed(&data), Err(Error::Invalid));
    }
    let mut stream = Stream::new(42)?;
    stream.feed(&snapshot(b'A'))?;
    stream.feed(RESIZE)?;
    stream.feed(b"\x1b_")?;
    assert_eq!(stream.feed(&vec![b'a'; MAX_CONTROL + 1]), Err(Error::Limit));
    assert!(stream.emulator().is_none());
    Ok(())
}

pub(crate) const RESIZE: &[u8] = b"\x1b_rex1;42;{\"type\":\"resize\",\"cols\":5,\"rows\":2}\x1b\\";

#[test]
fn invalid_child_exit_rejects_the_stream_only_on_its_own_channel() -> Result<()> {
    let mut stream = Stream::new(42)?;
    stream.feed(&snapshot(b'A'))?;
    stream.feed(RESIZE)?;
    stream.feed(b"\x1b_rex1;41;{\"type\":\"child_exited\"}\x1b\\")?;
    assert_eq!(
        stream.feed(b"\x1b_rex1;42;{\"type\":\"child_exited\"}\x1b\\"),
        Err(Error::Invalid)
    );
    assert!(stream.emulator().is_none());
    Ok(())
}

#[test]
fn leave_space_for_a_wide_glyph_during_restore_and_resize() -> Result<()> {
    let mut stream = Stream::new(42)?;
    let tiny = with_state(b'A', |h, _, p| {
        h[0] = 1;
        h[18] = 0;
        p[0] = 1;
    });
    assert_eq!(stream.feed(&tiny), Err(Error::Invalid));
    let mut stream = Stream::new(42)?;
    stream.feed(&snapshot(b'A'))?;
    stream.feed(RESIZE)?;
    stream.feed(b"\x1b_rex1;42;{\"type\":\"resize\",\"cols\":2,\"rows\":2}\x1b\\")?;
    assert_eq!(
        stream.feed(b"\x1b_rex1;42;{\"type\":\"resize\",\"cols\":1,\"rows\":2}\x1b\\"),
        Err(Error::Invalid)
    );
    Ok(())
}

#[test]
fn history_cannot_substitute_for_the_active_screen() -> Result<()> {
    let mut data = with_state(b'A', |_, s, _| s[2] = 0);
    let begin = 10 + 10 + 912 + 10 + 54;
    let page: Vec<_> = data.drain(begin..begin + 10 + 31).collect();
    data.splice(
        begin + 20..begin + 36,
        record(4, &[0, 0, 1, 0, 0, 0]).into_iter().chain(page),
    );
    assert_eq!(Stream::new(42)?.feed(&data), Err(Error::Invalid));
    Ok(())
}

#[test]
fn every_split_keeps_the_snapshot_and_live_tail_separate() -> Result<()> {
    let data = [snapshot(b'A'), RESIZE.to_vec(), b"B".to_vec()].concat();
    for split in 0..=data.len() {
        let mut stream = Stream::new(42)?;
        stream.feed(&data[..split])?;
        if split < data.len() - 1 {
            assert!(stream.emulator().is_none());
        }
        stream.feed(&data[split..])?;
        let Damage::Full(frame) = stream.emulator().ok_or(Error::Invalid)?.take_damage() else {
            panic!("no first paint")
        };
        assert_eq!(
            (
                frame.cells[0].symbol.as_str(),
                frame.cells[1].symbol.as_str()
            ),
            ("A", "B")
        );
    }
    Ok(())
}

#[test]
fn broken_records_never_reveal_partial_output() -> Result<()> {
    let mut broken = snapshot(b'A');
    broken[20] ^= 1;
    for (data, expected) in [
        (broken, Error::Checksum),
        (snapshot(0x1b), Error::Invalid),
        (b"GHOSTSNP\x02\x00".to_vec(), Error::Version),
        (
            [
                b"GHOSTSNP\x01\x00".as_slice(),
                &[1, 0, 255, 255, 255, 255, 0, 0, 0, 0],
            ]
            .concat(),
            Error::Limit,
        ),
    ] {
        let mut stream = Stream::new(42)?;
        assert_eq!(stream.feed(&data), Err(expected));
        assert!(stream.emulator().is_none());
        assert_eq!(stream.feed(RESIZE), Err(Error::Closed));
    }
    let mut stream = Stream::new(42)?;
    let data = snapshot(b'A');
    stream.feed(&data[..data.len() - 1])?;
    assert_eq!(stream.finish(), Err(Error::Truncated));
    Ok(())
}

#[test]
fn ignore_unauthenticated_sizes_and_fail_closed_on_invalid_authenticated_updates() -> Result<()> {
    let mut stream = Stream::new(42)?;
    stream.feed(&snapshot(b'A'))?;
    stream.feed(RESIZE)?;
    for byte in b"\x1b_rex1;41;{\"type\":\"resize\",\"cols\":9,\"rows\":3}\x1b\\" {
        stream.feed(std::slice::from_ref(byte))?;
    }
    assert_eq!(stream.emulator().ok_or(Error::Invalid)?.size().cols(), 5);
    stream.feed(b"\x1b_rex1;42;{\"type\":\"resize\",\"cols\":9,\"rows\":3}\x1b\\")?;
    assert_eq!(stream.emulator().ok_or(Error::Invalid)?.size().cols(), 9);
    assert_eq!(
        stream.feed(b"\x1b_rex1;42;{\"type\":\"resize\",\"cols\":0,\"rows\":3}\x1b\\"),
        Err(Error::Invalid)
    );
    assert!(stream.emulator().is_none());
    Ok(())
}

#[test]
fn child_exit_keeps_the_last_frame_and_rejects_duplicate_exits() -> Result<()> {
    let mut stream = Stream::new(42)?;
    stream.feed(&snapshot(b'A'))?;
    stream.feed(RESIZE)?;
    let exit = b"\x1b_rex1;42;{\"type\":\"child_exited\",\"exit_code\":5}\x1b\\";
    stream.feed(exit)?;
    assert_eq!(stream.exit_code, Some(5));
    assert!(stream.emulator().is_some());
    assert_eq!(stream.feed(exit), Err(Error::Invalid));
    Ok(())
}

pub(crate) mod graphics;
mod history;
mod wrapping;

fn alternate_text(x: u8, flags: u8) -> Vec<u8> {
    two_screens(x, flags, |_, _| {})
}

fn two_screens(x: u8, flags: u8, configure: impl FnOnce(&mut [u8], &mut [u8])) -> Vec<u8> {
    let mut header = vec![0; 912];
    header[0] = 5;
    header[2] = 2;
    header[14] = 1;
    header[18] = 4;
    header[21] = 1;
    header[23] = 2;
    header[40] = 2;
    let mut primary = vec![0; 77];
    primary[2] = 1;
    primary[52] = 1;
    configure(&mut header, &mut primary);
    let mut active = vec![0; 54];
    active[0] = 1;
    active[2] = 1;
    active[12] = x;
    active[17] = flags;
    active[14] = 1;
    let mut page = vec![0; 20];
    page[0] = 5;
    page[2] = 2;
    page.extend([0, 1, 0, b'X', 0, 0, 0, 0, 0, 0, 0]);
    let mut alt = page.clone();
    alt[23] = b'M';
    [
        b"GHOSTSNP\x01\x00".to_vec(),
        record(1, &header),
        record(2, &primary),
        record(3, &page),
        record(2, &active),
        record(3, &alt),
        record(7, &[]),
        record(5, &[]),
        record(4, &[0; 6]),
        record(4, &[1, 0, 0, 0, 0, 0]),
        record(6, &[]),
        RESIZE.to_vec(),
    ]
    .concat()
}

#[test]
fn alternate_text_terminal_restores_the_visible_grid_and_cursor() -> Result<()> {
    let mut stream = Stream::new(42)?;
    stream.feed(&alternate_text(3, 0))?;
    let term = stream.emulator().ok_or(Error::Invalid)?;
    assert!(term.modes().alt_screen);
    assert_eq!(term.cursor_position(), Some((3, 1)));
    let Damage::Full(frame) = term.take_damage() else {
        return Err(Error::Invalid);
    };
    assert_eq!(frame.cells[0].symbol, "M");
    Ok(())
}

#[test]
fn pending_wrap_at_the_bottom_right_scrolls_on_the_next_character() -> Result<()> {
    let mut stream = Stream::new(42)?;
    stream.feed(&alternate_text(4, 1))?;
    assert_eq!(
        stream.emulator().ok_or(Error::Invalid)?.cursor_position(),
        Some((4, 1))
    );
    stream.feed(b"Y")?;
    let term = stream.emulator().ok_or(Error::Invalid)?;
    assert_eq!(term.cursor_position(), Some((1, 1)));
    let Damage::Full(frame) = term.take_damage() else {
        return Err(Error::Invalid);
    };
    assert_eq!(frame.cells[5].symbol, "Y");
    for (x, flags) in [(3, 1), (4, 2)] {
        assert!(Stream::new(42)?.feed(&alternate_text(x, flags)).is_err());
    }
    Ok(())
}
