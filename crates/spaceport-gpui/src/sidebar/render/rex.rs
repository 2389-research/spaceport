// ABOUTME: Paint each Rex session once with Herdr's workspace row.
// ABOUTME: Route agent selection by native block ID without issuing Herdr commands.
use super::{measure::SidebarMeasure, rows::SpacesRows};
use crate::{
    SpaceportWindow,
    i18n::fl,
    preferences::AgentSort,
    rex::{Monitor, Row, Space},
    sidebar::{
        Indicators,
        cell::{AgentRow, Cell, RowContext, RowData, RowState},
    },
};
use gpui::{prelude::*, *};
use spaceport_client::protocol::AgentStatus;
use spaceport_rex_client::State;
use spaceport_sidebar::row::{RowIcon, RowKind, RowTree, row};

pub(in crate::sidebar) fn status(state: Option<State>) -> AgentStatus {
    match state {
        Some(State::Working) => AgentStatus::Working,
        Some(State::Blocked | State::Error) => AgentStatus::Blocked,
        Some(State::Done) => AgentStatus::Done,
        Some(State::Idle) => AgentStatus::Idle,
        Some(State::Unknown) | None => AgentStatus::Unknown,
    }
}

impl SpaceportWindow {
    pub(super) fn rex_rows(
        &self,
        mut spaces: SpacesRows,
        mut agents: Stateful<Div>,
        m: &SidebarMeasure<'_>,
        indicators: Indicators,
        cx: &Context<Self>,
    ) -> (SpacesRows, Stateful<Div>, usize, Option<usize>) {
        let monitor = cx.global::<Monitor>();
        let device = monitor
            .device
            .as_deref()
            .map(spaceport_sidebar::origin::host_name);
        let show_spaces = !m.workspaces_collapsed && !monitor.collapsed;
        spaces = self.rex_header(spaces, monitor, device.as_deref(), m, cx);
        let Some(snapshot) = monitor.observation.as_ref() else {
            return (spaces, agents, 0, None);
        };
        let row_cx = RowContext {
            icon_only_agent: false,
            indicators,
            font: &self.config.sidebar,
            theme: &self.theme,
            look: m.look,
            width: m.width,
            nest: if device.is_some() {
                m.look.nest_indent()
            } else {
                0.
            },
            mark: Default::default(),
            host: device.as_deref().or_else(|| (!m.rex).then_some("Rex")), // i18n: data
            right_to_left: crate::direction::is_rtl(),
            painters: crate::sidebar::paint::PAINTERS,
        };
        let mut apps = Vec::new();
        for (index, space) in snapshot.spaces.iter().enumerate() {
            let blocks = snapshot.rows.iter().filter(|r| r.key.0 == space.id);
            if show_spaces {
                let selected = self.rex_space_id(cx) == Some(&space.id);
                if selected {
                    spaces.highlighted = Some(spaces.rows);
                }
                let attention = blocks.clone().filter_map(|r| r.state).min();
                spaces.list = spaces.list.child(self.rex_workspace(
                    index,
                    space,
                    status(attention),
                    selected,
                    &row_cx,
                    cx,
                ));
                spaces.rows += 1;
            }
            for block in blocks.filter(|r| r.agent.is_some()) {
                if m.agents_panel {
                    apps.push((space, block));
                } else if m.nested_agents && show_spaces {
                    let nested = RowContext {
                        nest: row_cx.nest + m.look.nest_indent(),
                        ..row_cx
                    };
                    spaces.list = spaces.list.child(self.rex_agent(
                        spaces.rows,
                        space,
                        block,
                        &nested,
                        m,
                        cx,
                    ));
                    spaces.rows += 1;
                }
            }
        }
        if show_spaces && snapshot.spaces.is_empty() {
            spaces.list = spaces.list.child(
                div()
                    .px(px(m.content_x))
                    .text_color(rgb(self.theme.muted))
                    .child(fl!("sidebar-rex-empty")),
            );
        }
        if self.agent_sort == AgentSort::Priority {
            apps.sort_by_key(|(_, block)| block.state);
        }
        let mut focused = None;
        for (index, (space, block)) in apps.iter().enumerate() {
            if self.rex_pane_key(cx).as_ref() == Some(&block.key) {
                focused = Some(index);
            }
            agents = agents.child(self.rex_agent(index, space, block, &row_cx, m, cx));
        }
        (spaces, agents, apps.len(), focused)
    }

