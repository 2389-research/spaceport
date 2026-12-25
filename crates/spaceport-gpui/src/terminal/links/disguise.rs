// ABOUTME: Finds explicit links whose visible text names a different site than they open.
// ABOUTME: Text that does not read as an address, such as a label, never counts.
use super::{
    super::selection::{continuations, shown},
    RowTarget, frame_link,
    wrap::MAX_WRAPPED_ROWS,
};
use crate::browser::WebUrl;
use spaceport_client::{protocol::FrameData, text::safe_text};
use std::ops::Range;

/// The most characters of a link's text the question shows.
pub(super) const MAX_SHOWN_TEXT: usize = 200;

/// Endings that make a name without a scheme read as a site. Endings that
/// files and version numbers share, such as `md`, `rs` and `app`, are left
/// out: `README.md` is a label, and a missed site only opens as it always has.
const SITE_ENDINGS: [&str; 30] = [
    "ai", "au", "biz", "br", "ca", "ch", "cloud", "cn", "co", "com", "de", "dev", "edu", "eu",
    "fr", "gov", "info", "int", "io", "it", "jp", "mil", "net", "nl", "org", "page", "ru", "tv",
    "uk", "us",
];

/// A web link whose text promises something its address does not keep.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct DisguisedLink {
    pub(crate) url: WebUrl,
    /// The text on screen, safe to show and bounded.
    pub(crate) text: String,
    pub(crate) broken: Promise,
}

/// What the text of a link promises.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Promise {
    /// An `https` address, where the link opens the same site over `http`.
    Secure,
    /// A site, where the link opens another one.
    Site,
}

/// What the text of a link says about where it goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Reading {
    Agrees,
    Breaks(Promise),
    /// The text names no address.
    Label,
}

/// The promise the text of a link to `url` breaks, if any.
#[cfg(test)]
pub(super) fn broken_promise(text: &str, url: &WebUrl) -> Option<Promise> {
    match read(text, url) {
        Reading::Breaks(promise) => Some(promise),
        Reading::Agrees | Reading::Label => None,
    }
}

fn read(text: &str, url: &WebUrl) -> Reading {
    // Overridden text paints in another order than it is read here.
    if text.contains(['\u{202d}', '\u{202e}']) {
        return Reading::Breaks(Promise::Site);
    }
    let text = text.replace(unseen, "");
    // A sentence may mention a site in passing; an address with a scheme, or
    // a site standing alone, is what the link says it opens.
    let mut words = text
        .split_whitespace()
        .filter(|word| word.contains(char::is_alphanumeric));
    let alone = words.next().filter(|_| words.next().is_none());
    // Every address counts, so one that agrees cannot vouch for another.
    let mut reading = Reading::Label;
    for word in text.split_whitespace() {
        match read_word(word, alone == Some(word), url) {
            Reading::Label => {}
            Reading::Agrees => reading = Reading::Agrees,
            broken => return broken,
        }
    }
    reading
}

fn read_word(word: &str, alone: bool, url: &WebUrl) -> Reading {
    let mut reading = Reading::Label;
    // Punctuation or a label may touch an address, so it starts anywhere.
    for (index, (scheme, rest)) in schemes(word).enumerate() {
        match read_address(scheme, rest, url) {
            Reading::Label => {}
            Reading::Agrees => reading = Reading::Agrees,
            // An address may carry another one in its path or query.
            _ if index > 0 && carries(url, &format!("{scheme}{}", authority(rest))) => {}
            broken => return broken,
        }
    }
    let bare = word.trim_start_matches(|c: char| !c.is_alphanumeric());
    if alone && schemes(word).next().is_none() && names_site(authority(bare)) {
        return read_address("", bare, url);
    }
    reading
}

/// Every address in `word` that has a scheme, as the scheme and what follows.
fn schemes(word: &str) -> impl Iterator<Item = (&'static str, &str)> {
    word.char_indices().filter_map(|(start, _)| {
        let word = &word[start..];
        ["https://", "http://"].into_iter().find_map(|scheme| {
            word.get(..scheme.len())
                .filter(|start| start.eq_ignore_ascii_case(scheme))
                .map(|_| (scheme, &word[scheme.len()..]))
        })
    })
}

/// Compares the site that `rest` starts with, after `scheme`, to the link's.
fn read_address(scheme: &str, rest: &str, url: &WebUrl) -> Reading {
    let name = authority(rest);
    if name.is_empty() {
        return Reading::Label;
    }
    let assumed = if scheme.is_empty() {
        "https://"
    } else {
        scheme
    };
    let Ok(said) = WebUrl::try_from(format!("{assumed}{name}")) else {
        return Reading::Breaks(Promise::Site);
    };
    if site(said.host()) != site(url.host()) {
        return match cut_inside_host(said.host(), &rest[name.len()..], url.host()) {
            true => Reading::Label,
            false => Reading::Breaks(Promise::Site),
        };
    }
    if scheme == "https://" && url.as_str().starts_with("http://") && !loopback(url.host()) {
        return Reading::Breaks(Promise::Secure);
    }
    Reading::Agrees
}

