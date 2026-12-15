// ABOUTME: Owns Core terminal presentation and worker coordination.
// ABOUTME: Refuses Core work when the application session has not opted in.
//! Terminals that herdr-core (Herdr 2) runs, shown as tabs in the window's
//! groups beside its Herdr tabs and pages. herdr-core streams raw output, so
//! the app emulates each one and paints it with the same painter as a Herdr
//! pane. A tab splits into panes the app lays out itself, drawn in the style
//! of the window's tab layout; any group can show one too, so terminals also
//! sit side by side across groups.
//!
//! Everything that waits runs off the UI thread: the hub connects (and may
//! start an installed core), each shown pane has a worker that owns its
//! `spaceport_backend::Terminal`, and terminal details are listed on a thread.
//! The window reads their mailboxes on its tick and renders the prepared
//! screens.

mod agents;
mod commands;
mod error;
mod fallback;
mod folder;
mod heal;
mod hub;
mod infos;
pub(crate) mod menu;
mod observation;
pub(crate) mod panes;

mod screen;
pub(crate) use screen::Graphics;
mod selection;
pub(crate) mod sidebar;
mod spawning;
mod split;
mod tabs;
mod view;
pub(crate) mod worker;
pub(crate) mod workspace_document;
mod workspace_ui;

#[cfg(test)]
pub(crate) fn set_document_for_test_as(
    cx: &mut App,
    core_id: &str,
    doc: spaceport_core_client::wire::Doc,
) {
    observation::set_document_for_test_as(cx, core_id, doc);
}

#[cfg(test)]
pub(crate) fn set_document_stale_for_test(cx: &mut App) {
    observation::set_document_stale_for_test(cx);
}

#[cfg(all(test, unix))]
pub(crate) fn set_terminals_for_test(cx: &mut App, terminals: Vec<TerminalInfo>) {
    observation::set_terminals_for_test(cx, terminals);
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests;

#[cfg(all(test, unix))]
pub(crate) use tests::scripted_core::connect as connect_backend_for_test;

pub(crate) use error::Error;
pub(crate) use hub::{Hub, Mismatch, Start, State};
pub(crate) use view::{CoreTerminalView, Look};

/// A terminal Core acknowledged and the app placed in its native tab.
#[derive(Debug)]
pub(crate) struct Created {
    pub(crate) tab: TabId,
    pub(crate) terminal: TerminalId,
}
/// Where a start's outcome arrives, once Core answers and the terminal is
/// placed. A dropped sender means the outcome is unknown.
pub(crate) type Receipt = std::sync::mpsc::Receiver<Result<Created, Error>>;
type Reporter = std::sync::mpsc::SyncSender<Result<Created, Error>>;

pub(crate) fn core_group_workspace<'a>(
    key: &CoreGroupKey,
    cx: &'a App,
) -> Option<&'a workspace_document::Workspace> {
    let projection = cx.try_global::<observation::Observation>()?.projection();
    if !projection.fresh() {
        return None;
    }
    if &projection.group_key(key.group_id())? != key {
        return None;
    }
    projection
        .document()?
        .value
        .workspaces()
        .iter()
        .find(|row| row.id == key.group_id())
}

pub(crate) fn install_observation(cx: &mut App) {
    observation::Observation::install(cx);
}

/// The catalog Core reported on the current connection, never a local SSH list.
pub(crate) fn machine_catalog(cx: &App) -> Option<&[spaceport_core_client::wire::MachineView]> {
    cx.try_global::<observation::Observation>()?
        .projection()
        .machines()
}

pub(crate) enum RemoteDocumentView<'a> {
    Loading,
    Ready(&'a [workspace_document::Workspace]),
    Stale,
    Failed(&'a observation::Error),
}

pub(crate) fn selected_remote_machine(cx: &App) -> Option<String> {
    cx.try_global::<observation::Observation>()?
        .selected_remote()
}

pub(crate) fn select_remote_machine(cx: &mut App, machine_id: &str) -> bool {
    cx.global_mut::<observation::Observation>()
        .select_remote(machine_id)
}

pub(crate) fn remote_document_status<'a>(
    cx: &'a App,
    machine_id: &str,
) -> Option<RemoteDocumentView<'a>> {
    Some(
        match cx
            .try_global::<observation::Observation>()?
            .remote_status(machine_id)?
        {
            observation::RemoteStatus::Loading => RemoteDocumentView::Loading,
            observation::RemoteStatus::Ready(document) => {
                RemoteDocumentView::Ready(document.value.workspaces())
            }
            observation::RemoteStatus::Stale => RemoteDocumentView::Stale,
            observation::RemoteStatus::Failed(error) => RemoteDocumentView::Failed(error),
        },
    )
}

