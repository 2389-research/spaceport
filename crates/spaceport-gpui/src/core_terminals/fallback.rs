// ABOUTME: Provides the opted-in Core fallback when Herdr is unavailable.
// ABOUTME: Preserves runtime-owned shells when the client closes or detaches.
//! With no Herdr 1 installed, the window's terminal is a herdr-core shell:
//! the user's running core, else the separately installed `herdr-core`.
//! The shell is named, so every launch comes back
//! to the same one instead of starting another. Only when herdr-core is
//! unavailable too does the status bar report the Core connection problem.

use super::{CoreTerminalView, Start, worker};
use crate::{SpaceportWindow, i18n::fl, window::Flash};
use gpui::{prelude::*, *};
use spaceport_backend::{Role, Size, Spawn, TerminalId, TerminalInfo};
use spaceport_core_client::CoreBackend;
use std::sync::mpsc;

/// The name of the shell the window shows in place of Herdr 1.
const SHELL: &str = "herdr-ui";

/// The stand-in shell this window shows: the terminal the window holds it by
/// and the view drawing it.
#[derive(Debug)]
pub(super) struct Shell {
    /// What the window addresses the shell by. It is the address herdr-core
    /// lists the shell under, else — for a shell that ended between a refusal
    /// and the list — the name it was spawned with.
    pub(super) terminal: TerminalId,
    pub(super) view: Entity<CoreTerminalView>,
}

#[derive(Default)]
pub(crate) enum Fallback {
    #[default]
    Off,
    /// The shell starting, or the one an earlier launch left, as the core
    /// lists it.
    Starting(mpsc::Receiver<ShellStart>),
    Shown(Shell),
    /// The core refused the shell because its executable was replaced while it
    /// ran. The person was told to restart the core; no start is attempted
    /// again until the connection changes.
    Stale,
}

/// A stand-in shell's start: the shell it found.
pub(crate) struct ShellStart {
    found: Result<TerminalId, super::Error>,
}

impl Fallback {
    /// The shell this window shows, while it shows one.
    pub(super) fn shown(&self) -> Option<&Shell> {
        match self {
            Fallback::Shown(shell) => Some(shell),
            _ => None,
        }
    }
}

/// Starts the stand-in shell on `core`, or finds the one an earlier launch
/// left, whose id the window holds it by.
fn shell(core: &CoreBackend, spawn: &Spawn) -> Result<TerminalId, super::Error> {
    match core.spawn(spawn) {
        Ok(info) => Ok(info.id),
        // An earlier launch's shell still runs: show it again.
        Err(spaceport_core_client::Error::Refused {
            kind: Some(kind), ..
        }) if kind == "name_taken" => reused(core).map_err(super::Error::from),
        Err(error) => Err(error.into()),
    }
}

/// The id of a shell herdr-core refused as already running, so the window
/// shows the one an earlier launch left: its address, as the core lists it.
fn reused(backend: &CoreBackend) -> spaceport_core_client::Result<TerminalId> {
    // A list that fails leaves the name, which the core resolves as it did
    // before; only the address is an improvement.
    let listed = backend.terminals().unwrap_or_default();
    reused_id(&listed).map_err(spaceport_core_client::Error::from)
}

/// Which id the window holds a reused shell by: the address herdr-core lists
/// it under, else the name it asked for. Everything reading the shell's
/// terminal — its status dot, the chat a label in it makes findable — finds
/// what the core reports by that id, and the core answers to the address; the
/// name stays only for a shell that ended between the refusal and the list.
pub(super) fn reused_id(listed: &[TerminalInfo]) -> spaceport_backend::Result<TerminalId> {
    match listed
        .iter()
        .find(|info| info.name.as_deref() == Some(SHELL))
    {
        Some(info) => Ok(info.id.clone()),
        None => TerminalId::new(SHELL),
    }
}

