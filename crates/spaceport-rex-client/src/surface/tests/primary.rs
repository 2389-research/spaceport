// ABOUTME: Restore Bash when Pi leaves an inactive alternate screen in Rex.
// ABOUTME: Check the saved cursor independently from the visible shell cursor.
use super::*;

fn after_pi(change: impl FnOnce(&mut [u8])) -> Vec<u8> {
    two_screens(3, 0, |header, primary| {
        header[21] = 0;
        primary[12] = 1;
        primary[55] = 1;
        primary[74..76].copy_from_slice(&(2u16 << 10).to_le_bytes());
        change(primary);
    })
}

#[test]
fn reopen_after_pi_and_continue_editing_the_primary_screen() -> Result<()> {
    let mut stream = Stream::new(42)?;
    stream.feed(&after_pi(|_| {}))?;
    let term = stream.emulator().ok_or(Error::Invalid)?;
    assert!(!term.modes().alt_screen);
    assert_eq!(term.cursor_position(), Some((1, 0)));
    stream.feed(b"Y\x1b8Z")?;
    let term = stream.emulator().ok_or(Error::Invalid)?;
    assert_eq!(term.cursor_position(), Some((1, 1)));
    let Damage::Full(frame) = term.take_damage() else {
        return Err(Error::Invalid);
    };
    assert_eq!(frame.cells[0].symbol, "X");
    assert_eq!(frame.cells[1].symbol, "Y");
    assert_eq!(frame.cells[5].symbol, "Z");
    Ok(())
}

#[test]
fn refuse_bad_cursor_and_inactive_page_bounds() -> Result<()> {
    for bytes in [
        after_pi(|s| s[53] = 5),
        after_pi(|s| s[73] = 128),
        after_pi(|s| s[76] = 1),
        two_screens(5, 0, |h, _| h[21] = 0),
    ] {
        let mut stream = Stream::new(42)?;
        assert!(stream.feed(&bytes).is_err());
        assert!(stream.emulator().is_none());
    }
    Ok(())
}
