//! Staged release of an active surface before a replacement host takes over.
use crate::LiveState;
use spaceport_client::ClientHandle;
use std::{
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::Instant,
};

pub(crate) struct Release {
    pub(super) inbox: Arc<Mutex<LiveState>>,
    pub(super) drained: Arc<AtomicBool>,
    pub(super) phase: ReleasePhase,
    pub(super) boot: String,
}

pub(super) enum ReleasePhase {
    Deferred(ClientHandle),
    Sent(String),
    Disconnecting,
}

impl Release {
    pub(super) fn resolved(&mut self) -> bool {
        // Disconnect() requests shutdown; only the event receiver closing proves
        // that this generation's transport is gone. Catalog removal alone is not
        // sufficient evidence to let another surface take ownership.
        if self.drained.load(Ordering::Acquire) {
            return true;
        }
        let Ok(mut state) = self.inbox.try_lock() else {
            return false;
        };
        if let ReleasePhase::Deferred(handle) = &self.phase {
            // Queue and register under the same lock, but never wait for that lock
            // on the UI thread. The destination stays fenced until acknowledgement.
            if !state.status.is_connected()
                || state
                    .snapshot
                    .as_ref()
                    .is_none_or(|s| s.boot_id != self.boot)
            {
                handle.disconnect();
                self.phase = ReleasePhase::Disconnecting;
                return false;
            }
            state.set_outer_focus(false);
            state.invalidate_surface();
            state.dirty = true;
            let result = handle
                .set_focus(&self.boot, false)
                .and_then(|()| handle.set_surface_active(&self.boot, false));
            match result {
                Ok(request) => {
                    state
                        .activation
                        .transition(crate::state::activation::Transition::Queued {
                            result: Ok(request.clone()),
                            boot: self.boot.clone(),
                            focus: None,
                            active: false,
                            now: Instant::now(),
                        });
                    self.phase = ReleasePhase::Sent(request);
                }
                // A full queue proves neither request entered the ordered queue,
                // which is transient backpressure rather than a dead transport:
                // the release keeps its destination fenced and retries next poll,
                // exactly as an active barrier does.
                Err(spaceport_client::Error::Full) => {}
                Err(_) => {
                    handle.disconnect();
                    self.phase = ReleasePhase::Disconnecting;
                }
            }
        }
        match &self.phase {
            ReleasePhase::Sent(request) => state.activation.request().is_some_and(|a| {
                a.request == *request
                    && a.boot == self.boot
                    && !a.active
                    && !state.activation.failed()
                    && state.activation.revision().is_some()
            }),
            _ => false,
        }
    }
}
