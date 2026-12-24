// ABOUTME: Bridges ordered connection events into bounded UI mailboxes.
// ABOUTME: Keeps reader notifications scoped to their test and connection owners.
pub(crate) mod idle;
mod reader;

use crate::{
    config::Theme,
    daemon::Start,
    state::{Answer, ConnectionStatus, LiveState},
    terminal::InputTarget,
};
use spaceport_client::{
    ClientEvent, ClientHandle, ConnectOptions, ConnectTarget, HostTheme, Method,
    connect_with_connector,
    protocol::{ClientHostAppearance, ClientHostColor, ClientPaneInputEvent},
};
use std::sync::{
    Arc, Mutex, MutexGuard, TryLockError,
    atomic::{AtomicBool, Ordering},
};

/// Test builds only: what a test blocks on while a `ConnectionBridge`'s event
/// reader applies an update. The app polls its mailbox every frame and never
/// waits on it, so nothing in a production build observes this channel; the
/// lifecycle tests block here rather than poll on a clock, because a bounded
/// clock wait is a timing guess that a loaded runner breaks. One channel and
/// one count per test thread, so every connection a test starts wakes the same
/// wait, and a wake a test did not need costs it one extra poll.
///
/// Only Unix socket lifecycle fixtures consume these wakes. Keep the module
/// and its reader hooks restricted to Unix unit tests, rather than the
/// integration feature, which also builds the plain application binary.
#[cfg(all(test, unix))]
pub(crate) mod applied {
    use std::{
        cell::RefCell,
        sync::{
            Arc,
            atomic::{AtomicU64, Ordering},
            mpsc::{Receiver, Sender, channel},
        },
    };

    thread_local! {
        static WAKES: (Sender<()>, RefCell<Receiver<()>>, Arc<AtomicU64>) = {
            let (sender, receiver) = channel();
            (sender, RefCell::new(receiver), Arc::default())
        };
    }

    /// The reader of one connection, cloned onto its thread.
    pub(crate) struct Wake {
        sender: Sender<()>,
        applied: Arc<AtomicU64>,
    }

    impl Wake {
        /// Records that an update reached the inbox, or that the reader ended.
        pub(crate) fn notify(&self) {
            self.applied.fetch_add(1, Ordering::Release);
            let _ = self.sender.send(());
        }
    }

    pub(crate) fn wake() -> Wake {
        WAKES.with(|(sender, _, applied)| Wake {
            sender: sender.clone(),
            applied: applied.clone(),
        })
    }

    /// How many updates the readers of this test have applied so far.
    pub(crate) fn count() -> u64 {
        WAKES.with(|(_, _, applied)| applied.load(Ordering::Acquire))
    }

    /// Blocks until a reader has applied an update or has ended.
    ///
    /// A reader that stops without ending hangs the waiting test instead of
    /// failing it on a clock: a regression should stop the suite loudly, and
    /// the CI job's own timeout bounds it.
    pub(crate) fn wait() {
        WAKES.with(|(_, receiver, _)| {
            let _ = receiver.borrow().recv();
        });
    }

    /// Blocks until [`count`] reaches `applied`, as a test that knows how many
    /// updates it is waiting for waits on.
    pub(crate) fn wait_for(applied: u64) {
        while count() < applied {
            wait();
        }
    }
}

