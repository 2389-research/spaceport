// ABOUTME: Provide the running app's read-only Rex observation to the sidebar and CLI.
// ABOUTME: Leave ordinary Spaceport windows alone without explicit opt-in.
use gpui::App;
use serde_json::{Value, json};
#[cfg(any(target_os = "macos", target_os = "linux", test))]
use spaceport_control_protocol::protocol::rex::RecoveryOutcome;
use spaceport_control_protocol::protocol::rex::{Failure, MAX_RECOVERY, Recovery};
use spaceport_rex_client::State;
pub(crate) use spaceport_rex_runtime::session::Health;
use spaceport_rex_runtime::{
    device::DeviceKey, recovery::Disposition, registry::HasSession, session::Session,
};
mod actions;
pub(crate) use actions::{Refusal, Route, refuses_silently, route};
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub(crate) mod abilities;
pub(crate) mod attention;
pub(crate) mod budget;
mod connections;
pub(crate) use connections::Fleet;
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub(crate) mod catalog;
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub(crate) mod doctor;
pub(crate) mod fleet;
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub(crate) mod hosts;
mod navigation;
mod selection;
pub(crate) use selection::Drawn;
use selection::Selection;
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub(crate) mod presets;
pub(crate) mod recovery;
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub(crate) mod restore;
pub(crate) mod resume;
mod spaces;
pub(crate) use spaces::{Space, Tab};
mod panes;
#[cfg(any(target_os = "macos", target_os = "linux", test))]
pub(crate) mod tab_menu;
#[cfg(any(target_os = "macos", target_os = "linux", test))]
mod tear_off;
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub(crate) mod transfer;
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

/// A workspace whose only tab moved to another workspace on the same device.
/// Rex keeps the workspace, so the window drawing it says what became of the
/// tab rather than showing a device with nothing on it.
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub(crate) struct Emptied {
    pub(crate) from: Arc<str>,
    /// The workspace the tab moved to, which the state names.
    pub(crate) to: String,
}

#[derive(Default)]
pub(crate) struct Monitor {
    pub(crate) collapsed: bool,
    /// The saved target this view shows. A window that holds no destination,
    /// or one opened on a fixture address, shows none.
    pub(crate) device: Option<DeviceKey>,
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    input: input::Input,
    /// The workspaces windows gave to other windows, each naming the window
    /// that gave it away and the one that took it. The device keeps observing
    /// them: only which window draws them changes.
    #[cfg(any(target_os = "macos", target_os = "linux", test))]
    moved: Vec<tear_off::Moved>,
    /// The workspaces a tab moved out of, newest last and bounded: each one
    /// stays listed and empty until a tab arrives there.
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    emptied: Vec<Emptied>,
    /// The panes whose tab is being moved to another workspace. Their streams
    /// end because the tab left, never because the program did.
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    moving: Vec<Key>,
    /// The blocks a move took, whose stream is reopened through the
    /// destination: no key reaches the shell until that stream paints.
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    reopening: Vec<Arc<str>>,
    pub(crate) observation: Option<Observation>,
    /// What Rex last said about the selected workspace's resume records.
    /// The read names its own workspace, so a report for another one is never
    /// shown under the workspace a window selects next.
    pub(crate) resume: Option<spaceport_backend::resume::Report>,
    /// The workspace a window's pane details page names, while that page is
    /// open: the resume read covers it even when another window of this device
    /// drew last, so the page never waits on a report for another workspace.
    pub(crate) resume_page: Option<Arc<str>>,
    /// Where this device points while no window draws it: the pane a launch
    /// restored, or the first workspace of its roster. A window starts from
    /// this place and keeps its own from then on.
    own: Selection,
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    parked: VecDeque<input::Active>,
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
    #[cfg(all(target_os = "macos", feature = "integration-test"))]
    pub(crate) screen_socket: Option<std::os::unix::net::UnixStream>,
    screens: panes::Samples,
    /// The connection record the runtime owns: this device's generation,
    /// health, retry place and streams. The window holds the view of it and
    /// never mints a generation or ends a connection of its own.
    pub(crate) session: Session,
    /// The windows drawing this device's surface, each with its own place in
    /// the roster and the one that picked last standing last. A device with
    /// none draws nothing and types nothing; showing Herdr releases their
    /// streams and keeps their places, and the device stays observant until a
    /// window picks it up again.
    surfaces: Vec<selection::Surface>,
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    tasks: Vec<gpui::Task<()>>,
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    terminal_attempt: u64,
    view: View,
}