/// Whether the text stops partway through `host`, and so promises nothing yet.
/// `said` with a path after it is whole, and so is one that reads as a site:
/// `bank.es` is not a short `bank.es.example.net`.
fn cut_inside_host(said: &str, after: &str, host: &str) -> bool {
    let Some(missing) = host.strip_prefix(said) else {
        return false;
    };
    let marked = after.starts_with('…') || after.starts_with("...");
    if !said.contains('.') {
        return after.is_empty() || marked;
    }
    marked && !missing.starts_with('.') && !names_site(said)
}

/// The host at the start of an address, with any name and port, and without
/// the punctuation around the address or the mark of shortened text.
fn authority(rest: &str) -> &str {
    let end = rest.find(['/', '?', '#', '\\', '…']).unwrap_or(rest.len());
    let end = rest.find("...").map_or(end, |cut| cut.min(end));
    let name = &rest[..end];
    // A user name may hold punctuation, and the host comes after it.
    let name = if name.contains('@') {
        name
    } else {
        name.split(CLOSING).next().unwrap_or(name)
    };
    let name = match name.starts_with('[') {
        true => name,
        false => name.split(']').next().unwrap_or(name),
    };
    name.trim_end_matches(['.', ':'])
}

/// Punctuation that ends an address and is never part of a host.
const CLOSING: [char; 30] = [
    '`', '|', '"', '\'', '“', '”', '‘', '’', '«', '»', '<', '>', '(', ')', '{', '}', '*', ',', ';',
    '!', '（', '）', '，', '；', '：', '！', '」', '』', '】', '│',
];

/// Whether a reader cannot see that `c` is there.
fn unseen(c: char) -> bool {
    matches!(
        c,
        '\u{ad}'
            | '\u{61c}'
            | '\u{180e}'
            | '\u{200b}'..='\u{200f}'
            | '\u{202a}'..='\u{202c}'
            | '\u{2060}'..='\u{2069}'
            | '\u{feff}'
    )
}

/// Whether `url` itself holds `text`.
fn carries(url: &WebUrl, text: &str) -> bool {
    let text = text.replace(unseen, "").to_lowercase();
    let text = text.trim_matches(|c: char| c.is_whitespace() || c == '…' || CLOSING.contains(&c));
    url.as_str().to_lowercase().contains(text)
}

/// Reads the rows of a link both as one wrapped text and each on its own:
/// neighbouring rows may be one address, or a label beside another link.
fn read_rows(rows: &[String], url: &WebUrl) -> Reading {
    let whole = read(&rows.concat(), url);
    let each: Vec<_> = rows.iter().map(|row| read(row, url)).collect();
    // The rest of a wrapped address may look like a site of its own.
    let broken = rows.iter().zip(&each).find_map(|(row, reading)| {
        let wrapped = whole == Reading::Agrees && carries(url, row);
        (matches!(reading, Reading::Breaks(_)) && !wrapped).then_some(*reading)
    });
    if let Some(broken) = broken {
        return broken;
    }
    // A label above an address garbles it when they are joined. The address
    // still says where it goes, unless the row below could extend its host.
    let clear = each.iter().enumerate().any(|(index, reading)| {
        let below = rows.get(index + 1).zip(each.get(index + 1));
        *reading == Reading::Agrees
            && below.is_none_or(|(row, reading)| {
                *reading == Reading::Agrees || !row.contains(['.', '@'])
            })
    });
    match whole {
        Reading::Breaks(_) if clear => Reading::Label,
        whole => whole,
    }
}

/// The rows as the question shows them: a wrapped address joined, and a label
/// apart from the address below it.
fn shown_rows(rows: &[String], url: &WebUrl) -> String {
    let mut text = String::new();
    for (index, row) in rows.iter().enumerate() {
        let above = index.checked_sub(1).and_then(|above| rows.get(above));
        let apart = above.is_some_and(|above| {
            schemes(row).next().is_some()
                || (read(above, url) == Reading::Label && read(row, url) != Reading::Label)
        });
        if apart {
            text.push(' ');
        }
        text.push_str(row);
    }
    text
}

/// Whether text without a scheme starts with a site's name.
fn names_site(text: &str) -> bool {
    let name = text.split(['/', '?', '#']).next().unwrap_or(text);
    // A name and a host is a mail address.
    if name.contains('@') {
        return false;
    }
    let host = name.split(':').next().unwrap_or(name).to_lowercase();
    host.starts_with("www.")
        || host
            .rsplit_once('.')
            .is_some_and(|(name, ending)| !name.is_empty() && SITE_ENDINGS.contains(&ending))
}

/// The host, without the parts that do not make it another site.
fn site(host: &str) -> &str {
    let host = host.strip_suffix('.').unwrap_or(host);
    host.strip_prefix("www.").unwrap_or(host)
}

fn loopback(host: &str) -> bool {
    host == "localhost" || host == "[::1]" || host.starts_with("127.")
}