pub(crate) struct ConnectionBridge {
    pub target: ConnectTarget,
    // The last age evidence delivered to the UI survives a reset when the reader owns the old lock.
    idle_target: ConnectTarget,
    history: Option<idle::Session>,
    delivered_idle: std::cell::RefCell<spaceport_client::agent_idle::IdleTracker>,
    /// The endpoint this bridge connects, as the log names this connection's
    /// records; [`Self::named`] sets it, and a trade keeps the other side's.
    endpoint: Option<String>,
    /// The connection epoch of the last attempt this bridge started, which a
    /// detach keeps so its records still name the attempt that ended.
    pub(crate) epoch: Option<u64>,
    pub handle: Option<ClientHandle>,
    pub inbox: Arc<Mutex<LiveState>>,
    pub drained: Arc<AtomicBool>,
    pub integrations: Arc<Mutex<IntegrationInbox>>,
    pub(crate) links: Arc<Mutex<crate::links::LinkInbox>>,
    /// Answers the window has read whose mailbox copy could not be cleared
    /// then, as the event reader held it. Cleared at the next update, which
    /// holds the mailbox, so they are not copied into every later one. At
    /// most one per [`Answer`]; touched only by the window.
    retired: Mutex<Vec<(Answer, String)>>,
    /// Scrollback answers, fenced with the connection like the main inbox.
    pub scrollback: Arc<Mutex<crate::scrollback::Inbox>>,
    sound_cancel: Arc<AtomicBool>,
}

/// One integration operation, independent of the modal dialog response slot.
#[derive(Default)]
pub(crate) struct IntegrationInbox {
    pub list: Option<Method>,
    pub install: Option<Method>,
    pub pending: Option<(String, Option<crate::Result<serde_json::Value>>)>,
}

fn integration_methods(methods: &[String]) -> (Option<Method>, Option<Method>) {
    let list_v2 = Method::IntegrationListV2.advertised_in(methods);
    let install_v2 = Method::IntegrationInstallV2.advertised_in(methods);
    if list_v2 && install_v2 {
        (
            Some(Method::IntegrationListV2),
            Some(Method::IntegrationInstallV2),
        )
    } else {
        (
            Method::IntegrationList
                .advertised_in(methods)
                .then_some(Method::IntegrationList),
            Method::IntegrationInstall
                .advertised_in(methods)
                .then_some(Method::IntegrationInstall),
        )
    }
}

impl IntegrationInbox {
    fn apply(&mut self, event: ClientEvent) -> Option<ClientEvent> {
        match &event {
            ClientEvent::Connected(welcome) => {
                (self.list, self.install) = integration_methods(&welcome.methods);
            }
            ClientEvent::Disconnected { .. } => {
                self.list = None;
                self.install = None;
                if let Some((_, result)) = &mut self.pending {
                    *result = Some(Err(crate::Error::NotConnected));
                }
            }
            _ => {}
        }
        let Some((id, result)) = &mut self.pending else {
            return Some(event);
        };
        match event {
            ClientEvent::Response {
                request_id,
                response,
            } if request_id == *id => {
                *result = Some(Ok(response));
                None
            }
            ClientEvent::CommandRejected {
                request_id: Some(request_id),
                reason,
            } if request_id == *id => {
                *result = Some(Err(crate::Error::Client(reason)));
                None
            }
            event => Some(event),
        }
    }
}

/// What the daemon is told about this client's terminal: the colors cells are
/// painted with, and the system appearance rather than the theme's lightness,
/// so Herdr's light and dark theme overrides follow the OS as they would in a
/// terminal that reports its color scheme.
pub(crate) fn host_theme(theme: &Theme, light: bool) -> HostTheme {
    let rgb = |color: u32| {
        let [_, r, g, b] = color.to_be_bytes();
        ClientHostColor { r, g, b }
    };
    HostTheme {
        foreground: rgb(theme.foreground),
        background: rgb(theme.background),
        palette: theme.palette.map(rgb),
        appearance: if light {
            ClientHostAppearance::Light
        } else {
            ClientHostAppearance::Dark
        },
    }
}

impl ConnectionBridge {
    pub fn new(target: ConnectTarget) -> Self {
        let state = LiveState::default();
        Self {
            idle_target: target.clone(),
            history: None,
            delivered_idle: Default::default(),
            target,
            endpoint: None,
            epoch: None,
            handle: None,
            sound_cancel: state.sound_connection_cancel.clone(),
            inbox: Arc::new(Mutex::new(state)),
            drained: Arc::new(AtomicBool::new(true)),
            integrations: Arc::default(),
            links: Arc::default(),
            retired: Mutex::default(),
            scrollback: Arc::default(),
        }
    }

