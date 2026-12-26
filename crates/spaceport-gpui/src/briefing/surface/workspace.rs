// ABOUTME: Pins an app-owned Briefing before the focused workspace's numbered tabs.
// ABOUTME: Keeps each visit and scroll position local to one live workspace.
use super::*;
use crate::browser::Slot;
use spaceport_client::protocol::{ClientShellAgent, ClientShellSnapshot};
use spaceport_client::{ConnectTarget, briefing_roster::Attachment, session_key::Place};
use spaceport_settings::AgentEntry;
use std::sync::Arc;

// Metadata may arrive before the terminal frame. Match its agent, pane and
// tab before showing a task, then check the displayed snapshot before focus.
fn task_agent<'a>(
    snapshot: &'a ClientShellSnapshot,
    workspace: &str,
    pane: &str,
) -> Option<&'a ClientShellAgent> {
    let mut agents = snapshot.agents.iter().filter(|a| a.pane_id == pane);
    let agent = agents.next()?;
    let mut panes = snapshot.panes.iter().filter(|p| p.pane_id == pane);
    let actual = panes.next()?;
    let mut tabs = snapshot.tabs.iter().filter(|t| t.tab_id == agent.tab_id);
    let tab = tabs.next()?;
    (agents.next().is_none()
        && panes.next().is_none()
        && tabs.next().is_none()
        && agent.workspace_id == workspace
        && actual.workspace_id == workspace
        && actual.tab_id == agent.tab_id
        && tab.workspace_id == workspace)
        .then_some(agent)
}

#[cfg(briefing_model)]
mod actions;
#[cfg(briefing_model)]
mod context;
#[cfg(briefing_model)]
mod model;
mod report;
#[cfg(briefing_model)]
mod terminal;

pub(super) struct Scope {
    attachment: Attachment<ConnectTarget>,
    boot: String,
    id: String,
    owner: Arc<()>,
    #[cfg(briefing_model)]
    panel: Option<model::Panel>,
    resume: bool,
}

impl Scope {
    fn belongs_to(&self, endpoint: &Endpoint) -> bool {
        Arc::ptr_eq(&self.owner, endpoint.briefing_identity())
            && &self.attachment == endpoint.briefing_attachment()
            && endpoint.live().latest_snapshot().is_some_and(|snapshot| {
                snapshot.boot_id == self.boot
                    && snapshot
                        .workspaces
                        .iter()
                        .any(|ws| ws.workspace_id == self.id)
            })
    }

    pub(super) fn can_open(&self, window: &SpaceportWindow, index: usize, key: &Key) -> bool {
        let endpoint = &window.endpoints[index];
        window.selected_endpoint == index
            && window.briefing_workspace() == Some(self.id.as_str())
            && matches!(
                endpoint.live().status,
                crate::state::ConnectionStatus::Connected
            )
            && self.contains(endpoint, key)
    }

    pub(super) fn contains(&self, endpoint: &Endpoint, key: &Key) -> bool {
        let Some(Place::Herdr { boot, pane }) = key.location().place() else {
            return false;
        };
        self.boot == *boot
            && self.belongs_to(endpoint)
            && endpoint
                .briefing_snapshot()
                .is_some_and(|s| task_agent(s, &self.id, pane).is_some())
            && endpoint
                .live()
                .snapshot
                .as_ref()
                .is_some_and(|s| s.boot_id == self.boot && task_agent(s, &self.id, pane).is_some())
    }
}

impl SpaceportWindow {
    pub(crate) fn has_briefing_tab(&self, cx: &App) -> bool {
        self.config.agent_entry == AgentEntry::Workspace
            && !self.rex_strip(cx)
            && self.selected_core_group().is_none()
            && self.briefing_workspace().is_some()
    }

    fn briefing_workspace(&self) -> Option<&str> {
        self.live.snapshot.as_ref()?.focused_workspace_id.as_deref()
    }

    pub(crate) fn workspace_briefing_open(&self) -> bool {
        self.briefing_surface
            .as_ref()
            .is_some_and(|surface| surface.workspace.is_some())
    }

    pub(crate) fn briefing_tab(&self, slot: Slot, cx: &mut Context<Self>) -> Stateful<Div> {
        let selected = self.workspace_briefing_open();
        let (fill, ink) = self.tab_colors(selected, slot.id);
        let label = fl!("briefing-surface-title");
        let tab = div()
            .id("workspace-briefing-tab")
            .debug_selector(|| "workspace-briefing-tab".into())
            .role(Role::Tab)
            .aria_label(label.clone())
            .aria_selected(selected)
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .px(px(14.))
            .h(px(self.tab_strip_height()))
            .text_font(&self.config.tabs)
            .text_size(px(self.config.tabs.size))
            .font_weight(FontWeight::SEMIBOLD)
            .cursor_pointer()
            .bg(rgb(fill))
            .text_color(rgb(ink))
            .border_b_2()
            .border_color(rgb(if selected { self.theme.primary() } else { fill }))
            .hover(|tab| tab.bg(rgb(self.theme.active)))
            .on_click(cx.listener(|this, _, window, cx| this.open_workspace_briefing(window, cx)))
            .child(label);
        self.chrome_stop(crate::window::chrome_focus::Region::TitleBar, tab)
    }

