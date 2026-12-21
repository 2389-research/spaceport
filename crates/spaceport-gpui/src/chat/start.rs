//! Starting a new chat from this window: a tab in the focused workspace, in
//! the focused pane's folder, running the ACP helper that came with this
//! app for the agent the user picked. Once the program reports its pane,
//! discovery attaches the chat view as for any other chat.
//!
//! The endpoint API has no method that starts a command, so this follows the
//! closed-agent reopen: `tab.create` through the connection's script slot,
//! then one fixed line typed into the shell of the pane it made. The
//! program's path rides in the tab's environment rather than in the line,
//! so nothing typed depends on where the app is installed, and the agent's
//! name comes from the shared table, never from daemon text.

use crate::{
    NavigationTarget, SpaceportWindow,
    browser::GroupId,
    i18n::{Localize, fl},
    window::Flash,
};
use gpui::{prelude::*, *};
use serde_json::json;
use spaceport_chat_protocol::Agent;
use spaceport_client::Method;
use spaceport_control_protocol::protocol::chat::CREATION_WAIT_SECONDS;
use std::{
    path::{Path, PathBuf},
    sync::{Arc, mpsc},
    time::{Duration, Instant},
};

#[cfg(feature = "integration-test")]
#[path = "start/native.rs"]
pub(crate) mod native;

/// The environment variable the typed line runs the program from.
pub(crate) use spaceport_chat_core::env::PROGRAM_ENV;
/// The legacy lookup name; the shared locator prefers the app-owned helper.
const PROGRAM: &str = if cfg!(windows) {
    "herdr-acp.exe"
} else {
    "herdr-acp"
};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    // keep-sorted start
    #[error("{} is not installed on this host", .0.display_name())]
    AgentMissing(Agent),
    #[error("Select a Core terminal tab before starting a chat in this group")]
    CoreTerminalRequired,
    #[error("ACP chats are off in Settings")]
    Disabled,
    #[error(transparent)]
    Environment(#[from] super::env::Error),
    #[error("{app} is not connected", app = crate::constants::WINDOW_TITLE)]
    NotConnected,
    #[error("chats start on this machine's Herdr or an SSH host's")]
    NotLocal,
    #[error("no workspace is focused")]
    NoWorkspace,
    #[error("{program} was not found beside {app} or on PATH", program = Program::file_name(), app = crate::constants::WINDOW_TITLE)]
    ProgramMissing,
    #[error("{app} is still looking for {program}", app = crate::constants::WINDOW_TITLE, program = Program::file_name())]
    ProgramUnknown,
    #[error("{0}")]
    Request(#[source] Arc<spaceport_client::Error>),
    #[error("Herdr's answer did not name the chat's tab")]
    Response,
    #[error("another tab is still opening")]
    SlotBusy,
    #[error("{0}")]
    Start(#[source] Arc<crate::Error>),
    #[error("Herdr did not open the chat's tab in time")]
    Timeout,
    // keep-sorted end
}

/// Where the ACP helper this window starts chats with is, once looked for.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) enum Program {
    #[default]
    Unknown,
    Looking,
    Found(PathBuf),
    Missing,
}

impl Program {
    /// The preferred helper filename shown while its actual path is unresolved.
    pub(crate) fn file_name() -> String {
        crate::bundled::preferred_name(PROGRAM).unwrap_or_else(|| PROGRAM.to_owned())
    }

    /// The program found on this machine. A lookup not yet finished is not
    /// a missing program: it may still find one.
    pub(crate) fn found(&self) -> Result<&Path, Error> {
        match self {
            Self::Found(program) => Ok(program),
            Self::Missing => Err(Error::ProgramMissing),
            Self::Unknown | Self::Looking => Err(Error::ProgramUnknown),
        }
    }
}

/// The program beside this app's executable, as the bundle and `cargo
/// build` lay it out, else the first on the login shell's `PATH`. Blocking:
/// run it off the UI thread.
pub(crate) fn locate() -> Option<PathBuf> {
    crate::bundled::locate(PROGRAM)
}

#[cfg(test)]
pub(crate) fn locate_in(exe: Option<&Path>, path: Option<&std::ffi::OsStr>) -> Option<PathBuf> {
    crate::bundled::locate_in(PROGRAM, exe, path)
}

/// The line typed into the new tab's shell. On Unix `sh` runs it, so it
/// reads the same from bash, zsh, fish, or nushell; on Windows it is the
/// PowerShell Herdr gives panes. A leading space keeps it out of the history
/// of shells that honor that. The shell stays when the chat quits, so an
/// agent that failed to start leaves its message on screen.
pub(crate) fn command_line(agent: Agent) -> String {
    if cfg!(windows) {
        format!("& $env:{PROGRAM_ENV} {agent}")
    } else {
        format!(" sh -c 'exec \"${PROGRAM_ENV}\" {agent}'")
    }
}

/// The line typed into a new tab on an SSH host: the first `herdr-acp`
/// found there, `~/.herdr/bin` before the rest, else a message saying where
/// to install it, which stays on screen.
pub(crate) fn remote_command_line(agent: Agent) -> String {
    format!(
        " sh -c '{}'",
        super::remote_program_script(&agent.to_string())
    )
}

/// The `tab.create` a chat runs in, labelled after its agent, with the
/// `[chat.env]` variables in its environment. A local chat also carries
/// this app's program there; a remote one finds its host's own.
pub(crate) fn tab_params(
    workspace: &str,
    cwd: Option<&str>,
    agent: Agent,
    program: Option<&Path>,
    extra: &std::collections::BTreeMap<String, String>,
) -> serde_json::Value {
    let mut params = json!({
        "workspace_id": workspace,
        "label": agent.display_name(),
        "focus": true,
    });
    let mut env: serde_json::Map<String, serde_json::Value> = extra
        .iter()
        .map(|(name, value)| (name.clone(), json!(value)))
        .collect();
    if let Some(program) = program {
        env.insert(PROGRAM_ENV.to_owned(), json!(program.to_string_lossy()));
    }
    if !env.is_empty() {
        params["env"] = serde_json::Value::Object(env);
    }
    if let Some(cwd) = cwd {
        params["cwd"] = json!(cwd);
    }
    params
}

/// The daemon-acknowledged IDs of a newly created chat tab.
#[derive(Debug)]
pub(crate) struct Created {
    pub(crate) tab_id: String,
    pub(crate) pane_id: String,
}

/// Where a start's outcome arrives once the daemon answers. A dropped
/// sender means the outcome is unknown.
pub(crate) type Receipt = mpsc::Receiver<crate::Result<Created, Arc<crate::Error>>>;
type Reporter = mpsc::SyncSender<crate::Result<Created, Arc<crate::Error>>>;

/// A chat whose tab is being made, fenced by the selection, connection, and
/// daemon boot it was asked of.
#[derive(Debug)]
pub(crate) struct Starting {
    agent: Agent,
    /// Whether the chat runs on an SSH host, so its line finds the host's
    /// own program.
    remote: bool,
    boot: String,
    /// When the start gives up waiting for the tab, the same wait `chat new`
    /// promises its caller.
    pub(crate) deadline: Instant,
    endpoint: (u64, u64),
    endpoint_id: String,
    request: String,
    report: Reporter,
}

/// Where a new chat would run, before it starts: the host a launcher states
/// and the folder the daemon gives the focused pane.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Entry {
    pub(crate) folder: Option<String>,
    pub(crate) host: super::identity::Host,
}

