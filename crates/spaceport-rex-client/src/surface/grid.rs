// ABOUTME: Translate primary screen rows into text and numeric SGR for the existing emulator.
// ABOUTME: Reject control characters and unsupported cell forms before exposing the frame.
use super::{
    Emulator, Error, Result,
    snapshot::{number, word},
};
use std::collections::HashMap;
use unicode_width::UnicodeWidthChar;

fn color(bytes: &[u8], key: u8) -> Result<String> {
    match bytes {
        [0, 0, 0, 0] => Ok(String::new()),
        // Preserve Spaceport's named palette for the two ANSI color banks.
        [1, i, 0, 0] if *i < 8 => Ok(format!(";{}", key - 8 + i)),
        [1, i, 0, 0] if *i < 16 => Ok(format!(";{}", key + 44 + i)),
        [1, i, 0, 0] => Ok(format!(";{key};5;{i}")),
        [2, r, g, b] => Ok(format!(";{key};2;{r};{g};{b}")),
        _ => Err(Error::Unsupported),
    }
}

pub(super) fn style(bytes: &[u8]) -> Result<String> {
    let flags = word(bytes, 12)?;
    if flags & !0x177 != 0 || number(bytes, 8)? != 0 || word(bytes, 14)? != 0 {
        return Err(Error::Unsupported);
    }
    let mut seq = String::from("\x1b[0");
    for (mask, sgr) in [
        (1, ";1"),
        (2, ";3"),
        (4, ";2"),
        (16, ";7"),
        (32, ";8"),
        (64, ";9"),
        (256, ";4"),
    ] {
        if flags & mask != 0 {
            seq.push_str(sgr)
        }
    }
    seq.push_str(&color(&bytes[..4], 38)?);
    seq.push_str(&color(&bytes[4..8], 48)?);
    seq.push('m');
    Ok(seq)
}

// A soft wrap may cross a page boundary. Only the first retained row can
// have a continuation whose preceding row is outside the snapshot.
pub(super) fn paint(page: &[u8], term: &mut Emulator, mut wrapped: Option<bool>) -> Result<bool> {
    let cols = word(page, 0)?;
    let rows = word(page, 2)?;
    if rows == 0 || cols != term.size().cols() || word(page, 6)? != 0 {
        return Err(Error::Unsupported);
    }
    let mut rest = page.get(20..).ok_or(Error::Invalid)?;
    let mut styles = HashMap::from([(0, String::from("\x1b[0m"))]);
    for _ in 0..word(page, 4)? {
        let (entry, tail) = rest.split_at_checked(18).ok_or(Error::Invalid)?;
        if styles
            .insert(word(entry, 0)?, style(&entry[2..])?)
            .is_some()
        {
            return Err(Error::Invalid);
        }
        rest = tail;
    }
    for _ in 0..rows {
        let count = word(rest, 1)?;
        if count > cols {
            return Err(Error::Invalid);
        }
        let flags = rest[0];
        let wraps = flags & 1 != 0;
        let continuation = flags & 2 != 0;
        if flags & 0xc0 != 0
            || (wraps && count != cols)
            || (continuation && count == 0)
            || wrapped.is_some_and(|prior| prior != continuation)
        {
            return Err(Error::Unsupported);
        }
        let width = 1 << ((flags >> 4) & 3);
        let (cells, tail) = rest[3..]
            .split_at_checked(usize::from(count) * width)
            .ok_or(Error::Invalid)?;
        if wrapped == Some(false) {
            term.feed(b"\r\n")
        }
        paint_row(cells, width, &styles, term)?;
        wrapped = Some(wraps);
        rest = tail;
    }
    if number(rest, 0)? != 0 {
        return Err(Error::Unsupported);
    }
    if rest.len() != 4 {
        return Err(Error::Invalid);
    }
    wrapped.ok_or(Error::Invalid)
}

fn paint_row(
    cells: &[u8],
    width: usize,
    styles: &HashMap<u16, String>,
    term: &mut Emulator,
) -> Result<()> {
    let mut active = 0;
    let mut spacer = false;
    let mut line = String::new();
    for bytes in cells.chunks_exact(width) {
        let mut raw = [0; 8];
        raw[..width].copy_from_slice(bytes);
        let bits = u64::from_le_bytes(raw) << if width < 4 { 2 } else { 0 };
        if bits & 3 != 0 || (bits >> 44) & !12 != 0 {
            return Err(Error::Unsupported);
        }
        let id = ((bits >> 26) & 0xffff) as u16;
        let kind = (bits >> 42) & 3;
        let code = ((bits >> 2) & 0xff_ffff) as u32;
        if spacer {
            if kind != 2 || code != 0 || id != active {
                return Err(Error::Invalid);
            }
            spacer = false;
            continue;
        }
        if kind > 1 {
            return Err(Error::Unsupported);
        }
        let ch = if code == 0 {
            ' '
        } else {
            char::from_u32(code).ok_or(Error::Invalid)?
        };
        if ch.is_control() {
            return Err(Error::Invalid);
        }
        spacer = kind == 1;
        if ch.width() != Some(if spacer { 2 } else { 1 }) {
            return Err(Error::Unsupported);
        }
        if id != active {
            line.push_str(styles.get(&id).ok_or(Error::Invalid)?);
            active = id;
        }
        line.push(ch);
    }
    if spacer {
        return Err(Error::Invalid);
    }
    if active != 0 {
        line.push_str("\x1b[0m")
    }
    term.feed(line.as_bytes());
    Ok(())
}
