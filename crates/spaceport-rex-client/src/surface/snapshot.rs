// ABOUTME: Check Ghostty v1 framing and restore a bounded primary screen and history.
// ABOUTME: Require complete records through FINISH before handing off any live bytes.
use super::{Emulator, Error, Result, Size, grid};
use std::ops::Range;

const MAX_BYTES: usize = 4 * 1024 * 1024;
const MAX_RECORDS: usize = 4096;
const MAX_HISTORY: usize = 10_000;
const MAGIC: &[u8; 10] = b"GHOSTSNP\x01\x00";

#[derive(Default)]
pub(super) struct Decoder {
    bytes: Vec<u8>,
    offset: usize,
    records: Vec<(u16, Range<usize>)>,
}

impl Decoder {
    pub(super) fn push<'a>(&mut self, chunk: &'a [u8]) -> Result<Option<(Emulator, &'a [u8])>> {
        let previous = self.bytes.len();
        self.bytes
            .extend_from_slice(&chunk[..chunk.len().min(MAX_BYTES - previous)]);
        if self.offset == 0 {
            if self.bytes.len() < 10 {
                return Ok(None);
            }
            if !self.bytes.starts_with(MAGIC) {
                return Err(Error::Version);
            }
            self.offset = 10;
        }
        while self.bytes.len() - self.offset >= 10 {
            let head = &self.bytes[self.offset..][..10];
            let tag = word(head, 0)?;
            let length = number(head, 2)? as usize;
            let start = self.offset + 10;
            if length > MAX_BYTES - start || self.records.len() >= MAX_RECORDS {
                return Err(Error::Limit);
            }
            let end = start + length;
            let Some(body) = self.bytes.get(start..end) else {
                return Ok(None);
            };
            if crc32c::crc32c_append(crc32c::crc32c(&head[..6]), body) != number(head, 6)? {
                return Err(Error::Checksum);
            }
            self.offset = end;
            self.records.push((tag, start..end));
            if tag == 6 {
                let mut records = self
                    .records
                    .iter()
                    .filter(|(tag, _)| (1..=10).contains(tag))
                    .map(|(tag, range)| (*tag, &self.bytes[range.clone()]));
                return Ok(Some((restore(&mut records)?, &chunk[end - previous..])));
            }
        }
        if self.bytes.len() == MAX_BYTES {
            return Err(Error::Limit);
        }
        Ok(None)
    }
}

pub(super) fn word(bytes: &[u8], offset: usize) -> Result<u16> {
    Ok(u16::from_le_bytes(field(bytes, offset)?))
}

pub(super) fn number(bytes: &[u8], offset: usize) -> Result<u32> {
    Ok(u32::from_le_bytes(field(bytes, offset)?))
}

fn field<const N: usize>(bytes: &[u8], offset: usize) -> Result<[u8; N]> {
    bytes
        .get(offset..offset + N)
        .and_then(|v| v.try_into().ok())
        .ok_or(Error::Invalid)
}

type Records<'a, 'b> = &'b mut dyn Iterator<Item = (u16, &'a [u8])>;

fn expect_tag<'a>(records: Records<'a, '_>, expected: u16) -> Result<&'a [u8]> {
    match records.next() {
        Some((tag, payload)) if tag == expected => Ok(payload),
        Some((8..=10, _)) => Err(Error::Unsupported),
        _ => Err(Error::Invalid),
    }
}

