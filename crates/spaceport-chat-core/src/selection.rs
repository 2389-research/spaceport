//! Transcript text selection, independent of which virtualized rows are
//! mounted: the caret a pointer press or drag names, the range two carets
//! span, and the text a copy of it takes.
//!
//! The text a selection reads is [`Document`]'s — a cached projection of the
//! prepared bodies, which the window draws its segments from as well, so a
//! copy is the same text that is on screen. Which anchors and ranges the
//! pointer made is the app's to keep: this crate holds the model, the app
//! holds the gesture.

mod document;

pub use document::{Document, Segment};

use document::Order;
use spaceport_chat_protocol::EntryId;
use spaceport_client::text::MAX_COPY_BYTES;
use std::ops::Range;

/// Which of an entry's texts a segment belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Region {
    /// One prepared body part, by index. An entry drawn without prepared
    /// parts, such as a notice or a folded summary, has its text in `Body(0)`.
    Body(usize),
    /// The original record behind a notice, shown when it is expanded.
    Details,
    /// The header above historical Q&A or a tool call.
    Label,
    /// An expanded tool call's output, one block per content item.
    ToolContent,
    /// An expanded tool call's structured input, as the agent sent it.
    ToolInput,
    /// An expanded tool call's locations, one row each.
    ToolLocations,
    /// An expanded tool call's structured output, as the agent sent it.
    ToolOutput,
    /// An expanded tool call's full title, and what else the agent said
    /// about the call.
    ToolTitle,
}

/// Where a segment sits in its region: the block, the row within it, and
/// the table column.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Cell {
    pub block: usize,
    pub row: usize,
    pub column: usize,
}

impl Cell {
    pub fn block(block: usize) -> Self {
        Self {
            block,
            ..Self::default()
        }
    }

    pub fn row(row: usize) -> Self {
        Self {
            row,
            ..Self::default()
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct Position {
    region: Region,
    cell: Cell,
}

/// A text segment in one exact prepared revision and snapshot. Old callbacks
/// cannot start a selection in a replacement session which reused entry ids.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Key {
    entry: EntryId,
    revision: u64,
    epoch: u64,
    position: Position,
}

impl Key {
    pub fn entry(self) -> EntryId {
        self.entry
    }
}

/// One end of a selection: a segment, and a byte offset within its text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Caret {
    pub key: Key,
    pub offset: usize,
}

#[derive(Clone, Debug)]
struct RangeSelection {
    anchor: Caret,
    head: Caret,
    /// Entry order/revisions throughout the selection, not just its endpoints.
    covered: Vec<(EntryId, u64)>,
}

/// A selection's two ends and whether a press is still dragging one of them.
#[derive(Default, Debug)]
pub struct Selection {
    range: Option<RangeSelection>,
    selecting: bool,
}

impl Selection {
    pub fn is_empty(&self) -> bool {
        self.range
            .as_ref()
            .is_none_or(|range| range.anchor == range.head)
    }

    pub fn is_selecting(&self) -> bool {
        self.selecting
    }

    pub fn clear(&mut self) -> bool {
        self.selecting = false;
        self.range.take().is_some()
    }

    pub fn release(&mut self) {
        self.selecting = false;
    }

    /// Returns whether stale selection state was cleared. An append outside
    /// its span leaves a selection intact; replacing any covered entry does not.
    pub fn validate(&mut self, document: &Document) -> bool {
        if self
            .range
            .as_ref()
            .is_some_and(|range| !range.valid(document))
        {
            self.clear()
        } else {
            false
        }
    }

    /// Starts or extends a selection at `caret`: one click places an empty
    /// range, two take the word or atom under it, three its segment's text,
    /// and `extend` moves the head of the range already there.
    pub fn press(
        &mut self,
        document: &Document,
        caret: Caret,
        clicks: usize,
        extend: bool,
    ) -> bool {
        let Some(segment) = document.segment(caret.key) else {
            return false;
        };
        self.validate(document);
        self.selecting = true;
        let atom = segment
            .atomic()
            .iter()
            .find(|range| range.contains(&caret.offset))
            .cloned();
        let caret = Caret {
            offset: segment.caret(caret.offset),
            ..caret
        };
        if extend && let Some(range) = self.range.as_mut() {
            range.head = caret;
            range.remember(document);
            return true;
        }
        let offsets = match clicks {
            0 | 1 => caret.offset..caret.offset,
            2 => atom.unwrap_or_else(|| word_at(segment.text(), caret.offset)),
            _ => 0..segment.text().len(),
        };
        let mut range = RangeSelection {
            anchor: Caret {
                offset: offsets.start,
                ..caret
            },
            head: Caret {
                offset: offsets.end,
                ..caret
            },
            covered: Vec::new(),
        };
        range.remember(document);
        self.range = Some(range);
        true
    }