    pub(crate) fn open_workspace_briefing(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.menu.page.is_some() || !self.has_briefing_tab(cx) || self.workspace_briefing_open()
        {
            return;
        }
        let Some(endpoint) = self.endpoints.get(self.selected_endpoint) else {
            return;
        };
        let Some(snapshot) = self.live.snapshot.as_ref() else {
            return;
        };
        let Some(id) = snapshot.focused_workspace_id.as_ref() else {
            return;
        };
        let tab = self.briefing_tabs.iter().position(|tab| {
            tab.workspace
                .as_ref()
                .is_some_and(|scope| scope.id == *id && scope.belongs_to(endpoint))
        });
        let surface = if let Some(index) = tab {
            self.briefing_tabs.swap_remove(index)
        } else {
            let mut surface = BriefingSurface::new(endpoint.id.clone(), cx.focus_handle());
            surface.workspace = Some(Scope {
                attachment: endpoint.briefing_attachment().clone(),
                boot: snapshot.boot_id.clone(),
                id: id.clone(),
                owner: endpoint.briefing_identity().clone(),
                #[cfg(briefing_model)]
                panel: None,
                resume: false,
            });
            surface
        };
        self.chrome_region = None;
        window.focus(&surface.focus, cx);
        self.briefing_surface = Some(surface);
        cx.notify();
    }

    pub(super) fn park_briefing(&mut self, mut surface: BriefingSurface, resume: bool) {
        if let Some(scope) = &mut surface.workspace {
            #[cfg(briefing_model)]
            {
                scope.panel = None;
            }
            scope.resume = resume;
            self.briefing_tabs.push(surface);
        }
    }

    pub(crate) fn leave_briefing_tab(&mut self) {
        if self.workspace_briefing_open()
            && let Some(surface) = self.briefing_surface.take()
        {
            self.park_briefing(surface, false);
        }
    }

    pub(crate) fn leave_briefing_for(&mut self, target: &NavigationTarget<&str>) -> bool {
        // A direct visit to another workspace takes precedence over its
        // remembered tab. Merely switching workspaces restores that tab.
        if let Some(endpoint) = self.endpoints.get(self.selected_endpoint)
            && let Some(snapshot) = endpoint.live().latest_snapshot()
        {
            let destination = match target {
                NavigationTarget::Pane(id) => snapshot
                    .panes
                    .iter()
                    .find(|p| p.pane_id == *id)
                    .map(|p| &p.workspace_id),
                NavigationTarget::Tab(id) => snapshot
                    .tabs
                    .iter()
                    .find(|t| t.tab_id == *id)
                    .map(|t| &t.workspace_id),
                NavigationTarget::Workspace(_) => None,
            };
            if let Some(id) = destination {
                for tab in &mut self.briefing_tabs {
                    if let Some(scope) = &mut tab.workspace
                        && &scope.id == id
                        && scope.belongs_to(endpoint)
                    {
                        scope.resume = false;
                    }
                }
            }
        }
        if self.workspace_briefing_open() {
            // The workspace change takes effect only once its snapshot arrives.
            if matches!(target, NavigationTarget::Workspace(_)) {
                return false;
            }
            self.leave_briefing_tab();
            return true;
        }
        self.briefing_surface.take().is_some()
    }

    pub(crate) fn sync_briefing_tab(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.config.agent_entry != AgentEntry::Workspace {
            self.briefing_tabs.clear();
            if self.workspace_briefing_open() {
                self.close_briefing(window, cx);
            }
            return;
        }
        let enabled = self.has_briefing_tab(cx);
        #[cfg(briefing_model)]
        model::invalidate_stale(self);
        if let Some(scope) = self
            .briefing_surface
            .as_ref()
            .and_then(|s| s.workspace.as_ref())
            && (!enabled
                || self.activity_section().is_some()
                || self.briefing_workspace() != Some(&scope.id)
                || !self
                    .endpoints
                    .get(self.selected_endpoint)
                    .is_some_and(|ep| scope.belongs_to(ep)))
            && let Some(surface) = self.briefing_surface.take()
        {
            if surface.focus.contains_focused(window, cx) {
                window.focus(&self.focus, cx);
            }
            self.park_briefing(surface, true);
        }
        self.briefing_tabs.retain(|tab| {
            tab.workspace
                .as_ref()
                .is_some_and(|scope| self.endpoints.iter().any(|ep| scope.belongs_to(ep)))
        });
        if enabled
            && self.briefing_surface.is_none()
            && self.activity_section().is_none()
            && self.briefing_tabs.iter().any(|tab| {
                tab.workspace.as_ref().is_some_and(|s| {
                    s.resume
                        && Some(s.id.as_str()) == self.briefing_workspace()
                        && self
                            .endpoints
                            .get(self.selected_endpoint)
                            .is_some_and(|ep| s.belongs_to(ep))
                })
            })
        {
            self.open_workspace_briefing(window, cx);
        }
    }
}
