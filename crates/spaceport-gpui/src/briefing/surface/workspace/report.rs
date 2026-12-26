// ABOUTME: Groups the workspace's observed sessions by what needs attention.
// ABOUTME: Uses the same verified selection and review actions as an agent visit.
use super::*;
use crate::briefing::{
    detail::{self, DetailLook},
    list::{Entry, Link},
    roster_list::{age_text, attention_text},
};
use spaceport_client::{
    briefing_attention::Attention, protocol::ClientShellSnapshot, text::safe_text,
};
use spaceport_sidebar::agents::pane_name;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Group {
    Waiting,
    Completed,
    Busy,
    Other,
}

impl Group {
    fn of(entry: &Entry) -> Self {
        match entry.label() {
            Attention::Waiting | Attention::Failed => Self::Waiting,
            Attention::Finished => Self::Completed,
            Attention::Working => Self::Busy,
            _ => Self::Other,
        }
    }

    fn title(self) -> String {
        match self {
            Self::Waiting => fl!("briefing-workspace-waiting"),
            Self::Completed => fl!("briefing-workspace-done"),
            Self::Busy => fl!("briefing-workspace-busy"),
            Self::Other => fl!("briefing-workspace-other"),
        }
    }
}

pub(super) struct Task<'a> {
    pub(super) entry: &'a Entry,
    pub(super) title: String,
    context: String,
    pub(super) pane: String,
}

impl<'a> Task<'a> {
    fn read(
        entry: &'a Entry,
        snapshot: &ClientShellSnapshot,
        workspace: &str,
        endpoint: &Endpoint,
        now: u64,
    ) -> Option<Self> {
        let Some(Place::Herdr { boot, pane }) = entry.key().location().place() else {
            return None;
        };
        if *boot != snapshot.boot_id {
            return None;
        }
        let agent = task_agent(snapshot, workspace, pane)?;
        let name = safe_text(spaceport_client::text::agent_name(agent), 80);
        let tab = snapshot
            .tabs
            .iter()
            .find(|t| t.workspace_id == workspace && t.tab_id == agent.tab_id);
        let title = pane_name(agent, snapshot, &name).unwrap_or_else(|| name.clone());
        let mut context = vec![name];
        if let Some(tab) = tab {
            context.push(fl!(
                "briefing-workspace-tab",
                number = tab.number.to_string()
            ));
        }
        if let Ok(report) = endpoint.briefing_status(true, pane, now)
            && report.status().unread() > 0
        {
            context.push(fl!(
                "briefing-workspace-changes",
                count = report.status().unread() as i64
            ));
        }
        Some(Self {
            entry,
            title,
            context: context.join(" · "),
            pane: pane.clone(),
        })
    }

    fn row(
        &self,
        index: usize,
        endpoint: &Endpoint,
        theme: &Theme,
        cx: &mut Context<SpaceportWindow>,
    ) -> Stateful<Div> {
        let status = attention_text(self.entry.label());
        let age = age_text(self.entry.age());
        let key = self.entry.key().clone();
        let attachment = endpoint.briefing_attachment().clone();
        let owner = endpoint.briefing_identity().clone();
        let action = move || {
            RowAction::new(
                attachment.clone(),
                owner.clone(),
                Selection::new(key.clone()),
            )
        };
        let click = action.clone();
        let chosen = self.entry.chosen();
        let ring = spaceport_widgets::focus::ring(theme);
        let color = match Group::of(self.entry) {
            Group::Waiting => theme.ink(theme.palette[3]),
            Group::Completed => theme.ink(theme.palette[2]),
            Group::Busy => theme.ink(theme.palette[4]),
            Group::Other => theme.subtext(),
        };
        div()
            .id(SharedString::from(format!("workspace-task-{}", self.pane)))
            .debug_selector(move || format!("workspace-briefing-row-{index}"))
            .role(Role::ListItem)
            .aria_selected(chosen)
            .aria_label(fl!(
                "briefing-row-spoken",
                name = format!("{} · {}", self.title, self.context),
                status = status.clone(),
                age = age.clone()
            ))
            .aria_keyshortcuts(keys::OPEN_TERMINAL)
            .tab_index(0)
            .focus_visible(move |style| style.shadow(ring))
            .flex()
            .items_center()
            .gap(px(12.))
            .px(px(14.))
            .py(px(11.))
            .border_l_2()
            .border_color(rgb(color))
            .rounded(px(corners::CONTROL))
            .bg(rgb(if chosen {
                theme.primary_wash()
            } else {
                theme.surface
            }))
            .cursor_pointer()
            .hover(|r| r.bg(rgb(theme.active)))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.apply_briefing_row(click(), cx);
            }))
            .on_key_down(cx.listener(move |this, event: &KeyDownEvent, window, cx| {
                let open = keys::opens_terminal(&event.keystroke);
                let choose = event.keystroke.modifiers == Modifiers::default()
                    && matches!(event.keystroke.key.as_str(), "enter" | "space");
                if open || choose {
                    cx.stop_propagation();
                    window.prevent_default();
                    if !event.is_held {
                        if open {
                            this.open_briefing_row_terminal(action(), window, cx);
                        } else {
                            this.apply_briefing_row(action(), cx);
                        }
                    }
                }
            }))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(3.))
                    .child(
                        div()
                            .truncate()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(self.title.clone()),
                    )
                    .child(
                        div()
                            .truncate()
                            .text_color(rgb(theme.subtext()))
                            .child(self.context.clone()),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_end()
                    .gap(px(3.))
                    .child(div().font_weight(FontWeight::MEDIUM).child(status))
                    .child(div().text_color(rgb(theme.subtext())).child(age)),
            )
    }
}

