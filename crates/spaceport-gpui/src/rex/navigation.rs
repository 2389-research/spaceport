// ABOUTME: Route sidebar shortcuts to the same workspace or agent as a click.
// ABOUTME: Keep commands for hidden Herdr terminals out of the selected Rex workspace.
use super::{Key, Monitor};
use crate::{NavigationTarget, SpaceportWindow, controls::Command, preferences::AgentSort};
use gpui::{Context, Window};
use std::sync::Arc;

pub(crate) fn allows(command: Command) -> bool {
    use Command::*;
    matches!(
        command,
        PreviousWorkspace
            | NextWorkspace
            | WorkspaceNumber(_)
            | PreviousAgent
            | NextAgent
            | AgentNumber(_)
            | PreviousTab
            | NextTab
            | TabNumber(_)
            | ToggleSidebar
            | ToggleStatusBar
            | ToggleFullScreen
            | ToggleZenMode
            | FocusNextRegion
            | FocusPreviousRegion
            | IncreaseFontSize
            | DecreaseFontSize
            | ResetFontSize
            | About
            | Logs
            | Keybinds
            | Settings
            | Sessions
            | DevicesOverview
            | Themes
            | Palette
            | WorkspacePicker
            | ResumePalette
            | CheckForUpdates
            | CloseWindow
            | Quit
    )
}

pub(crate) enum Destination {
    Herdr {
        endpoint: String,
        id: String,
        agent: bool,
    },
    Workspace(Arc<str>),
    Agent(Key),
}

impl Destination {
    pub(crate) fn open(
        self,
        host: &mut SpaceportWindow,
        window: &mut Window,
        cx: &mut Context<SpaceportWindow>,
    ) {
        match self {
            Self::Workspace(id) => {
                host.select_rex_space(&id, window, cx);
            }
            Self::Agent(key) => {
                host.select_rex_pane(&key, window, cx);
            }
            Self::Herdr {
                endpoint,
                id,
                agent,
            } => {
                let target: NavigationTarget<&str> = if agent {
                    NavigationTarget::Pane(&id)
                } else {
                    NavigationTarget::Workspace(&id)
                };
                host.navigate_endpoint(&endpoint, target, cx);
            }
        }
    }
}

impl Monitor {
    pub(crate) fn step<'a>(
        &'a self,
        host: &SpaceportWindow,
        mut rows: Vec<(usize, &'a str)>,
        agents: bool,
        command: Command,
    ) -> Option<Destination> {
        if self.standalone() {
            rows.clear();
        }
        let first_rex = rows.len();
        // The sidebar numbers a workspace within its host. This index is local to that calculation.
        let rex = host.endpoints.len();
        let mut reports = Vec::new();
        if let Some(snapshot) = &self.observation {
            if agents {
                reports.extend(snapshot.rows.iter().filter(|r| r.agent.is_some()));
                if host.agent_sort == AgentSort::Priority {
                    reports.sort_by_key(|row| row.state);
                }
                rows.extend(reports.iter().map(|row| (rex, row.key.1.as_ref())));
            } else {
                rows.extend(snapshot.spaces.iter().map(|s| (rex, s.id.as_ref())));
            }
        }
        let selected = if self.visible() {
            rex
        } else {
            host.selected_endpoint
        };
        let current = if self.visible() && agents {
            let key = self.space().and_then(|s| s.key());
            reports
                .iter()
                .position(|row| Some(&row.key) == key)
                .map(|i| first_rex + i)
        } else {
            let focused = if self.visible() {
                self.space().map(|s| s.id.as_ref())
            } else {
                host.live.snapshot.as_ref().and_then(|s| {
                    if agents {
                        s.focused_pane_id.as_deref()
                    } else {
                        s.focused_workspace_id.as_deref()
                    }
                })
            };
            rows.iter()
                .position(|&(index, id)| index == selected && Some(id) == focused)
        };
        let index = crate::sidebar::sidebar_step(&rows, current, selected, command)?;
        let &(endpoint, id) = rows.get(index)?;
        if index < first_rex {
            Some(Destination::Herdr {
                endpoint: host.endpoints.get(endpoint)?.id.clone(),
                id: id.to_owned(),
                agent: agents,
            })
        } else if agents {
            Some(Destination::Agent(
                reports.get(index - first_rex)?.key.clone(),
            ))
        } else {
            Some(Destination::Workspace(id.into()))
        }
    }
}
