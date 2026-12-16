// ABOUTME: Reads the saved tab file, including tab kinds the app no longer shows.
// ABOUTME: Validates retired payloads so recovery backs up damaged files before replacement.
//! The schema of `browser-tabs.json` as any earlier build may have written
//! it. Only this module can name a retired tab kind: it checks the whole
//! file, reserves every ID in it, and hands the store the tabs that restore.
use super::{
    Location, MAX_FILE_BYTES, MAX_TABS, MAX_TITLE_CHARS, Saved, SavedEntry, Scope, Tab, TabId,
    TerminalId, ending::LegacyOwner,
};
use crate::WebUrl;
use crate::{Error, Result};
use serde::{
    Deserialize, Deserializer, Serialize,
    de::{IgnoredAny, MapAccess, SeqAccess, Visitor},
};
use spaceport_panes::{Node, Panes};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt, io,
    path::{Component, Path, PathBuf},
};

#[derive(Deserialize)]
struct SavedFile {
    tabs: Vec<SavedTab>,
    #[serde(default)]
    next: u64,
    #[serde(default)]
    legacy_owners: Vec<SavedOwner>,
}

// An invalid core field still counts against any other owner for the same
// pane. Never pick a winner among conflicting records.
#[derive(Deserialize)]
#[serde(untagged)]
enum SavedOwner {
    Known(LegacyOwner),
    /// A record this build cannot read still names the pane it claims, so a
    /// second claim on that pane is ambiguous and neither one is kept.
    Unreadable(PaneClaim),
    Rejected(IgnoredAny),
}

/// A rejected proof can name more than one pane through duplicate keys.
/// Keep the two sets separate: a file can name far more pairs than panes.
#[derive(Default)]
struct PaneClaim {
    tabs: BTreeSet<TabId>,
    terminals: BTreeSet<TerminalId>,
}

impl<'de> Deserialize<'de> for PaneClaim {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(Self::default())
    }
}

impl<'de> Visitor<'de> for PaneClaim {
    type Value = Self;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a saved proof of the pane its Core ran")
    }

    fn visit_map<A: MapAccess<'de>>(mut self, mut map: A) -> Result<Self, A::Error> {
        while let Some(key) = map.next_key::<String>()? {
            match key.as_str() {
                "tab" => self
                    .tabs
                    .extend(map.next_value::<SavedEntry<TabId>>()?.parsed()),
                "terminal" => self
                    .terminals
                    .extend(map.next_value::<SavedEntry<TerminalId>>()?.parsed()),
                _ => {
                    map.next_value::<IgnoredAny>()?;
                }
            }
        }
        Ok(self)
    }

    fn visit_seq<A: SeqAccess<'de>>(mut self, mut seq: A) -> Result<Self, A::Error> {
        self.tabs.extend(seq.next_element::<TabId>()?);
        self.terminals.extend(seq.next_element::<TerminalId>()?);
        // The buffered form refuses a sequence it could not finish: a record
        // whose core is unreadable still names the pane in its first two slots.
        while seq.next_element::<IgnoredAny>()?.is_some() {}
        Ok(self)
    }
}

fn validated_owners(tabs: &[Tab], entries: &[SavedOwner]) -> Vec<LegacyOwner> {
    let mut by_pane = BTreeMap::new();
    let mut conflicts = BTreeMap::<TabId, Vec<_>>::new();
    for entry in entries {
        match entry {
            SavedOwner::Known(owner) => {
                by_pane
                    .entry((owner.tab, &owner.terminal))
                    .and_modify(|prior| *prior = None)
                    .or_insert(Some(owner));
            }
            SavedOwner::Unreadable(claim) => {
                for tab in &claim.tabs {
                    conflicts.entry(*tab).or_default().push(&claim.terminals);
                }
            }
            SavedOwner::Rejected(_) => {}
        }
    }
    // Only the bounded set of live panes in each tab needs to check its claims.
    by_pane
        .into_values()
        .flatten()
        .filter(|owner| owner.valid(tabs))
        .filter(|owner| {
            !conflicts.get(&owner.tab).is_some_and(|claims| {
                claims
                    .iter()
                    .any(|terminals| terminals.contains(&owner.terminal))
            })
        })
        .cloned()
        .collect()
}