pub(crate) fn machine_catalog_error(cx: &App) -> Option<&observation::Error> {
    cx.try_global::<observation::Observation>()?
        .projection()
        .machine_error()
}

pub(crate) fn machine_catalog_started(cx: &App) -> bool {
    cx.try_global::<observation::Observation>()
        .is_some_and(|observation| observation.projection().started())
}

pub(crate) fn machine_catalog_epoch(cx: &App) -> Option<u64> {
    let projection = cx.try_global::<observation::Observation>()?.projection();
    projection.started().then(|| projection.epoch())
}

pub(crate) fn machine_catalog_fresh(cx: &App) -> bool {
    cx.try_global::<observation::Observation>()
        .is_some_and(|observation| observation.projection().fresh())
}

pub(crate) fn machine_catalog_stale(cx: &App) -> bool {
    cx.try_global::<observation::Observation>()
        .is_some_and(|observation| observation.projection().stale())
}

/// A stable class for control output; Core's arbitrary error text is not echoed.
pub(crate) fn machine_catalog_error_code(cx: &App) -> Option<&'static str> {
    let error = machine_catalog_error(cx)?;
    Some(match error {
        observation::Error::Core(spaceport_core_client::Error::Refused { .. }) => "refused",
        observation::Error::Core(spaceport_core_client::Error::Timeout(_)) => "timeout",
        observation::Error::Core(spaceport_core_client::Error::Lost) => "disconnected",
        observation::Error::Core(spaceport_core_client::Error::Unsupported(_)) => "unsupported",
        observation::Error::Core(
            spaceport_core_client::Error::Frame(_)
            | spaceport_core_client::Error::Invalid(..)
            | spaceport_core_client::Error::Json(_)
            | spaceport_core_client::Error::Protocol(_),
        ) => "invalid_response",
        _ => "failed",
    })
}

#[cfg(test)]
pub(crate) fn set_machine_catalog_for_test(
    cx: &mut App,
    machines: Option<Vec<spaceport_core_client::wire::MachineView>>,
) {
    observation::set_machines_for_test(cx, machines);
}

#[cfg(test)]
pub(crate) fn set_remote_document_for_test(
    cx: &mut App,
    machine_id: &str,
    doc: spaceport_core_client::wire::Doc,
) {
    observation::set_remote_document_for_test(cx, machine_id, doc);
}

#[cfg(test)]
pub(crate) fn set_selected_remote_machine_state_for_test(
    cx: &mut App,
    machine_id: &str,
    state: &str,
) {
    observation::set_selected_remote_machine_state_for_test(cx, machine_id, state);
}

#[cfg(test)]
pub(crate) fn set_machine_catalog_error_for_test(
    cx: &mut App,
    error: spaceport_core_client::Error,
) {
    observation::set_machine_error_for_test(cx, error);
}

#[cfg(test)]
pub(crate) fn set_machine_catalog_pending_for_test(cx: &mut App) {
    observation::set_machine_catalog_pending_for_test(cx);
}

use crate::{
    SpaceportWindow,
    browser::{CoreGroupKey, Location, Scope, Store, TabId},
    i18n::{Localize, fl},
    window::Flash,
};
use gpui::{prelude::*, *};
use spaceport_backend::{Spawn, TerminalId, TerminalInfo};
use spaceport_client::ConnectTarget;
use spaceport_panes::{Axis, Panes};
use std::collections::HashMap;

/// What a terminal being started is for.
#[derive(Clone, Debug)]
pub(crate) enum Purpose {
    /// A new tab in a workspace.
    Tab { scope: Scope, workspace: String },
    /// A new pane beside `at` in a tab.
    Split {
        tab: TabId,
        at: TerminalId,
        axis: Axis,
    },
}

/// What one window keeps of a tab's panes: the one in use and the one that
/// fills the tab. The tree itself, and whether the tab only watches, belong
/// to the app's tab [`Store`], which every window reads and edits.
#[derive(Debug)]
struct TabPanes {
    /// The pane keys go to while the tab has focus.
    active: TerminalId,
    /// How far the zoomed pane has grown over the tab; it shrinks back to
    /// its place when unzoomed.
    zoom: crate::motion::Toggle,
    /// The pane filling the tab, the rest hidden behind it, kept while it
    /// shrinks back.
    zoomed: Option<TerminalId>,
}

