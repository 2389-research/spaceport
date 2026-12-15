// ABOUTME: Dispatches explicit tab closures only through their verified Core.
// ABOUTME: Acknowledges completed requests to the app, independent of window lifetime.
use super::{SpaceportWindow, Start, Store, TerminalId};
use gpui::Context;
use spaceport_browser::EndingAttempt;
use spaceport_core_client::{CoreBackend, Error, Method, wire::TerminalState};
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

    /// Individual pane closures are not tab-close retries.
    pub(in crate::core_terminals) fn end_core_terminal(&self, terminal: TerminalId) {
        if let Some(backend) = self.core_terminals.hub.backend() {
            end_on(backend.clone(), terminal, None);
        }
    }
}

fn end_on(backend: CoreBackend, terminal: TerminalId, attempt: Option<EndingAttempt>) {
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
