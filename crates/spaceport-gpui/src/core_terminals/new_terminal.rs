// ABOUTME: Starts Core terminals on this computer or on a machine Core added.
// ABOUTME: Names no local folder for a machine's terminal, whose paths are its own.
//! The `new_core_terminal` command and the machines it offers. Core's own
//! catalog is the only list of machines, and one it no longer reports
//! connected is refused rather than started: the row a pick came from can be
//! a refresh old.
//!
//! A terminal on a machine sends that machine's name as `on` and no folder:
//! this computer's paths name nothing there, and the machine-qualified address
//! Core answers with is the one the tab holds.

use super::{Mismatch, Purpose};
use crate::{
    SpaceportWindow,
    i18n::{Localize, fl},
    window::Flash,
};
use gpui::{App, Context, Window};
use spaceport_backend::Spawn;

/// Core's word for a machine a terminal can start on now, as `machine.list`
/// reports it.
pub(crate) const CONNECTED_STATE: &str = "connected";

/// The most characters of Core's own word for a connection the menu prints.
const MAX_STATE_CHARS: usize = 32;

/// A Core machine a terminal can start on, as Core last reported it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct MachineTarget {
    /// Core's own name for the machine, which the spawn sends as `on`.
    pub(crate) name: String,
    /// Whether Core reports it connected, so a terminal can start on it now.
    pub(crate) connected: bool,
    /// Core's word for the connection, shown beside a machine that cannot
    /// take a terminal.
    pub(crate) state: String,
}

/// The machines a new terminal can start on, in the order Core's catalog lists
/// them. Nothing at all while Core has not answered with a catalog, or the
/// last answer failed.
pub(crate) fn machine_targets(cx: &App) -> Vec<MachineTarget> {
    super::machine_catalog(cx)
        .unwrap_or_default()
        .iter()
        .map(|view| MachineTarget {
            name: view.machine.name.clone(),
            connected: view.state == CONNECTED_STATE,
            state: spaceport_client::text::safe_text(&view.state, MAX_STATE_CHARS),
        })
        .collect()
}

/// Whether Core reports `machine` connected now, so a terminal can start on it.
pub(crate) fn machine_connected(cx: &App, machine: &str) -> bool {
    machine_targets(cx)
        .into_iter()
        .any(|target| target.name == machine && target.connected)
}

impl SpaceportWindow {
    /// The `new_core_terminal` command: starts a shell in herdr-core on this
    /// computer and shows it in a tab of the focused workspace.
    pub(crate) fn new_core_terminal(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.new_core_terminal_on(None, window, cx);
    }

    /// Starts a shell in herdr-core on `machine`, or on this computer for
    /// `None`, and shows it in a tab of the focused workspace. With no core
    /// running, the separately installed `herdr-core` starts. Refused on
    /// another host, where the shell would run on this computer instead.
    pub(crate) fn new_core_terminal_on(
        &mut self,
        machine: Option<&str>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.core_enabled() {
            self.show_flash(Flash::warning(crate::core_feature::disabled_message()), cx);
            return;
        }
        if self.selected_core_group().is_none() && self.selected_is_remote() {
            self.show_flash(Flash::warning(fl!("core-terminals-local-only")), cx);
            return;
        }
        if let Some(machine) = machine
            && !machine_connected(cx, machine)
        {
            self.show_flash(
                Flash::warning(fl!("core-terminals-machine-offline", machine = machine)),
                cx,
            );
            return;
        }
        let Some((scope, workspace)) = self.active_browser_key(cx) else {
            self.show_flash(Flash::warning(fl!("core-terminals-open-workspace")), cx);
            return;
        };
        if let Some(key) = self.selected_core_group() {
            match self.core_terminals.hub.backend_for(key.hub_core_id()) {
                Ok(_) => {}
                // A group's terminal starts only on its own live Core; a
                // window not joined yet does not join from here.
                Err(Mismatch::Absent | Mismatch::Lost | Mismatch::Other) => {
                    self.show_flash(Flash::warning(fl!("core-workspace-stale")), cx);
                    return;
                }
            }
        }
        self.dismiss_menu(window, cx);
        let spawn = Spawn {
            machine: machine.map(str::to_owned),
            ..Spawn::default()
        };
        if let Err(error) = self.start_core_program(Purpose::Tab { scope, workspace }, spawn, cx) {
            self.show_flash(Flash::warning(error.localize()), cx);
        }
    }
}
