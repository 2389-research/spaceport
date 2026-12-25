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
#[cfg(any(target_os = "macos", target_os = "linux"))]
use spaceport_sidebar::metrics::{ARROW_RESERVE, line_height};
use spaceport_sidebar::row::{RowIcon, RowKind, RowTree, row};

pub(crate) fn status(state: Option<State>) -> AgentStatus {
    match state {
        Some(State::Working) => AgentStatus::Working,
        Some(State::Blocked | State::Error) => AgentStatus::Blocked,
        Some(State::Done) => AgentStatus::Done,
        Some(State::Idle) => AgentStatus::Idle,
        Some(State::Unknown) | None => AgentStatus::Unknown,
    }
}

/// A Rex terminal's state in words, as its row shows it.
pub(crate) fn state_text(row: &Row) -> String {
    if row.detached {
        return fl!("sidebar-rex-detached");
    }
    match row.state {
        Some(State::Blocked) => fl!("sidebar-rex-blocked"),
        Some(State::Working) => fl!("sidebar-rex-working"),
        Some(State::Error) => fl!("sidebar-rex-error"),
        Some(State::Done) => fl!("sidebar-rex-done"),
        Some(State::Idle) => fl!("sidebar-rex-idle"),
        Some(State::Unknown) if !row.reported => fl!("sidebar-rex-no-report"),
        Some(State::Unknown) => fl!("sidebar-rex-unknown"),
        None => fl!("sidebar-rex-unsupported"),
    }
}

