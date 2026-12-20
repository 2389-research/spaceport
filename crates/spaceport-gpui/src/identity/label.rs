// ABOUTME: ID-01's label: the headline, the host, the tab number and the compact name.
// ABOUTME: Reads the records the sidebar paints, and takes every localized word from the caller.

//! One pane's label, in the precedence ID-01 states. The headline is the
//! explicit pane rename, then the sanitized agent title, then the canonical
//! agent or project display name, with a token a name has already said dropped;
//! the host is the configured display alias, this machine's word only when
//! locality is confirmed, the safe machine label, else the caller's word for an
//! unknown host and a code that tells two such hosts apart; the tab is the
//! number the sidebar shows, and a label the sidebar shows no tab for omits the
//! number and takes a suffix instead — never an invented `#1`; and the compact
//! name is two initials of the name's words, or the first two graphemes of one
//! word.
//!
//! Every word is the caller's: the app localizes "Agent", "Local" and "Unknown
//! host" and passes them in, as [`state_label`](spaceport_sidebar::agents::state_label)
//! takes its fallback, so this model holds no English of its own. The records
//! come from the sidebar's own helpers — `pane_name`, `agent_place` and
//! `agent_names` — so the label a reader sees is the one ID-02 compares.

use spaceport_client::protocol::{ClientShellAgent, ClientShellSnapshot};
use spaceport_client::text::{agent_names, safe_text};
use spaceport_sidebar::agents::{PANE_CAPTION_LIMIT, agent_place, pane_name};
use unicode_segmentation::UnicodeSegmentation;

use super::collision;
use super::hash;

/// The middle dot before a suffix, so a code reads as an annotation of the
/// label rather than as part of it (ID-02).
const SUFFIX_SEPARATOR: char = '\u{b7}';

/// The scope an unnamed host's code is hashed under. It names a display code
/// and never an owner.
const UNNAMED_SCOPE: &str = "unknown-host";

/// The words a label is built from. The caller owns every one of them.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Words<'a> {
    /// The caller's word for a pane that nothing names.
    pub(crate) agent: &'a str,
    /// The caller's word for this machine, shown only when locality is
    /// confirmed.
    pub(crate) local: &'a str,
    /// The caller's words for a host nothing names. A distinguishing code
    /// follows them.
    pub(crate) unknown_host: &'a str,
}

/// Where an agent's terminal runs, as this window lists that endpoint.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Host<'a> {
    /// The endpoint's configured display alias: what its sidebar rows say.
    pub(crate) alias: Option<&'a str>,
    /// The endpoint's stable ID, which keys the code an unnamed host carries.
    pub(crate) endpoint_id: &'a str,
    /// Whether this endpoint is this machine's own daemon, as the app confirms
    /// it. Locality is never read off a label.
    pub(crate) local: bool,
    /// The machine the endpoint runs on when the app knows one: an SSH target
    /// or a WSL distribution.
    pub(crate) machine: Option<&'a str>,
}

/// Everything one pane's label is read from: the records the sidebar paints,
/// and the words only the app localizes.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Source<'a> {
    /// The agent the row is for.
    pub(crate) agent: &'a ClientShellAgent,
    /// The endpoint it runs on.
    pub(crate) host: Host<'a>,
    /// An explicit short alias the user or a plugin gave the pane, which the
    /// compact name uses instead of deriving initials.
    pub(crate) short: Option<&'a str>,
    /// The snapshot the row is painted from.
    pub(crate) snapshot: &'a ClientShellSnapshot,
    /// The caller's words.
    pub(crate) words: Words<'a>,
}

/// One pane's label, before the window resolves collisions (ID-02).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Label {
    /// Two initials of the headline's words, or the first two graphemes of its
    /// one word.
    pub(crate) compact: String,
    /// The name a reader reads first.
    pub(crate) headline: String,
    /// Where the pane runs.
    pub(crate) host: String,
    /// The number of the tab the sidebar shows, and `None` when it shows no
    /// tab for this agent.
    pub(crate) tab: Option<usize>,
    /// Whether the headline is only the caller's word for an unnamed agent, so
    /// the label needs a suffix even when nothing else reads alike.
    pub(crate) unnamed: bool,
}

