// ABOUTME: Check Ghostty v1 framing and restore a bounded primary screen and history.
// ABOUTME: Require complete records through FINISH before handing off any live bytes.
use super::{Emulator, Error, Result, Size, grid};
use std::ops::Range;
mod graphics;
pub(super) use graphics::Canvas;
pub(super) const PIXELS: usize = 32 * 1024 * 1024;

const MAX_BYTES: usize = 4 * 1024 * 1024;
const MAX_RECORDS: usize = 4096;
pub(super) const MAX_HISTORY: usize = 10_000;
const MAGIC: &[u8; 10] = b"GHOSTSNP\x01\x00";

/// A test-only brake on the snapshot decoder: every record it reads pays this
/// many extra passes over a value nothing reads back. Zero in every real run,
/// so no decode pays more than one relaxed load; the seeded-slowdown proof
/// raises it so a budget cell crosses the number it was given.
#[cfg(test)]
pub(super) static BRAKE: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// What one record pays to the brake, or nothing in a real build.
#[cfg(test)]
fn braked() {
    let passes = BRAKE.load(std::sync::atomic::Ordering::Relaxed);
    let mut value = 1_u64;
    for _ in 0..passes {
        value = std::hint::black_box(
            value
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1),
        );
    }
    std::hint::black_box(value);
}

#[cfg(not(test))]
fn braked() {}

type Snapshot<'a> = (Emulator, Option<Canvas>, &'a [u8]);

#[derive(Default)]
pub(super) struct Decoder {
    bytes: Vec<u8>,
    graphics: usize,
    offset: usize,
    records: Vec<(u16, Range<usize>)>,
}