impl TabPanes {
    fn new(active: TerminalId) -> Self {
        Self {
            active,
            zoom: crate::motion::Toggle::default(),
            zoomed: None,
        }
    }

    /// Lets go of a pane that left `panes`, as when another window closed
    /// it: the first pane is in use then, and nothing fills the tab.
    fn follow(&mut self, panes: &Panes) {
        if !panes.contains(&self.active) {
            self.active = panes.first().clone();
        }
        if self
            .zoomed
            .as_ref()
            .is_some_and(|zoomed| !panes.contains(zoomed))
        {
            self.zoomed = None;
            self.zoom = crate::motion::Toggle::default();
        }
    }

    /// Zooms `terminal`, or unzooms, animating from where the zoom is now.
    fn set_zoom(&mut self, terminal: Option<TerminalId>) {
        let now = crate::motion::now();
        match terminal {
            Some(terminal) => {
                self.zoomed = Some(terminal);
                self.zoom.set(true, now, false);
            }
            None => self.zoom.set(false, now, false),
        }
    }

    /// The zoomed pane while it shows, and how much of the tab it fills.
    fn zoom_at(&self, now: std::time::Instant) -> Option<(&TerminalId, f32)> {
        let zoomed = self.zoomed.as_ref()?;
        (self.zoom.is_open() || self.zoom.moving(now)).then(|| (zoomed, self.zoom.shown(now)))
    }
}

/// `tab`'s pane tree and whether it only watches, as the app's store holds
/// them.
fn layout(tab: TabId, cx: &App) -> Option<(&Panes, bool)> {
    match &cx.try_global::<Store>()?.get(tab)?.location {
        Some(Location::CoreTerminal { panes, observe, .. }) => Some((panes, *observe)),
        _ => None,
    }
}

/// The window's herdr-core state.
#[derive(Default)]
pub(crate) struct CoreTerminals {
    /// A split's line being dragged and where it is held. The store takes
    /// the share once the drag ends, so a drag saves once.
    dragging: Option<(split::SplitDrag, spaceport_panes::Share)>,
    /// The shell shown when no Herdr 1 is installed.
    fallback: fallback::Fallback,
    /// A shown tab whose active pane should take the keyboard once its view
    /// exists.
    focus_wanted: Option<TabId>,
    pub(crate) hub: Hub,
    infos: infos::Infos,
    /// How the views draw now, to tell when the window's look changed.
    look: Option<Look>,
    spawning: spawning::Spawning,
    tabs: HashMap<TabId, TabPanes>,
    views: HashMap<(TabId, TerminalId), Entity<CoreTerminalView>>,
    workspace_ui: workspace_ui::State,
}

impl CoreTerminals {
    pub(crate) fn new(enabled: bool) -> Self {
        Self {
            hub: Hub::new(enabled),
            ..Self::default()
        }
    }

    /// Every view on screen: the tabs' panes and the stand-in shell.
    fn shown(&self) -> impl Iterator<Item = &Entity<CoreTerminalView>> {
        let fallback = self.fallback.shown().map(|shell| &shell.view);
        self.views.values().chain(fallback)
    }

    /// The herdr-core group this window shows, or none for a legacy
    /// workspace.
    pub(crate) fn selected_group(&self) -> Option<&CoreGroupKey> {
        self.workspace_ui.selected_group.as_ref()
    }

    /// Whether any shown terminal has output the window has not drawn.
    pub(crate) fn updated(&self, cx: &App) -> bool {
        self.shown().any(|view| view.read(cx).changed())
    }

    /// Whether a herdr-core terminal holds the keyboard.
    pub(crate) fn focused(&self, window: &Window, cx: &App) -> bool {
        self.shown()
            .any(|view| view.read(cx).focus_handle().contains_focused(window, cx))
    }