impl Entry {
    /// The tooltip a New Chat launcher shows for `agent`.
    pub(crate) fn line(&self, agent: &str) -> String {
        super::identity::entry_line(agent, &self.host, self.folder.as_deref())
    }

    /// The dimmed text a New Chat menu row shows.
    pub(crate) fn detail(&self) -> String {
        super::identity::entry_detail(&self.host, self.folder.as_deref())
    }
}

impl SpaceportWindow {
    /// Looks for the program once, off the UI thread.
    pub(super) fn locate_chat_program(&mut self, cx: &mut Context<Self>) {
        if self.chats.program != Program::Unknown {
            return;
        }
        self.chats.program = Program::Looking;
        let found = cx.background_executor().spawn(async { locate() });
        cx.spawn(async move |this, cx| {
            let found = found.await;
            let _ = this.update(cx, |this, cx| {
                this.chats.program = found.map_or(Program::Missing, Program::Found);
                cx.notify();
            });
        })
        .detach();
    }

    /// Whether this window can start a chat now: the selected Herdr runs on
    /// this machine and the program is here, or it runs on an SSH host,
    /// whose own program the new tab looks for.
    pub(crate) fn can_start_chat(&self) -> bool {
        if !self.config.features.acp_chats {
            return false;
        }
        match self.chat_route() {
            Some(super::Route::Local) => matches!(self.chats.program, Program::Found(_)),
            Some(super::Route::Ssh(_)) => true,
            None => false,
        }
    }

