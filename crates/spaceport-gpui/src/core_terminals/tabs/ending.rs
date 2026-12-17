// ABOUTME: Dispatches explicit tab closures only through their verified Core.
// ABOUTME: Acknowledges completed requests to the app, independent of window lifetime.
use super::{SpaceportWindow, Start, Store, TerminalId};
use gpui::{App, Context};
use spaceport_browser::{EndingAttempt, TabId};
use spaceport_core_client::{Core, CoreBackend, Error, Method, wire::TerminalState};
use std::time::Instant;

impl SpaceportWindow {
    pub(in crate::core_terminals) fn end_closed_core_terminals(&mut self, cx: &mut Context<Self>) {
        self.end_closed_core_terminals_at(Instant::now(), cx);
    }

    pub(in crate::core_terminals) fn end_closed_core_terminals_at(
        &mut self,
        now: Instant,
        cx: &mut Context<Self>,
    ) {
        let Some(store) = cx.try_global::<Store>() else {
            return;
        };
        if store.endings_in_flight() > 0 {
            let revoked = Store::update(cx, |store| store.poll_endings(now));
            if revoked > 0 {
                tracing::warn!(revoked, "Core tab endings revoked without confirmation");
            }
        }
        let store = cx.global::<Store>();
        if !store.has_ending() {
            return;
        }
        let hub = &mut self.core_terminals.hub;
        let Some(backend) = hub.backend() else {
            // Join uses the hub's existing outage backoff and cannot start a Core.
            hub.connect(Start::Join);
            return;
        };
        let core = &backend.core().hello().core.id;
        if !store.ending_ready(core, now) {
            return;
        }
        let Ok(backend) = hub.backend_for(core) else {
            return;
        };
        Store::update(cx, |store| {
            while let Some((terminal, attempt)) = store.claim_ending(core, now) {
                end_on(backend.clone(), terminal, Some(attempt));
            }
        });
    }

    /// A terminal this window started and could not place, ended once on the
    /// Core it is joined to. Not a pane close: the store never held the pane.
    pub(in crate::core_terminals) fn end_core_terminal(&self, terminal: TerminalId) {
        if let Some(backend) = self.core_terminals.hub.backend() {
            end_on(backend.clone(), terminal, None);
        }
    }

    /// The Core that ran one pane of `tab`, read while the tab still holds it:
    /// the store keeps that proof only as long as the tree names the terminal.
    /// The end goes to the address Core reports for that pane, so a
    /// machine-scoped group's own `t7` ends as `box/t7`. `None` for a mirror, an
    /// unproven pane and another machine's group.
    pub(in crate::core_terminals) fn core_pane_end(
        &self,
        tab: TabId,
        terminal: &TerminalId,
        cx: &App,
    ) -> Option<PaneEnd> {
        let store = cx.try_global::<Store>()?;
        let (core, terminal) = store.terminal_end(tab, terminal)?;
        Some(PaneEnd {
            core: core.to_owned(),
            terminal,
        })
    }

    /// Ends the terminal of one pane this window just took out of its tab,
    /// once and only on the Core that ran it, and reports whether that Core
    /// took it. A mirror, a pane the store could not prove and a Core this
    /// window is not joined to keep their terminal running. A tab close is the
    /// only path that retries.
    pub(in crate::core_terminals) fn end_core_pane(&self, proof: Option<PaneEnd>) -> bool {
        let Some(PaneEnd { core, terminal }) = proof else {
            return false;
        };
        let Ok(backend) = self.core_terminals.hub.backend_for(&core) else {
            return false;
        };
        end_pane_on(backend.clone(), terminal);
        true
    }
}

/// The Core that ran a pane, and the pane, as the tab held them.
pub(in crate::core_terminals) struct PaneEnd {
    core: String,
    terminal: TerminalId,
}

