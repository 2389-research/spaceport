//! The agents list: every listed host's agents in the panel's one order, so a
//! blocked agent on one host can sit above an idle one on another.

use crate::{
    NavigationTarget, SpaceportWindow,
    direction::Logical,
    sidebar::{
        AgentSection, Indicators, agent_name,
        agents::{agent_place, pane_name, state_label, status_text},
        cell::{AgentRow, Cell, RowContext, RowData, layout_for},
        layout::SidebarLook,
        line_height, scaled, tokens, wash,
    },
};
use gpui::{prelude::*, *};
use spaceport_client::protocol::{ClientShellAgent, ClientShellSnapshot};
use spaceport_settings::AgentVisit;

impl SpaceportWindow {
    /// Appends a row for each agent `panel_agents` lists, in that order, and
    /// returns the list with how many rows it painted and where the selected
    /// host's focused agent sits among them, for the reveal. A row's host
    /// shapes its own context, as the agent may belong to any listed host.
    pub(super) fn append_agent_rows(
        &self,
        mut list: Stateful<Div>,
        indicators: Indicators,
        look: SidebarLook,
        width: f32,
        show_sections: bool,
        cx: &mut Context<Self>,
    ) -> (Stateful<Div>, usize, Option<usize>) {
        let font = &self.config.sidebar;
        let theme = &self.theme;
        let mut count = 0;
        let mut focused = None;
        let now = spaceport_client::agent_idle::now_ms();
        let mut previous = None;
        for (index, agent) in self.panel_agents_at(now) {
            let Some(endpoint) = self.endpoints.get(index) else {
                continue;
            };
            let host = endpoint.view();
            let selected = !self.rex_visible(cx) && index == self.selected_endpoint;
            let live = self.live_of(index);
            let Some(snapshot) = live.snapshot.as_deref() else {
                continue;
            };
            let row_cx = RowContext {
                icon_only_agent: false,
                line_badge: None,
                indicators,
                font,
                theme,
                look,
                width,
                // Agents list under their own heading, not under a host, but
                // each carries its host's colour.
                nest: 0.,
                mark: wash::HostMark::resolve(
                    &self.config.sidebar_style,
                    host.label,
                    selected,
                    theme,
                ),
                host: self.agent_host(&host),
                right_to_left: crate::direction::is_rtl(),
                painters: crate::sidebar::paint::PAINTERS,
            };
            let Some(lines) = self.panel_agent_lines(index, agent) else {
                continue;
            };
            if show_sections {
                let section = crate::sidebar::agents::sections::Section::of(
                    live,
                    agent,
                    now,
                    self.config.quiet_after,
                );
                if previous != Some(section) {
                    list = list.child(self.agent_section_heading(section, look, cx));
                    count += 1;
                    previous = Some(section);
                }
                if self.agent_section_folds.contains(&section) {
                    continue;
                }
            }
            if selected && agent.focused {
                focused = Some(count);
            }
            let gap = self.agent_row_gap(count);
            count += 1;
            list = list.child(self.agent_cell(
                index, agent, snapshot, &row_cx, lines, gap, false, previous, now, cx,
            ));
        }
        (list, count, focused)
    }

    /// Whether the agents' rows follow a configured `[sidebar_layout.agents]`.
    fn custom_agent_rows(&self) -> bool {
        self.config.usage.inline
            && self.config.sidebar_layout.agents != crate::config::AgentLayout::default()
    }

    /// The host an agent's row names: a remote's label, among several hosts.
    fn agent_host<'a>(&self, host: &'a spaceport_endpoint::HostView<'a>) -> Option<&'a str> {
        (self.endpoints.len() > 1 && host.id != crate::endpoint::LOCAL).then_some(host.label)
    }

    /// The lines the expanded panel paints for host `index`'s agent, or None
    /// when it paints no row for it: [`Self::configured_agent_lines`] for
    /// that host. Stepping asks this too, so it skips what is not painted.
    pub(in crate::sidebar) fn panel_agent_lines(
        &self,
        index: usize,
        agent: &ClientShellAgent,
    ) -> Option<Vec<Vec<tokens::ResolvedToken>>> {
        let endpoint = self.endpoints.get(index)?;
        let host = endpoint.view();
        let snapshot = self.live_of(index).snapshot.as_deref()?;
        self.configured_agent_lines(agent, snapshot, self.agent_host(&host))
    }

