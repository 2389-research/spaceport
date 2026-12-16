//! Conservative redaction for a diagnostics bundle: the home directory reads
//! `~`, and anything that names or looks like a credential is replaced. It
//! would rather hide a harmless value than leak a secret.

const REDACTED: &str = "[redacted]";

/// Names whose values are secrets, matched within a key, case-insensitively.
const SECRET_NAMES: [&str; 11] = [
    "token",
    "secret",
    "password",
    "passwd",
    "api_key",
    "apikey",
    "auth",
    "cookie",
    "private_key",
    "credential",
    "session_key",
];

/// Prefixes of well-known token formats.
const TOKEN_PREFIXES: [&str; 11] = [
    "ghp_",
    "gho_",
    "ghu_",
    "ghs_",
    "ghr_",
    "github_pat_",
    "glpat-",
    "sk-",
    "xoxb-",
    "xoxp-",
    "AKIA",
];

/// Unbroken runs at least this long that mix letters and digits are taken
/// for keys or tokens; names such as branches break theirs with `-`.
const OPAQUE_LENGTH: usize = 24;

/// Characters that end a name inside one word: a query parameter, a JSON field,
/// a shell-like assignment, or the escaped quote of a field's own JSON text.
const PAIR_DELIMITERS: [char; 11] = ['&', ',', '"', '\'', '\\', '{', '}', '[', ']', '(', ')'];

/// Characters that end an unquoted value, so the rest of the word still reads.
const VALUE_END: [char; 9] = ['&', ',', '"', '\'', '\\', '}', ']', ')', ' '];

pub(super) struct Redactor {
    home: Option<String>,
}

pub(super) fn secret_name(name: &str) -> bool {
    let name = name.trim().trim_matches(['"', '\'']).to_ascii_lowercase();
    !name.is_empty() && SECRET_NAMES.iter().any(|secret| name.contains(secret))
}

fn opaque_run(run: &str) -> bool {
    run.len() >= OPAQUE_LENGTH
        && !run.starts_with(['/', '~'])
        && run
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '/'))
        && run.chars().any(|c| c.is_ascii_digit())
        && run.chars().any(|c| c.is_ascii_alphabetic())
}

/// Whether `word`, or the value it assigns, looks like a key or a token.
fn opaque(word: &str) -> bool {
    if word.contains("://") {
        return false;
    }
    word.split(['=', ':']).any(|part| {
        let part = part
            .trim_matches(|c: char| matches!(c, '"' | '\'' | ',' | ';' | ')' | '(' | '[' | ']'));
        TOKEN_PREFIXES
            .iter()
            .any(|prefix| part.starts_with(prefix) && part.len() > prefix.len() + 8)
            || (!part.starts_with(['/', '~', '.']) && part.split(['-', '_', '.']).any(opaque_run))
    })
}

/// The quote that opens a value, escaped or not: a log field carries a JSON
/// body's quotes escaped, and an answer that opens with none is a bare value.
fn opening_quote(value: &str) -> &'static str {
    ["\\\"", "\\'", "\"", "'"]
        .into_iter()
        .find(|quote| value.starts_with(quote))
        .unwrap_or_default()
}

/// Whether the quote starting at `at` in `rest` is escaped: an odd run of
/// backslashes before it makes it part of the value rather than its closer.
fn quote_is_escaped(rest: &str, at: usize) -> bool {
    rest[..at].chars().rev().take_while(|c| *c == '\\').count() % 2 == 1
}

/// What replaces a credential's value, how much of `value` it covers, and
/// whether the value closed inside this word. A quoted value keeps its opening
/// quote, and only an unescaped closing quote ends it, so a quote escaped inside
/// the value is never taken for its end; a value that does not close here leaves
/// the words after it to the caller's continuation.
fn redacted_value(value: &str) -> (String, usize, bool) {
    let quote = opening_quote(value);
    if quote.is_empty() {
        let end = value.find(VALUE_END).unwrap_or(value.len());
        // A value that opens with a delimiter ends only with the word.
        let end = if end == 0 { value.len() } else { end };
        return (REDACTED.to_owned(), end, true);
    }
    let mark = quote.chars().next_back().unwrap_or('"');
    let rest = &value[quote.len()..];
    match rest.rfind(quote) {
        // The last quote is escaped, so it is part of the value: the value runs
        // past this word, and redacting the rest of the line hides its tail.
        Some(end) if quote_is_escaped(rest, end) => {
            (format!("{quote}{REDACTED}"), value.len(), false)
        }
        Some(end) => (
            format!("{quote}{REDACTED}{quote}"),
            quote.len() + end + quote.len(),
            true,
        ),
        // No closer of its own: the value runs past this word unless a bare
        // mark ends it with something in front of the mark.
        None if value.len() > quote.len() && value.ends_with(mark) => {
            (format!("{quote}{REDACTED}{mark}"), value.len(), true)
        }
        None => (format!("{quote}{REDACTED}"), value.len(), false),
    }
}