impl Source<'_> {
    /// The label this pane shows.
    pub(crate) fn label(&self) -> Label {
        let (headline, unnamed) = headline(self.agent, self.snapshot, &self.words);
        Label {
            compact: compact(&headline, self.short),
            headline,
            host: self.host.word(&self.words),
            tab: tab(self.agent, self.snapshot),
            unnamed,
        }
    }
}

impl Host<'_> {
    /// The host word: the configured alias, this machine's word when locality
    /// is confirmed, the safe machine label, else the caller's word for an
    /// unknown host and the code that tells two nameless hosts apart.
    fn word(&self, words: &Words<'_>) -> String {
        if let Some(alias) = self.alias.and_then(readable_alias) {
            return alias;
        }
        if self.local {
            return words.local.to_owned();
        }
        if let Some(machine) = self.machine.and_then(readable_alias) {
            return machine;
        }
        format!("{} {}", words.unknown_host, self.code())
    }

    /// The code an unnamed host carries, from its endpoint ID's own hash: two
    /// base-32 characters that grant no identity and only keep two nameless
    /// hosts from reading alike on one screen.
    fn code(&self) -> String {
        collision::code(
            hash::owner_hash(UNNAMED_SCOPE, self.endpoint_id),
            collision::SHORTEST,
        )
    }
}

impl Label {
    /// The text a reader sees, with `code` after the separator when the window
    /// allocated the pane one (ID-02).
    pub(crate) fn shown(&self, code: Option<&str>) -> String {
        let mut shown = format!("{} {}", self.host, self.headline);
        if let Some(tab) = self.tab {
            shown.push_str(&format!(" #{tab}"));
        }
        if let Some(code) = code {
            shown.push(' ');
            shown.push(SUFFIX_SEPARATOR);
            shown.push(' ');
            shown.push_str(code);
        }
        shown
    }

    /// The text ID-02 compares: the label without a suffix, its runs of
    /// whitespace collapsed and its letters lowercased, so neither colour nor
    /// ornament nor a capital hides a collision.
    pub(crate) fn normalized(&self) -> String {
        normalize(&self.shown(None))
    }

    /// Whether this label has to carry a suffix to identify its pane: its
    /// headline is only the caller's word for an unknown agent, or the sidebar
    /// shows no tab number for it (ID-01's Tab row supplies a suffix in place
    /// of a number it cannot show).
    pub(crate) fn needs_suffix(&self) -> bool {
        self.unnamed || self.tab.is_none()
    }
}