    /// A bridge whose records name `endpoint`, which only the window knows.
    pub fn named(mut self, endpoint: &str) -> Self {
        self.endpoint = Some(endpoint.to_owned());
        self
    }

    pub(crate) fn remember_idle(&mut self, cx: &gpui::App) {
        self.history = cx
            .try_global::<idle::History>()
            .and_then(|history| history.session(&self.target));
    }

    fn reset(&mut self, status: ConnectionStatus, active: bool) {
        // Retire audio even when the event reducer holds the inbox. Boot-scoped
        // cancellation alone cannot be reached without that lock.
        self.sound_cancel.store(true, Ordering::Release);
        let same_target = self.idle_target == self.target;
        if let Ok(mut state) = self.inbox.try_lock() {
            if same_target {
                self.delivered_idle
                    .get_mut()
                    .clone_from(&state.idle_tracker);
            }
            state.cancel_sounds();
        }
        if let Some(handle) = self.handle.take() {
            handle.disconnect();
        }
        let mut state = LiveState::default();
        if same_target {
            state.idle_tracker.clone_from(self.delivered_idle.get_mut());
            state.idle_tracker.interrupt();
        } else {
            self.idle_target.clone_from(&self.target);
            *self.delivered_idle.get_mut() = Default::default();
        }
        state.status = status;
        state.set_outer_focus(active);
        self.sound_cancel = state.sound_connection_cancel.clone();
        // Old readers and deferred paint acknowledgements retain only the old inbox.
        self.inbox = Arc::new(Mutex::new(state));
        self.drained = Arc::new(AtomicBool::new(true));
        self.integrations = Arc::default();
        self.links = Arc::default();
        // The new mailbox holds none of the old answers.
        self.retired = Mutex::default();
        self.scrollback = Arc::default();
    }

    pub fn detach(&mut self, active: bool) {
        tracing::debug!("Connection bridge detaching");
        self.reset(ConnectionStatus::Detached, active);
    }

    pub fn reconnect(
        &mut self,
        options: ConnectOptions,
        active: bool,
        surface_active: bool,
        start: Start,
    ) {
        tracing::debug!("Connection bridge reconnecting");
        self.reset(ConnectionStatus::Connecting, active);
        self.start(options, surface_active, start, |events| {
            std::thread::Builder::new()
                .name("herdr-gui-events".into())
                .spawn(events)
                .map(|_| ())
        });
    }