fn terminal(header: &[u8]) -> Result<Size> {
    let size = super::terminal_size(word(header, 0)?, word(header, 2)?)?;
    if word(header, 21)? != 0
        || word(header, 23)? != 1
        || word(header, 12)? != 0
        || word(header, 14)? != size.rows() - 1
        || word(header, 16)? != 0
        || word(header, 18)? != size.cols() - 1
    {
        return Err(Error::Unsupported);
    }
    // Tab stops and the original palette precede the override mask.
    let start = 103 + usize::from(size.cols()).div_ceil(8) + 256 * 3;
    let mask = header.get(start..start + 32).ok_or(Error::Invalid)?;
    if mask.iter().any(|b| *b != 0) {
        return Err(Error::Unsupported);
    }
    let mut rest = &header[start + 32..];
    // Check both variable fields (PWD and title) without retaining their contents.
    for _ in 0..2 {
        let length = number(rest, 0)? as usize;
        rest = rest[4..].get(length..).ok_or(Error::Invalid)?;
    }
    if !rest.is_empty() {
        return Err(Error::Invalid);
    }
    Ok(size)
}

// Offsets follow src/terminal/snapshot/{terminal,screen,history}.zig. Version
// one is not frozen. Restrict this reader to the shapes tested with Rex 1.0.1.
fn restore(records: Records<'_, '_>) -> Result<Emulator> {
    let header = expect_tag(records, 1)?;
    let size = terminal(header)?;
    let modes = u64::from_le_bytes(field(header, 39)?);
    let screen = expect_tag(records, 2)?;
    if screen.len() != 54 || word(screen, 0)? != 0 || screen[17] & 3 != 0 || screen[52..] != [0, 0]
    {
        return Err(Error::Unsupported);
    }
    let x = word(screen, 12)?;
    let y = word(screen, 14)?;
    if x >= size.cols() || y >= size.rows() {
        return Err(Error::Invalid);
    }
    let count = usize::from(word(screen, 2)?);
    let history_len = u64::from_le_bytes(field(screen, 4)?);
    if count > MAX_RECORDS || history_len > MAX_HISTORY as u64 {
        return Err(Error::Limit);
    }
    let mut pages = Vec::new();
    for _ in 0..count {
        pages.push(expect_tag(records, 3)?)
    }
    if !expect_tag(records, 7)?.is_empty() {
        return Err(Error::Unsupported);
    }
    if !expect_tag(records, 5)?.is_empty() {
        return Err(Error::Invalid);
    }
    let history = expect_tag(records, 4)?;
    if history.len() != 6 || word(history, 0)? != 0 {
        return Err(Error::Invalid);
    }
    let mut older = Vec::new();
    let mut older_rows = 0;
    for _ in 0..number(history, 2)? {
        let page = expect_tag(records, 3)?;
        older_rows += u64::from(word(page, 2)?);
        if older_rows > history_len {
            return Err(Error::Invalid);
        }
        older.push(page)
    }
    if !expect_tag(records, 6)?.is_empty() {
        return Err(Error::Invalid);
    }
    let mut rows = 0;
    let total = history_len as usize + usize::from(size.rows());
    if total * usize::from(size.cols()) > spaceport_terminal::MAX_SCROLLBACK_CELLS {
        return Err(Error::Limit);
    }
    let mut term = Emulator::new(size, MAX_HISTORY);
    for page in older.into_iter().rev().chain(pages) {
        let height = usize::from(word(page, 2)?);
        if height == 0 || height > total - rows {
            return Err(Error::Invalid);
        }
        if rows > 0 {
            term.feed(b"\r\n")
        }
        grid::paint(page, &mut term)?;
        rows += height;
    }
    if rows != total {
        return Err(Error::Invalid);
    }
    term.feed(format!("\x1b[{};{}H", y + 1, x + 1).as_bytes());
    term.feed(grid::style(&screen[18..34])?.as_bytes());
    for (bit, mode) in [
        (4, 1),
        (9, 7),
        (13, 25),
        (20, 1000),
        (21, 1002),
        (22, 1003),
        (23, 1004),
        (25, 1006),
        (26, 1007),
        (36, 2004),
    ] {
        let op = if modes & (1u64 << bit) != 0 { 'h' } else { 'l' };
        term.feed(format!("\x1b[?{mode}{op}").as_bytes());
    }
    Ok(term)
}