/// `word` with the value of every `name=value` or `name:"value"` whose name
/// looks like a credential replaced, wherever the pair sits: a query parameter
/// after a harmless one, or a JSON field past the first pair — and whether the
/// last of them left a quoted value open for the words that follow. `None`
/// when no pair names a secret.
fn redacted_pairs(word: &str) -> Option<(String, bool)> {
    let mut out = String::with_capacity(word.len());
    let mut rest = word;
    let mut found = false;
    let mut open = false;
    while let Some(at) = rest.find(['=', ':']) {
        let (head, tail) = rest.split_at(at);
        out.push_str(head);
        // A name is the last segment of `head`: a quoted JSON key ends with its
        // own quote, so the segment before that empty one is the name.
        let key = head
            .rsplit(PAIR_DELIMITERS)
            .find(|name| !name.is_empty())
            .unwrap_or_default();
        let (assignment, value) = tail.split_at(1);
        out.push_str(assignment);
        // An address's own colon, and a value that is a URL, keep their text.
        if !secret_name(key) || value.starts_with("//") {
            rest = value;
            continue;
        }
        let (replacement, used, closed) = redacted_value(value);
        out.push_str(&replacement);
        rest = &value[used..];
        found = true;
        open = !closed;
    }
    out.push_str(rest);
    found.then_some((out, open))
}

/// `scheme://user:password@host` without its user information.
fn without_userinfo(word: &str) -> Option<String> {
    let start = word.find("://")? + 3;
    let rest = &word[start..];
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let at = rest[..end].rfind('@')?;
    Some(format!("{}{REDACTED}{}", &word[..start], &rest[at..]))
}

impl Redactor {
    pub(super) fn new(home: Option<&std::path::Path>) -> Self {
        Self {
            home: home
                .and_then(std::path::Path::to_str)
                .map(|home| home.trim_end_matches('/').to_owned())
                .filter(|home| home.len() > 1),
        }
    }

    pub(super) fn redact(&self, text: &str) -> String {
        text.lines()
            .map(|line| self.line(line))
            .collect::<Vec<_>>()
            .join("\n")
            + if text.ends_with('\n') { "\n" } else { "" }
    }

    fn line(&self, line: &str) -> String {
        let line = match &self.home {
            Some(home) => line.replace(home.as_str(), "~"),
            None => line.to_owned(),
        };
        // A TOML assignment whose key names a secret keeps only its key.
        if let Some((key, _)) = line.split_once('=')
            && !key.trim().contains(' ')
            && secret_name(key.trim().rsplit('.').next().unwrap_or_default())
        {
            return format!("{}= \"{REDACTED}\"", key);
        }
        let mut redacting = false;
        let mut words = Vec::new();
        let mut previous_secret = false;
        for word in line.split(' ') {
            if redacting {
                // A secret that did not close runs to the end of its line: a
                // quote inside it cannot end it, so no tail of it prints.
                words.push(REDACTED.to_owned());
                continue;
            }
            if previous_secret && !word.is_empty() {
                previous_secret = false;
                words.push(REDACTED.to_owned());
                continue;
            }
            if let Some(index) = word.find(['=', ':'])
                && secret_name(&word[..index])
                && !word[index + 1..].starts_with("//")
            {
                let value = &word[index + 1..];
                if value.is_empty() {
                    // `password: hunter2`: the value is the next word.
                    previous_secret = true;
                    words.push(word.to_owned());
                } else {
                    // Whichever quote form opened the value, a value that did
                    // not close in this word holds the words after it, and an
                    // escaped quote inside the value never closes it.
                    let (_, _, closed) = redacted_value(value);
                    redacting = !closed;
                    words.push(format!("{}{REDACTED}", &word[..=index]));
                }
                continue;
            }
            if matches!(
                word.to_ascii_lowercase().as_str(),
                "bearer" | "basic" | "token"
            ) {
                previous_secret = true;
                words.push(word.to_owned());
                continue;
            }
            let word = without_userinfo(word).unwrap_or_else(|| word.to_owned());
            if opaque(&word) {
                words.push(REDACTED.to_owned());
            } else if let Some((pairs, open)) = redacted_pairs(&word) {
                // A value left open here holds the words that follow it, to the
                // end of the line; the module hides a line's tail rather than
                // risk printing the rest of a secret.
                redacting = open;
                words.push(pairs);
            } else {
                words.push(word);
            }
        }
        words.join(" ")
    }
}