    /// The pane in use and the tree of a tab this window shows and drives;
    /// a mirror only watches.
    fn driven<'a>(&'a self, tab: TabId, cx: &'a App) -> Option<(&'a TerminalId, &'a Panes)> {
        let shown = self.tabs.get(&tab)?;
        let (panes, observe) = layout(tab, cx)?;
        // Another window may have closed the pane since this one's last tick.
        let active = match panes.contains(&shown.active) {
            true => &shown.active,
            false => panes.first(),
        };
        (!observe).then_some((active, panes))
    }

    /// What herdr-core reports of every pane this window drives, which a chat
    /// may be drawn over: a chat running in the stand-in shell — no tab, so
    /// not in any tab's panes — is found through them. A mirror only watches.
    pub(crate) fn chat_terminals<'a>(
        &'a self,
        cx: &'a App,
    ) -> impl Iterator<Item = &'a TerminalInfo> + 'a {
        self.panes(cx)
            .filter(|pane| pane.drives)
            .filter_map(|pane| pane.info)
    }

    /// The pane a new chat in `tab` opens beside: the one in use, in a tab
    /// that drives its terminals.
    pub(crate) fn chat_split_at(&self, tab: TabId, cx: &App) -> Option<TerminalId> {
        self.driven(tab, cx).map(|(active, _)| active.clone())
    }

    /// Shows a new tab of `panes`, a mirror when `observe`, with what
    /// herdr-core reports of `infos`, as a restored tab and a finished list
    /// would.
    #[cfg(test)]
    #[allow(clippy::unwrap_used)]
    pub(crate) fn show_for_test(
        &mut self,
        panes: Panes,
        observe: bool,
        infos: Vec<TerminalInfo>,
        cx: &mut App,
    ) -> TabId {
        let active = panes.first().clone();
        let location = Location::CoreTerminal {
            panes,
            observe,
            name: None,
        };
        let tab = Store::update(cx, |store| {
            store.open(Scope::endpoint("test"), "w", Some(location), None)
        })
        .unwrap();
        self.tabs.insert(tab, TabPanes::new(active));
        for info in infos {
            self.infos.insert(info);
        }
        tab
    }

    /// Adopts `tab` the way a tick that found it in the strip does, and takes
    /// what herdr-core reports of its panes, for a test that opened the tab in
    /// the workspace key the window shows.
    #[cfg(test)]
    pub(crate) fn adopt_for_test(&mut self, tab: TabId, panes: &Panes, infos: Vec<TerminalInfo>) {
        self.tabs
            .entry(tab)
            .or_insert_with(|| TabPanes::new(panes.first().clone()));
        for info in infos {
            self.infos.insert(info);
        }
    }

    /// The pane in use in `tab`, for a test that checks which pane a click
    /// showed. Unix-only with its one caller: the headless core-agent test
    /// joins the hub, whose pattern is unix-gated.
    #[cfg(all(test, unix))]
    pub(crate) fn active_pane(&self, tab: TabId) -> Option<&TerminalId> {
        self.tabs.get(&tab).map(|shown| &shown.active)
    }

    /// Whether `tab` is a herdr-core tab that drives its terminals, not a
    /// mirror that only watches.
    pub(crate) fn drives(&self, tab: TabId, cx: &App) -> bool {
        self.driven(tab, cx).is_some()
    }

    /// Makes `terminal` the pane in use in `tab`; whether that changed.
    pub(crate) fn set_active(&mut self, tab: TabId, terminal: TerminalId, cx: &App) -> bool {
        let Some(shown) = self.tabs.get_mut(&tab) else {
            return false;
        };
        let held = layout(tab, cx).is_some_and(|(panes, _)| panes.contains(&terminal));
        if shown.active == terminal || !held {
            return false;
        }
        shown.active = terminal;
        true
    }

    /// The tab whose panes hold `terminal`, among tabs that drive them.
    pub(crate) fn tab_of(&self, terminal: &TerminalId, cx: &App) -> Option<TabId> {
        self.tabs.keys().copied().find(|tab| {
            self.driven(*tab, cx)
                .is_some_and(|(_, panes)| panes.contains(terminal))
        })
    }

    /// The tab and pane whose view holds the keyboard.
    pub(crate) fn focused_pane(&self, window: &Window, cx: &App) -> Option<(TabId, TerminalId)> {
        self.views
            .iter()
            .find(|(_, view)| view.read(cx).focus_handle().is_focused(window))
            .map(|(key, _)| key.clone())
    }
}

impl SpaceportWindow {
    pub(crate) fn core_enabled(&self) -> bool {
        self.core_terminals.hub.enabled()
    }