impl Decoder {
    pub(super) fn push<'a>(&mut self, chunk: &'a [u8]) -> Result<Option<Snapshot<'a>>> {
        let previous = self.bytes.len();
        self.bytes
            .extend_from_slice(&chunk[..chunk.len().min(MAX_BYTES + PIXELS - previous)]);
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
            braked();
            let head = &self.bytes[self.offset..][..10];
            let tag = word(head, 0)?;
            let length = number(head, 2)? as usize;
            let start = self.offset + 10;
            let graphics = self.graphics
                + if matches!(tag, 8..=10) {
                    10 + length
                } else {
                    0
                };
            if graphics > PIXELS
                || start + length - graphics > MAX_BYTES
                || self.records.len() >= MAX_RECORDS
            {
                return Err(Error::Limit);
            }
            let end = start + length;
            let Some(body) = self.bytes.get(start..end) else {
                return Ok(None);
            };
            if crc32c::crc32c_append(crc32c::crc32c(&head[..6]), body) != number(head, 6)? {
                return Err(Error::Checksum);
            }
            self.graphics = graphics;
            self.offset = end;
            self.records.push((tag, start..end));
            if tag == 6 {
                let mut records = self
                    .records
                    .iter()
                    .filter(|(tag, _)| (1..=10).contains(tag))
                    .map(|(tag, range)| (*tag, &self.bytes[range.clone()]));
                let header = expect_tag(&mut records, 1)?;
                let size = terminal(header)?;
                let (term, canvas) = match (word(header, 21)?, word(header, 23)?, self.graphics > 0)
                {
                    (0, 1 | 2, false) => (restore(header, size, &mut records)?, None),
                    (1, 2, graphics) => alternate(header, size, &mut records, graphics)?,
                    _ => return Err(Error::Unsupported),
                };
                return Ok(Some((term, canvas, &chunk[end - previous..])));
            }
        }
        if self.bytes.len() == MAX_BYTES + PIXELS
            || self.bytes.len() - self.graphics > MAX_BYTES && self.bytes.len() - self.offset < 10
        {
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
    if word(header, 12)? != 0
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
fn restore(header: &[u8], size: Size, records: Records<'_, '_>) -> Result<Emulator> {
    let modes = u64::from_le_bytes(field(header, 39)?);
    let screen = expect_tag(records, 2)?;
    if !matches!(screen.len(), 54 | 77) || word(screen, 0)? != 0 || screen[17] & 2 != 0 {
        return Err(Error::Unsupported);
    }
    let x = word(screen, 12)?;
    let y = word(screen, 14)?;
    if x >= size.cols() || y >= size.rows() {
        return Err(Error::Invalid);
    }
    let count = usize::from(word(screen, 2)?);
    let history_len = u64::from_le_bytes(field(screen, 4)?);
    if count > MAX_RECORDS {
        return Err(Error::Limit);
    }
    let mut pages = Vec::new();
    for _ in 0..count {
        pages.push(expect_tag(records, 3)?)
    }
    let retained_alternate = word(header, 23)? == 2;
    if retained_alternate {
        // Rex can retain the inactive grid after a TUI exits. Only paint the shell.
        alternate_page(size, records)?;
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
        let height = word(page, 2)?;
        if height == 0 || word(page, 0)? != size.cols() {
            return Err(Error::Invalid);
        }
        older_rows += u64::from(height);
        if older_rows > history_len {
            return Err(Error::Invalid);
        }
        older.push(page)
    }
    if retained_alternate && expect_tag(records, 4)? != [1, 0, 0, 0, 0, 0] {
        return Err(Error::Unsupported);
    }
    if !expect_tag(records, 6)?.is_empty() {
        return Err(Error::Invalid);
    }
    let mut rows = 0;
    let mut total = usize::try_from(history_len)
        .ok()
        .and_then(|n| n.checked_add(usize::from(size.rows())))
        .ok_or(Error::Limit)?;
    // Rex sends history newest first. Keep only complete pages within both
    // budgets. The active pages must always fit and include the visible grid.
    let limit = (MAX_HISTORY + usize::from(size.rows()))
        .min(spaceport_terminal::MAX_SCROLLBACK_CELLS / usize::from(size.cols()));
    let mut dropped = 0;
    while total > limit {
        let page = older.pop().ok_or(Error::Limit)?;
        let height = usize::from(word(page, 2)?);
        total -= height;
        dropped += height;
    }
    // One line past the history budget, so the gap row never pushes out a line
    // that survived the trim above.
    let mut term = Emulator::new(size, MAX_HISTORY + 1);
    if dropped > 0 {
        gap_row(&mut term, dropped);
    }
    let mut wrapped = None;
    for page in older.into_iter().rev().chain(pages) {
        let height = usize::from(word(page, 2)?);
        if height == 0 || height > total - rows {
            return Err(Error::Invalid);
        }
        wrapped = Some(grid::paint(page, &mut term, wrapped)?);
        rows += height;
    }
    if rows != total || wrapped == Some(true) {
        return Err(Error::Invalid);
    }
    restore_saved_cursor(&mut term, size, &screen[52..])?;
    restore_cursor(&mut term, screen, x, y, modes)?;
    Ok(term)
}

/// Name the history the budget above dropped, as the oldest history row.
/// Without it a scrolled-up view would continue from older text and read the
/// gap as real output. The row is emulator content like any shell output, so it
/// is not a translated app message, and it is cut to the grid's width so a
/// narrow terminal never wraps it into a second row.
pub(super) fn gap_row(term: &mut Emulator, dropped: usize) {
    let text = format!("--- {dropped} earlier lines dropped ---");
    let end = text
        .char_indices()
        .nth(usize::from(term.size().cols()))
        .map_or(text.len(), |(index, _)| index);
    term.feed(&text.as_bytes()[..end]);
    term.feed(b"\r\n");
}

// Ghostty v1 puts the optional 23-byte saved cursor before the hyperlink tag.
// Restore only the plain charset without protection, pending wrap or origin mode.
fn restore_saved_cursor(term: &mut Emulator, size: Size, tail: &[u8]) -> Result<()> {
    if tail == [0, 0] {
        return Ok(());
    }
    // The default charset selects G0 on the left and G2 on the right.
    if tail.len() != 25
        || tail[0] != 1
        || tail[21] != 0
        || word(tail, 22)? != 2 << 10
        || tail[24] != 0
    {
        return Err(Error::Unsupported);
    }
    let x = word(tail, 1)?;
    let y = word(tail, 3)?;
    if x >= size.cols() || y >= size.rows() {
        return Err(Error::Invalid);
    }
    term.feed(format!("\x1b[{};{}H", y + 1, x + 1).as_bytes());
    term.feed(grid::style(&tail[5..21])?.as_bytes());
    term.feed(b"\x1b7");
    Ok(())
}

fn restore_cursor(term: &mut Emulator, screen: &[u8], x: u16, y: u16, modes: u64) -> Result<()> {
    term.feed(format!("\x1b[{};{}H", y + 1, x + 1).as_bytes());
    term.feed(grid::style(&screen[18..34])?.as_bytes());
    restore_modes(term, modes);
    if screen[17] & 1 != 0 && !term.restore_pending_wrap() {
        return Err(Error::Unsupported);
    }
    Ok(())
}

fn restore_modes(term: &mut Emulator, modes: u64) {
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
        (28, 1016),
        (36, 2004),
    ] {
        let op = if modes & (1u64 << bit) != 0 { 'h' } else { 'l' };
        term.feed(format!("\x1b[?{mode}{op}").as_bytes());
    }
}

