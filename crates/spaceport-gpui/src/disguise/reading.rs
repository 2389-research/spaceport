// ABOUTME: Reads the addresses in a link's text and compares them to where it goes.
// ABOUTME: Follows an address across rows, and tells it from a label beside another link.
use super::{Promise, Row};
use crate::browser::WebUrl;
use std::ops::Range;

/// Endings that make a name without a scheme read as a site. Endings that
/// files and version numbers share, such as `md`, `rs` and `app`, are left
/// out: `README.md` is a label, and a missed site only opens as it always has.
const SITE_ENDINGS: [&str; 30] = [
    "ai", "au", "biz", "br", "ca", "ch", "cloud", "cn", "co", "com", "de", "dev", "edu", "eu",
    "fr", "gov", "info", "int", "io", "it", "jp", "mil", "net", "nl", "org", "page", "ru", "tv",
    "uk", "us",
];

/// What a text says about where its link goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Reading {
    Agrees,
    Breaks(Promise),
    /// It names no site yet.
    Label,
}

/// An address in a text, by its place in it.
struct Address {
    start: usize,
    scheme: &'static str,
    /// The host, with any user name and port.
    host: Range<usize>,
    /// The end of the word it is in.
    end: usize,
    reading: Reading,
}

/// The promise that the text of a link to `url` breaks, if any.
pub(super) fn broken_promise(rows: &[Row], url: &WebUrl) -> Option<Promise> {
    // Bidi formatting, isolate, embedding, override, and mark controls can
    // make text paint in another order than it is read here.
    if rows.iter().any(|row| row.text.chars().any(is_bidi_control)) {
        return Some(Promise::Site);
    }
    let link = Link::new(rows, url);
    link.broken_whole().or_else(|| link.broken_row())
}

fn is_bidi_control(c: char) -> bool {
    matches!(
        c,
        '\u{061c}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}'
    )
}

/// The rows as the question shows them: a wrapped address joined, and a label
/// apart from the address below it.
pub(super) fn shown(rows: &[Row]) -> String {
    let mut text = String::new();
    for (index, row) in rows.iter().enumerate() {
        let above = index.checked_sub(1).and_then(|above| rows.get(above));
        let apart = above.is_some_and(|above| {
            let named = |text: &str| schemes(text).next().is_some();
            named(&row.text) || (!above.full && !named(&above.text))
        });
        if apart {
            text.push(' ');
        }
        text.push_str(&row.text);
    }
    text
}

/// A link's rows, read both as one wrapped text and each on its own:
/// neighbouring rows may be one address, or a label beside another link.
struct Link<'a> {
    url: &'a WebUrl,
    /// The rows joined, and where each one is and whether it is full.
    text: String,
    rows: Vec<(Range<usize>, bool)>,
    whole: Vec<Address>,
    /// The joined text and the link's path, to compare without case.
    lower: String,
    path: String,
}

impl<'a> Link<'a> {
    fn new(rows: &[Row], url: &'a WebUrl) -> Self {
        let mut text = String::new();
        let rows = rows
            .iter()
            .map(|row| {
                let start = text.len();
                text.push_str(readable(&row.text).trim());
                (start..text.len(), row.full)
            })
            .collect();
        let whole = addresses(&text, url);
        let target = url.as_str().to_ascii_lowercase();
        let path = target
            .split_once("://")
            .and_then(|(_, rest)| rest.find(['/', '?', '#']).map(|at| rest[at..].to_owned()));
        Self {
            url,
            lower: text.to_ascii_lowercase(),
            text,
            rows,
            whole,
            path: path.unwrap_or_default(),
        }
    }

    /// The promise broken by an address in the joined text.
    fn broken_whole(&self) -> Option<Promise> {
        self.whole.iter().find_map(|address| {
            let Reading::Breaks(promise) = address.reading else {
                return None;
            };
            let kept = self.nested(address.start, address.host.end) || self.garbled(address);
            (!kept).then_some(promise)
        })
    }