impl BriefingSurface {
    pub(in crate::briefing::surface) fn render_workspace(
        &mut self,
        endpoint: &Endpoint,
        theme: &Theme,
        ui: &FontConfig,
        cx: &mut Context<SpaceportWindow>,
    ) -> AnyElement {
        let now = self.now_ms();
        let root = self.root(endpoint, theme, ui, cx);
        let Some(scope) = self.workspace.as_ref() else {
            return root.into_any_element();
        };
        let list = self.visit.list(endpoint, now);
        let (
            Some(snapshot),
            List::Read {
                entries,
                link,
                ambiguous,
                unidentified,
                ..
            },
        ) = (endpoint.briefing_snapshot(), &list)
        else {
            #[cfg(briefing_model)]
            if let Some(scope) = self.workspace.as_mut() {
                scope.panel = None;
            }
            return root
                .child(statement(theme, ui, fl!("briefing-list-unread")))
                .into_any_element();
        };
        let workspace = workspace_label(snapshot, &scope.id);
        let tasks = tasks(entries, snapshot, &scope.id, endpoint, now);
        let partial =
            *ambiguous + *unidentified > 0 || workspace_agents(snapshot, &scope.id) != tasks.len();
        let chosen = tasks.iter().find(|task| task.entry.chosen());
        if chosen.is_some() {
            self.show_detail(endpoint);
        } else if self.visit.selection().is_some() {
            self.visit = VisitController::default();
            self.notice = Some(Notice::Row(RowRefusal::Stale));
        }
        let selected = chosen.map(|task| task.title.as_str());
        let detail = self.visit.detail(endpoint);
        let target = selected.filter(|_| *link == Link::Current);
        let controls = briefing_controls(theme, &endpoint.label, target, detail.is_some(), cx);
        let mut page = self.workspace_page(endpoint, &workspace, theme, ui);
        if *link == Link::Retained {
            page = page.child(
                statement(theme, ui, fl!("briefing-retained")).id("workspace-briefing-offline"),
            );
        }
        let counts = Counts::read(tasks.iter().map(|task| task.entry.label()));
        if !tasks.is_empty() {
            page = page.child(summary(counts, theme));
        }
        #[cfg(briefing_model)]
        if let Some(scope) = self.workspace.as_mut() {
            let eligible =
                *link == Link::Current && !partial && !tasks.is_empty() && counts.unknown == 0;
            page = page.children(scope.summary_panel(eligible, theme, cx));
        }
        if partial {
            page = page.child(
                statement(theme, ui, fl!("briefing-workspace-partial"))
                    .id("workspace-briefing-partial")
                    .debug_selector(|| "workspace-briefing-partial".into()),
            );
        } else if tasks.is_empty() {
            page = page.child(statement(theme, ui, fl!("briefing-workspace-empty")));
        }
        if let Some(why) = self.notice {
            page = page.child(statement(theme, ui, notice_text(why, selected)));
        }
        let rows = task_list(
            &tasks,
            endpoint,
            &DetailLook {
                link: *link,
                theme,
                ui,
            },
            now,
            cx,
            self,
        );
        root.child(page.child(rows))
            .child(
                div()
                    .flex()
                    .flex_none()
                    .justify_end()
                    .border_t_1()
                    .border_color(rgb(theme.active))
                    .p(px(10.))
                    .child(controls),
            )
            .into_any_element()
    }
}

