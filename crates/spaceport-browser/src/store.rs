// ABOUTME: Stores saved native tabs with exact runtime and workspace identities.
// ABOUTME: Preserves Core references while feature gates control their visibility.
//! Client-owned native tabs and the workspace each one belongs to.
//! Windows share tab references; the selected runtime owns their terminals.
use super::Location;
use crate::Error;
use gpui::{App, Global};
use serde::{Deserialize, Serialize};
use spaceport_panes::{Axis, Panes, TerminalId};
use spaceport_reorder::Beside;
use std::path::{Path, PathBuf};
use uuid::Uuid;

mod ending;
pub use ending::EndingAttempt;
pub(super) mod identities;
mod saved;

const MAX_TABS: usize = 256;
const MAX_FILE_BYTES: u64 = 1024 * 1024;
const MAX_TITLE_CHARS: usize = 200;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct TabId(u64);

#[cfg(any(test, feature = "test-support"))]
impl TabId {
    pub fn test(id: u64) -> Self {
        Self(id)
    }
}

/// An ID a control request names, as `tab list` printed it. Only ever
/// compared with the store's own IDs.
impl From<u64> for TabId {
    fn from(id: u64) -> Self {
        Self(id)
    }
}

impl From<TabId> for u64 {
    fn from(id: TabId) -> Self {
        id.0
    }
}

impl std::fmt::Display for TabId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