    /// Whether a new tab runs in herdr-core. The window's core is on this
    /// computer, so a tab on another host stays with that host's Herdr, where
    /// its shell starts on the host and in the workspace's folder.
    pub(crate) fn new_tabs_use_core(&self) -> bool {
        self.core_enabled()
            && (self.selected_core_group().is_some()
                || (self.config.herdr_2_terminals && !self.selected_is_remote()))
    }

    /// The `new_core_terminal` command: starts a shell in herdr-core and
    /// shows it in a tab of the focused workspace. With no core running, the
    /// separately installed `herdr-core` starts. Refused on another
    /// host, where the shell would run on this computer instead.
    pub(crate) fn new_core_terminal(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.core_enabled() {
            self.show_flash(Flash::warning(crate::core_feature::disabled_message()), cx);
            return;
        }
        if self.selected_core_group().is_none() && self.selected_is_remote() {
            self.show_flash(Flash::warning(fl!("core-terminals-local-only")), cx);
            return;
        }
        let Some((scope, workspace)) = self.active_browser_key(cx) else {
            self.show_flash(Flash::warning(fl!("core-terminals-open-workspace")), cx);
            return;
        };
        if let Some(key) = self.selected_core_group() {
            match self.core_terminals.hub.backend_for(key.hub_core_id()) {
                Ok(_) => {}
                // A group's terminal starts only on its own live Core; a
                // window not joined yet does not join from here.
                Err(Mismatch::Absent | Mismatch::Lost | Mismatch::Other) => {
                    self.show_flash(Flash::warning(fl!("core-workspace-stale")), cx);
                    return;
                }
            }
        }
        self.dismiss_menu(window, cx);
        if let Err(error) =
            self.start_core_program(Purpose::Tab { scope, workspace }, Spawn::default(), cx)
        {
            self.show_flash(Flash::warning(error.localize()), cx);
        }
    }

    /// Starts `spawn` in herdr-core for `purpose`, once the hub connects.
    pub(crate) fn start_core_program(
        &mut self,
        purpose: Purpose,
        mut spawn: Spawn,
        cx: &App,
    ) -> crate::Result<Receipt> {
        if !self.core_enabled() {
            return Err(crate::Error::StaleWorkspace);
        }
        if matches!(&purpose, Purpose::Tab { .. })
            && let Some(store) = cx.try_global::<Store>()
        {
            store.check_new_tab_id()?;
        }
        let mut core_id = self
            .core_terminals
            .hub
            .backend()
            .map(|backend| backend.core().hello().core.id.clone());
        if let Purpose::Split { tab, at, .. } = &purpose {
            let Some(tab) = cx.try_global::<Store>().and_then(|store| store.get(*tab)) else {
                return Err(crate::Error::StaleWorkspace);
            };
            if matches!(tab.scope, Scope::Core(_)) {
                core_id = tab
                    .scope
                    .core_group(&tab.workspace_id)
                    .map(|key| key.hub_core_id().to_owned());
            }
            let Some(expected) = core_id.as_deref() else {
                return Err(crate::Error::StaleWorkspace);
            };
            if self
                .core_terminals
                .hub
                .backend()
                .is_some_and(|backend| backend.core().hello().core.id.as_str() != expected)
            {
                return Err(crate::Error::StaleWorkspace);
            }
            if !matches!(tab.scope, Scope::Core(_)) {
                // A ready hub alone cannot identify an unscoped restored terminal or chat.
                let current =
                    cx.try_global::<observation::Observation>()
                        .is_some_and(|observation| {
                            let projection = observation.projection();
                            projection.observes(expected, at.as_str())
                                && projection
                                    .terminals()
                                    .iter()
                                    .find(|info| &info.id == at)
                                    .is_some_and(|info| self.core_chat_matches_terminal(info))
                        });
                if !current {
                    return Err(crate::Error::StaleWorkspace);
                }
            }
        }
        self.give_core_folder(&purpose, &mut spawn, cx);
        let (report, receipt) = std::sync::mpsc::sync_channel(1);
        let queued = self
            .core_terminals
            .spawning
            .transition(spawning::Event::Queue(
                purpose,
                Box::new(spawn),
                core_id,
                Some(report),
            ));
        if !matches!(queued, spawning::Outcome::Accepted) {
            return Err(crate::Error::ConnectionBusy);
        }
        self.core_terminals.hub.connect(Start::IfMissing);
        self.start_core_shell();
        Ok(receipt)
    }