impl HasSession for Monitor {
    fn session(&self) -> &Session {
        &self.session
    }

    fn session_mut(&mut self) -> &mut Session {
        &mut self.session
    }

    fn device(&self) -> Option<&DeviceKey> {
        self.device.as_ref()
    }
}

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

/// One pane's place on one device, as the runtime names it: the session and
/// block the server gave it, unique within that device only.
pub(crate) type Key = spaceport_rex_runtime::terminal::SessionKey;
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
    /// What a search names: the row's title, label, program, native IDs, the
    /// state word it shows and every report's text, app and owner.
    pub(crate) fn matches(&self, query: &str) -> bool {
        if query.is_empty() {
            return true;
        }
        let query = query.to_lowercase();
        let has = |text: &str| text.to_lowercase().contains(&query);
        [
            Some(self.title.as_str()),
            Some(self.label.as_str()),
            Some(self.key.0.as_ref()),
            Some(self.key.1.as_ref()),
            self.agent.as_deref(),
        ]
        .into_iter()
        .flatten()
        .any(has)
            || self
                .state
                .is_some_and(|state| has(fleet::state_word(state, self.reported)))
            || self.reports.iter().any(|report| report.matches(&query))
    }

    /// What the terminal says it is doing, and why it holds its state: the
    /// most urgent report that gives either. A blocked child names itself
    /// under an idle parent. Never screen text.
    pub(crate) fn activity(&self) -> Option<String> {
        fleet::driving(&self.reports).and_then(fleet::Report::activity)
    }
}