    /// The lines a configured agent row shows, empty for Herdr's own row, or
    /// None when the configured rows leave this agent out.
    pub(super) fn configured_agent_lines(
        &self,
        agent: &ClientShellAgent,
        snapshot: &ClientShellSnapshot,
        host: Option<&str>,
    ) -> Option<Vec<Vec<tokens::ResolvedToken>>> {
        if !self.custom_agent_rows() {
            return Some(Vec::new());
        }
        tokens::agent_rows(
            &self.config.sidebar_layout.agents,
            agent,
            snapshot,
            host,
            status_text,
        )
    }

    /// Space above the agent row painted `count`-th in its list: a
    /// configured `row_gap` between configured rows, none otherwise.
    pub(super) fn agent_row_gap(&self, count: usize) -> f32 {
        if self.custom_agent_rows() && count > 0 {
            f32::from(self.config.sidebar_layout.agents.row_gap) * line_height(&self.config.sidebar)
        } else {
            0.
        }
    }

    /// One agent's row, for the agents list, under its device's header, or
    /// `nested` under its workspace, where the row above already names the
    /// place: the agent of endpoint `index`, drawn in `row_cx`, that visits
    /// its agent when clicked.
    #[allow(clippy::too_many_arguments)]
    #[allow(
        clippy::too_many_lines,
        reason = "2026-12-16: keep badge placement and the spoken status on the same row projection"
    )]
    pub(in crate::sidebar) fn agent_cell(
        &self,
        index: usize,
        agent: &ClientShellAgent,
        snapshot: &ClientShellSnapshot,
        row_cx: &RowContext,
        mut lines: Vec<Vec<tokens::ResolvedToken>>,
        gap: f32,
        nested: bool,
        section: Option<AgentSection>,
        now: u64,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let rows = layout_for(self.config.layout.mode);
        let multi = self.endpoints.len() > 1;
        let selected = !self.rex_visible(cx) && index == self.selected_endpoint;
        let focused = selected && agent.focused;
        let endpoint_id = self
            .endpoints
            .get(index)
            .map(|endpoint| endpoint.id.clone())
            .unwrap_or_default();
        let id = agent.pane_id.clone();
        let navigate_endpoint = endpoint_id.clone();
        let menu_endpoint = endpoint_id.clone();
        let menu_pane = id.clone();
        let menu_open = selected && self.pane_menu_target() == Some(id.as_str());
        let name = agent_name(agent);
        let pane = pane_name(agent, snapshot, name);
        let place = (!nested).then(|| agent_place(agent, snapshot)).flatten();
        let status = status_text(agent.agent_status);
        let state = state_label(agent, &status);
        let idle_age = self.agent_idle_age(self.live_of(index), agent, now);
        let generic = state.eq_ignore_ascii_case(&status);
        let idle_heading = matches!(section, Some(AgentSection::Idle(_)));
        let heading_names_state = idle_heading && generic;
        let spoken_state: std::borrow::Cow<'_, str> = match idle_age.as_ref() {
            Some(age) => std::borrow::Cow::Owned(format!("{state} · {age}")),
            None => std::borrow::Cow::Borrowed(state.as_ref()),
        };
        let badge_age = idle_age.as_deref().filter(|_| tokens::has_age_slot(&lines));
        if heading_names_state {
            tokens::omit_idle_status(&mut lines, badge_age.is_some());
        }
        let icon = crate::icons::AgentIcon::from_identity(agent.agent.as_deref());
        // An integration can supply a session name in place of its app name.
        // Keep that fallback, and names whose app has only a generic icon.
        let app_label = agent.display_agent.as_deref() == Some(name)
            || agent
                .agent
                .as_deref()
                .is_some_and(|id| id.eq_ignore_ascii_case(name));
        let idle = |width| {
            badge_age.map(|age| {
                super::idle_badge::badge(
                    &id,
                    age,
                    &spoken_state,
                    self.config.agent_idle_icon,
                    row_cx,
                    width,
                )
            })
        };
        let host = &self.endpoints[index].label;
        let line_badge = |line, width| match line {
            0 => idle(width),
            1 => Some(super::host_badge::badge(
                &id,
                host,
                self.config.sidebar_style.hosts.get(host).copied(),
                focused,
                row_cx,
                width,
            )),
            _ => None,
        };
        let mut row_cx = RowContext {
            icon_only_agent: app_label
                && icon != crate::icons::AgentIcon::Generic
                && row_cx.width - row_cx.nest <= scaled(row_cx.font, crate::sidebar::SIDEBAR_WIDTH),
            ..*row_cx
        };
        let (lines, spoken, status_text, badge) = if lines.is_empty()
            && let Some(row) = crate::sidebar::agents::terminal_row::TerminalRow::from_snapshot(
                agent,
                snapshot,
                pane.as_deref(),
            ) {
            row_cx.icon_only_agent = true;
            row_cx.line_badge = Some(&line_badge);
            (
                row.lines(name),
                row.spoken(name, host, &spoken_state),
                None,
                None,
            )
        } else {
            let show_status = self
                .config
                .sidebar_layout
                .agents
                .shows_status_text(agent.agent.as_deref());
            let visible_status = (!heading_names_state
                && (show_status || (idle_age.is_some() && (section.is_some() || !generic))))
                .then_some(state.as_ref());
            let spoken = crate::sidebar::accessibility::agent_name(
                name,
                pane.as_deref(),
                &spoken_state,
                place,
                row_cx.host,
            );
            let badge = idle(row_cx.width).map(|(width, badge)| {
                // Card layouts use a fixed six-pixel gap even at compact densities.
                let gap = row_cx.look.density.gap().max(6.);
                row_cx.width = (row_cx.width - width - gap).max(0.);
                badge.ms(auto())
            });
            (
                lines,
                spoken,
                visible_status.map(std::borrow::Cow::Borrowed),
                badge,
            )
        };
        Cell::new(
            rows,
            RowData::Agent(AgentRow {
                key: format!("agent-{id}"),
                name,
                icon,
                status: agent.agent_status,
                place,
                pane,
                status_text,
                lines,
            }),
            &row_cx,
        )
        .selected(focused)
        .highlighted(menu_open)
        .row()
        .children(badge)
        .when(gap > 0., |row| row.mt(px(gap)))
        .id(SharedString::from(format!("agent-{endpoint_id}-{id}")))
        .role(Role::ListItem)
        .aria_label(spoken)
        .aria_selected(focused)
        .map(|control| self.chrome_stop(crate::window::chrome_focus::Region::Sidebar, control))
        .when(multi, |row| {
            row.debug_selector(|| format!("agent-{endpoint_id}-{id}"))
        })
        .on_mouse_down(
            MouseButton::Right,
            cx.listener(move |this, event: &MouseDownEvent, window, cx| {
                cx.stop_propagation();
                this.open_agent_menu(&menu_endpoint, &menu_pane, event.position, window, cx);
            }),
        )
        .on_click(cx.listener(move |this, _, window, cx| {
            this.visit_agent(&navigate_endpoint, &id, window, cx);
        }))
    }

    /// Visits the agent `pane` of `endpoint` because a person clicked its row,
    /// or the creature of the fleet garden that stands for it: the cartridge is
    /// a pointer shortcut onto this visit and not an action of its own.
    ///
    /// A selection is the one visit the saved entry choice answers for. With the
    /// shipped choice, or in a build that draws no Briefing, it opens the pane
    /// the row always opened; with a Briefing choice this build opens the
    /// roster surface, which keeps the row selected by its stable key, shows
    /// its detail and offers Terminal as its own target. An explicit Terminal shortcut and a
    /// restored window never come through here, so no choice moves them.
    pub(crate) fn visit_agent(
        &mut self,
        endpoint: &str,
        pane: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if crate::agent_entry::opens_pane(
            &self.config,
            AgentVisit::Selection,
            crate::agent_entry::BRIEFING_DRAWN,
        ) {
            self.navigate_endpoint(endpoint, NavigationTarget::Pane(pane), cx);
            window.focus(&self.focus, cx);
        } else {
            self.open_briefing(endpoint, pane, window, cx);
        }
    }
}