    /// Submits the oldest queued request once the hub is ready.
    fn start_core_shell(&mut self) -> bool {
        let terminals = &mut self.core_terminals;
        let Some(backend) = terminals.hub.backend() else {
            return false;
        };
        matches!(
            terminals.spawning.transition(spawning::Event::Start(
                backend,
                &terminals.infos,
                heal::spawn_worker
            )),
            spawning::Outcome::Stale
        )
    }

    /// Runs every window tick: joins Core for local metadata and restored tabs,
    /// places a started terminal, gives each shown pane its view, and takes new screens.
    pub(crate) fn poll_core_terminals(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.core_enabled() {
            return;
        }
        if self.selected_core_group().is_some()
            || self.endpoints.iter().any(|endpoint| {
                endpoint.id == crate::endpoint::LOCAL
                    && matches!(endpoint.connection.target, ConnectTarget::Local)
            })
        {
            // A selected Core group has its own exact hub identity. A plain
            // local window may also read an already-running Core's metadata.
            // Joining cannot start a runtime or change the legacy endpoint.
            self.core_terminals.hub.connect(Start::Join);
        }
        let connected = self.core_terminals.hub.backend().is_some();
        if self.core_terminals.hub.poll() {
            // A lost connection ended every pane's worker. Their views go, so
            // the next sync joins the core again and attaches each terminal
            // anew; nothing is started or replayed. A pane that held the
            // keyboard has its tab take it back once the new view is there.
            if connected && self.core_terminals.hub.backend().is_none() {
                if let Some((tab, _)) = self.core_terminals.focused_pane(window, cx) {
                    self.core_terminals.focus_wanted = Some(tab);
                }
                self.core_terminals.views.clear();
                // A shown shell lost its worker too. A pending start may
                // still deliver a repaired connection.
                if matches!(self.core_terminals.fallback, fallback::Fallback::Shown(_)) {
                    self.core_terminals.fallback = fallback::Fallback::Off;
                }
            }
            if let State::Unavailable { error, .. } = self.core_terminals.hub.state()
                && matches!(
                    self.core_terminals
                        .spawning
                        .transition(spawning::Event::Unavailable),
                    spawning::Outcome::Cleared
                )
            {
                let reason = error.to_string();
                self.show_flash(
                    Flash::warning(fl!("core-terminals-unavailable", reason = reason)),
                    cx,
                );
            }
            if self.start_core_shell() {
                self.show_flash(Flash::warning(fl!("core-workspace-stale")), cx);
            }
            cx.notify();
        }
        self.place_started_core_terminal(window, cx);
        // A tab closed in any window ends its own terminals; a mirror's, or
        // one another tab still types into, runs on.
        self.end_closed_core_terminals(cx);
        // A pane another window closed takes its view with it; the tab's
        // pane in use gets the keyboard it held, unless something newer, an
        // open dialog or menu, holds it.
        self.reveal_closed_core_pane(window, cx);
        if let Some(tab) = self.core_terminals.focus_wanted
            && self.core_pane_view(tab).is_some()
        {
            // Focus the user gave something else while the pane waited, such
            // as a picker's search field, is newer than the wish: keep it.
            if !self.group_shows_page(tab, cx) {
                self.core_terminals.focus_wanted = None;
            } else if keyboard_free(window.focused(cx).as_ref(), &self.focus) {
                self.focus_core_terminal(tab, window, cx);
            } else {
                self.core_terminals.focus_wanted = None;
            }
        }
        self.poll_core_fallback(window, cx);
        self.refresh_core_looks(cx);
        if let Some(view) = self.core_fallback_view() {
            view.update(cx, |view, cx| view.poll(cx));
        }
        self.poll_core_panes(window, cx);
        // One app-wide subscription supplies the chrome in every window.
        if !cx.has_global::<observation::Observation>() {
            cx.set_global(observation::Observation::default());
        }
        let backend = self.core_terminals.hub.backend().cloned();
        let observation = cx.global_mut::<observation::Observation>();
        let before = observation.projection().revision();
        observation.poll();
        if let Some(backend) = backend {
            observation.ensure(backend);
        }
        let projection = observation.projection();
        let info_changed = self.core_terminals.infos.sync(
            projection.revision(),
            projection.terminals(),
            projection.fresh(),
        );
        let changed = before != projection.revision() || info_changed;
        if changed {
            cx.notify();
        }
        self.clear_stale_core_group(cx);
        self.poll_core_workspace_edit(window, cx);
        if !cx.has_active_drag() {
            self.drop_core_split(cx);
        }
        // A zoom in motion draws a frame each tick until it lands.
        let now = crate::motion::now();
        if self
            .core_terminals
            .tabs
            .values()
            .any(|tab| tab.zoom.moving(now))
        {
            cx.notify();
        }
    }