#[derive(Deserialize)]
struct SavedTab {
    id: TabId,
    scope: Scope,
    workspace_id: String,
    location: Option<SavedLocation>,
    title: String,
    #[serde(default)]
    origin: Option<String>,
    /// Tabs saved before panels existed are all `Group` tabs.
    #[serde(default)]
    place: SavedPlace,
}

/// Retired payloads are still checked, so a file an earlier build refused
/// is refused now, but nothing of them is kept.
#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[expect(
    dead_code,
    reason = "retired payloads are parsed only to refuse the files they made invalid"
)]
enum SavedLocation {
    Web {
        url: WebUrl,
    },
    Local {
        file: LocalFile,
    },
    Review {
        checkout: ReviewCheckout,
    },
    Orchestrator {
        repo: OrchestratorRepo,
    },
    Code {
        file: SourceFile,
    },
    Devices,
    /// Tabs saved before splits named one `terminal`.
    CoreTerminal {
        #[serde(alias = "terminal")]
        panes: SavedPanes,
        #[serde(default)]
        observe: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        name: Option<String>,
    },
}

/// Only a well-formed tree that failed the live pane checks can be split up.
#[derive(Deserialize)]
#[serde(untagged)]
enum SavedPanes {
    Valid(Panes),
    Rejected(Node),
}

/// Where a tab was shown. Retired editor names remain parseable so a saved
/// file can retain its other tabs.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum SavedPlace {
    #[default]
    Group,
    Retired,
}

impl<'de> Deserialize<'de> for SavedPlace {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let name = String::deserialize(deserializer)?;
        match name.as_str() {
            "group" => Ok(Self::Group),
            "code" | "code_group" | "px0" => Ok(Self::Retired),
            _ => Err(serde::de::Error::unknown_variant(
                &name,
                &["group", "code", "code_group", "px0"],
            )),
        }
    }
}

impl SavedTab {
    fn valid(&self) -> bool {
        self.scope.valid_workspace(&self.workspace_id)
            && self.title.chars().count() <= MAX_TITLE_CHARS
            && self
                .origin
                .as_ref()
                .is_none_or(|pane| !pane.is_empty() && pane.len() <= 256)
            // Editor tabs did not have a terminal agent to own them.
            && (self.place == SavedPlace::Group || self.origin.is_none())
    }

    fn has_rejected_tree(&self) -> bool {
        matches!(
            self.location,
            Some(SavedLocation::CoreTerminal {
                panes: SavedPanes::Rejected(_),
                ..
            })
        )
    }

    /// The live tab, or `None` for a kind the app no longer shows: an
    /// editor tab, a page, or a blank tab outside a Core group.
    fn restore(mut self) -> Option<Tab> {
        if self.place == SavedPlace::Retired {
            return None;
        }
        let location = match (self.location.take(), &self.scope) {
            (Some(SavedLocation::Devices), _) => Some(Location::Devices),
            (
                Some(SavedLocation::CoreTerminal {
                    panes,
                    observe,
                    name,
                }),
                _,
            ) => {
                let SavedPanes::Valid(panes) = panes else {
                    return None;
                };
                Some(Location::CoreTerminal {
                    panes,
                    observe,
                    name,
                })
            }
            // A Core tab still waiting for its terminal reference.
            (None, Scope::Core(_)) => None,
            (None, Scope::Legacy(_))
            | (
                Some(
                    SavedLocation::Web { .. }
                    | SavedLocation::Local { .. }
                    | SavedLocation::Review { .. }
                    | SavedLocation::Orchestrator { .. }
                    | SavedLocation::Code { .. },
                ),
                _,
            ) => return None,
        };
        Some(self.with_location(location))
    }

    fn with_location(self, location: Option<Location>) -> Tab {
        Tab {
            id: self.id,
            scope: self.scope,
            workspace_id: self.workspace_id,
            location,
            title: self.title,
            origin: self.origin,
        }
    }
}