/// The explicit link at cell (`column`, `row`) of the pane or popup that
/// covers `columns` and `rows`, when its text breaks a promise.
pub(super) fn disguise_in(
    frame: &FrameData,
    column: u16,
    row: u16,
    columns: Range<u16>,
    rows: Range<u16>,
) -> Option<DisguisedLink> {
    let link = frame_link(frame, column, row, columns.clone(), rows.clone())?;
    let RowTarget::Web(url) = link.target else {
        return None;
    };
    let url = WebUrl::try_from(url).ok()?;
    let area = LinkArea::new(frame, column, row, columns, rows)?;
    let start = usize::from(link.columns.start - area.columns.start);
    let piece = area.piece(row, start)?;
    let text = area.text(row, &piece);
    let Reading::Breaks(broken) = read_rows(&text, &url) else {
        return None;
    };
    let shown = shown_rows(&text, &url);
    Some(DisguisedLink {
        url,
        text: safe_text(&shown, MAX_SHOWN_TEXT).trim().to_owned(),
        broken,
    })
}

/// The part of a link on one row.
struct Piece {
    text: String,
    /// Whether nothing but blanks comes before it, and after it.
    first: bool,
    last: bool,
}

/// The rows a link to `destination` may span.
struct LinkArea<'a> {
    frame: &'a FrameData,
    columns: Range<u16>,
    rows: Range<u16>,
    destination: &'a str,
}

impl<'a> LinkArea<'a> {
    fn new(
        frame: &'a FrameData,
        column: u16,
        row: u16,
        columns: Range<u16>,
        rows: Range<u16>,
    ) -> Option<Self> {
        let offset = usize::from(row) * usize::from(frame.width);
        let line = frame
            .cells
            .get(offset + usize::from(columns.start)..=offset + usize::from(column))?;
        // A wide glyph's continuation may leave the link to the glyph.
        let index = line.iter().rev().take(2).find_map(|cell| cell.hyperlink)?;
        Some(Self {
            destination: frame.hyperlinks.get(index as usize)?,
            frame,
            columns,
            rows,
        })
    }

    /// The part of the link around cell `at` of `row`.
    fn piece(&self, row: u16, at: usize) -> Option<Piece> {
        let offset = usize::from(row) * usize::from(self.frame.width);
        let cells = self.frame.cells.get(
            offset + usize::from(self.columns.start)..offset + usize::from(self.columns.end),
        )?;
        let continuing = continuations(cells);
        let linked = |i: &usize| {
            continuing[*i]
                || cells[*i]
                    .hyperlink
                    .and_then(|index| self.frame.hyperlinks.get(index as usize))
                    .is_some_and(|target| target == self.destination)
        };
        if at >= cells.len() || !linked(&at) {
            return None;
        }
        let start = (0..=at).rev().take_while(linked).last()?;
        let end = (at..cells.len()).take_while(linked).last()? + 1;
        let blank = |range: Range<usize>| {
            range
                .filter(|&i| !continuing[i])
                .all(|i| shown(&cells[i]).trim().is_empty())
        };
        Some(Piece {
            text: (start..end)
                .filter(|&i| !continuing[i])
                .map(|i| shown(&cells[i]))
                .collect(),
            first: blank(0..start),
            last: blank(end..cells.len()),
        })
    }

    /// The piece that ends `row`, or starts it, when the link goes on there.
    fn edge(&self, row: u16, end: bool) -> Option<Piece> {
        if !self.rows.contains(&row) {
            return None;
        }
        let width = usize::from(self.columns.end - self.columns.start);
        let offset =
            usize::from(row) * usize::from(self.frame.width) + usize::from(self.columns.start);
        let cells = self.frame.cells.get(offset..offset + width)?;
        let text = |cell: &_| !shown(cell).trim().is_empty();
        let at = if end {
            cells.iter().rposition(text)
        } else {
            cells.iter().position(text)
        };
        self.piece(row, at?)
    }

    /// The rows of text of the link `piece` of `row` belongs to. A terminal
    /// wraps at the edge and a program may indent what follows, so a link goes
    /// on where one row's last text and the next row's first are both its own.
    fn text(&self, row: u16, piece: &Piece) -> Vec<String> {
        let mut text = vec![piece.text.trim().to_owned()];
        let (mut above, mut first) = (row, piece.first);
        while first && row - above < MAX_WRAPPED_ROWS {
            let Some(next) = above.checked_sub(1).and_then(|row| self.edge(row, true)) else {
                break;
            };
            text.insert(0, next.text.trim().to_owned());
            above -= 1;
            first = next.first;
        }
        let (mut below, mut last) = (row, piece.last);
        while last && below - row < MAX_WRAPPED_ROWS {
            let Some(next) = below.checked_add(1).and_then(|row| self.edge(row, false)) else {
                break;
            };
            text.push(next.text.trim().to_owned());
            below += 1;
            last = next.last;
        }
        text
    }
}
