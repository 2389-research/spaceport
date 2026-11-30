//! The editing model the app's text fields share: grapheme-aware caret and
//! selection, UTF-16 mapping for the platform's input APIs, and replacing
//! text with or without newlines. Single-line fields drop line breaks; the
//! multi-line composer keeps them.

use std::ops::Range;
use unicode_segmentation::UnicodeSegmentation;

pub mod keys;

pub use keys::{EditCommand, KeyTable, Keys, Platform, edit_command};

#[cfg(any(test, feature = "test-support"))]
pub mod key_matrix;

/// Whether replaced text keeps its newlines.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Newlines {
    /// Every line break and carriage return is dropped.
    Strip,
    /// Line endings are normalized to `\n`.
    Keep,
}

/// What replaced text becomes for `newlines`.
pub fn normalize(text: &str, newlines: Newlines) -> String {
    match newlines {
        Newlines::Strip => text
            .chars()
            .filter(|ch| !matches!(ch, '\r' | '\n'))
            .collect(),
        Newlines::Keep => {
            let mut out = String::with_capacity(text.len());
            let mut chars = text.chars().peekable();
            while let Some(ch) = chars.next() {
                match ch {
                    '\r' => {
                        out.push('\n');
                        if chars.peek() == Some(&'\n') {
                            chars.next();
                        }
                    }
                    _ => out.push(ch),
                }
            }
            out
        }
    }
}

// Internal offsets are UTF-8 boundaries; only the platform input API uses UTF-16.
#[derive(Default)]
pub struct Editing {
    pub text: String,
    pub anchor: usize,
    pub cursor: usize,
    pub marked: Option<Range<usize>>,
}

pub fn from_utf16(text: &str, offset: usize) -> usize {
    let mut units = 0;
    for (byte, ch) in text.char_indices() {
        if units >= offset {
            return byte;
        }
        units += ch.len_utf16();
    }
    text.len()
}

pub fn to_utf16(text: &str, offset: usize) -> usize {
    text[..offset].encode_utf16().count()
}

pub fn byte_range(text: &str, range: Range<usize>) -> Range<usize> {
    // Clamp out-of-bounds requests and round split surrogate pairs forward.
    from_utf16(text, range.start.min(range.end))..from_utf16(text, range.start.max(range.end))
}

impl Editing {
    pub fn selection(&self) -> Range<usize> {
        self.anchor.min(self.cursor)..self.anchor.max(self.cursor)
    }

    /// Selects `range`, the caret at its end.
    pub fn select(&mut self, range: Range<usize>) {
        self.anchor = range.start;
        self.cursor = range.end;
    }

    /// Whether the caret is at the selection's start rather than its end.
    pub fn reversed(&self) -> bool {
        self.cursor < self.anchor
    }

    pub fn select_to(&mut self, offset: usize, extend: bool) {
        self.cursor = offset;
        if !extend {
            self.anchor = offset;
        }
    }

    /// A press at `offset`: a single click places the caret there, extending
    /// the selection when shift is held, and a double or later click selects
    /// the whole text so one keystroke replaces what the field holds.
    /// Single-line fields; the multi-line composer keeps its own word and
    /// line clicks.
    pub fn click(&mut self, offset: usize, click_count: usize, extend: bool) {
        if click_count >= 2 {
            self.select(0..self.text.len());
        } else {
            self.select_to(offset, extend);
        }
    }

    // Grapheme boundaries of the whole text, so arrows and deletion never
    // split what reads as one character: an accented letter, an emoji
    // sequence, a Hangul syllable. A slice would start a cluster of its own
    // at the cursor, splitting a letter from the accent typed before it.
    pub fn boundaries(&self) -> impl DoubleEndedIterator<Item = usize> + '_ {
        self.text
            .grapheme_indices(true)
            .map(|(i, _)| i)
            .chain([self.text.len()])
    }

    pub fn previous(&self) -> usize {
        self.boundaries().rfind(|i| *i < self.cursor).unwrap_or(0)
    }

    pub fn next(&self) -> usize {
        self.boundaries()
            .find(|i| *i > self.cursor)
            .unwrap_or(self.cursor)
    }

    /// The first boundary at or after `offset`, where an edit leaves the
    /// caret when what it inserted joins the cluster after it.
    fn boundary_from(&self, offset: usize) -> usize {
        self.boundaries()
            .find(|i| *i >= offset)
            .unwrap_or(self.text.len())
    }

    /// The bytes a replacement of UTF-16 `range` covers: that range, else
    /// the text being composed, else the selection.
    pub fn replaced(&self, range: Option<Range<usize>>) -> Range<usize> {
        range
            .map(|r| byte_range(&self.text, r))
            .or_else(|| self.marked.clone())
            .unwrap_or_else(|| self.selection())
    }

    pub fn replace(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        composing: bool,
        selection: Option<Range<usize>>,
        newlines: Newlines,
    ) -> bool {
        let range = self.replaced(range);
        self.replace_bytes(range, text, composing, selection, newlines)
    }

    /// Replaces the bytes of `range` with `text`. `selection` is the input
    /// method's, in UTF-16 units of `text`.
    pub fn replace_bytes(
        &mut self,
        range: Range<usize>,
        text: &str,
        composing: bool,
        selection: Option<Range<usize>>,
        newlines: Newlines,
    ) -> bool {
        let inserted = normalize(text, newlines);
        let changed = self.text[range.clone()] != inserted;
        self.text.replace_range(range.clone(), &inserted);
        self.marked = (composing && !inserted.is_empty())
            .then_some(range.start..range.start + inserted.len());
        self.cursor = range.start + inserted.len();
        if !composing {
            self.cursor = self.boundary_from(self.cursor);
        }
        self.anchor = self.cursor;
        if composing && let Some(selection) = selection {
            // IME selection is relative to the supplied text, not the whole buffer.
            // Map through newline handling as well as UTF-16 conversion.
            let upto = |end: usize| normalize(&text[..from_utf16(text, end)], newlines).len();
            self.anchor = range.start + upto(selection.start);
            self.cursor = range.start + upto(selection.end);
        }
        changed
    }
}

#[cfg(test)]
mod tests;