    /// The promise broken by a row that reads as an address of its own.
    fn broken_row(&self) -> Option<Promise> {
        self.rows.iter().enumerate().find_map(|(index, (row, _))| {
            addresses(&self.text[row.clone()], self.url)
                .into_iter()
                .find_map(|address| {
                    let Reading::Breaks(promise) = address.reading else {
                        return None;
                    };
                    let start = row.start + address.start;
                    let kept = self.continues(index, start)
                        || self.nested(start, row.start + address.host.end);
                    (!kept).then_some(promise)
                })
        })
    }

    /// Whether what reads as an address at `start` of row `index` is a part of
    /// one that goes on in another row and agrees when it is read whole.
    fn continues(&self, index: usize, start: usize) -> bool {
        let full = |index: Option<usize>| {
            index
                .and_then(|index| self.rows.get(index))
                .is_some_and(|(_, full)| *full)
        };
        self.whole.iter().any(|address| {
            if matches!(address.reading, Reading::Breaks(_)) {
                return false;
            }
            // A mail address below a site makes the site a user name, unless
            // the pane's edge shows that the text was wrapped there.
            if address.start == start {
                return full(Some(index)) || !self.text[address.host.clone()].contains('@');
            }
            // So is `Open` above `github.com` only a label.
            address.start < start
                && start < address.host.end
                && address.reading == Reading::Agrees
                && (full(index.checked_sub(1)) || !address.scheme.is_empty())
        })
    }

    /// Whether the text up to `end` is the path or query of an address before
    /// `start` that agrees, just as the link has it.
    fn nested(&self, start: usize, end: usize) -> bool {
        self.whole.iter().any(|address| {
            address.reading == Reading::Agrees
                && (address.host.end..address.end).contains(&start)
                && self
                    .lower
                    .get(address.host.end..end)
                    .is_some_and(|text| self.path.starts_with(text))
        })
    }

    /// Whether joining a plain label to an address that agrees made `address`
    /// up. Anything else that joins it could be the rest of its host.
    fn garbled(&self, address: &Address) -> bool {
        let row_of = |at: usize| self.rows.iter().position(|(row, _)| row.contains(&at));
        let ends = row_of(address.start).zip(row_of(address.host.end.saturating_sub(1)));
        let Some((first, last)) = ends.filter(|(first, last)| first != last) else {
            return false;
        };
        if self.rows[first].1 {
            return false;
        }
        let text = |index: usize| &self.text[self.rows[index].0.clone()];
        let agrees = |index: usize| {
            addresses(text(index), self.url)
                .iter()
                .any(|address| address.reading == Reading::Agrees)
        };
        // One site named on row after row.
        if (first..last + 1).all(agrees) {
            return true;
        }
        let labels = |mut rows: Range<usize>| rows.all(|index| plain_label(text(index)));
        (agrees(last) && labels(first..last))
            || (agrees(first)
                && labels(first + 1..last + 1)
                && !could_be_site(&self.text[address.host.clone()]))
    }
}

/// Whether `text` holds nothing that belongs in an address.
fn plain_label(text: &str) -> bool {
    !text.starts_with('-') && !text.contains(['.', '/', ':', '@', '?', '#', '\\', '…'])
}

/// `text` without what a reader cannot see, and with a space for each blank.
fn readable(text: &str) -> String {
    text.chars()
        .filter(|c| {
            !matches!(
                c,
                '\x00'..='\x08'
                    | '\x0e'..='\x1f'
                    | '\x7f'..='\u{0084}'
                    | '\u{0086}'..='\u{009f}'
                    | '\u{ad}'
                    | '\u{34f}'
                    | '\u{61c}'
                    | '\u{17b4}'..='\u{17b5}'
                    | '\u{180b}'..='\u{180f}'
                    | '\u{200b}'..='\u{200f}'
                    | '\u{202a}'..='\u{202e}'
                    | '\u{2060}'..='\u{206f}'
                    | '\u{fe00}'..='\u{fe0f}'
                    | '\u{feff}'
                    | '\u{fff0}'..='\u{fff8}'
                    | '\u{e0000}'..='\u{e0fff}'
            )
        })
        .map(|c| match c {
            '\t' | '\n' | '\x0b' | '\x0c' | '\r' | '\u{0085}' | '\u{2800}' | '\u{3164}'
            | '\u{ffa0}' | '\u{115f}' | '\u{1160}' => ' ',
            c => c,
        })
        .collect()
}