/// `text` as ID-02 compares it: its runs of whitespace collapsed and its
/// letters lowercased, so neither spacing nor a capital hides a collision.
pub(crate) fn normalize(text: &str) -> String {
    text.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

/// ID-01's headline, and whether it is only the caller's stand-in word: the
/// pane's explicit rename, then its sanitized title, then the canonical agent
/// name or the project it runs in.
fn headline(
    agent: &ClientShellAgent,
    snapshot: &ClientShellSnapshot,
    words: &Words<'_>,
) -> (String, bool) {
    let canonical = canonical(agent, snapshot);
    if let Some(pane) = pane_name(agent, snapshot, canonical.as_deref().unwrap_or("")) {
        return (suppress_repeats(&pane), false);
    }
    match canonical {
        Some(name) => (suppress_repeats(&name), false),
        None => (words.agent.to_owned(), true),
    }
}

/// The canonical name the snapshot carries for this agent — the first of its
/// display, short, integration and titled names that says anything — else the
/// project it runs in.
fn canonical(agent: &ClientShellAgent, snapshot: &ClientShellSnapshot) -> Option<String> {
    agent_names(agent)
        .into_iter()
        .flatten()
        .find_map(safe_line)
        .or_else(|| agent_place(agent, snapshot).and_then(|(project, _)| safe_line(project)))
}

/// The number of the tab the sidebar shows this agent in, and `None` when its
/// place has gone or the snapshot no longer lists that tab. The sidebar's own
/// row matches a tab on its workspace as well as its ID, so a tab ID reused in
/// another workspace is not this agent's. The label omits an unavailable
/// number and takes a suffix instead ([`Label::needs_suffix`]), so no `#1` is
/// invented.
fn tab(agent: &ClientShellAgent, snapshot: &ClientShellSnapshot) -> Option<usize> {
    agent_place(agent, snapshot)?;
    snapshot
        .tabs
        .iter()
        .find(|tab| tab.workspace_id == agent.workspace_id && tab.tab_id == agent.tab_id)
        .map(|tab| tab.number)
}

/// The compact name: `alias` when the caller has one, else the first two
/// initials of `name`'s words, or the first two graphemes of a single word.
/// The whole name stays in the details, and nothing here is unique.
pub(crate) fn compact(name: &str, alias: Option<&str>) -> String {
    if let Some(alias) = alias.and_then(safe_line) {
        return alias;
    }
    let words: Vec<&str> = name.unicode_words().collect();
    let initials = match words.as_slice() {
        [] => String::new(),
        [only] => only.graphemes(true).take(2).collect(),
        [first, second, ..] => [*first, *second]
            .into_iter()
            .filter_map(|word| word.graphemes(true).next())
            .collect(),
    };
    initials.to_uppercase()
}

/// A configured human-readable host alias (AX-03): safe, bounded text, and
/// `None` when it reads like a raw endpoint address or carries credentials, in
/// which case the host falls back to the safe machine label or unknown host.
fn readable_alias(text: &str) -> Option<String> {
    let text = safe_line(text)?;
    let folded = text.to_lowercase();
    (!reads_like_address(&folded)).then_some(text)
}

/// Whether `folded` reads like a raw endpoint address, login or credential
/// rather than a human-readable host alias: a URI scheme, an `ssh` prefix or
/// command, any `user@host` login, a `host:port` pair, or an IPv4/IPv6
/// literal.
fn reads_like_address(folded: &str) -> bool {
    if folded.contains("://")
        || folded.starts_with("ssh ")
        || folded.starts_with("ssh:")
        || folded.contains('@')
    {
        return true;
    }
    if let Some((host, port)) = folded.split_once(':') {
        let bracketed = host.starts_with('[') && host.ends_with(']');
        let raw_v6 = host.contains(':') || folded.matches(':').count() > 1;
        if raw_v6 || bracketed {
            return true;
        }
        if !port.is_empty() && port.chars().all(|c| c.is_ascii_digit()) {
            return true;
        }
    }
    let octets: Vec<&str> = folded.split('.').collect();
    octets.len() == 4
        && octets.iter().all(|octet| {
            !octet.is_empty()
                && octet.chars().all(|c| c.is_ascii_digit())
                && octet.parse::<u16>().is_ok_and(|value| value <= 255)
        })
}

/// `text` as the label shows it: one line of safe text, its whitespace
/// collapsed and its length bounded, and `None` when nothing is left.
fn safe_line(text: &str) -> Option<String> {
    let text = safe_text(text, PANE_CAPTION_LIMIT);
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    (!text.is_empty()).then_some(text)
}

/// `text` with every token it has already said dropped, so "Claude Code
/// Claude" reads "Claude Code". Case and spacing decide the repeat, so nothing
/// a reader could tell apart is lost.
fn suppress_repeats(text: &str) -> String {
    let mut said: Vec<String> = Vec::new();
    let kept: Vec<&str> = text
        .split_whitespace()
        .filter(|token| {
            let folded = token.to_lowercase();
            if said.contains(&folded) {
                return false;
            }
            said.push(folded);
            true
        })
        .collect();
    kept.join(" ")
}
