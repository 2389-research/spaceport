// ABOUTME: Provide the running app's read-only Rex observation to the sidebar and CLI.
// ABOUTME: Leave ordinary Spaceport windows alone without explicit opt-in.
use gpui::{App, Global};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
#[cfg(any(target_os = "macos", target_os = "linux"))]
use spaceport_control_protocol::protocol::rex::Receipt as Record;
#[cfg(any(target_os = "macos", target_os = "linux", test))]
use spaceport_control_protocol::protocol::rex::RecoveryOutcome;
use spaceport_control_protocol::protocol::rex::{Failure, MAX_RECOVERY, Recovery};
use spaceport_rex_client::State;
mod actions;
pub(crate) use actions::{Refusal, Route, route};
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub(crate) mod abilities;
pub(crate) mod attention;
pub(crate) mod budget;
mod connections;
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub(crate) mod doctor;
pub(crate) mod fleet;
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub(crate) mod hosts;
mod navigation;
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub(crate) mod presets;
pub(crate) mod recovery;
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub(crate) mod restore;
mod spaces;
pub(crate) use spaces::Space;
mod panes;
use std::{collections::VecDeque, sync::Arc};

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
    /// Complete rosters this device published while the window held one it had
    /// not taken yet: what its intake was behind by at the last take.
    coalesced: usize,
    pub(crate) collapsed: bool,
    pub(crate) device: Option<String>,
    /// The generation of the connection this device holds, minted by the
    /// runtime when the attempt began. A roster or diagnosis stamped with any
    /// other generation is dropped before it changes state, and a device with
    /// no connection holds none.
    #[cfg_attr(
        not(any(target_os = "macos", target_os = "linux")),
        allow(
            dead_code,
            reason = "2026-12-19: the observer and its handoff run on macOS and Linux only"
        )
    )]
    pub(crate) epoch: Option<spaceport_rex_runtime::epoch::Epoch>,
    /// The one diagnosis that stopped this device, cleared by the next
    /// verified roster.
    #[cfg_attr(
        not(any(target_os = "macos", target_os = "linux")),
        allow(
            dead_code,
            reason = "2026-12-17: the Rex doctor that reads this runs on macOS and Linux only"
        )
    )]
    pub(crate) failure: Option<Failure>,
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    guard: Option<spaceport_rex_client::ssh::Guard>,
    pub(crate) health: Health,
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    input: input::Input,
    pub(crate) observation: Option<Observation>,
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    parked: VecDeque<input::Active>,
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    pending_workspace: Option<Arc<()>>,
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    pin: Option<Arc<spaceport_rex_client::control::Pin>>,
    /// What the last New Workspace asked of this device became: the outcome
    /// the window showed and the step that follows it, which the control
    /// socket reports. It stands until another request settles or this app
    /// run ends, so a reader never sees a lost reply as the one before it.
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    pub(crate) receipt: Option<Record>,
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    pub(crate) reconnect_error: Option<String>,
    /// Bounded, newest last: the attempts and outcomes the doctor reports.
    #[cfg_attr(
        not(any(target_os = "macos", target_os = "linux")),
        allow(
            dead_code,
            reason = "2026-12-17: the Rex doctor that reads this runs on macOS and Linux only"
        )
    )]
    pub(crate) recovery: VecDeque<Recovery>,
    /// Where a restored pane was scrolled to, held until it is attached again.
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    restore_scroll: Option<(Key, u32)>,
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    resume_input: bool,
    /// Where this device is in the retry curve after a loss, and the one attempt
    /// it may still be waiting on; the runtime decides the curve.
    #[cfg_attr(
        not(any(target_os = "macos", target_os = "linux")),
        allow(
            dead_code,
            reason = "2026-12-18: the retry supervisor that reads this runs on macOS and Linux only"
        )
    )]
    retry: spaceport_rex_runtime::recovery::Schedule,
    #[cfg(all(target_os = "macos", feature = "integration-test"))]
    pub(crate) screen_socket: Option<std::os::unix::net::UnixStream>,
    screens: panes::Samples,
    selected: Option<Arc<str>>,
    /// The one window that draws this device's surface. Closing it, or
    /// showing Herdr in its place, leaves the device observant and shown by
    /// no window until one picks it up again.
    surface: Option<gpui::WindowId>,
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    tasks: Vec<gpui::Task<()>>,
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    terminal_attempt: u64,
    view: View,
}
impl Global for Monitor {}