/// Every address in `text`, in order.
fn addresses(text: &str, url: &WebUrl) -> Vec<Address> {
    // A link's text names a site by its first word; a site mentioned later in
    // a sentence is prose that promises nothing.
    let first = words(text).find(|word| text[word.clone()].contains(char::is_alphanumeric));
    // Punctuation or a label may touch an address, so it starts anywhere.
    let mut found: Vec<_> = words(text)
        .flat_map(|word| {
            schemes(&text[word.clone()]).filter_map(move |(at, scheme)| {
                address(text, word.start + at, scheme, word.end, url)
            })
        })
        .collect();
    if let Some(word) = first {
        // Another address may follow in the path, which ends where it does.
        let before = schemes(&text[word.clone()])
            .next()
            .map_or(word.end, |(at, _)| word.start + at);
        let sites = bare_sites(&text[word.start..before], url);
        found.extend(sites.into_iter().filter_map(|at| {
            address(text, word.start + at, "", before, url).map(|site| Address {
                end: word.end,
                ..site
            })
        }));
    }
    found
}

/// Where each site without a scheme starts in `word`, before any path.
fn bare_sites(word: &str, url: &WebUrl) -> Vec<usize> {
    // A browser skips slashes before a host.
    let lead = word.len() - word.trim_start_matches(['/', '\\']).len();
    let name = raw_authority(&word[lead..]);
    let start = name.find(char::is_alphanumeric).unwrap_or(name.len());
    if same_site(&name[start..], url) {
        return vec![lead + start];
    }
    // A name and a host is a mail address.
    if name.contains('@') {
        return Vec::new();
    }
    let mut sites = Vec::new();
    let mut start = lead;
    for part in name.split_inclusive(|c: char| !in_host(c) || c == ':') {
        let lead = part.find(char::is_alphanumeric).unwrap_or(part.len());
        if names_site(authority(&part[lead..])) {
            sites.push(start + lead);
        }
        start += part.len();
    }
    sites
}

/// Whether `name`, just as it stands, is the site `url` opens.
fn same_site(name: &str, url: &WebUrl) -> bool {
    WebUrl::try_from(format!("https://{name}"))
        .is_ok_and(|said| site(said.host()) == site(url.host()))
}

fn address(
    text: &str,
    start: usize,
    scheme: &'static str,
    end: usize,
    url: &WebUrl,
) -> Option<Address> {
    let rest = text.get(start + scheme.len()..end)?;
    let from = end - rest.trim_start_matches(['/', '\\']).len();
    let rest = &text[from..end];
    let host = from..from + host_text(rest, url).len();
    (!raw_authority(rest).is_empty()).then(|| Address {
        start,
        scheme,
        reading: read_address(scheme, rest, url),
        host,
        end,
    })
}

/// The words of `text`, by their place in it.
fn words(text: &str) -> impl Iterator<Item = Range<usize>> {
    text.split_whitespace().map(|word| {
        let start = word.as_ptr().addr() - text.as_ptr().addr();
        start..start + word.len()
    })
}

/// Every scheme in `word`, and where it starts.
fn schemes(word: &str) -> impl Iterator<Item = (usize, &'static str)> {
    word.char_indices().filter_map(|(start, _)| {
        ["https://", "http://"].into_iter().find_map(|scheme| {
            word.get(start..start + scheme.len())
                .is_some_and(|text| text.eq_ignore_ascii_case(scheme))
                .then_some((start, scheme))
        })
    })
}

