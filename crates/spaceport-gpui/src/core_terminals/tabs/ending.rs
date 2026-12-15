// ABOUTME: Dispatches explicit tab closures only through their verified Core.
// ABOUTME: Acknowledges completed requests to the app, independent of window lifetime.
use super::{SpaceportWindow, Start, Store, TerminalId};
use gpui::Context;
use spaceport_core_client::{CoreBackend, Error, Method};
use std::{sync::mpsc::SyncSender, time::Instant};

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
            Store::update(cx, |store| store.poll_endings(now));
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
            while let Some((terminal, ack)) = store.claim_ending(core, now) {
                end_on(backend.clone(), terminal, Some(ack));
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

fn end_on(backend: CoreBackend, terminal: TerminalId, ack: Option<SyncSender<()>>) {
    let ended = std::thread::Builder::new()
        .name("herdr-core-kill".into())
        .spawn(move || {
            match backend.kill(&terminal) {
                Ok(()) => {}
                Err(Error::Refused {
                    method: Method::TerminalKill,
                    kind: Some(kind),
                    ..
                }) if ack.is_some() && kind == "not_found" => {}
                Err(error) => {
                    tracing::warn!(%error, %terminal, "Could not end a herdr-core terminal");
                    return;
                }
            }
            if let Some(ack) = ack {
                let _ = ack.try_send(());
            }
        });
    if let Err(error) = ended {
        tracing::warn!(%error, "Could not start a herdr-core kill worker");
    }
}