/// The daemon a workspace ID belongs to. IDs are only unique within one
/// daemon, so a local session and a saved host can both have a `w_1`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Scope {
    Legacy(String),
    Core(CoreScope),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum ScopeKind {
    Core,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CoreScope {
    kind: ScopeKind,
    hub_core_id: String,
    machine_id: Option<String>,
    document_name: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct CoreGroupKey {
    scope: CoreScope,
    group_id: Uuid,
}

fn valid_core_id(value: &str) -> bool {
    !value.trim().is_empty() && value.len() <= 128 && !value.chars().any(char::is_control)
}

impl CoreGroupKey {
    pub fn new(
        hub_core_id: &str,
        machine_id: Option<&str>,
        document_name: &str,
        group_id: Uuid,
    ) -> Option<Self> {
        let key = Self {
            scope: CoreScope {
                kind: ScopeKind::Core,
                hub_core_id: hub_core_id.to_owned(),
                machine_id: machine_id.map(str::to_owned),
                document_name: document_name.to_owned(),
            },
            group_id,
        };
        key.valid().then_some(key)
    }

    pub fn group_id(&self) -> Uuid {
        self.group_id
    }

    pub fn hub_core_id(&self) -> &str {
        &self.scope.hub_core_id
    }

    pub fn machine_id(&self) -> Option<&str> {
        self.scope.machine_id.as_deref()
    }

    pub fn document_name(&self) -> &str {
        &self.scope.document_name
    }

    pub fn parts(&self) -> (Scope, String) {
        (Scope::Core(self.scope.clone()), self.group_id.to_string())
    }

    fn valid(&self) -> bool {
        valid_core_id(&self.scope.hub_core_id)
            && self.scope.machine_id.as_deref().is_none_or(valid_core_id)
            && !self.scope.document_name.trim().is_empty()
            && self.scope.document_name.len() <= 128
            && !self.scope.document_name.chars().any(char::is_control)
            && !self.group_id.is_nil()
    }
}

impl Scope {
    /// A local daemon, named by the client socket the window connects to.
    pub fn local(client_socket: &Path) -> Self {
        Self::Legacy(format!("local:{}", client_socket.display()))
    }

    /// A saved SSH host, named by its catalog ID.
    pub fn endpoint(id: &str) -> Self {
        Self::Legacy(id.to_owned())
    }

    /// The scope as `tab list` reports a tab's host.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Legacy(id) => id,
            Self::Core(core) => core.machine_id.as_deref().unwrap_or(&core.hub_core_id),
        }
    }

    pub fn core_group(&self, workspace_id: &str) -> Option<CoreGroupKey> {
        let Self::Core(scope) = self else {
            return None;
        };
        let key = CoreGroupKey {
            scope: scope.clone(),
            group_id: Uuid::parse_str(workspace_id).ok()?,
        };
        key.valid().then_some(key)
    }

    pub fn valid_workspace(&self, workspace_id: &str) -> bool {
        match self {
            Self::Legacy(_) => !workspace_id.is_empty() && workspace_id.len() <= 256,
            Self::Core(_) => self
                .core_group(workspace_id)
                .is_some_and(|key| key.group_id.to_string() == workspace_id),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Tab {
    pub id: TabId,
    pub scope: Scope,
    pub workspace_id: String,
    /// `None` while a Core tab waits for its terminal reference.
    pub location: Option<Location>,
    /// The native content title, updated from terminal reports.
    pub title: String,
    /// The Herdr pane that opened the tab, when it has one.
    pub origin: Option<String>,
}

impl Tab {
    pub fn requires_core(&self) -> bool {
        matches!(self.scope, Scope::Core(_))
            || matches!(self.location, Some(Location::CoreTerminal { .. }))
    }

    pub fn core_group(&self) -> Option<CoreGroupKey> {
        self.scope.core_group(&self.workspace_id)
    }
}

/// The tabs as they are written, and as [`saved::parse`] restores them.
#[derive(Default, Serialize)]
struct Saved {
    tabs: Vec<Tab>,
    /// Preserve IDs of tabs removed by a later app version across saves.
    next: u64,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    legacy_owners: Vec<ending::LegacyOwner>,
}

/// Tests each entry against its original schema during partial recovery.
#[derive(Deserialize)]
#[serde(untagged)]
pub(super) enum SavedEntry<T> {
    // An array of small rejected values must not reserve a full tab per slot.
    Parsed(Box<T>),
    Rejected(serde::de::IgnoredAny),
}

impl<T> SavedEntry<T> {
    pub(super) fn parsed(self) -> Option<T> {
        match self {
            Self::Parsed(value) => Some(*value),
            Self::Rejected(serde::de::IgnoredAny) => None,
        }
    }
}

#[derive(Default)]
pub struct Store {
    /// One compact JSON length per tab, in store order. Only edited tabs need recounting.
    tab_bytes: Vec<u64>,
    tabs: Vec<Tab>,
    next: u64,
    pub(super) closed: super::closed::ClosedTabs,
    ending: Vec<ending::Ending>,
    legacy_owners: Vec<ending::LegacyOwner>,
    writer: Option<spaceport_state_file::Writer<Saved>>,
    quitting: bool,
    restoration_blocked: bool,
}

impl Global for Store {}

/// Page titles are untrusted: one line, bounded, and free of control and
/// bidirectional formatting characters that could disguise a tab.
fn clean_title(title: &str) -> String {
    spaceport_client::text::safe_text(title, MAX_TITLE_CHARS * 4)
        .chars()
        .take(MAX_TITLE_CHARS)
        .collect::<String>()
        .trim()
        .to_owned()
}

impl Store {
    #[cfg(any(test, feature = "test-support"))]
    pub fn restored_for_test(bytes: &[u8]) -> crate::Result<Self> {
        let saved = saved::parse(bytes)?;
        let tab_bytes = saved.tabs.iter().map(saved::tab_bytes).collect();
        Ok(Self {
            tab_bytes,
            tabs: saved.tabs,
            legacy_owners: saved.legacy_owners,
            next: saved.next,
            ..Self::default()
        })
    }

    /// Supplies an ambiguous in-memory target to test callers independently
    /// of the saved-file parser, which rejects duplicate IDs.
    #[cfg(feature = "test-support")]
    pub fn duplicate_tab_for_test(&mut self, tab: Tab) {
        self.tab_bytes.push(saved::tab_bytes(&tab));
        self.tabs.push(tab);
    }

    /// Restores tabs before GPUI starts. Both saved files can name tab IDs.
    pub fn load(path: Option<PathBuf>) -> Self {
        let mut store = Self::default();
        let Some(path) = path else { return store };
        let restored = store.restore_tabs(&path);
        if let Err(error) = restored {
            tracing::warn!(%error, "Cannot restore saved tab state; saving and new tabs are blocked");
            store.restoration_blocked = true;
            return store;
        }
        match spaceport_state_file::Writer::start("browser-tabs", path) {
            Ok(writer) => store.writer = Some(writer),
            Err(error) => tracing::warn!(%error, "Cannot start browser-tab worker"),
        }
        store
    }

    /// Restores both saved files, then counts each tab the writer would emit.
    fn restore_tabs(&mut self, path: &Path) -> crate::Result<()> {
        let restored = self.restore_saved(path);
        self.tab_bytes = self.tabs.iter().map(saved::tab_bytes).collect();
        restored
    }

    fn restore_saved(&mut self, path: &Path) -> crate::Result<()> {
        let mut expansions = Vec::new();
        if let Some(bytes) = spaceport_state_file::read(path, MAX_FILE_BYTES)? {
            match saved::parse(&bytes) {
                Ok(saved) => {
                    self.tabs = saved.tabs;
                    self.legacy_owners = saved.legacy_owners;
                    self.next = saved.next;
                }
                Err(error) => {
                    tracing::warn!(%error, "Cannot fully restore browser tabs");
                    let (saved, pending) = saved::recover(&bytes);
                    self.tabs = saved.tabs;
                    self.legacy_owners = saved.legacy_owners;
                    spaceport_state_file::preserve_rejected(path, &bytes)?;
                    self.next = saved.next.max(identities::tabs(&bytes)?);
                    expansions = pending;
                }
            }
        }
        let floor = super::layouts::reserved_next(&path.with_file_name("editor-groups.json"))?;
        self.next = self.next.max(floor);
        saved::expand(self, expansions);
        Ok(())
    }

    /// Checks whether a new tab can receive an ID before its caller starts a terminal.
    pub fn check_new_tab_id(&self) -> crate::Result<()> {
        self.following_tab_id().map(|_| ())
    }

    fn following_tab_id(&self) -> crate::Result<u64> {
        if self.restoration_blocked {
            return Err(Error::RestorationBlocked);
        }
        self.next.checked_add(1).ok_or(Error::TabIdsExhausted)
    }

    pub fn install(self, cx: &mut App) {
        cx.set_global(self);
        cx.on_app_quit(|cx| {
            let store = cx.global_mut::<Self>();
            store.quitting = true;
            let writer = store.writer.take();
            cx.background_executor().spawn(async move {
                if let Some(writer) = writer {
                    writer.finish();
                }
            })
        })
        .detach();
    }

    /// Runs `f` against the app's store, creating an unsaved one for
    /// fixtures that never installed it.
    pub fn update<R>(cx: &mut App, f: impl FnOnce(&mut Self) -> R) -> R {
        if !cx.has_global::<Self>() {
            cx.set_global(Self::default());
        }
        f(cx.global_mut::<Self>())
    }

    fn tab_index(&self, id: TabId) -> Option<usize> {
        self.tabs.iter().position(|tab| tab.id == id)
    }

    fn remove_tab(&mut self, index: usize) -> Tab {
        self.tab_bytes.remove(index);
        self.tabs.remove(index)
    }

    fn save_edited(&mut self, index: usize) {
        self.tab_bytes[index] = saved::tab_bytes(&self.tabs[index]);
        self.save();
    }

    fn save(&self) {
        if self.quitting {
            return;
        }
        if let Some(writer) = &self.writer {
            // The writer coalesces pending snapshots. Don't displace a readable
            // snapshot with an oversized edit, even if it hasn't reached disk yet.
            if !saved::fits(self.next, &self.legacy_owners, self.tab_bytes.iter().sum()) {
                tracing::warn!("Skipping browser-tab save: snapshot exceeds the file limit");
                return;
            }
            writer.save(self.saved());
        }
    }

    fn saved(&self) -> Saved {
        Saved {
            tabs: self.tabs.clone(),
            legacy_owners: self.legacy_owners.clone(),
            next: self.next,
        }
    }

    /// Every tab of every workspace, in the order they were opened.
    pub fn tabs(&self) -> impl Iterator<Item = &Tab> {
        self.tabs.iter()
    }

    pub fn get(&self, id: TabId) -> Option<&Tab> {
        self.tabs.iter().find(|tab| tab.id == id)
    }

    /// The one tab of `listed`'s workspace whose panes hold `terminal`, as a
    /// Go To row listed under another tab follows a pane it has moved to.
    /// `None` when no tab holds it, or more than one does, so a pane with two
    /// homes is refused rather than reached. A mirror only watches, so it
    /// never holds a pane to reach.
    pub fn holder(&self, listed: &Tab, terminal: &TerminalId) -> Option<TabId> {
        let mut holders = self
            .in_workspace(&listed.scope, &listed.workspace_id)
            .filter(|tab| {
                matches!(
                    &tab.location,
                    Some(Location::CoreTerminal { panes, observe: false, .. })
                        if panes.contains(terminal)
                )
            });
        let holder = holders.next()?.id;
        holders.next().is_none().then_some(holder)
    }

    /// The tab strip tabs of one workspace, in the order they were opened.
    pub fn in_workspace<'a>(
        &'a self,
        scope: &'a Scope,
        workspace_id: &'a str,
    ) -> impl Iterator<Item = &'a Tab> + 'a {
        self.tabs
            .iter()
            .filter(move |tab| &tab.scope == scope && tab.workspace_id == workspace_id)
    }

    pub fn in_core_group<'a>(
        &'a self,
        key: &'a CoreGroupKey,
    ) -> impl Iterator<Item = &'a Tab> + 'a {
        self.tabs
            .iter()
            .filter(move |tab| tab.core_group().as_ref() == Some(key))
    }

    /// Opens a tab when the store has room and can allocate an ID.
    pub fn open(
        &mut self,
        scope: Scope,
        workspace_id: &str,
        location: Option<Location>,
        origin: Option<String>,
    ) -> Option<TabId> {
        let title = location
            .as_ref()
            // i18n: data
            .map_or_else(|| "New Tab".to_owned(), Location::default_title);
        self.restore_tab(Tab {
            id: TabId(0),
            scope,
            workspace_id: workspace_id.to_owned(),
            location,
            title,
            origin,
        })
    }

    pub fn open_core(&mut self, key: &CoreGroupKey, location: Option<Location>) -> Option<TabId> {
        let (scope, workspace_id) = key.parts();
        self.open(scope, &workspace_id, location, None)
    }

    /// Opens a tab together with proof from the Core that ran the program.
    pub fn open_spawned(
        &mut self,
        scope: Scope,
        workspace: &str,
        terminal: &TerminalId,
        core: &str,
    ) -> Option<TabId> {
        let location = Location::CoreTerminal {
            panes: Panes::single(terminal.clone()),
            observe: false,
            name: None,
        };
        self.insert_tab(
            Tab {
                id: TabId(0),
                scope,
                workspace_id: workspace.to_owned(),
                title: location.default_title(),
                location: Some(location),
                origin: None,
            },
            Some((terminal, core)),
        )
    }

    pub(super) fn restore_tab(&mut self, tab: Tab) -> Option<TabId> {
        self.insert_tab(tab, None)
    }

    fn insert_tab(&mut self, mut tab: Tab, proof: Option<(&TerminalId, &str)>) -> Option<TabId> {
        if self.tabs.len() >= MAX_TABS {
            return None;
        }
        let following = self.following_tab_id().ok()?;
        let id = TabId(self.next);
        tab.id = id;
        let bytes = saved::tab_bytes(&tab);
        // Budget the snapshot this open would write, ownership included, before
        // it changes anything.
        let mut owners = self.legacy_owners.clone();
        owners.extend(ending::proven(&tab, proof));
        if !saved::fits(
            following,
            &owners,
            self.tab_bytes.iter().sum::<u64>() + bytes,
        ) {
            return None;
        }
        self.next = following;
        self.tab_bytes.push(bytes);
        ending::inserted(&mut self.ending, &mut self.legacy_owners, &tab, proof);
        self.tabs.push(tab);
        self.save();
        Some(id)
    }

    /// Moves a tab beside another; whether it moved. Workspaces list their
    /// tabs in store order, so landing beside one of the same workspace
    /// reorders that workspace's strip alone.
    pub fn move_tab(&mut self, id: TabId, beside: Beside<TabId>) -> bool {
        let (Beside::Before(anchor) | Beside::After(anchor)) = beside;
        if anchor == id {
            return false;
        }
        let Some(from) = self.tab_index(id) else {
            return false;
        };
        let tab = self.tabs.remove(from);
        let Some(at) = self.tab_index(anchor) else {
            self.tabs.insert(from, tab);
            return false;
        };
        let to = match beside {
            Beside::Before(_) => at,
            Beside::After(_) => at + 1,
        };
        self.tabs.insert(to, tab);
        if to == from {
            return false;
        }
        let bytes = self.tab_bytes.remove(from);
        self.tab_bytes.insert(to, bytes);
        self.save();
        true
    }

    /// Closes a tab. A herdr-core tab's terminals end with it, as a Herdr
    /// tab's panes do, so it cannot be reopened; a mirror only stops watching.
    pub fn close(&mut self, id: TabId) -> Option<Tab> {
        let index = self.tab_index(id)?;
        let tab = self.remove_tab(index);
        if matches!(tab.location, Some(Location::CoreTerminal { .. })) {
            self.queue_endings(&tab);
        } else {
            self.closed.push_page(tab.clone());
        }
        self.legacy_owners.retain(|owner| owner.tab != id);
        self.save();
        Some(tab)
    }

    /// Removes a tab without recording it as closed, as when its view moves
    /// into a detached window of its own.
    pub fn detach(&mut self, id: TabId) -> Option<Tab> {
        let index = self.tab_index(id)?;
        let tab = self.remove_tab(index);
        ending::withdraw(&mut self.ending, &self.legacy_owners, &tab);
        self.legacy_owners.retain(|owner| owner.tab != id);
        self.save();
        Some(tab)
    }

    /// Updates a native content reference or title. Returns whether it changed.
    pub fn visited(&mut self, id: TabId, location: Option<Location>, title: Option<&str>) -> bool {
        let Some(index) = self.tab_index(id) else {
            return false;
        };
        let tab = &mut self.tabs[index];
        let mut changed = false;
        if let Some(location) = location
            && tab.location.as_ref() != Some(&location)
        {
            self.legacy_owners.retain(|owner| owner.tab != id);
            tab.location = Some(location);
            ending::withdraw(&mut self.ending, &self.legacy_owners, tab);
            changed = true;
        }
        if let Some(title) = title.map(clean_title).filter(|title| !title.is_empty())
            && tab.title != title
        {
            tab.title = title;
            changed = true;
        }
        if changed {
            self.save_edited(index);
        }
        changed
    }

    /// A newly spawned pane brings its own Core identity.
    pub fn split_terminal(
        &mut self,
        id: TabId,
        at: &TerminalId,
        axis: Axis,
        new: &TerminalId,
        core: Option<&str>,
    ) -> Option<Result<(), spaceport_panes::Error>> {
        let index = self.tab_index(id)?;
        let tab = &mut self.tabs[index];
        let Some(Location::CoreTerminal { panes, .. }) = &mut tab.location else {
            return None;
        };
        let result = panes.split(at, axis, new.clone());
        if result.is_ok() {
            ending::inserted(
                &mut self.ending,
                &mut self.legacy_owners,
                tab,
                core.map(|core| (new, core)),
            );
            self.save_edited(index);
        }
        Some(result)
    }

    /// Validate both trees on copies. A failed move cannot publish a partial
    /// layout, transfer ownership or revoke an unrelated close.
    pub fn move_terminal(&mut self, from: TabId, terminal: &TerminalId, to: TabId) -> bool {
        let owner = self.terminal_core(from, terminal).map(str::to_owned);
        // A machine-scoped group holds its machine's own terminals, which only
        // that machine's name addresses; a group here would spell the pane as a
        // terminal of its own.
        if self
            .get(from)
            .is_some_and(|tab| ending::group_machine(tab).is_some())
        {
            return false;
        }
        let (Some(src), Some(dst)) = (self.tab_index(from), self.tab_index(to)) else {
            return false;
        };
        let Ok([source, target]) = self.tabs.get_disjoint_mut([src, dst]) else {
            return false;
        };
        if matches!(target.scope, Scope::Core(_))
            && target.core_group().is_none_or(|key| {
                key.machine_id().is_some() || owner.as_deref() != Some(key.hub_core_id())
            })
        {
            return false;
        }
        let (
            Some(Location::CoreTerminal {
                panes: left,
                observe: false,
                ..
            }),
            Some(Location::CoreTerminal {
                panes: right,
                observe: false,
                ..
            }),
        ) = (&mut source.location, &mut target.location)
        else {
            return false;
        };
        let mut remaining = left.clone();
        let mut combined = right.clone();
        if !remaining.remove(terminal)
            || combined
                .split(right.first(), Axis::Row, terminal.clone())
                .is_err()
        {
            return false;
        }
        *left = remaining;
        *right = combined;
        self.legacy_owners
            .retain(|entry| entry.tab != from || entry.terminal != *terminal);
        ending::inserted(
            &mut self.ending,
            &mut self.legacy_owners,
            target,
            owner.as_deref().map(|core| (terminal, core)),
        );
        // Both trees changed, so both counted lengths go with them.
        self.tab_bytes[src] = saved::tab_bytes(&self.tabs[src]);
        self.tab_bytes[dst] = saved::tab_bytes(&self.tabs[dst]);
        self.save();
        true
    }

    /// Changes a Core terminal tab's pane tree in place, and saves when the
    /// tree changed. Every window draws this one tree. `None` when `id` is
    /// not a Core terminal tab.
    pub fn edit_panes<R>(&mut self, id: TabId, edit: impl FnOnce(&mut Panes) -> R) -> Option<R> {
        let index = self.tab_index(id)?;
        let tab = &mut self.tabs[index];
        let Some(Location::CoreTerminal { panes, .. }) = &mut tab.location else {
            return None;
        };
        let before = panes.clone();
        let result = edit(panes);
        if *panes != before {
            self.legacy_owners
                .retain(|owner| owner.tab != id || panes.contains(&owner.terminal));
            ending::withdraw(&mut self.ending, &self.legacy_owners, tab);
            self.save_edited(index);
        }
        Some(result)
    }

    /// Names a Core terminal tab what `name` says, or clears its name with
    /// `None` so its program's title reads again, and saves. `None` when `id`
    /// is not a Core terminal tab.
    pub fn named(&mut self, id: TabId, name: Option<&str>) -> Option<bool> {
        let index = self.tab_index(id)?;
        let tab = &mut self.tabs[index];
        let Some(Location::CoreTerminal { name: kept, .. }) = &mut tab.location else {
            return None;
        };
        let name = name.map(clean_title).filter(|name| !name.is_empty());
        if *kept == name {
            return Some(false);
        }
        *kept = name;
        self.save_edited(index);
        Some(true)
    }

    /// Drops the tabs of workspaces the daemon closed.
    pub fn forget_workspaces(&mut self, scope: &Scope, closed: &[String]) -> bool {
        self.closed.forget_workspaces(scope, closed);
        let before = self.tabs.len();
        for index in (0..before).rev() {
            let tab = &self.tabs[index];
            if &tab.scope == scope && closed.contains(&tab.workspace_id) {
                self.remove_tab(index);
            }
        }
        let changed = self.tabs.len() != before;
        if changed {
            self.legacy_owners.retain(|owner| owner.valid(&self.tabs));
            self.save();
        }
        changed
    }

    /// Whether any tab belongs to one of `closed`, without claiming the
    /// store for writing, which would redraw every window.
    pub fn has_workspaces(&self, scope: &Scope, closed: &[String]) -> bool {
        self.closed.has_workspaces(scope, closed)
            || self
                .tabs
                .iter()
                .any(|tab| &tab.scope == scope && closed.contains(&tab.workspace_id))
    }
}

#[cfg(test)]
mod tests;