#[derive(Default)]
struct Position {
    spaces: usize,
    agents: usize,
    focused: Option<usize>,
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
        let mut pos = Position::default();
        for monitor in Monitor::all(cx) {
            spaces = self.rex_header(spaces, monitor, monitor.device.as_deref(), m, cx);
            (spaces, agents) =
                self.rex_host_rows((spaces, agents), monitor, &mut pos, m, indicators, cx);
        }
        (spaces, agents, pos.agents, pos.focused)
    }

    fn rex_host_rows(
        &self,
        (mut spaces, mut agents): (SpacesRows, Stateful<Div>),
        monitor: &Monitor,
        pos: &mut Position,
        m: &SidebarMeasure<'_>,
        indicators: Indicators,
        cx: &Context<Self>,
    ) -> (SpacesRows, Stateful<Div>) {
        let Some(snapshot) = monitor.observation.as_ref() else {
            return (spaces, agents);
        };
        let device = monitor.device.as_deref();
        let show_spaces = !m.workspaces_collapsed && !monitor.collapsed;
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
            host: device.or_else(|| (!m.rex).then_some("Rex")), // i18n: data
            right_to_left: crate::direction::is_rtl(),
            painters: crate::sidebar::paint::PAINTERS,
        };
        let mut apps = Vec::new();
        for (index, space) in snapshot.spaces.iter().enumerate() {
            let blocks = snapshot.rows.iter().filter(|r| r.key.0 == space.id);
            if show_spaces {
                let selected =
                    monitor.shows(self.window_id) && self.rex_space_id(cx) == Some(&space.id);
                if selected {
                    spaces.highlighted = Some(spaces.rows);
                }
                let attention = blocks.clone().filter_map(|r| r.state).min();
                spaces.list = spaces.list.child(self.rex_workspace(
                    index + pos.spaces,
                    (monitor, space),
                    status(attention),
                    selected,
                    &row_cx,
                    cx,
                ));
                spaces.rows += 1;
            }
            for block in blocks.filter(|r| r.state.is_some()) {
                if m.agents_panel {
                    apps.push((space, block));
                } else if m.nested_agents && show_spaces {
                    let nested = RowContext {
                        nest: row_cx.nest + m.look.nest_indent(),
                        ..row_cx
                    };
                    spaces.list = spaces.list.child(self.rex_agent(
                        spaces.rows,
                        (monitor, space),
                        block,
                        &nested,
                        m,
                        cx,
                    ));
                    spaces.rows += 1;
                }
            }
        }
        pos.spaces += snapshot.spaces.len();
        if show_spaces && snapshot.spaces.is_empty() {
            let empty = div()
                .px(px(m.content_x))
                .text_color(rgb(self.theme.muted))
                .child(fl!("sidebar-rex-empty"));
            spaces.list = spaces.list.child(match monitor.device.clone() {
                Some(target) => {
                    let label = format!("{target} · {}", fl!("sidebar-rex-empty"));
                    self.sidebar_button(
                        empty
                            .id(SharedString::from(format!("rex-empty-{target}")))
                            .debug_selector(|| "rex-empty".into())
                            .cursor_pointer()
                            .on_click(cx.listener(move |host, _, window, cx| {
                                cx.stop_propagation();
                                host.select_empty_rex_device(&target, window, cx);
                            })),
                        label,
                    )
                    .into_any_element()
                }
                None => empty.into_any_element(),
            });
            spaces.rows += 1;
        }
        if self.agent_sort == AgentSort::Priority {
            apps.sort_by_key(|(_, block)| block.state);
        }
        for (space, block) in apps {
            if monitor.shows(self.window_id) && self.rex_pane_key(cx).as_ref() == Some(&block.key) {
                pos.focused = Some(pos.agents);
            }
            agents =
                agents.child(self.rex_agent(pos.agents, (monitor, space), block, &row_cx, m, cx));
            pos.agents += 1;
        }
        (spaces, agents)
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
            && monitor.session.health() != crate::rex::Health::Live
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
        (monitor, space): (&Monitor, &Space),
        status: AgentStatus,
        selected: bool,
        look: &RowContext<'_>,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let id = space.id.clone();
        let target = monitor.device.clone();
        let key = match &target {
            Some(target) => format!("rex-space-{target:?}-{id}"),
            None => format!("rex-space-{id}"),
        };
        // Use the same painter as Herdr without inventing checkout or branch metadata.
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        let (end_button, end_reserve) = {
            let end_id = space.id.clone();
            let end_target = target.clone();
            let action = div()
                .id(SharedString::from(format!("rex-end-{index}")))
                .debug_selector(move || format!("rex-end-{index}"))
                .role(Role::Button)
                .aria_label(fl!("sidebar-rex-end-action"))
                .flex()
                .items_center()
                .justify_center()
                .w(px(ARROW_RESERVE))
                .h(px(line_height(&self.config.sidebar)))
                .flex_none()
                .rounded(px(4.))
                .text_color(rgb(self.theme.muted))
                .cursor_pointer()
                .hover(|style| style.bg(rgb(self.theme.active)))
                .child("…")
                .on_click(cx.listener(move |host, _, window, cx| {
                    cx.stop_propagation();
                    host.open_rex_end_confirmation(end_target.as_deref(), &end_id, window, cx);
                }));
            (Some(action), true)
        };
        // Windows has no Rex surface, so the row offers only selection.
        #[cfg(not(any(target_os = "macos", target_os = "linux")))]
        let (end_button, end_reserve): (Option<Stateful<Div>>, bool) = (None, false);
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
            end_reserve,
            RowIcon::None,
            end_button,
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
            host.select_rex_device_space(target.as_deref(), &id, window, cx);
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
        (monitor, space): (&Monitor, &Space),
        row: &Row,
        look: &RowContext<'_>,
        m: &SidebarMeasure<'_>,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let state = state_text(row);
        let key = row.key.clone();
        let name = row.agent.as_deref().unwrap_or(&row.title);
        // The report that says what the terminal is doing, when it says
        // anything the name does not already say. Never screen text.
        let activity = row.activity().filter(|activity| activity.as_str() != name);
        let target = monitor.device.clone();
        let selected =
            monitor.shows(self.window_id) && self.rex_pane_key(cx).as_ref() == Some(&key);
        let id = format!("rex-agent-{target:?}-{key:?}");
        let place = (!m.nested_agents).then_some((space.label.as_str(), None));
        // A row announces the same parts it paints: the name, the report
        // activity as the pane, its state, where it runs and its host.
        let spoken = crate::sidebar::accessibility::agent_name(
            name,
            activity.as_deref(),
            &state,
            place,
            look.host,
        );
        let button = Cell::new(
            m.row_layout,
            RowData::Agent(AgentRow {
                key: id.clone(),
                name,
                icon: crate::icons::AgentIcon::from_identity(Some(name)),
                status: status(row.state),
                place,
                pane: activity,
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
        .aria_label(spoken)
        .on_click(cx.listener(move |host, _, window, cx| {
            cx.stop_propagation();
            host.select_rex_device_pane(target.as_deref(), &key, window, cx);
        }));
        self.chrome_stop(crate::window::chrome_focus::Region::Sidebar, button)
    }
}