/// The tabs of a saved file that restore, and the next free ID.
pub(super) fn parse(bytes: &[u8]) -> Result<Saved> {
    let file: SavedFile = serde_json::from_slice(bytes)?;
    // A rejected tree needs recovery, and a repeated ID names no one tab.
    let mut ids = std::collections::HashSet::new();
    if file.tabs.len() > MAX_TABS
        || !file
            .tabs
            .iter()
            .all(|tab| tab.valid() && !tab.has_rejected_tree() && ids.insert(tab.id))
    {
        return Err(Error::InvalidBrowserTabs);
    }
    // Saved group picks may still name a discarded tab. Never assign its ID
    // to a new tab, or that old pick could show unrelated content.
    let next = file
        .tabs
        .iter()
        .map(|tab| tab.id.0.saturating_add(1))
        .max()
        .unwrap_or(0)
        .max(file.next);
    let tabs: Vec<_> = file
        .tabs
        .into_iter()
        .filter_map(SavedTab::restore)
        .collect();
    let legacy_owners = validated_owners(&tabs, &file.legacy_owners);
    Ok(Saved {
        tabs,
        next,
        legacy_owners,
    })
}

/// A rejected tree waits for all valid rows and both files' ID reservations.
pub(super) struct Expansion {
    at: usize,
    tab: SavedTab,
}

/// Restores independent entries that still pass this build's schema checks.
pub(super) fn recover(bytes: &[u8]) -> (Saved, Vec<Expansion>) {
    #[derive(Default, Deserialize)]
    struct Entries {
        tabs: Vec<SavedEntry<SavedTab>>,
    }
    let Ok(file) = super::identities::rows::<Entries>(bytes) else {
        return Default::default();
    };
    let Ok(duplicates) = super::identities::duplicate_tabs(bytes) else {
        return Default::default();
    };
    let mut saved = Saved::default();
    let mut expansions = Vec::new();
    for (index, entry) in file.tabs.into_iter().enumerate() {
        let Some(tab) = entry.parsed() else { continue };
        saved.next = saved.next.max(tab.id.0.saturating_add(1));
        // A row an earlier build retired restores nothing and owns nothing.
        // A repeated ID is ambiguous even when one of its rows is unreadable,
        // so no row naming it restores; `saved.next` keeps it reserved.
        if index >= MAX_TABS
            || !tab.valid()
            || duplicates.contains(&tab.id)
            || tab.place == SavedPlace::Retired
        {
            continue;
        }
        if tab.has_rejected_tree() {
            expansions.push(Expansion {
                at: saved.tabs.len(),
                tab,
            });
        } else {
            saved.tabs.extend(tab.restore());
        }
    }
    // Read this list independently: a damaged proof envelope must not hide
    // a readable tab. Ignore the first two slots for positional saves too.
    #[derive(Deserialize)]
    struct Ownership {
        #[serde(rename = "tabs")]
        _tabs: IgnoredAny,
        #[serde(default, rename = "next")]
        _next: Option<IgnoredAny>,
        #[serde(default)]
        legacy_owners: Vec<SavedOwner>,
    }
    if let Ok(proofs) = serde_json::from_slice::<Ownership>(bytes) {
        saved.legacy_owners = validated_owners(&saved.tabs, &proofs.legacy_owners);
    }
    (saved, expansions)
}

/// Keep the first occurrence in tree order, stopping once this row cannot fit.
fn unique_leaves<'a>(root: &'a Node, ids: &mut Vec<&'a TerminalId>, limit: usize) -> Option<()> {
    match root {
        Node::Leaf(id) => {
            if !ids.contains(&id) {
                if ids.len() == limit {
                    return None;
                }
                ids.push(id);
            }
        }
        Node::Split { first, second, .. } => {
            unique_leaves(first, ids, limit)?;
            unique_leaves(second, ids, limit)?;
        }
    }
    Some(())
}

/// Count exactly what the state-file writer would emit, without building JSON.
struct ByteCount(u64);