    pub(super) fn chat_route(&self) -> Option<super::Route> {
        self.endpoints
            .get(self.selected_endpoint)
            .and_then(|endpoint| super::discovery::route(&endpoint.connection.target, &self.live))
    }

    /// The host and folder a new chat from `group` would use, or why none can
    /// start there. Read-only: the launchers state it before the first send.
    pub(crate) fn chat_entry(&self, group: Option<GroupId>, cx: &App) -> Result<Entry, Error> {
        if !self.config.features.acp_chats {
            return Err(Error::Disabled);
        }
        if self.core_chat_group_tab(group, cx).is_some() {
            // A herdr-core split runs on this machine, whatever machine the
            // tab's panes are on, so the program has to be here.
            self.chats.program.found()?;
            return Ok(Entry {
                folder: None,
                host: super::identity::Host::Local,
            });
        }
        if self.selected_core_group().is_some() {
            return Err(Error::CoreTerminalRequired);
        }
        let host = match self.chat_route().ok_or(Error::NotLocal)? {
            super::Route::Local => {
                self.chats.program.found()?;
                super::identity::Host::Local
            }
            super::Route::Ssh(host) => super::identity::Host::Ssh(host),
        };
        let snapshot = self
            .live
            .snapshot
            .as_deref()
            .filter(|_| self.live.status.is_connected())
            .ok_or(Error::NotConnected)?;
        let pane = snapshot
            .focused_pane_id
            .as_deref()
            .and_then(|id| snapshot.panes.iter().find(|pane| pane.pane_id == id));
        if pane
            .map(|pane| pane.workspace_id.clone())
            .or_else(|| snapshot.focused_workspace_id.clone())
            .is_none()
        {
            return Err(Error::NoWorkspace);
        }
        Ok(Entry {
            folder: pane.and_then(|pane| pane.foreground_cwd.clone().or_else(|| pane.cwd.clone())),
            host,
        })
    }

    pub(crate) fn chat_starting(&self) -> bool {
        self.chats.starting.is_some()
    }

    /// Opens a tab running a chat with `agent` in the workspace of `beside`,
    /// else of the focused pane, in that pane's folder.
    pub(crate) fn start_chat(
        &mut self,
        agent: Agent,
        beside: Option<&str>,
    ) -> Result<Receipt, Error> {
        if !self.config.features.acp_chats {
            return Err(Error::Disabled);
        }
        if self.chat_agent_missing(agent) {
            return Err(Error::AgentMissing(agent));
        }
        let program = match self.chat_route().ok_or(Error::NotLocal)? {
            super::Route::Ssh(_) => None,
            super::Route::Local => Some(self.chats.program.found()?.to_owned()),
        };
        if self.script_slot_busy() {
            return Err(Error::SlotBusy);
        }
        let snapshot = self
            .live
            .snapshot
            .as_deref()
            .filter(|_| self.live.status.is_connected())
            .ok_or(Error::NotConnected)?;
        let pane = beside
            .or(snapshot.focused_pane_id.as_deref())
            .and_then(|id| snapshot.panes.iter().find(|pane| pane.pane_id == id));
        let workspace = pane
            .map(|pane| pane.workspace_id.clone())
            .or_else(|| snapshot.focused_workspace_id.clone())
            .ok_or(Error::NoWorkspace)?;
        let cwd = pane.and_then(|pane| pane.foreground_cwd.clone().or_else(|| pane.cwd.clone()));
        let boot = snapshot.boot_id.clone();
        let endpoint = &self.endpoints[self.selected_endpoint];
        super::check_env(&self.config.chat.env)?;
        let request = endpoint
            .connection
            .request_script(
                &boot,
                Method::TabCreate,
                tab_params(
                    &workspace,
                    cwd.as_deref(),
                    agent,
                    program.as_deref(),
                    &self.config.chat.env,
                ),
            )
            .map_err(|_| Error::NotConnected)?;
        self.chats.last_started = Some(agent);
        let (report, receipt) = mpsc::sync_channel(1);
        self.chats.starting = Some(Starting {
            agent,
            remote: program.is_none(),
            boot,
            deadline: Instant::now() + Duration::from_secs(CREATION_WAIT_SECONDS),
            endpoint: (self.selection_epoch, endpoint.generation),
            endpoint_id: endpoint.id.clone(),
            request,
            report,
        });
        Ok(receipt)
    }