impl SpaceportWindow {
    /// Runs every tick: while Herdr 1 is missing, connects and shows the
    /// shell; once Herdr 1 answers again, gives the window back to it.
    pub(super) fn poll_core_fallback(&mut self, cx: &mut Context<Self>) {
        if !self.core_enabled() {
            return;
        }
        if !self.live.missing_installation {
            if !matches!(self.core_terminals.fallback, Fallback::Off) {
                self.core_terminals.fallback = Fallback::Off;
                cx.notify();
            }
            return;
        }
        self.core_terminals.hub.connect(Start::IfMissing);
        match &self.core_terminals.fallback {
            Fallback::Off => self.start_fallback_shell(),
            Fallback::Starting(found) => match found.try_recv() {
                Ok(start) => self.shell_started(start.found, cx),
                Err(mpsc::TryRecvError::Empty) => {}
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.core_terminals.fallback = Fallback::Off
                }
            },
            Fallback::Shown(_) => {}
            Fallback::Stale => {
                if self.core_terminals.hub.backend().is_none() {
                    // A lost or replaced connection can be a restarted core:
                    // let the next fresh connection try once more.
                    self.core_terminals.fallback = Fallback::Off;
                }
            }
        }
    }

    /// Shows the shell a start found, or gives up on it for this tick. A
    /// stale refusal tells the person once and waits for a new connection.
    fn shell_started(&mut self, found: Result<TerminalId, super::Error>, cx: &mut Context<Self>) {
        match found {
            Ok(terminal) => self.show_fallback_shell(terminal, cx),
            Err(error @ super::Error::StaleCore(_)) => {
                tracing::warn!(%error, "The herdr-core fallback shell needs a restarted core");
                self.core_terminals.fallback = Fallback::Stale;
                self.show_flash(
                    Flash::warning(fl!(
                        "core-terminals-start-failed",
                        reason = error.to_string()
                    )),
                    cx,
                );
            }
            Err(error) => {
                tracing::warn!(%error, "Could not start the herdr-core shell");
                self.core_terminals.fallback = Fallback::Off;
            }
        }
    }

    fn start_fallback_shell(&mut self) {
        let Some(backend) = self.core_terminals.hub.backend().cloned() else {
            return;
        };
        let (send, receive) = mpsc::sync_channel(1);
        let spawn = Spawn {
            name: Some(SHELL.to_owned()),
            ..Spawn::default()
        };
        let spawned = std::thread::Builder::new()
            .name("herdr-core-shell".into())
            .spawn(move || {
                let found = shell(&backend, &spawn).map_err(super::Error::stale);
                let _ = send.send(ShellStart { found });
            });
        if spawned.is_ok() {
            self.core_terminals.fallback = Fallback::Starting(receive);
        }
    }

    fn show_fallback_shell(&mut self, terminal: TerminalId, cx: &mut Context<Self>) {
        let (Some(backend), Ok(size)) = (
            self.core_terminals.hub.backend().cloned(),
            Size::new(80, 24),
        ) else {
            self.core_terminals.fallback = Fallback::Off;
            return;
        };
        let link = match worker::spawn(backend, terminal.clone(), size, Role::Active) {
            Ok(link) => link,
            Err(error) => {
                tracing::warn!(%error, "Could not start a herdr-core terminal worker");
                self.core_terminals.fallback = Fallback::Off;
                return;
            }
        };
        let (look, painter) = (self.core_look(), self.painter.clone());
        let view =
            cx.new(|cx| CoreTerminalView::new(terminal.clone(), link, look, painter, false, cx));
        self.core_terminals.fallback = Fallback::Shown(Shell { terminal, view });
        cx.notify();
    }

    /// The shell shown in place of Herdr 1's terminal, while it is.
    pub(crate) fn core_fallback_view(&self) -> Option<Entity<CoreTerminalView>> {
        self.core_terminals
            .fallback
            .shown()
            .map(|shell| shell.view.clone())
    }

    /// Shows the stand-in shell in place of Herdr 1, holding what herdr-core
    /// reports of `info`'s terminal, as a launch that found the shell it left
    /// running would.
    #[cfg(test)]
    pub(crate) fn show_core_shell_for_test(&mut self, info: TerminalInfo, cx: &mut Context<Self>) {
        let terminal = info.id.clone();
        self.core_terminals.infos.insert(info);
        let (look, painter) = (self.core_look(), self.painter.clone());
        let view = cx.new(|cx| {
            CoreTerminalView::new(
                terminal.clone(),
                worker::Link::for_test(),
                look,
                painter,
                false,
                cx,
            )
        });
        self.core_terminals.fallback = Fallback::Shown(Shell { terminal, view });
    }
}