/// Whether this connection's own record says `terminal` is live under that
/// exact address, so one kill reaches this pane and no other. A selector the
/// Core resolved elsewhere, a terminal already gone, a state this build cannot
/// read and a refused read all answer no.
pub(in crate::core_terminals) fn ends_exact_live(core: &Core, terminal: &TerminalId) -> bool {
    let address = terminal.as_str();
    match core.terminal_get(address) {
        Ok(record) => record.address == address && record.state == TerminalState::Live,
        Err(error) => {
            tracing::warn!(%error, %terminal, "Could not read a closed herdr-core pane");
            false
        }
    }
}

/// Ends one pane's terminal on the Core that ran it, in one attempt. A refused
/// kill is left to the Core, unlike a closed tab's terminals, which retry.
pub(in crate::core_terminals) fn end_pane(core: &Core, terminal: &TerminalId) {
    if !ends_exact_live(core, terminal) {
        return;
    }
    if let Err(error) = core.kill(terminal.as_str()) {
        tracing::warn!(%error, %terminal, "Could not end a closed herdr-core pane");
    }
}

// One synchronous UI action per capture. Other tests still spawn real workers.
#[cfg(all(test, unix))]
type PaneDispatches = Vec<(String, TerminalId)>;

#[cfg(all(test, unix))]
thread_local! {
    pub(in crate::core_terminals) static PANE_DISPATCHES: std::cell::RefCell<Option<PaneDispatches>> =
        const { std::cell::RefCell::new(None) };
}

fn end_pane_on(backend: CoreBackend, terminal: TerminalId) {
    #[cfg(all(test, unix))]
    if PANE_DISPATCHES.with_borrow_mut(|capture| {
        let Some(calls) = capture else { return false };
        calls.push((backend.core().hello().core.id.clone(), terminal.clone()));
        true
    }) {
        return;
    }
    let ended = std::thread::Builder::new()
        .name("herdr-core-kill".into())
        .spawn(move || end_pane(backend.core(), &terminal));
    if let Err(error) = ended {
        tracing::warn!(%error, "Could not start a herdr-core kill worker");
    }
}

fn end_on(backend: CoreBackend, terminal: TerminalId, attempt: Option<EndingAttempt>) {
    #[cfg(all(test, unix))]
    assert!(
        PANE_DISPATCHES.with_borrow(Option::is_none),
        "pane close bypassed verified dispatch"
    );
    let ended = std::thread::Builder::new()
        .name("herdr-core-kill".into())
        .spawn(move || {
            if let Some(attempt) = attempt {
                end_closed(&backend, terminal.as_str(), attempt);
            } else if let Err(error) = backend.kill(&terminal) {
                tracing::warn!(%error, %terminal, "Could not end a herdr-core terminal");
            }
        });
    if let Err(error) = ended {
        tracing::warn!(%error, "Could not start a herdr-core kill worker");
    }
}

/// Core accepts names as selectors. Check the actual address on the same
/// connection on every attempt. Lookup and kill are separate server calls.
fn end_closed(backend: &CoreBackend, address: &str, attempt: EndingAttempt) {
    let core = backend.core();
    match core.terminal_get(address) {
        Err(error) => return failed(attempt, Method::TerminalGet, error),
        Ok(record) if record.address != address => return attempt.revoke(),
        Ok(record) => match record.state {
            TerminalState::Finished => return attempt.confirm(),
            TerminalState::Live => {}
            TerminalState::Other => return attempt.revoke(),
        },
    }
    if !attempt.dispatch() {
        return;
    }
    match core.kill(address) {
        Err(error) => failed(attempt, Method::TerminalKill, error),
        Ok(record) if record.address != address => attempt.revoke(),
        Ok(record) => match record.state {
            TerminalState::Finished => attempt.confirm(),
            TerminalState::Live => {} // Still running: back off, then revalidate.
            TerminalState::Other => attempt.revoke(),
        },
    }
}

fn failed(attempt: EndingAttempt, called: Method, error: Error) {
    match error {
        Error::Refused {
            method,
            kind: Some(kind),
            ..
        } if method == called => match kind.as_str() {
            "not_found" => attempt.confirm(),
            "unavailable" | "busy" => {}
            _ => attempt.revoke(),
        },
        Error::Busy | Error::Io(_) | Error::Lost | Error::Timeout(_) => {}
        _ => attempt.revoke(),
    }
}
