// ABOUTME: Provide the running app's read-only Rex observation to the sidebar and CLI.
// ABOUTME: Leave ordinary Spaceport windows alone without explicit opt-in.
use gpui::{App, Global};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use spaceport_rex_client::State;
mod connections;
pub(crate) mod fleet;
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub(crate) mod hosts;
mod navigation;
pub(crate) use navigation::allows;
mod spaces;
pub(crate) use spaces::Space;
mod panes;
use std::sync::Arc;

#[cfg(all(target_os = "macos", feature = "rex-terminal-preview"))]
pub(crate) mod desktop;
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub(crate) mod input;
#[cfg(any(target_os = "macos", target_os = "linux"))]
mod worker;
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub(crate) mod workspace;
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub(crate) use worker::Ready;
#[cfg(target_os = "macos")]
pub(crate) use worker::install;

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Health {
    #[default]
    Connecting,
    Live,
    Stale,
    Denied,
    Error,
}

/// Fixture launches have no Herdr endpoint. A shared window starts on Herdr.
/// Losing a Rex session must never hand the keyboard to the hidden shell.
#[derive(Default, PartialEq, Eq)]
enum View {
    #[default]
    Standalone,
    Herdr,
    Rex,
    /// A shared window whose device was disconnected: the Rex surface stays
    /// up with no destination, so no key reaches the Herdr shell behind it
    /// until the user chooses one.
    Choosing,
}

#[derive(Default)]
pub(crate) struct Monitor {
    pub(crate) collapsed: bool,
    pub(crate) device: Option<String>,
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    guard: Option<spaceport_rex_client::ssh::Guard>,
    pub(crate) health: Health,
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    input: input::Input,
    pub(crate) observation: Option<Observation>,
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    parked: std::collections::VecDeque<input::Active>,
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    pending_workspace: Option<Arc<()>>,
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    pin: Option<Arc<spaceport_rex_client::control::Pin>>,
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    pub(crate) reconnect_error: Option<String>,
    screens: panes::Samples,
    selected: Option<Arc<str>>,
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    tasks: Vec<gpui::Task<()>>,
    view: View,
}
impl Global for Monitor {}

pub(crate) struct Observation {
    observed_at: u64,
    roster: Value,
    pub(crate) rows: Vec<Row>,
    pub(crate) spaces: Vec<Space>,
}
pub(crate) type Key = (Arc<str>, Arc<str>);
pub(crate) struct Row {
    pub(crate) agent: Option<String>,
    pub(crate) detached: bool,
    pub(crate) key: Key,
    /// The block's own label, before the session's name is added to the title.
    pub(crate) label: String,
    pub(crate) reported: bool,
    pub(crate) reports: Vec<fleet::Report>,
    pub(crate) state: Option<State>,
    pub(crate) title: String,
}

impl Row {
    pub(crate) fn matches(&self, query: &str) -> bool {
        query.is_empty() || self.title.to_lowercase().contains(query)
    }
}

pub(crate) fn report(cx: &App) -> Option<Value> {
    let report = observation_report(cx);
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    if let Some(devices) = cx.try_global::<crate::menu::devices::RexDevices>() {
        return Some(devices.report(report, cx));
    }
    report
}

fn observation_report(cx: &App) -> Option<Value> {
    let monitor = cx.try_global::<Monitor>()?;
    // A window waiting for a destination reports no device, as one with none.
    if monitor.choosing_a_destination() {
        return None;
    }
    let observation = monitor.observation.as_ref();
    let mut reply = json!({
        "state":monitor.health,
        "observed_at":observation.map(|o|o.observed_at),
        "roster":observation.map(|o|&o.roster)
    });
    if let Some(health) = monitor.screens.health {
        reply["selected"]=monitor.space().and_then(|s|{
            let tab=s.tab()?;
            let key=tab.key();
            let frame=monitor.screen(key,s.revision);
            let state=match (monitor.health,health,frame){
                (Health::Live,_,_) if !tab.current().supported || monitor.unavailable(key,s.revision)=>Health::Error,
                (Health::Live,Health::Live,None)=>Health::Connecting,
                (Health::Live,state,_)=>state,
                (state,_,_)=>state,
            };
            Some(json!({"session_id":key.0.as_ref(),"window_id":tab.id.as_deref(),"block_id":key.1.as_ref(),"state":state,"read_only":true,"panes":tab.panes.len(),"columns":frame.map(|f|f.width),"rows":frame.map(|f|f.height)}))
        }).unwrap_or_default();
    }
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    monitor.input.describe(&mut reply, cx);
    Some(reply)
}

#[cfg(any(target_os = "macos", target_os = "linux", test))]
impl Monitor {
    pub(crate) fn alongside_herdr() -> Self {
        Self {
            view: View::Herdr,
            ..Self::default()
        }
    }