impl io::Write for ByteCount {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0 += bytes.len() as u64;
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn json_bytes(value: &impl Serialize) -> u64 {
    let mut count = ByteCount(0);
    if serde_json::to_writer(&mut count, value).is_err() {
        // An unencodable value must never replace the last readable snapshot.
        return MAX_FILE_BYTES + 1;
    }
    count.0
}

// Charge each tab a separator byte. The first pays for the writer's final newline.
pub(super) fn tab_bytes(tab: &Tab) -> u64 {
    json_bytes(tab) + 1
}

fn envelope_bytes(next: u64, owners: &[LegacyOwner]) -> u64 {
    // Serializing an empty list reproduces the writer's own separators.
    #[derive(Serialize)]
    struct Envelope<'a> {
        tabs: &'a [Tab],
        next: u64,
        #[serde(skip_serializing_if = "Option::is_none")]
        legacy_owners: Option<&'a [LegacyOwner]>,
    }
    json_bytes(&Envelope {
        tabs: &[],
        next,
        legacy_owners: (!owners.is_empty()).then_some(owners),
    })
}

pub(super) fn fits(next: u64, owners: &[LegacyOwner], tab_bytes: u64) -> bool {
    // Even the empty list is followed by the writer's newline.
    envelope_bytes(next, owners) + tab_bytes.max(1) <= MAX_FILE_BYTES
}

impl SavedTab {
    /// Budget the whole row before inserting any tabs. A long saved name copied
    /// across panes can otherwise make the next snapshot too large to read.
    fn singles(
        mut self,
        room: usize,
        next: u64,
        owners: &[LegacyOwner],
        bytes: u64,
    ) -> Option<(Vec<Tab>, u64, u64)> {
        let SavedLocation::CoreTerminal {
            panes: SavedPanes::Rejected(root),
            observe,
            name,
        } = self.location.take()?
        else {
            return None;
        };
        let mut ids = Vec::new();
        unique_leaves(&root, &mut ids, room)?;
        let following = next.checked_add((ids.len() - 1) as u64)?;
        let available = bytes.checked_sub(envelope_bytes(following, owners))?;
        let mut used = 0;
        let mut singles = Vec::new();
        let base = self.with_location(None);
        for (id, terminal) in std::iter::once(base.id)
            .chain((next..following).map(TabId))
            .zip(ids)
        {
            let single = Tab {
                id,
                location: Some(Location::CoreTerminal {
                    panes: Panes::single(terminal.clone()),
                    observe,
                    name: name.clone(),
                }),
                ..base.clone()
            };
            used += tab_bytes(&single);
            if used > available {
                return None;
            }
            singles.push(single);
        }
        Some((singles, following, bytes - used))
    }
}

pub(super) fn expand(store: &mut super::Store, expansions: Vec<Expansion>) {
    if expansions.is_empty() {
        return;
    }
    let Some(mut bytes) = MAX_FILE_BYTES.checked_sub(store.tabs.iter().map(tab_bytes).sum()) else {
        return;
    };
    let mut inserted = 0;
    for Expansion { at, tab } in expansions {
        // A valid sibling or an earlier expansion already owns this original ID.
        if store.get(tab.id).is_some() {
            continue;
        }
        let room = MAX_TABS - store.tabs.len();
        if let Some((singles, following, remaining)) =
            tab.singles(room, store.next, &store.legacy_owners, bytes)
        {
            let index = at + inserted;
            inserted += singles.len();
            store.tabs.splice(index..index, singles);
            store.next = following;
            bytes = remaining;
        }
    }
}

fn bounded_path(text: &str) -> bool {
    !text.is_empty() && text.len() <= 4096 && !text.chars().any(char::is_control)
}

/// An old source tab's payload, which passed that tab's check.
#[derive(Deserialize)]
#[serde(try_from = "RawSourceFile")]
struct SourceFile;

#[derive(Deserialize)]
struct RawSourceFile {
    path: String,
    #[expect(dead_code, reason = "only its type is checked")]
    line: Option<u32>,
}

