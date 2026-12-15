//! How a search compares a term with a conversation's wording, and picks the
//! one stretch of a line a hit shows.

/// The most characters one hit's excerpt holds.
pub(super) const MAX_EXCERPT_CHARS: usize = 200;

/// The most characters one excerpt begins before the match it shows, so a
/// person sees the wording the match sat in.
pub(super) const EXCERPT_LEAD_CHARS: usize = 40;

/// `text` with every character replaced by the lower-case form Unicode gives
/// that character on its own: the shape both sides of a match are compared in.
///
/// Each character is lowered by itself, so no locale decides a match and the
/// ordinary case differences never hide one. This is per-character lowercasing,
/// not full case folding: a character Unicode gives no lower-case form of its
/// own keeps the form it has, so `ß` stays `ß` against a term written `ss`, and
/// a final sigma stays `ς` where `Σ` lowers to `σ`, which leaves `ΟΔΟΣ` and a
/// term written `οδος` different wording.
pub(super) fn lower(text: &str) -> String {
    let mut lowered = String::with_capacity(text.len());
    for character in text.chars() {
        lowered.extend(character.to_lowercase());
    }
    lowered
}

/// Where `needle`, already lowered, matches `text`, as the bytes of `text` the
/// match covers.
///
/// The match names whole characters. One character may lower to several and
/// none lowers to nothing, so a lowered match can begin or end inside one
/// character's own lowered form; a match that does widens to that whole
/// character. Nothing is rewritten, and both ends always fall on character
/// boundaries of `text`.
pub(super) fn find(text: &str, needle: &str) -> Option<(usize, usize)> {
    if needle.is_empty() {
        // A term with no lowered bytes names no wording; it matches no place
        // rather than every place.
        return None;
    }
    let lowered = lower(text);
    let at = lowered.find(needle)?;
    // The match holds at least one lowered byte, so its last byte names the
    // character it was lowered from.
    let start = character_at(text, at).map_or(text.len(), |(start, _)| start);
    let end = character_at(text, at + needle.len() - 1).map_or(text.len(), |(_, end)| end);
    Some((start, end))
}

/// The character of `text` whose lowered form holds the lowered byte `at`, as
/// its first and one-past-last byte in `text`, or `None` past the lowered text.
fn character_at(text: &str, at: usize) -> Option<(usize, usize)> {
    let mut lowered = 0;
    for (index, character) in text.char_indices() {
        let end = lowered + character.to_lowercase().map(char::len_utf8).sum::<usize>();
        if at < end {
            return Some((index, index + character.len_utf8()));
        }
        lowered = end;
    }
    None
}

/// The line of `text` that the match starting at `start` sits on, cut to at most
/// [`MAX_EXCERPT_CHARS`] characters and beginning at most
/// [`EXCERPT_LEAD_CHARS`] before the match.
///
/// The excerpt is the wording as written: nothing is added to say it was cut,
/// because that wording belongs to the view that draws it.
pub(super) fn excerpt(text: &str, start: usize) -> String {
    let line_start = text
        .get(..start)
        .and_then(|before| before.rfind('\n'))
        .map_or(0, |at| at + 1);
    let line_end = text
        .get(start..)
        .and_then(|from| from.find('\n'))
        .map_or(text.len(), |at| start + at);
    let Some(line) = text.get(line_start..line_end) else {
        return String::new();
    };
    let lead = text
        .get(line_start..start)
        .map_or(0, |before| before.chars().count());
    let skip = lead.saturating_sub(EXCERPT_LEAD_CHARS);
    line.chars().skip(skip).take(MAX_EXCERPT_CHARS).collect()
}