    pub(crate) fn standalone(&self) -> bool {
        self.view == View::Standalone
    }

    pub(crate) fn visible(&self) -> bool {
        self.view != View::Herdr
    }

    pub(crate) fn show_herdr(cx: &mut gpui::Context<crate::SpaceportWindow>) {
        if cx
            .try_global::<Self>()
            .is_some_and(|m| matches!(m.view, View::Rex | View::Choosing))
        {
            let monitor = cx.global_mut::<Self>();
            #[cfg(any(target_os = "macos", target_os = "linux"))]
            monitor.park_input();
            monitor.view = View::Herdr;
            cx.notify();
        }
    }

    /// A shared window left without a device by an explicit disconnect. Its
    /// Rex surface keeps the keyboard off the Herdr shell underneath until
    /// the user chooses Herdr or another device.
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    pub(crate) fn choosing() -> Self {
        Self {
            view: View::Choosing,
            ..Self::default()
        }
    }

    pub(crate) fn choosing_a_destination(&self) -> bool {
        self.view == View::Choosing
    }

    pub(crate) fn samples_screens(&self) -> bool {
        self.screens.health.is_some()
    }
    pub(crate) fn publish(&mut self, mut observation: Observation) {
        if self.observation.is_none() && self.selected.is_none() {
            self.selected = observation.spaces.first().map(|s| s.id.clone());
        }
        if let Some(old) = &self.observation {
            for space in &mut observation.spaces {
                if let Some(previous) = old.spaces.iter().find(|s| s.id == space.id) {
                    space.restore(previous);
                }
            }
        }
        self.health = Health::Live;
        self.observation = Some(observation);
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        self.check_input();
    }
    #[cfg(all(target_os = "macos", feature = "integration-test"))]
    pub(crate) fn interrupt_device(&mut self) {
        self.guard.take();
    }

    /// Holds a verified identity without a transport, for tests that check
    /// which pane an input request opens.
    #[cfg(all(test, any(target_os = "macos", target_os = "linux")))]
    pub(crate) fn accept_input(&mut self, pin: spaceport_rex_client::control::Pin) {
        self.pin = Some(Arc::new(pin));
    }

    fn fail(&mut self, denied: bool) {
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        self.guard.take();
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        {
            self.pending_workspace = None;
            self.input.release();
            self.parked.clear();
        }
        self.health = if self.observation.is_some() {
            Health::Stale
        } else if denied {
            Health::Denied
        } else {
            Health::Error
        };
    }
}

#[cfg(any(target_os = "macos", target_os = "linux", test))]
impl Observation {
    pub(crate) fn prepare(
        roster: &spaceport_rex_client::Roster,
    ) -> spaceport_rex_client::Result<Self> {
        use crate::notifications::safe_text;
        let mut rows = Vec::new();
        let mut spaces = Vec::new();
        for session in &roster.sessions {
            let session_key: Arc<str> = session.session_id.as_str().into();
            let name = safe_text(
                if session.label.is_empty() {
                    &session.session_id
                } else {
                    &session.label
                },
                256,
            );
            let start = rows.len();
            for block in &session.blocks {
                if rows.len() >= 512 {
                    return Err(spaceport_rex_client::Error::TooLarge);
                }
                let label = safe_text(
                    if block.label.is_empty() {
                        &block.block_id
                    } else {
                        &block.label
                    },
                    256,
                );
                let state = block.attention();
                let agent = block
                    .status
                    .as_ref()
                    .and_then(|s| s.records.iter().find(|record| Some(record.state) == state))
                    .and_then(|record| record.effective_app.as_deref())
                    .or(block.creator_name.as_deref().filter(|_| state.is_none()))
                    .map(|s| safe_text(s, 128))
                    .unwrap_or_default();
                // Truncation must preserve the part that distinguishes sibling blocks.
                let title = if agent.is_empty() || agent == label {
                    format!("{label} · {name}")
                } else {
                    format!("{agent} · {label} · {name}")
                };
                rows.push(Row {
                    agent: (state.is_some() && !agent.is_empty()).then_some(agent),
                    detached: block.window_id.is_none(),
                    key: (session_key.clone(), block.block_id.as_str().into()),
                    label: label.clone(),
                    reported: block.status.as_ref().is_some_and(|s| !s.records.is_empty()),
                    reports: block
                        .status
                        .as_ref()
                        .map(|status| status.records.iter().map(fleet::Report::of).collect())
                        .unwrap_or_default(),
                    state,
                    title,
                });
            }
            spaces.push(Space::prepare(session, session_key, name, &rows[start..]));
        }
        rows.sort_by_key(|r| r.state.unwrap_or(State::Unknown));
        Ok(Self {
            observed_at: chrono::Utc::now().timestamp().max(0) as u64,
            roster: serde_json::to_value(roster)?,
            rows,
            spaces,
        })
    }
}

#[cfg(test)]
pub(crate) mod tests;