    /// [`Self::start_chat`], reporting a failure as a flash.
    /// A herdr-core tab in the active group splits with the chat instead.
    pub(crate) fn start_chat_or_flash(&mut self, agent: Agent, cx: &mut Context<Self>) {
        let started = match self.core_chat_group_tab(None, cx) {
            Some(tab) => self.start_core_chat(agent, tab, cx).map(drop),
            None if self.selected_core_group().is_some() => Err(Error::CoreTerminalRequired),
            None => self.start_chat(agent, None).map(drop),
        };
        if let Err(error) = started {
            self.flash_chat_error(&error, cx);
        }
        cx.notify();
    }

    /// Starts a chat from a tab strip's launcher, so its tab opens in that
    /// strip's group as one from the strip's "+" does.
    /// A herdr-core tab the strip shows splits with the chat instead.
    pub(crate) fn start_chat_in(&mut self, agent: Agent, group: GroupId, cx: &mut Context<Self>) {
        if let Some(tab) = self.core_chat_group_tab(Some(group), cx) {
            if let Err(error) = self.start_core_chat(agent, tab, cx) {
                self.flash_chat_error(&error, cx);
            }
            cx.notify();
            return;
        }
        if self.selected_core_group().is_some() {
            self.flash_chat_error(&Error::CoreTerminalRequired, cx);
            return;
        }
        match self.start_chat(agent, None) {
            Ok(_) => self.expect_new_tab_in(group),
            Err(error) => self.flash_chat_error(&error, cx),
        }
        cx.notify();
    }

    fn flash_chat_error(&mut self, error: &Error, cx: &mut Context<Self>) {
        self.show_flash(
            Flash::warning(fl!("chat-start-failed", error = error.to_string())),
            cx,
        );
    }

    /// Runs every tick: once the tab exists, types the line that starts the
    /// chat and shows the tab.
    pub(super) fn poll_chat_start(&mut self, cx: &mut Context<Self>) {
        let Some(starting) = &self.chats.starting else {
            return;
        };
        let current = starting.endpoint
            == (
                self.selection_epoch,
                self.endpoints[self.selected_endpoint].generation,
            )
            && self.live.status.is_connected()
            && self
                .live
                .snapshot
                .as_ref()
                .is_some_and(|snapshot| snapshot.boot_id == starting.boot);
        if !current {
            if let Some(starting) = self.chats.starting.take() {
                let _ = starting
                    .report
                    .try_send(Err(Arc::new(crate::Error::StaleConnection)));
            }
            return self.show_flash(
                Flash::warning(fl!(
                    "chat-start-failed",
                    error = crate::Error::StaleConnection.localize()
                )),
                cx,
            );
        }
        if Instant::now() >= starting.deadline {
            if let Some(starting) = self.chats.starting.take() {
                let error = super::Error::from(Error::Timeout).into();
                let _ = starting.report.try_send(Err(Arc::new(error)));
            }
            return self.show_flash(
                Flash::warning(fl!("chat-start-failed", error = Error::Timeout.to_string())),
                cx,
            );
        }
        let request = starting.request.clone();
        let Some(result) = self.take_answer(crate::state::Answer::Script, &request) else {
            return;
        };
        let Some(starting) = self.chats.starting.take() else {
            return;
        };
        let typed: crate::Result<Created> = result
            .map_err(|error| super::Error::from(Error::Request(error)).into())
            .and_then(|response| {
                crate::window::tab_start::created_tab(&response)?
                    .ok_or_else(|| super::Error::from(Error::Response).into())
            })
            .and_then(|(tab, pane)| {
                let line = if starting.remote {
                    remote_command_line(starting.agent)
                } else {
                    command_line(starting.agent)
                };
                self.type_script_line(&starting.boot, &pane, &line)?;
                Ok(Created {
                    tab_id: tab,
                    pane_id: pane,
                })
            });
        match typed {
            Ok(created) => {
                self.navigate_endpoint(
                    &starting.endpoint_id,
                    NavigationTarget::Tab(&created.tab_id),
                    cx,
                );
                let _ = starting.report.try_send(Ok(created));
                cx.notify();
            }
            Err(error) => {
                let error = Arc::new(error);
                let _ = starting.report.try_send(Err(error.clone()));
                self.show_flash(
                    Flash::warning(fl!("chat-start-failed", error = error.localize())),
                    cx,
                );
            }
        }
    }
}