/// Whether Rex is on in this app run: the saved device catalog, or a device
/// this run registered. A run with neither is off, and a read-only command
/// refuses it rather than answering an empty one.
#[cfg(any(target_os = "macos", target_os = "linux", test))]
pub(crate) fn informed(cx: &App) -> bool {
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    if cx
        .try_global::<crate::menu::devices::RexDevices>()
        .is_some()
    {
        return true;
    }
    !Monitor::all(cx).is_empty()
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
    let monitor = Monitor::try_current(cx)?;
    // A window waiting for a destination reports no device, as one with none.
    if monitor.choosing_a_destination() {
        return None;
    }
    let observation = monitor.observation.as_ref();
    let mut reply = json!({
        "state":monitor.session.health(),
        "observed_at":observation.map(|o|o.observed_at),
        "overloaded":monitor.session.overloaded(),
        "roster":observation.map(|o|&o.roster)
    });
    if let Some(health) = monitor.screens.health {
        reply["selected"]=monitor.shown().map(|drawn|{
            let (space,tab,key)=(drawn.space,drawn.tab,drawn.key);
            let frame=monitor.screen(key,space.revision);
            let state=match (monitor.session.health(),health,frame){
                (Health::Live,_,_) if !drawn.pane.supported || monitor.unavailable(key,space.revision)=>Health::Error,
                (Health::Live,Health::Live,None)=>Health::Connecting,
                (Health::Live,state,_)=>state,
                (state,_,_)=>state,
            };
            json!({"session_id":key.0.as_ref(),"window_id":tab.id.as_deref(),"block_id":key.1.as_ref(),"state":state,"read_only":true,"panes":tab.panes.len(),"columns":frame.map(|f|f.width),"rows":frame.map(|f|f.height)})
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

    /// Ends what this device holds for its surface: one input attachment and
    /// the parked views of the window it came from. Nothing types into it
    /// until a window takes the surface again; the sessions stay where they
    /// are, and so does the observation.
    fn release_streams(&mut self) {
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        {
            self.resume_input = false;
            self.input.release();
            self.parked.clear();
        }
    }

    pub(crate) fn show_herdr(cx: &mut gpui::Context<crate::SpaceportWindow>) {
        if Monitor::try_current(cx).is_some_and(Self::choosing_a_destination) {
            // The placeholder owns no connection. Release it when the user picks Herdr.
            Monitor::release_placeholder(cx);
            cx.notify();
            return;
        }
        if Monitor::try_current(cx).is_some_and(|m| matches!(m.view, View::Rex | View::Choosing)) {
            let monitor = Monitor::current_mut(cx);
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
            surfaces: vec![selection::Surface {
                selection: None,
                window: surface,
            }],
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
    pub(crate) fn publish(&mut self, observation: Observation) {
        #[cfg(any(target_os = "macos", target_os = "linux", test))]
        let reconnected = self.session.health() != Health::Live;
        if self.observation.is_none() && self.own.space().is_none() {
            self.own
                .start_at(observation.spaces.first().map(|s| s.id.clone()));
        }
        self.session.verified();
        #[cfg(any(target_os = "macos", target_os = "linux", test))]
        if reconnected {
            remember_recovery(&mut self.recovery, RecoveryOutcome::Connected, None);
        }
        self.observation = Some(observation);
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        {
            // A workspace a fresh roster names with tabs in it is no longer
            // the workspace a tab moved out of.
            self.forget_filled();
            self.check_input();
        }
    }

    /// Records that the app is opening this device again, which is the first
    /// entry of a recovery the doctor reports.
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    pub(crate) fn attempting(&mut self) {
        self.session.attempting();
        remember_recovery(&mut self.recovery, RecoveryOutcome::Attempted, None);
    }

    /// Ends this observation epoch with the failure it ended on. An earlier
    /// roster stands, so its panes keep showing the last verified state, and
    /// a channel lost under one is a stale roster rather than an unreachable
    /// device. The connection ends in one place, the runtime's record, which
    /// also ends the pending operation with the epoch, and the window releases
    /// what it still held for it on the same edge: its tasks, its input
    /// attachment and its parked streams. A lost device never keeps a live
    /// attachment.
    pub(crate) fn fail(&mut self, failure: Failure) {
        let disposition = self.session.ended(failure);
        // A device the app tries again keeps the keyboard it had only while
        // its wait stands; one only a person can reopen gives it up.
        let retrying = disposition == Disposition::Retry && self.session.schedule().waiting();
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        {
            self.release_connection();
            if !retrying {
                self.resume_input = false;
            }
        }
        #[cfg(not(any(target_os = "macos", target_os = "linux")))]
        let _ = retrying;
        #[cfg(any(target_os = "macos", target_os = "linux", test))]
        if let Some(failure) = self.session.failure() {
            remember_recovery(&mut self.recovery, RecoveryOutcome::Failed, Some(failure));
        }
    }

    /// Drops what the window held for the connection that ended, so nothing
    /// outlives it: both observation tasks, including a sleeping screen retry,
    /// the one input attachment and every parked stream. The pending operation
    /// ended with the epoch in `Session::ended`.
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    fn release_connection(&mut self) {
        // Stop both observation tasks, including a sleeping screen retry.
        self.tasks.clear();
        self.input.release();
        self.parked.clear();
        // A resume report answers for a workspace of a connection that is gone.
        self.resume = None;
    }

    #[cfg(all(target_os = "macos", feature = "integration-test"))]
    pub(crate) fn interrupt_device(&mut self) {
        self.session.release_guard();
    }

    /// Holds a verified identity without a transport, for tests that check
    /// which pane an input request opens.
    #[cfg(all(test, any(target_os = "macos", target_os = "linux")))]
    pub(crate) fn accept_input(&mut self, pin: spaceport_rex_client::control::Pin) {
        self.session.hold_pin(Arc::new(pin));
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

    /// Unix seconds this roster was observed at, which is what a fleet row
    /// dates it by.
    pub(crate) fn observed_at(&self) -> u64 {
        self.observed_at
    }

    /// The server instance this roster answered as, when it named one: a
    /// changed instance is a server restart whose old rows the inbox cannot
    /// read again.
    #[cfg_attr(
        not(any(target_os = "macos", target_os = "linux")),
        allow(
            dead_code,
            reason = "2026-12-23: only the macOS/Linux Rex worker feeds the attention inbox"
        )
    )]
    pub(crate) fn instance_id(&self) -> Option<&str> {
        self.roster.get("instance_id").and_then(Value::as_str)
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

#[cfg(all(test, any(target_os = "macos", target_os = "linux")))]
impl Monitor {
    /// How many tasks this window holds: a lost connection drops them all, and
    /// one waiting retry is one task.
    pub(crate) fn task_count(&self) -> usize {
        self.tasks.len()
    }
}

#[cfg(test)]
pub(crate) mod tests;