    /// Moves the range's head to `caret` while a press holds it.
    pub fn drag(&mut self, document: &Document, caret: Caret) -> bool {
        if !self.selecting || self.validate(document) {
            return false;
        }
        let Some(segment) = document.segment(caret.key) else {
            return false;
        };
        let Some(range) = self.range.as_mut() else {
            return false;
        };
        let head = Caret {
            offset: segment.caret(caret.offset),
            ..caret
        };
        if range.head == head {
            return false;
        }
        range.head = head;
        range.remember(document);
        true
    }

    pub fn select_all(&mut self, document: &Document) -> bool {
        let Some((anchor, head)) = document.ends() else {
            return self.clear();
        };
        let mut range = RangeSelection {
            anchor,
            head,
            covered: Vec::new(),
        };
        range.remember(document);
        self.range = Some(range);
        self.selecting = false;
        true
    }

    /// The bytes of `key`'s segment the selection covers, when it covers any.
    pub fn highlight(&self, document: &Document, key: Key) -> Option<Range<usize>> {
        let Ends {
            start,
            end,
            from,
            to,
        } = self.range.as_ref()?.ends(document)?;
        let position = document.order(key)?;
        if position < from || position > to {
            return None;
        }
        let from = if key == start.key { start.offset } else { 0 };
        let to = if key == end.key {
            end.offset
        } else {
            document.segment(key)?.text().len()
        };
        (from < to).then_some(from..to)
    }

    /// Selected visible text, with original tabs in code and TeX for math.
    /// Refuse over-limit copies rather than silently copying a partial range.
    pub fn text(&self, document: &Document) -> Option<String> {
        let range = self.range.as_ref().filter(|range| range.valid(document))?;
        let Ends {
            start,
            end,
            from,
            to,
        } = range.ends(document)?;
        if start == end {
            return None;
        }
        let mut text = String::new();
        let mut first = true;
        for (entry_index, entry) in document
            .entries
            .iter()
            .enumerate()
            .take(to.entry + 1)
            .skip(from.entry)
        {
            for (segment_index, segment) in entry.segments.iter().enumerate() {
                let position = Order {
                    entry: entry_index,
                    segment: segment_index,
                };
                if position < from || position > to {
                    continue;
                }
                let separator = if first {
                    ""
                } else if segment_index == 0 {
                    "\n\n"
                } else {
                    segment.separator
                };
                let offsets = (if position == from { start.offset } else { 0 })
                    ..(if position == to {
                        end.offset
                    } else {
                        segment.text().len()
                    });
                let selected = segment.copy(offsets);
                if text
                    .len()
                    .saturating_add(separator.len())
                    .saturating_add(selected.len())
                    > MAX_COPY_BYTES
                {
                    return None;
                }
                text.push_str(separator);
                text.push_str(selected);
                first = false;
            }
        }
        (!text.is_empty()).then_some(text)
    }
}

/// A selection's ends in reading order, with where each lies in the document.
struct Ends {
    start: Caret,
    end: Caret,
    from: Order,
    to: Order,
}

impl RangeSelection {
    fn ends(&self, document: &Document) -> Option<Ends> {
        let anchor = document.order(self.anchor.key)?;
        let head = document.order(self.head.key)?;
        Some(
            if (anchor, self.anchor.offset) <= (head, self.head.offset) {
                Ends {
                    start: self.anchor,
                    end: self.head,
                    from: anchor,
                    to: head,
                }
            } else {
                Ends {
                    start: self.head,
                    end: self.anchor,
                    from: head,
                    to: anchor,
                }
            },
        )
    }

    /// The entries the selection spans, each with the version it was made
    /// against.
    fn span<'d>(
        &self,
        document: &'d Document,
    ) -> Option<impl Iterator<Item = (EntryId, u64)> + use<'d>> {
        let Ends { from, to, .. } = self.ends(document)?;
        Some(
            document.entries[from.entry..=to.entry]
                .iter()
                .map(|entry| (entry.id, entry.version)),
        )
    }

    fn remember(&mut self, document: &Document) {
        self.covered = self
            .span(document)
            .map(Iterator::collect)
            .unwrap_or_default();
    }

    /// Whether every entry the selection spans is still the version it was
    /// made against.
    fn valid(&self, document: &Document) -> bool {
        self.span(document)
            .is_some_and(|span| span.eq(self.covered.iter().copied()))
    }
}

fn word_at(text: &str, offset: usize) -> Range<usize> {
    let offset = text.floor_char_boundary(offset.min(text.len()));
    let Some(here) = text[offset..].chars().next() else {
        return offset..offset;
    };
    let is_word = |ch: char| ch.is_alphanumeric() || ch == '_';
    if !is_word(here) {
        return offset..offset + here.len_utf8();
    }
    let start = text[..offset]
        .char_indices()
        .rev()
        .take_while(|&(_, ch)| is_word(ch))
        .last()
        .map_or(offset, |(at, _)| at);
    let end = text[offset..]
        .char_indices()
        .find(|&(_, ch)| !is_word(ch))
        .map_or(text.len(), |(at, _)| offset + at);
    start..end
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests;
