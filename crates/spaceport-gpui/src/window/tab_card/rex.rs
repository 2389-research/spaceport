// ABOUTME: Finds a Rex tab's panes for its card, and opens the one a row names.
// ABOUTME: Reads the device's observed roster only, and asks the device for nothing.
use super::{
    Contents,
    rows::{PaneRow, PaneTarget, TERMINAL, line, ordered, terminal},
};
use crate::{
    SpaceportWindow,
    icons::AgentIcon,
    rex::{Health, Key, Monitor, Row, Tab},
    sidebar::{rex_state_text, rex_status},
};
use gpui::App;
use spaceport_rex_client::State;
use std::sync::Arc;

/// A tab on a Rex device. The pane it shows changes as focus moves, so a pane
/// names only a detached terminal, which is a tab of one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RexTab {
    device: Option<String>,
    place: Place,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Place {
    Detached(Key),
    Window { session: Arc<str>, id: Arc<str> },
}

impl RexTab {
    pub(crate) fn new(device: Option<&str>, tab: &Tab) -> Self {
        Self {
            device: device.map(str::to_owned),
            place: match &tab.id {
                Some(id) => Place::Window {
                    session: tab.key().0.clone(),
                    id: id.clone(),
                },
                None => Place::Detached(tab.key().clone()),
            },
        }
    }

    fn is(&self, tab: &Tab) -> bool {
        match &self.place {
            Place::Detached(key) => tab.id.is_none() && tab.holds(key),
            Place::Window { session, id } => &tab.key().0 == session && tab.id.as_ref() == Some(id),
        }
    }

    pub(super) fn contents(&self, cx: &App) -> Option<Contents> {
        let monitor = Monitor::find(self.device.as_deref(), cx)?;
        let observation = monitor.observation.as_ref()?;
        let tab = observation
            .spaces
            .iter()
            .flat_map(|space| &space.tabs)
            .find(|tab| self.is(tab))?;
        Some(Contents {
            lost: monitor.session.health() != Health::Live,
            rows: rex_rows(self.device.as_deref(), tab, &observation.rows),
            title: tab.label.clone(),
        })
    }
}

impl SpaceportWindow {
    /// The Rex tab this window shows.
    pub(super) fn shown_rex_tab(&self, cx: &App) -> Option<RexTab> {
        let monitor = Monitor::try_current(cx).filter(|monitor| monitor.shows(self.window_id))?;
        let drawn = monitor.drawn(self.window_id)?;
        let tab = drawn.space.tabs.iter().find(|tab| tab.holds(drawn.key))?;
        Some(RexTab::new(monitor.device.as_deref(), tab))
    }
}

/// A Rex tab's panes. Rex reports no folder, so its rows name none.
pub(super) fn rex_rows(device: Option<&str>, tab: &Tab, rows: &[Row]) -> Vec<PaneRow> {
    let rows = tab
        .panes
        .iter()
        .filter_map(|pane| rows.iter().find(|row| row.key == pane.key))
        .map(|row| {
            let label = line(&row.label);
            let program = row
                .agent
                .as_deref()
                .and_then(line)
                .or_else(|| label.clone())
                .unwrap_or_else(terminal);
            PaneRow {
                closed: false,
                folder: None,
                icon: match &row.agent {
                    Some(agent) => {
                        AgentIcon::from_identity(Some(agent.to_lowercase().as_str())).path()
                    }
                    None => TERMINAL,
                },
                message: row
                    .activity()
                    .as_deref()
                    .and_then(line)
                    .or(label)
                    .filter(|message| *message != program),
                program,
                status: rex_status(row.state),
                target: PaneTarget::Rex(device.map(str::to_owned), row.key.clone()),
                urgent: matches!(row.state, Some(State::Blocked | State::Error)),
                word: row.state.is_some().then(|| rex_state_text(row)),
            }
        })
        .collect();
    ordered(rows)
}