impl TryFrom<RawSourceFile> for SourceFile {
    type Error = Error;

    fn try_from(raw: RawSourceFile) -> Result<Self> {
        if !bounded_path(&raw.path) || !Path::new(&raw.path).is_absolute() {
            return Err(Error::InvalidBrowserTabs);
        }
        Ok(Self)
    }
}

/// The checkout an old Orchestrator tab saved: an absolute, bounded path
/// without control characters; a remote one is a POSIX path whatever this
/// machine's own convention.
#[derive(Deserialize)]
#[serde(try_from = "RawOrchestratorRepo")]
struct OrchestratorRepo;

#[derive(Deserialize)]
struct RawOrchestratorRepo {
    checkout: String,
}

impl TryFrom<RawOrchestratorRepo> for OrchestratorRepo {
    type Error = Error;

    fn try_from(raw: RawOrchestratorRepo) -> Result<Self> {
        let checkout = raw.checkout;
        if !bounded_path(&checkout)
            || !(checkout.starts_with('/') || Path::new(&checkout).is_absolute())
        {
            return Err(Error::InvalidBrowserTabs);
        }
        Ok(Self)
    }
}

/// The local checkout an old review tab saved; `repo_key` was the daemon's
/// Git common directory.
#[derive(Deserialize)]
#[serde(try_from = "RawReviewCheckout")]
struct ReviewCheckout;

#[derive(Deserialize)]
struct RawReviewCheckout {
    #[serde(default)]
    repo_key: Option<String>,
    branch: String,
    checkout: Option<String>,
}

impl TryFrom<RawReviewCheckout> for ReviewCheckout {
    type Error = Error;

    fn try_from(raw: RawReviewCheckout) -> Result<Self> {
        let path = |text: &str| bounded_path(text) && Path::new(text).is_absolute();
        let branch = !raw.branch.is_empty()
            && raw.branch.len() <= 1024
            && !raw.branch.chars().any(char::is_control);
        let named = raw.repo_key.is_some() || raw.checkout.is_some();
        if !named
            || raw.repo_key.as_deref().is_some_and(|key| !path(key))
            || !branch
            || raw.checkout.as_deref().is_some_and(|c| !path(c))
        {
            return Err(Error::InvalidBrowserTabs);
        }
        Ok(Self)
    }
}

/// A file inside a folder an old local page tab served. Only the folder's
/// own files were served, never a hidden one, and never from a folder
/// holding the home directory.
#[derive(Deserialize)]
#[serde(try_from = "RawLocalFile")]
struct LocalFile;

#[derive(Deserialize)]
struct RawLocalFile {
    root: PathBuf,
    /// Relative to `root`, `/`-separated.
    entry: String,
}

impl TryFrom<RawLocalFile> for LocalFile {
    type Error = Error;

    fn try_from(raw: RawLocalFile) -> Result<Self> {
        let home = spaceport_client::local_path::home_dir();
        if !servable(&raw.root, &raw.entry, home.as_deref()) {
            return Err(Error::InvalidBrowserTabs);
        }
        Ok(Self)
    }
}

/// Plain names only: no `..`, no hidden files or folders, nothing empty.
fn plain_component(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with('.')
        && !name.contains(['/', '\\', '\0'])
        && !name.chars().any(char::is_control)
}

fn servable(root: &Path, entry: &str, home: Option<&Path>) -> bool {
    let absolute = root.is_absolute()
        && root.components().all(|part| {
            matches!(
                part,
                Component::RootDir | Component::Prefix(_) | Component::Normal(_)
            )
        })
        && root
            .components()
            .any(|part| matches!(part, Component::Normal(_)));
    let normal = |part: Component<'_>| match part {
        Component::Normal(name) => name.to_str().is_some_and(|name| !name.starts_with('.')),
        _ => true,
    };
    // A folder holding the home directory would expose all of it.
    let exposes_home = home.is_some_and(|home| home.starts_with(root));
    absolute
        && !exposes_home
        && root.components().all(normal)
        && entry.split('/').all(plain_component)
}

#[cfg(test)]
mod tests;