pub(crate) struct Observation {
    #[cfg_attr(
        not(any(target_os = "macos", target_os = "linux")),
        allow(
            dead_code,
            reason = "2026-12-17: the doctor that reads facts is macOS/Linux only"
        )
    )]
    pub(crate) facts: RosterFacts,
    observed_at: u64,
    roster: Value,
    pub(crate) rows: Vec<Row>,
    pub(crate) spaces: Vec<Space>,
}
/// What the doctor reports about a verified roster: its version and counts,
/// never a label or a cell.
#[cfg_attr(
    not(any(target_os = "macos", target_os = "linux")),
    allow(
        dead_code,
        reason = "2026-12-17: the doctor that reads facts is macOS/Linux only"
    )
)]
pub(crate) struct RosterFacts {
    pub(crate) api_revision: u32,
    pub(crate) blocks: usize,
    pub(crate) rex_version: String,
    pub(crate) sessions: usize,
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

/// Whether this app run holds any Rex state a read-only command can report:
/// the preference's device catalog, or an observation.
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub(crate) fn informed(cx: &App) -> bool {
    cx.try_global::<Monitor>().is_some()
        || cx
            .try_global::<crate::menu::devices::RexDevices>()
            .is_some()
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
        "overloaded":monitor.overloaded(),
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

    /// Whether `window` is the one window that draws this device's surface.
    /// The device keeps its observation and its selection; only the window
    /// holding the surface paints it, so two windows never share one view.
    pub(crate) fn shows(&self, window: gpui::WindowId) -> bool {
        self.visible() && self.surface == Some(window)
    }

    /// Claims the surface for `window` when no window holds it, which is how a
    /// window opening after the last one closed brings a device back on screen.
    pub(crate) fn claim_unheld(&mut self, window: gpui::WindowId) {
        if self.surface.is_none() {
            self.take_surface(window);
        }
    }

    /// Gives the surface to `window`, and gives the streams of the window it
    /// came from back to the server: those views belong to that window's
    /// frames, so they are not reused here.
    pub(crate) fn take_surface(&mut self, surface: gpui::WindowId) {
        if self.surface == Some(surface) {
            return;
        }
        self.surface = Some(surface);
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        {
            self.resume_input = false;
            self.input.release();
            self.parked.clear();
        }
    }

    /// Gives the surface back only if `window` was the one holding it, which
    /// is what a closing window asks.
    pub(crate) fn release_window(&mut self, window: gpui::WindowId) {
        if self.surface == Some(window) {
            self.release_surface();
        }
    }

    /// Ends this window's hold on the surface. Nothing samples or types until
    /// a window shows the device again; the sessions stay where they are.
    pub(crate) fn release_surface(&mut self) {
        self.surface = None;
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        {
            self.resume_input = false;
            self.input.release();
            self.parked.clear();
        }
    }

    pub(crate) fn show_herdr(cx: &mut gpui::Context<crate::SpaceportWindow>) {
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        if cx
            .try_global::<Self>()
            .is_some_and(Self::choosing_a_destination)
        {
            // The placeholder owns no connection. Release it when the user picks Herdr.
            if let Some(next) = cx
                .global_mut::<crate::menu::devices::RexDevices>()
                .background
                .pop()
            {
                cx.set_global(next);
            } else {
                cx.remove_global::<Self>();
            }
            cx.notify();
            return;
        }
        if cx
            .try_global::<Self>()
            .is_some_and(|m| matches!(m.view, View::Rex | View::Choosing))
        {
            let monitor = cx.global_mut::<Self>();
            #[cfg(any(target_os = "macos", target_os = "linux"))]
            monitor.park_input();
            monitor.view = View::Herdr;
            // Retain the owner of the parked views. A different window must
            // release them, while this window can reuse them on return.
            cx.notify();
        }
    }

    /// A shared window left without a device by an explicit disconnect. Its
    /// Rex surface keeps the keyboard off the Herdr shell underneath until
    /// the user chooses Herdr or another device.
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    pub(crate) fn choosing(surface: gpui::WindowId) -> Self {
        Self {
            surface: Some(surface),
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
        #[cfg(any(target_os = "macos", target_os = "linux", test))]
        let reconnected = self.health != Health::Live;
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
        self.failure = None;
        self.retry.verified();
        #[cfg(any(target_os = "macos", target_os = "linux", test))]
        if reconnected {
            remember_recovery(&mut self.recovery, RecoveryOutcome::Connected, None);
        }
        self.observation = Some(observation);
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        self.check_input();
    }

    /// Records that the app is opening this device again, which is the first
    /// entry of a recovery the doctor reports.
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    pub(crate) fn attempting(&mut self) {
        self.retry.began();
        remember_recovery(&mut self.recovery, RecoveryOutcome::Attempted, None);
    }

    /// Ends this observation epoch with the failure it ended on. An earlier
    /// roster stands, so its panes keep showing the last verified state, and
    /// a channel lost under one is a stale roster rather than an unreachable
    /// device.
    pub(crate) fn fail(&mut self, failure: Failure) {
        let failure = if self.observation.is_some() && failure == Failure::Unreachable {
            Failure::StaleRoster
        } else {
            failure
        };
        // Only a device that answered before is opened again by the app: a
        // first attempt that verified nothing is the user's to retry from the
        // picker. The epoch names the device it was minted for, so the retry is
        // scattered by the address the connection was opened on even when the
        // window holds no target string (the preview device).
        if self.observation.is_some() {
            let key = self.epoch.as_ref().map_or_else(
                || {
                    spaceport_rex_runtime::device::DeviceKey::new(
                        self.device.as_deref().unwrap_or_default(),
                    )
                },
                |epoch| epoch.device().clone(),
            );
            self.retry.failed(failure, &key, std::time::Instant::now());
        }
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        if !self.retry.waiting() {
            self.resume_input = false;
        }
        self.failure = Some(failure);
        remember_recovery(&mut self.recovery, RecoveryOutcome::Failed, Some(failure));
        self.stop(failure)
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

    fn stop(&mut self, failure: Failure) {
        // The connection this device held is over: nothing stamped with its
        // generation may change state after this.
        self.epoch = None;
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        self.guard.take();
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        {
            // Stop both observation tasks, including a sleeping screen retry.
            self.tasks.clear();
            // A cancelled supervisor cannot run its own cleanup.
            self.retry.disarm();
            self.pending_workspace = None;
            self.input.release();
            self.parked.clear();
        }
        self.health = match failure {
            _ if self.observation.is_some() => Health::Stale,
            Failure::AuthorizationDenied | Failure::ChangedIdentity => Health::Denied,
            _ => Health::Error,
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
            facts: RosterFacts {
                api_revision: roster.api_revision,
                blocks: roster.sessions.iter().map(|s| s.blocks.len()).sum(),
                rex_version: roster.rex_version.clone(),
                sessions: roster.sessions.len(),
            },
            observed_at: utc_seconds(),
            roster: serde_json::to_value(roster)?,
            rows,
            spaces,
        })
    }
}

/// The recovery history keeps its newest [`MAX_RECOVERY`] entries, so a long
/// session reports its latest attempts and never a growing list.
#[cfg(any(target_os = "macos", target_os = "linux", test))]
fn remember_recovery(
    recovery: &mut VecDeque<Recovery>,
    outcome: RecoveryOutcome,
    failure: Option<Failure>,
) {
    recovery.push_back(Recovery {
        at: utc_seconds(),
        outcome,
        failure,
    });
    while recovery.len() > MAX_RECOVERY {
        recovery.pop_front();
    }
}

/// Unix seconds, clamped at zero: the app's one clock for reported times.
#[cfg(any(target_os = "macos", target_os = "linux", test))]
pub(crate) fn utc_seconds() -> u64 {
    chrono::Utc::now().timestamp().max(0) as u64
}

#[cfg(test)]
pub(crate) mod tests;