    #[allow(clippy::too_many_lines, reason = "2026-11-27 baseline: 102 lines")]
    fn start(
        &mut self,
        options: ConnectOptions,
        surface_active: bool,
        start: Start,
        spawn: impl FnOnce(Box<dyn FnOnce() + Send>) -> std::io::Result<()>,
    ) {
        self.drained = Arc::new(AtomicBool::new(false));
        // Every update and the reader's own end wakes a waiting test.
        #[cfg(all(test, unix))]
        let wake = applied::wake();
        #[cfg(all(test, unix))]
        let reader_wake = applied::wake();
        let target = self.target.clone();
        let startup_inbox = self.inbox.clone();
        let result =
            connect_with_connector(target, options, surface_active, move |target, stop| {
                let result = crate::daemon::connect(target, start, stop, || {
                    tracing::debug!("Connection bridge starting local daemon");
                    if let Ok(mut state) = startup_inbox.lock()
                        && state.status == ConnectionStatus::Connecting
                    {
                        state.daemon_starting();
                    }
                })
                .map(|(stream, local)| {
                    if let Ok(mut state) = startup_inbox.lock() {
                        #[cfg(any(target_os = "macos", target_os = "linux"))]
                        {
                            state.local_peer_warning = None;
                        }
                        state.local_daemon_peer = match local {
                            #[cfg(any(target_os = "macos", target_os = "linux"))]
                            crate::daemon::LocalPeer::Trusted => true,
                            #[cfg(any(target_os = "macos", target_os = "linux"))]
                            crate::daemon::LocalPeer::Rejected(warning) => {
                                state.local_peer_warning = Some(warning);
                                false
                            }
                            crate::daemon::LocalPeer::Unverified => false,
                        };
                        state.dirty = true;
                    }
                    stream
                });
                if let Err(error) = &result {
                    let category = if crate::daemon::is_missing_installation(error) {
                        "missing_installation"
                    } else {
                        "daemon_connect"
                    };
                    tracing::debug!(category, error_kind = ?error.kind(), raw_os_error = ?error.raw_os_error(), "Connection bridge connector failed");
                }
                if result
                    .as_ref()
                    .is_err_and(crate::daemon::is_missing_installation)
                    && let Ok(mut state) = startup_inbox.lock()
                    && state.status == ConnectionStatus::StartingDaemon
                {
                    state.missing_installation = true;
                    state.dirty = true;
                }
                result
            })
            .map_err(crate::Error::from)
            .and_then(|client| {
                let handle = client.handle.clone();
                let epoch = handle.epoch();
                self.handle = Some(client.handle);
                self.epoch = Some(epoch);
                let inbox = self.inbox.clone();
                let drained = self.drained.clone();
                let integrations = self.integrations.clone();
                let links = self.links.clone();
                let scrollback = self.scrollback.clone();
                // This connection's records name its own attempt, not whichever
                // connection the window has selected.
                let terms = spaceport_client::correlation::Connection {
                    endpoint: self.endpoint.clone(),
                    epoch,
                    boot: None,
                };
                // Drain ordered events even while GPUI is busy; retain only coherent state.
                spawn(Box::new(move || {
                    let _correlation = spaceport_client::correlation::enter(terms);
                    let reader = reader::Reader {
                        drained,
                        handle,
                        inbox,
                        integrations,
                        links,
                        scrollback,
                        #[cfg(all(test, unix))]
                        wake: reader_wake,
                    };
                    reader.read(&client.events);
                }))
                .map_err(crate::Error::from)
            });
        if let Err(error) = result {
            // The io worker did start and its records already name this
            // attempt, even though the event reader never did; the published
            // terms keep the same epoch rather than disagreeing with them.
            tracing::warn!(
                category = "bridge_startup",
                "Connection bridge startup failed"
            );
            self.drained.store(true, Ordering::Release);
            if let Some(handle) = self.handle.take() {
                handle.disconnect();
            }
            if let Ok(mut state) = self.inbox.lock() {
                state.apply(
                    ClientEvent::Disconnected {
                        reason: error.to_string(),
                        ssh: None,
                    },
                    crate::state::describe,
                    crate::state::localize,
                );
            }
            // A startup failure ends the wait too, once its state is in place:
            // no reader exists to wake anyone later.
            #[cfg(all(test, unix))]
            wake.notify();
        }
    }

    /// Cheap enough to call every display frame: never blocks the UI thread.
    pub fn has_update(&self) -> bool {
        self.try_inbox().is_some_and(|state| state.dirty)
    }