    fn rex_header(
        &self,
        mut spaces: SpacesRows,
        monitor: &Monitor,
        device: Option<&str>,
        m: &SidebarMeasure<'_>,
        cx: &Context<Self>,
    ) -> SpacesRows {
        if !m.workspaces_collapsed
            && let Some(name) = device
        {
            spaces.list = spaces
                .list
                .child(self.rex_device_header(name, monitor, m.look, cx));
            spaces.rows += 1;
        }
        if !m.rex
            && !m.workspaces_collapsed
            && device.is_none()
            && monitor.health != crate::rex::Health::Live
        {
            spaces.list = spaces.list.child(
                div()
                    .debug_selector(|| "rex-availability".into())
                    .px(px(m.content_x))
                    .text_color(rgb(self.theme.muted))
                    .child(format!(
                        "{} · {}",
                        fl!("sidebar-rex-title"),
                        monitor.status()
                    )),
            );
            spaces.rows += 1;
        }

        spaces
    }

    fn rex_workspace(
        &self,
        index: usize,
        space: &Space,
        status: AgentStatus,
        selected: bool,
        look: &RowContext<'_>,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let id = space.id.clone();
        let key = format!("rex-space-{id}");
        // Use the same painter as Herdr without inventing checkout or branch metadata.
        let button = row(
            &key,
            &[(&space.label, true)],
            "",
            RowKind::Workspace,
            status,
            look.indicators,
            false,
            RowState {
                selected,
                ..Default::default()
            },
            RowTree::None,
            false,
            RowIcon::None,
            None,
            None,
            None,
            &[],
            look,
        )
        .id(SharedString::from(key))
        .debug_selector(move || format!("rex-row-{index}"))
        .role(Role::ListItem)
        .aria_selected(selected)
        .aria_label(crate::sidebar::accessibility::workspace_name(
            &space.label,
            false,
            status,
            false,
            look.host,
        ))
        .on_click(cx.listener(move |host, _, window, cx| {
            cx.stop_propagation();
            host.select_rex_space(&id, window, cx);
        }));
        #[cfg(all(target_os = "macos", feature = "integration-test"))]
        let button = button
            .relative()
            .child(crate::sidebar::native_tests::host_arrow(format!(
                "rex-row-{index}"
            )));
        self.chrome_stop(crate::window::chrome_focus::Region::Sidebar, button)
    }

    fn rex_agent(
        &self,
        index: usize,
        space: &Space,
        row: &Row,
        look: &RowContext<'_>,
        m: &SidebarMeasure<'_>,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let state = match row.state {
            Some(State::Blocked) => fl!("sidebar-rex-blocked"),
            Some(State::Working) => fl!("sidebar-rex-working"),
            Some(State::Error) => fl!("sidebar-rex-error"),
            Some(State::Done) => fl!("sidebar-rex-done"),
            Some(State::Idle) => fl!("sidebar-rex-idle"),
            Some(State::Unknown) if !row.reported => fl!("sidebar-rex-no-report"),
            Some(State::Unknown) => fl!("sidebar-rex-unknown"),
            None => fl!("sidebar-rex-unsupported"),
        };
        let key = row.key.clone();
        let name = row.agent.as_deref().unwrap_or(&row.title);
        let selected = self.rex_pane_key(cx).as_ref() == Some(&key);
        let id = format!("rex-agent-{key:?}");
        let state = if row.detached {
            fl!("sidebar-rex-detached")
        } else {
            state
        };
        let button = Cell::new(
            m.row_layout,
            RowData::Agent(AgentRow {
                key: id.clone(),
                name,
                icon: crate::icons::AgentIcon::from_identity(Some(name)),
                status: status(row.state),
                place: (!m.nested_agents).then_some((&space.label, None)),
                pane: None,
                status_text: Some(state.as_str().into()),
                lines: Vec::new(),
            }),
            look,
        )
        .selected(selected)
        .row()
        .id(SharedString::from(id))
        .debug_selector(move || format!("rex-agent-{index}"))
        .role(Role::ListItem)
        .aria_selected(selected)
        .aria_label(format!("{} · {state}", row.title))
        .on_click(cx.listener(move |host, _, window, cx| {
            cx.stop_propagation();
            host.select_rex_pane(&key, window, cx);
        }));
        self.chrome_stop(crate::window::chrome_focus::Region::Sidebar, button)
    }
}