    fn place_started_core_terminal(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.finish_started_core_terminal(window, cx);
        if self.start_core_shell() {
            self.show_flash(Flash::warning(fl!("core-workspace-stale")), cx);
        }
    }

    fn finish_started_core_terminal(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let spawning::Outcome::Finished(core, purpose, outcome, report) = self
            .core_terminals
            .spawning
            .transition(spawning::Event::Poll)
        else {
            return;
        };
        let spawning::Spawned { replaced, result } = *outcome;
        // The start restarted this computer's core, or found it restarted: the
        // window's link to the old one is gone, so take the start's link to the
        // new one before placing or reporting the terminal through it. That
        // link's core is the one that ran this start, whatever the link before
        // it named.
        let repaired = replaced.is_some();
        if let Some(backend) = replaced {
            self.adopt_local_core(backend, window, cx);
        }
        let info = match result {
            Ok(info) => info,
            Err(error) => {
                let reason = error.to_string();
                self.show_flash(
                    Flash::warning(fl!("core-terminals-start-failed", reason = reason)),
                    cx,
                );
                if let Some(report) = report {
                    let _ = report.try_send(Err(error));
                }
                return;
            }
        };
        // Only the Core that ran the request can show its new terminal: once
        // the window has joined another Core, or holds no Core connection,
        // the terminal cannot be placed here, and a receipt naming it would
        // claim a tab this window does not have. Dropping the report leaves
        // the outcome unknown.
        if !repaired
            && matches!(
                self.core_terminals.hub.backend_for(&core),
                Err(Mismatch::Absent | Mismatch::Other)
            )
        {
            self.show_flash(Flash::warning(fl!("core-workspace-stale")), cx);
            return;
        }
        // Known at once, so a chat it labels attaches without waiting
        // for the next list.
        let info = self.core_terminals.infos.insert(info);
        let terminal = info.id.clone();
        let placed = match purpose {
            Purpose::Tab { scope, workspace } => {
                let location = Location::CoreTerminal {
                    panes: Panes::single(info.id),
                    observe: false,
                    name: None,
                };
                let opened = Store::update(cx, |store| {
                    store.open(scope, &workspace, Some(location), None)
                });
                match opened {
                    Some(id) => {
                        self.sync_core_views(cx);
                        self.show_browser_tab(id, window, cx);
                    }
                    None => self.show_flash(
                        crate::browser::tab_open_failure(cx, fl!("core-terminals-too-many-tabs")),
                        cx,
                    ),
                }
                opened
            }
            Purpose::Split { tab, at, axis } => self
                .place_split(tab, &at, axis, info.id, window, cx)
                .then_some(tab),
        };
        if let Some(report) = report {
            let outcome = placed
                .map(|tab| Created {
                    tab,
                    terminal: terminal.clone(),
                })
                .ok_or(Error::ViewMissing(terminal));
            let _ = report.try_send(outcome);
        }
        cx.notify();
    }

    /// Gives the tab whose pane another window closed the keyboard that pane
    /// held, so the tab's pane in use has it instead. The view that went is
    /// the only thing a reveal may take it from, so this reaches past
    /// [`Self::focus_core_terminal`].
    fn reveal_closed_core_pane(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let orphaned = self.orphaned_core_tab(window, cx);
        self.sync_core_views(cx);
        let Some((tab, gone)) = orphaned else {
            return;
        };
        if reveal_allowed(window.focused(cx).as_ref(), &self.focus, &gone) {
            self.take_core_keyboard(tab, window, cx);
        }
    }

    /// The tab showing a pane another window closed, with the focus handle of
    /// the view that goes with it.
    fn orphaned_core_tab(&self, window: &Window, cx: &App) -> Option<(TabId, FocusHandle)> {
        let (tab, pane) = self
            .core_terminals
            .focused_pane(window, cx)
            .filter(|(tab, pane)| {
                layout(*tab, cx).is_some_and(|(panes, _)| !panes.contains(pane))
            })?;
        let gone = self
            .core_terminals
            .views
            .get(&(tab, pane))?
            .read(cx)
            .focus_handle();
        Some((tab, gone.clone()))
    }