    /// Never blocks. A reader that panicked while holding the inbox poisons it;
    /// that connection is retired and its inbox reports a disconnection.
    fn try_inbox(&self) -> Option<MutexGuard<'_, LiveState>> {
        match self.inbox.try_lock() {
            Ok(state) => Some(state),
            Err(TryLockError::WouldBlock) => None,
            Err(TryLockError::Poisoned(error)) => {
                if let Some(handle) = &self.handle {
                    handle.disconnect();
                }
                let mut state = error.into_inner();
                reader::recover(&self.inbox, &mut state);
                Some(state)
            }
        }
    }

    /// Preserve final reader events until the UI has consumed their projection.
    pub(crate) fn retry_ready(&self) -> bool {
        self.drained.load(Ordering::Acquire) && self.try_inbox().is_some_and(|state| !state.dirty)
    }

    /// Whether the worker has reported this link up, which the window learns
    /// only when it next takes an update. Never blocks: `None` while the event
    /// reader holds the inbox, when the answer is not yet known.
    pub fn reports_connected(&self) -> Option<bool> {
        self.try_inbox().map(|state| state.status.is_connected())
    }

    pub fn take_update(&self) -> Option<LiveState> {
        let mut state = self.try_inbox()?;
        if let Ok(mut retired) = self.retired.lock() {
            for (answer, request) in retired.drain(..) {
                state.clear_answer(answer, &request);
            }
        }
        if !state.dirty {
            return None;
        }
        state.dirty = false;
        if let Some(history) = &self.history {
            history.observe(&mut state);
        }
        // Deliver the single response once rather than cloning a potentially large
        // checkout list into every subsequent surface update.
        let response = state
            .dialog_response
            .as_mut()
            .and_then(|(_, result)| result.take());
        let notifications = std::mem::take(&mut state.notifications);
        let notifications_lost = std::mem::take(&mut state.notifications_lost);
        let sounds = std::mem::take(&mut state.sound_events);
        let reload_sound = std::mem::take(&mut state.reload_sound);
        let clipboard_writes = std::mem::take(&mut state.clipboard_writes);
        let bells = std::mem::take(&mut state.bells);
        // A trust warning belongs to this connection, but the terminal must
        // finish connecting before it is shown. Drain it only once then.
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        let local_peer_warning = if state.status.is_connected() {
            state.local_peer_warning.take()
        } else {
            None
        };
        self.delivered_idle
            .borrow_mut()
            .clone_from(&state.idle_tracker);
        let mut update = state.clone();
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        {
            update.local_peer_warning = local_peer_warning;
        }
        update.settings_reload = false;
        update.notifications = notifications;
        update.notifications_lost = notifications_lost;
        update.sound_events = sounds;
        update.reload_sound = reload_sound;
        update.clipboard_writes = clipboard_writes;
        update.bells = bells;
        if let Some((_, result)) = &mut update.dialog_response {
            *result = response;
        }
        Some(update)
    }

    /// Clear `request`'s answer from the mailbox once the window has read it,
    /// now if the mailbox is free and otherwise at the next update. Never
    /// blocks, and a newer request in the slot is left alone.
    pub(crate) fn retire_answer(&self, answer: Answer, request: &str) {
        if let Ok(mut state) = self.inbox.try_lock() {
            state.clear_answer(answer, request);
            return;
        }
        if let Ok(mut retired) = self.retired.lock() {
            retired.retain(|(pending, _)| *pending != answer);
            retired.push((answer, request.to_owned()));
        }
    }

    /// Drain only when the background settings loader can accept a reload.
    /// Inbox contention leaves the coalesced request pending for the next poll.
    pub(crate) fn take_settings_reload(&self) -> bool {
        self.inbox
            .try_lock()
            .map(|mut state| std::mem::take(&mut state.settings_reload))
            .unwrap_or(false)
    }

    pub fn request_dialog(
        &self,
        boot_id: &str,
        method: Method,
        params: serde_json::Value,
    ) -> crate::Result<String> {
        // Register while holding the mailbox so even an immediate rejection is retained.
        let mut state = self
            .inbox
            .try_lock()
            .map_err(|_| crate::Error::ConnectionBusy)?;
        let id = self
            .handle
            .as_ref()
            .ok_or(crate::Error::NotConnected)?
            .request(boot_id, method, params)?;
        state.dialog_response = Some((id.clone(), None));
        Ok(id)
    }

    /// Queues a chat or closed-agent tab start, correlated in its own slot so
    /// a dialog opened meanwhile cannot take its answer.
    pub(crate) fn request_script(
        &self,
        boot_id: &str,
        method: Method,
        params: serde_json::Value,
    ) -> crate::Result<String> {
        let mut state = self
            .inbox
            .try_lock()
            .map_err(|_| crate::Error::ConnectionBusy)?;
        let id = self
            .handle
            .as_ref()
            .ok_or(crate::Error::NotConnected)?
            .request(boot_id, method, params)?;
        state.script_response = Some((id.clone(), None));
        Ok(id)
    }

    pub fn request_integration(
        &self,
        boot_id: &str,
        method: Method,
        params: serde_json::Value,
    ) -> crate::Result<String> {
        // Registration and event delivery share this lock, including immediate rejection.
        let mut inbox = self
            .integrations
            .try_lock()
            .map_err(|_| crate::Error::ConnectionBusy)?;
        if inbox.pending.is_some() {
            return Err(crate::Error::ConnectionBusy);
        }
        let supported = match method {
            Method::IntegrationList | Method::IntegrationListV2 => inbox.list == Some(method),
            Method::IntegrationInstall | Method::IntegrationInstallV2 => {
                inbox.install == Some(method)
            }
            _ => false,
        };
        if !supported {
            return Err(spaceport_client::Error::UnsupportedMethod.into());
        }
        let id = self
            .handle
            .as_ref()
            .ok_or(crate::Error::NotConnected)?
            .request(boot_id, method, params)?;
        inbox.pending = Some((id.clone(), None));
        Ok(id)
    }

    /// Queues a link resolve without waiting on the event reader: a busy
    /// mailbox is reported as such, and the caller tries again later.
    pub(crate) fn request_link(&self, cell: &crate::links::LinkCell) -> crate::Result<String> {
        let mut links = self
            .links
            .try_lock()
            .map_err(|_| crate::Error::ConnectionBusy)?;
        links.request(
            self.handle.as_ref().ok_or(crate::Error::NotConnected)?,
            cell,
        )
    }

    /// Report `theme` once this connection has a snapshot to address it to.
    /// The handle skips repeats and starts over on every new connection, so
    /// this is safe to call whenever the theme or appearance may have changed.
    pub fn sync_host_theme(&self, live: &LiveState, theme: &HostTheme) {
        let (Some(handle), Some(snapshot)) = (&self.handle, &live.snapshot) else {
            return;
        };
        if !live.status.is_connected() {
            return;
        }
        // A full queue leaves nothing recorded; the next sync resends it all.
        if let Err(error) = handle.set_host_theme(&snapshot.boot_id, theme) {
            tracing::debug!(%error, "Connection bridge host theme not queued");
        }
    }

    pub fn send_input(
        handle: &ClientHandle,
        boot_id: &str,
        target: &InputTarget,
        event: ClientPaneInputEvent,
    ) -> Result<(), spaceport_client::SendError> {
        Self::send_inputs(handle, boot_id, target, [event])
    }

    /// Sends `events` to `target` as one message, in order.
    pub fn send_inputs(
        handle: &ClientHandle,
        boot_id: &str,
        target: &InputTarget,
        events: impl IntoIterator<Item = ClientPaneInputEvent>,
    ) -> Result<(), spaceport_client::SendError> {
        match target {
            InputTarget::Pane(id) => handle.send_input(boot_id, id, events),
            InputTarget::Popup(id) => handle.send_popup_input(boot_id, id, events),
        }
    }
}

impl Drop for ConnectionBridge {
    fn drop(&mut self) {
        self.sound_cancel.store(true, Ordering::Release);
        if let Ok(mut state) = self.inbox.try_lock() {
            state.cancel_sounds();
        }
        // Detach this client only; never kill a daemon or PTY.
        if let Some(handle) = &self.handle {
            tracing::debug!("Connection bridge dropping client");
            handle.disconnect();
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests;