// Restore only the visible alternate grid. Never substitute primary history for a TUI.
fn alternate(
    header: &[u8],
    size: Size,
    records: Records<'_, '_>,
    graphics: bool,
) -> Result<(Emulator, Option<Canvas>)> {
    let primary = expect_tag(records, 2)?;
    if primary.len() < 54 || word(primary, 0)? != 0 || word(primary, 2)? == 0 {
        return Err(Error::Invalid);
    }
    for _ in 0..word(primary, 2)? {
        expect_tag(records, 3)?;
    }
    let (screen, page) = alternate_page(size, records)?;
    let x = word(screen, 12)?;
    let y = word(screen, 14)?;
    let storage = if graphics {
        Some(expect_tag(records, 8)?)
    } else {
        None
    };
    if !expect_tag(records, 7)?.is_empty() || !expect_tag(records, 5)?.is_empty() {
        return Err(Error::Unsupported);
    }
    let canvas = storage
        .map(|s| graphics::restore(header, size, s, records))
        .transpose()?;
    for index in 0..2 {
        let history = expect_tag(records, 4)?;
        if history.len() != 6 || word(history, 0)? != index {
            return Err(Error::Invalid);
        }
        for _ in 0..number(history, 2)? {
            expect_tag(records, 3)?;
        }
    }
    if !expect_tag(records, 6)?.is_empty() {
        return Err(Error::Invalid);
    }
    let mut term = Emulator::new(size, 0);
    term.feed(b"\x1b[?1049h");
    if canvas.is_none() && grid::paint(page, &mut term, None)? {
        return Err(Error::Invalid);
    }
    restore_cursor(
        &mut term,
        screen,
        x,
        y,
        u64::from_le_bytes(field(header, 39)?),
    )?;
    Ok((term, canvas))
}

fn alternate_page<'a>(size: Size, records: Records<'a, '_>) -> Result<(&'a [u8], &'a [u8])> {
    let screen = expect_tag(records, 2)?;
    if screen.len() != 54
        || word(screen, 0)? != 1
        || word(screen, 2)? != 1
        || screen[17] & 2 != 0
        || screen[52..] != [0, 0]
    {
        return Err(Error::Unsupported);
    }
    let x = word(screen, 12)?;
    let y = word(screen, 14)?;
    let page = expect_tag(records, 3)?;
    if x >= size.cols()
        || y >= size.rows()
        || word(page, 0)? != size.cols()
        || word(page, 2)? != size.rows()
    {
        return Err(Error::Invalid);
    }
    Ok((screen, page))
}