    /// Gives a herdr-core tab's active pane the keyboard as the tab is
    /// shown, or as soon as its view exists for a restored tab still waiting
    /// on the hub. An open menu or dialog keeps the keyboard it was given,
    /// whoever asks: what the person is typing into is newer than any reveal.
    /// Everything else the window draws — Herdr 1's terminal, a page's address
    /// field, a chat — is their own road to this tab, and gives way.
    pub(crate) fn focus_core_terminal(&mut self, tab: TabId, window: &mut Window, cx: &mut App) {
        if self.menu.page.is_some() || self.menu.application.is_some() {
            return;
        }
        self.take_core_keyboard(tab, window, cx);
    }

    /// Focuses `tab`'s pane in use, or the chat drawn over it, with no other
    /// claim on the keyboard checked.
    fn take_core_keyboard(&mut self, tab: TabId, window: &mut Window, cx: &mut App) {
        self.core_terminals.focus_wanted = None;
        // A pane drawn as a chat gives its chat the keyboard.
        let chat = self
            .core_terminals
            .tabs
            .get(&tab)
            .and_then(|shown| self.core_chat_focus(tab, &shown.active, window, cx));
        if let Some(focus) = chat {
            window.focus(&focus, cx);
            return;
        }
        match self.core_pane_view(tab) {
            Some(view) => window.focus(&view.read(cx).focus_handle().clone(), cx),
            None => self.core_terminals.focus_wanted = Some(tab),
        }
    }

    /// The view of `tab`'s active pane.
    fn core_pane_view(&self, tab: TabId) -> Option<&Entity<CoreTerminalView>> {
        let active = &self.core_terminals.tabs.get(&tab)?.active;
        self.core_terminals.views.get(&(tab, active.clone()))
    }

    /// How the window draws terminals, for its herdr-core views.
    pub(crate) fn core_look(&self) -> Look {
        Look {
            background: self.fill().base(self.terminal_theme().background),
            cell_height: self.config.terminal.line_height(),
            cell_width: self.cell_width,
            font: crate::config::font_for(&self.config.terminal),
            ground: self.ground(),
            option_as_alt: self.config.option_as_alt,
            padding: self.config.terminal_padding,
        }
    }

    /// Gives `tab`'s pane `terminal` a view, as its first draw would.
    #[cfg(test)]
    pub(crate) fn draw_core_view_for_test(
        &mut self,
        tab: TabId,
        terminal: TerminalId,
        cx: &mut Context<Self>,
    ) {
        let (look, painter) = (self.core_look(), self.painter.clone());
        let id = terminal.clone();
        let view = cx.new(|cx| {
            CoreTerminalView::new(id, worker::Link::for_test(), look, painter, false, cx)
        });
        self.core_terminals.views.insert((tab, terminal), view);
    }

    /// Keeps every view drawing as the window does after a font, theme, or
    /// option change.
    fn refresh_core_looks(&mut self, cx: &mut Context<Self>) {
        if self.core_terminals.shown().next().is_none() {
            return;
        }
        let look = self.core_look();
        if self.core_terminals.look.as_ref() == Some(&look) {
            return;
        }
        let views: Vec<Entity<CoreTerminalView>> = self.core_terminals.shown().cloned().collect();
        for view in views {
            view.update(cx, |view, cx| view.set_look(look.clone(), cx));
        }
        self.core_terminals.look = Some(look);
    }
}

/// Whether a pane waiting for the keyboard may take it: nothing holds it, or
/// only the window itself does.
fn keyboard_free(focused: Option<&FocusHandle>, window: &FocusHandle) -> bool {
    focused.is_none_or(|focused| focused == window)
}

/// Whether a tab's pane in use may take the keyboard a pane another window
/// closed held: nothing newer holds it, or only the view that went.
fn reveal_allowed(focused: Option<&FocusHandle>, window: &FocusHandle, gone: &FocusHandle) -> bool {
    keyboard_free(focused, window) || focused == Some(gone)
}

fn purpose_matches_core(purpose: &Purpose, actual_core_id: &str) -> bool {
    let Purpose::Tab { scope, workspace } = purpose else {
        return true;
    };
    let Scope::Core(_) = scope else {
        return true;
    };
    let Some(key) = scope.core_group(workspace) else {
        return false;
    };
    CoreGroupKey::new(
        actual_core_id,
        None,
        workspace_document::NAME,
        key.group_id(),
    )
    .as_ref()
        == Some(&key)
}
