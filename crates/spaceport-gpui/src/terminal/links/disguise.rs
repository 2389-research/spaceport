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
#[derive(Debug, PartialEq, Eq)]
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
    let mut words = text.split_whitespace().map(|word| {
        word.trim_start_matches(['<', '(', '[', '"', '\''])
            .trim_end_matches(['>', ')', ']', '"', '\'', ',', ';', ':', '!', '?'])
    });
    // A sentence may mention a site in passing; an address with a scheme, or
    // a site standing alone, is what the link says it opens.
    let alone = text.split_whitespace().nth(1).is_none();
    words
        .find_map(|word| match read_word(word, alone, url) {
            Reading::Label => None,
            reading => Some(reading),
        })
        .unwrap_or(Reading::Label)
}

fn read_word(word: &str, alone: bool, url: &WebUrl) -> Reading {
    let scheme = ["https://", "http://"].into_iter().find(|scheme| {
        word.get(..scheme.len())
            .is_some_and(|start| start.eq_ignore_ascii_case(scheme))
    });
    let rest = &word[scheme.map_or(0, str::len)..];
    // Shortened text still names the site when the cut is after it.
    let rest = rest
        .find(['…'])
        .into_iter()
        .chain(rest.find("..."))
        .min()
        .map_or(rest, |cut| &rest[..cut]);
    if rest.is_empty() || (scheme.is_none() && !(alone && names_site(rest))) {
        return Reading::Label;
    }
    let Ok(said) = WebUrl::try_from(format!("{}{rest}", scheme.unwrap_or("https://"))) else {
        return Reading::Breaks(Promise::Site);
    };
    if site(said.host()) != site(url.host()) {
        // Text cut inside the host promises nothing yet. One that already reads
        // as a whole site does: `github.com` is not `github.com.example.net`.
        if url.host().starts_with(said.host()) && !names_site(said.host()) {
            return Reading::Label;
        }
        return Reading::Breaks(Promise::Site);
    }
    if scheme == Some("https://") && url.as_str().starts_with("http://") && !loopback(url.host()) {
        return Reading::Breaks(Promise::Secure);
    }
    Reading::Agrees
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
    let Reading::Breaks(broken) = read(&text, &url) else {
        return None;
    };
    // Links to one place on neighbouring rows read as one text, though each
    // of them says where it goes.
    if read(&piece.text, &url) == Reading::Agrees {
        return None;
    }
    Some(DisguisedLink {
        url,
        text: safe_text(&text, MAX_SHOWN_TEXT).trim().to_owned(),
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

    /// The whole text of the link `piece` of `row` belongs to. A terminal
    /// wraps at the edge and a program may indent what follows, so a link goes
    /// on where one row's last text and the next row's first are both its own.
    fn text(&self, row: u16, piece: &Piece) -> String {
        let mut text = piece.text.trim_end().to_owned();
        let (mut above, mut first) = (row, piece.first);
        while first && row - above < MAX_WRAPPED_ROWS {
            let Some(next) = above.checked_sub(1).and_then(|row| self.edge(row, true)) else {
                break;
            };
            text.insert_str(0, next.text.trim_end());
            above -= 1;
            first = next.first;
        }
        let (mut below, mut last) = (row, piece.last);
        while last && below - row < MAX_WRAPPED_ROWS {
            let Some(next) = below.checked_add(1).and_then(|row| self.edge(row, false)) else {
                break;
            };
            text.push_str(next.text.trim());
            below += 1;
            last = next.last;
        }
        text
    }
}