fn workspace_label(snapshot: &ClientShellSnapshot, id: &str) -> String {
    snapshot
        .workspaces
        .iter()
        .find(|ws| ws.workspace_id == id)
        .map(|ws| safe_text(&ws.label, 120))
        .unwrap_or_default()
}

pub(super) fn tasks<'a>(
    entries: &'a [Entry],
    snapshot: &ClientShellSnapshot,
    workspace: &str,
    endpoint: &Endpoint,
    now: u64,
) -> Vec<Task<'a>> {
    let mut tasks: Vec<_> = entries
        .iter()
        .filter_map(|e| Task::read(e, snapshot, workspace, endpoint, now))
        .collect();
    tasks.sort_by_key(|task| Group::of(task.entry));
    tasks
}

// A conflicting agent and pane leave both workspaces incomplete.
pub(super) fn workspace_agents(snapshot: &ClientShellSnapshot, id: &str) -> usize {
    snapshot
        .agents
        .iter()
        .filter(|a| {
            a.workspace_id == id
                || snapshot
                    .panes
                    .iter()
                    .any(|p| p.pane_id == a.pane_id && p.workspace_id == id)
        })
        .count()
}

#[derive(Clone, Copy, Default)]
struct Counts {
    failed: usize,
    finished: usize,
    idle: usize,
    unknown: usize,
    waiting: usize,
    working: usize,
}

impl Counts {
    fn read(labels: impl Iterator<Item = Attention>) -> Self {
        let mut counts = Self::default();
        for label in labels {
            match label {
                Attention::Waiting => counts.waiting += 1,
                Attention::Failed => counts.failed += 1,
                Attention::Finished => counts.finished += 1,
                Attention::Working => counts.working += 1,
                Attention::Idle => counts.idle += 1,
                Attention::Unknown | Attention::Absent | Attention::Offline => counts.unknown += 1,
            }
        }
        counts
    }
}

fn summary(counts: Counts, theme: &Theme) -> Stateful<Div> {
    let mut text = fl!(
        "briefing-workspace-summary",
        waiting = counts.waiting.to_string(),
        working = counts.working.to_string(),
        finished = counts.finished.to_string()
    );
    if counts.failed > 0 {
        text.push_str(" · ");
        text.push_str(&fl!(
            "briefing-ai-failures",
            count = counts.failed.to_string()
        ));
    }
    if counts.idle > 0 {
        text.push_str(" · ");
        text.push_str(&fl!("briefing-ai-idle", count = counts.idle.to_string()));
    }
    div()
        .id("workspace-briefing-summary")
        .role(Role::Group)
        .aria_label(text.clone())
        .text_color(rgb(theme.subtext()))
        .child(text)
}

fn task_list(
    tasks: &[Task<'_>],
    endpoint: &Endpoint,
    look: &DetailLook<'_>,
    now: u64,
    cx: &mut Context<SpaceportWindow>,
    surface: &BriefingSurface,
) -> Stateful<Div> {
    let detail = surface.visit.detail(endpoint);
    let mut previous = None;
    let mut rows = div()
        .id("workspace-briefing-rows")
        .role(Role::List)
        .aria_label(fl!("briefing-list-label"))
        .flex()
        .flex_col()
        .gap(px(5.));
    for (index, task) in tasks.iter().enumerate() {
        let group = Group::of(task.entry);
        if previous != Some(group) {
            rows = rows.child(
                div()
                    .mt(px(12.))
                    .mb(px(3.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(group.title()),
            );
            previous = Some(group);
        }
        rows = rows.child(task.row(index, endpoint, look.theme, cx));
        if task.entry.chosen()
            && let Some(prepared) = detail
        {
            rows = rows.child(detail::render(prepared, look, &task.title, now));
        }
    }
    rows
}

impl BriefingSurface {
    fn workspace_page(
        &self,
        endpoint: &Endpoint,
        workspace: &str,
        theme: &Theme,
        ui: &FontConfig,
    ) -> Stateful<Div> {
        div()
            .id("briefing-roster-scroll")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .px(px(20.))
            .py(px(16.))
            .child(
                div()
                    .text_color(rgb(theme.subtext()))
                    .truncate()
                    .child(format!("{} / {}", endpoint.label, workspace)),
            )
            .child(
                div()
                    .mt(px(5.))
                    .mb(px(14.))
                    .text_size(px(ui.size + 8.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(fl!("briefing-workspace-heading")),
            )
    }
}

#[cfg(all(test, briefing_model))]
mod tests;