/// Compares the site that `rest` starts with, after `scheme`, to the link's.
fn read_address(scheme: &str, rest: &str, url: &WebUrl) -> Reading {
    let name = host_text(rest, url);
    if name.is_empty() {
        // Something other than a host stands where the host should be.
        return match raw_authority(rest).contains(char::is_alphanumeric) {
            true => Reading::Breaks(Promise::Site),
            false => Reading::Label,
        };
    }
    let assumed = match scheme {
        "" => "https://",
        scheme => scheme,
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
    // What follows the host up to the path must not go on as another.
    let after = &raw_authority(rest)[name.len()..];
    let goes_on = |(at, _)| after[at + 1..].starts_with(char::is_alphanumeric);
    if after.match_indices('.').any(goes_on) {
        return Reading::Breaks(Promise::Site);
    }
    if scheme == "https://" && url.as_str().starts_with("http://") && !loopback(url.host()) {
        return Reading::Breaks(Promise::Secure);
    }
    Reading::Agrees
}

/// Whether the text stops partway through `host`, and so promises nothing yet.
/// `said` with a path after it is whole, and so is one that reads as a site:
/// `bank.es` is not a short `bank.es.example.net`, and a dotless host without
/// a truncation mark or before a dot is not a cut host either.
fn cut_inside_host(said: &str, after: &str, host: &str) -> bool {
    let Some(missing) = host.strip_prefix(said) else {
        return false;
    };
    let marked = after.starts_with('…') || after.starts_with("...");
    marked && !missing.starts_with('.') && !names_site(said)
}

/// What stands between the scheme and the path, or the mark of a cut.
fn raw_authority(rest: &str) -> &str {
    let end = rest.find(['/', '?', '#', '\\', '…']).unwrap_or(rest.len());
    let end = rest.find("...").map_or(end, |cut| cut.min(end));
    &rest[..end]
}

/// The host at the start of an address: all of it when that is the link's own
/// site, since a host may hold marks and symbols, or else up to where it ends.
fn host_text<'a>(rest: &'a str, url: &WebUrl) -> &'a str {
    let name = raw_authority(rest);
    match same_site(name, url) {
        true => name,
        false => authority(rest),
    }
}

/// Whether a host, with its port, usually holds `c`.
fn in_host(c: char) -> bool {
    c.is_alphanumeric() || matches!(c, '-' | '.' | ':' | '%' | '_')
}

/// The host at the start of an address, with any user name and port. It ends
/// at the first character a host cannot hold, such as a quote or an arrow.
fn authority(rest: &str) -> &str {
    let name = raw_authority(rest);
    // A user name may hold punctuation, and the host comes after it.
    if name.contains('@') {
        return name;
    }
    let (literal, tail) = match name.starts_with('[') {
        true => match name.find(']') {
            Some(close) => name.split_at(close + 1),
            None => return name,
        },
        false => ("", name),
    };
    let tail = tail
        .find(|c: char| !in_host(c))
        .map_or(tail, |end| &tail[..end])
        .trim_end_matches(['.', ':', '_']);
    &name[..literal.len() + tail.len()]
}

/// The last part of the host in `text`, when it has more than one.
fn ending(text: &str) -> Option<String> {
    let name = text.split(['/', '?', '#']).next().unwrap_or(text);
    let host = name.split(':').next().unwrap_or(name).to_lowercase();
    host.rsplit_once('.')
        .filter(|(name, _)| !name.is_empty())
        .map(|(_, ending)| ending.to_owned())
}

/// Whether text without a scheme starts with a site's name.
fn names_site(text: &str) -> bool {
    // A name and a host is a mail address.
    !text.contains('@')
        && (text
            .get(..4)
            .is_some_and(|start| start.eq_ignore_ascii_case("www."))
            || ending(text).is_some_and(|ending| SITE_ENDINGS.contains(&ending.as_str())))
}

/// Whether `host` ends as a site can: in a known way, as a country's does, or
/// as a number.
fn could_be_site(host: &str) -> bool {
    host.contains('@')
        || names_site(host)
        || ending(host).is_some_and(|ending| {
            (ending.len() <= 3 && ending.chars().all(char::is_alphabetic))
                || ending.chars().all(|c| c.is_ascii_digit())
        })
}

/// The host, without the parts that do not make it another site.
fn site(host: &str) -> &str {
    let host = host.strip_suffix('.').unwrap_or(host);
    host.strip_prefix("www.").unwrap_or(host)
}

fn loopback(host: &str) -> bool {
    host == "localhost" || host == "[::1]" || host.starts_with("127.")
}
