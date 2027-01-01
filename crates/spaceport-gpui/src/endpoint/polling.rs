//! The window's periodic endpoint work: draining each connection, activating
//! the selected surface, probing sessions, and naming the connection the
//! diagnostic log stamps on records captured outside a connection's own thread.
use super::{Endpoint, LOCAL, Redraw};
use crate::{
    SpaceportWindow,
    i18n::fl,
    notification_mutes::{Daemon, Mutes},
    state::{Answer, DialogResponse},
};
use gpui::{ClipboardItem, Context};
use spaceport_client::RemoteHost;
use std::collections::VecDeque;
use std::time::Instant;

/// What a tick through the endpoints changed.
#[derive(Default)]
struct Polled {
    /// The widest redraw the changes need.
    changed: Redraw,
    /// OSC 52 payloads to write, drained per endpoint so a later poll does
    /// not re-read them.
    clipboard_writes: VecDeque<String>,
    /// Whether the selected endpoint itself moved on. Only then does the
    /// window take its state: another endpoint changing, or this one's inbox
    /// being busy for a poll, must not replace what the window has stamped
    /// since, such as the split drag request it is waiting on.
    selected_changed: bool,
}

/// Whether a barrier is out and the surface it asked for is not ready yet:
/// the terminal is loading, so its budget is held rather than spent.
fn awaiting_surface(activation: &crate::state::activation::Fence) -> bool {
    matches!(
        activation,
        crate::state::activation::Fence::Sent { .. }
            | crate::state::activation::Fence::Acknowledged { .. }
    )
}

/// Whether an inbox fence is an active state that a deferred `fence_focus_change`
/// retry (parked in `self.live` while the reader held the inbox lock) must
/// supersede once the lock is free.
fn allows_deferred_focus_retry(activation: &crate::state::activation::Fence) -> bool {
    match activation {
        crate::state::activation::Fence::Open => true,
        crate::state::activation::Fence::Sent { request, .. }
        | crate::state::activation::Fence::Acknowledged { request, .. }
        | crate::state::activation::Fence::Ready { request, .. } => request.active,
        crate::state::activation::Fence::Releasing { .. }
        | crate::state::activation::Fence::Retry { .. }
        | crate::state::activation::Fence::Failed { .. } => false,
    }
}

impl Endpoint {
    /// The connection this endpoint's records name, as the log stamps them:
    /// `None` until the endpoint's first attempt, and no daemon boot until that
    /// attempt's handshake names one. A detached or lost link keeps the epoch of
    /// the attempt that ended; a retired connection is replaced with one that
    /// names nothing until it dials.
    pub(crate) fn correlation(&self) -> Option<spaceport_client::correlation::Connection> {
        Some(spaceport_client::correlation::Connection {
            endpoint: Some(self.id.clone()),
            epoch: self.connection.epoch?,
            boot: self
                .host
                .live()
                .snapshot
                .as_ref()
                .map(|snapshot| snapshot.boot_id.clone()),
        })
    }
}

impl SpaceportWindow {
    /// `request`'s answer in `answer`'s slot once it has arrived, cleared
    /// from the selected connection's mailbox too so later updates do not
    /// keep copying it.
    pub(crate) fn take_answer(&mut self, answer: Answer, request: &str) -> Option<DialogResponse> {
        let result = self.live.take_answer(answer, request)?;
        if let Some(endpoint) = self.selected_endpoint() {
            endpoint.connection.retire_answer(answer, request);
        }
        Some(result)
    }

    /// Writes daemon-forwarded OSC 52 payloads to the pasteboard and reports
    /// the copy with the `endpoint-copied` flash, unless the toast is
    /// configured off. Returns whether anything was written, so the window
    /// repaints for the flash.
    ///
    /// A pane program's empty payload asks to clear the clipboard. That is not
    /// honored: this client writes the clipboard for copies it did not ask
    /// for, so a clear arriving after a selection the user just made would
    /// wipe that copy while the flash still reported it. The clipboard belongs
    /// to the user's gestures here, not to whichever pane spoke last.
    pub(super) fn apply_clipboard_writes(
        &mut self,
        writes: impl IntoIterator<Item = String>,
        cx: &mut Context<Self>,
    ) -> bool {
        let mut wrote = false;
        for text in writes {
            if text.is_empty() {
                tracing::debug!("dropped the terminal's empty clipboard clear");
                continue;
            }
            cx.write_to_clipboard(ClipboardItem::new_string(text));
            wrote = true;
        }
        if !wrote {
            return false;
        }
        if self.config.clipboard_toast.enabled {
            self.show_flash(crate::window::Flash::success(fl!("endpoint-copied")), cx);
        }
        true
    }

    pub(crate) fn poll_endpoints(&mut self, cx: &mut Context<Self>) {
        // A Core-only view has no legacy endpoint to poll. Its Core link is
        // handled later in the window tick, and no connection is left to name
        // the records captured in the meantime.
        if self.endpoints.is_empty() {
            spaceport_client::correlation::publish(None);
            return;
        }
        self.poll_connection_setup(cx);
        let mut polled = self.poll_connections(cx);
        self.sync_selected_endpoint(polled.selected_changed, cx);
        self.renew_activation();
        if self.queue_retry_activation() {
            polled.changed = Redraw::Window;
        }
        // The window's state is current: a dropped row the daemon has answered
        // is done.
        self.finish_workspace_settle();
        // Held input precedes any deferred navigation.
        self.flush_pending_input(cx);
        if self.settle_navigation(cx) {
            polled.changed = Redraw::Window;
        }
        self.sync_server_keymap(cx);
        match polled.changed {
            Redraw::None => {}
            Redraw::Terminal => self.redraw_terminal(cx),
            Redraw::Window => {
                cx.notify();
                // A fleet the daemon changed reaches a scene that holds its
                // first frame under reduced motion here and nowhere else.
                self.see_ambient_fleet(cx);
            }
        }
    }

    /// Draws the scene behind the rows again when the fleet it reads differs
    /// from the one its last frame drew. A style that holds its first frame
    /// under reduced motion has no other frame to take, so without this a
    /// creature whose row went away would keep sitting in the gap and a click on
    /// it would open a pane that is gone. Only a window that shows a scene pays
    /// for the read, and only a tick that changed something makes it.
    pub(crate) fn see_ambient_fleet(&mut self, cx: &mut Context<Self>) {
        if !self.ambient_layer_shown() {
            return;
        }
        let fleet = self.ambient_fleet();
        self.ambient_view
            .update(cx, |view, cx| view.see_fleet(&fleet, cx));
    }

    /// What each connection and the endpoint catalog report this tick.
    fn poll_connection_setup(&mut self, cx: &mut Context<Self>) {
        self.recover_connections(
            Instant::now(),
            std::time::SystemTime::now(),
            super::wake::network_changes(),
        );
        // Record the focused target the user last saw before a newer snapshot
        // can replace it; input held across a gap may only go there.
        self.flush_pending_input(cx);
        if let Some(error) = self.catalog.poll_write() {
            crate::storage_warning::warn_storage_failure("Save host selection", &error); // i18n: data
            self.notices.show(
                crate::notice::Cause::Configuration,
                fl!("endpoint-save-selection-failed", error = error.to_string()),
            );
            cx.notify();
        }
        if let Some(result) = self.catalog.poll() {
            match result {
                Ok(update) => {
                    self.catalog.accept(&update);
                    self.reconcile_devices(update.hosts, update.wsl, cx);
                }
                Err(error) => {
                    self.notices.show(
                        crate::notice::Cause::Configuration,
                        fl!("endpoint-catalog-failed", error = error.to_string()),
                    );
                    cx.notify();
                }
            }
        }
    }

    /// Drains every connection, writes what they forwarded, and follows the
    /// selection and the toasts that moved.
    fn poll_connections(&mut self, cx: &mut Context<Self>) -> Polled {
        let mut polled = Polled::default();
        for index in 0..self.endpoints.len() {
            self.drain_endpoint(index, &mut polled, cx);
        }
        crate::palette::LastSeen::trim(
            self.endpoints
                .iter_mut()
                .map(|endpoint| &mut endpoint.last_seen),
        );
        if self.apply_clipboard_writes(std::mem::take(&mut polled.clipboard_writes), cx) {
            polled.changed = Redraw::Window;
        }
        self.restore_selection(cx);
        if self.tick_toasts(
            self.menu.page.is_some() || self.toasts_hidden,
            Instant::now(),
            cx,
        ) {
            polled.changed = Redraw::Window;
        }
        polled
    }

    /// One endpoint's turn in the tick: its snapshot, its mutes, its sound,
    /// and the connection it may redial.
    fn drain_endpoint(&mut self, index: usize, polled: &mut Polled, cx: &mut Context<Self>) {
        let endpoint = &mut self.endpoints[index];
        let updated = endpoint.poll(Instant::now());
        // Nothing to keep current, or to silence, while nothing is muted.
        let muted = Mutes::any(cx)
            .and(endpoint.live().latest_snapshot())
            .filter(|_| endpoint.live().status.is_connected())
            .cloned()
            .map(|snapshot| (Daemon::of(endpoint), snapshot));
        // Only a change touches the global, which every window observes.
        if updated == Redraw::Window
            && let Some((daemon, snapshot)) = &muted
        {
            let now = std::time::SystemTime::now();
            if Mutes::any(cx).is_some_and(|mutes| !mutes.current(daemon, snapshot, now)) {
                Mutes::update(cx, |mutes| mutes.reconcile(daemon, snapshot, now));
            }
        }
        // OSC 52 copies, like bells, are taken from every endpoint but applied
        // only from the selected one: a background host's program cannot
        // replace what the user is about to paste.
        let mut clipboard_writes = std::mem::take(&mut endpoint.live_mut().clipboard_writes);
        if index == self.selected_endpoint {
            polled.clipboard_writes.append(&mut clipboard_writes);
        } else if !clipboard_writes.is_empty() {
            tracing::debug!(
                count = clipboard_writes.len(),
                "dropped clipboard writes from a background host"
            );
        }
        // Bells are a presentation effect: only the selected endpoint's
        // ring, as the TUI drops them from inactive endpoints.
        let bells = std::mem::take(&mut endpoint.live_mut().bells);
        polled.selected_changed |= index == self.selected_endpoint && updated != Redraw::None;
        let silenced = Mutes::any(cx)
            .map(|mutes| match &muted {
                Some((daemon, snapshot)) => mutes.silenced(daemon, snapshot),
                None => mutes.silenced_offline(&endpoint.id),
            })
            .unwrap_or_default();
        // `latest_snapshot` borrows `&self`, so resolve it before the
        // `&mut` borrows; the clone is the one `Service::poll` already made.
        let snapshot = endpoint.live().latest_snapshot().cloned();
        // Herdr forwards a bell to its session's foreground client and drops
        // one without, so the bell this window receives came from the pane it
        // shows: a muted device, workspace, tab, or pane silences it as it
        // silences that place's notifications.
        let bell_muted = silenced.host()
            || snapshot.as_deref().is_some_and(|snapshot| {
                silenced.notice(
                    snapshot.focused_workspace_id.as_deref(),
                    snapshot.focused_tab_id.as_deref(),
                    snapshot.focused_pane_id.as_deref(),
                )
            });
        if index == self.selected_endpoint && !bell_muted {
            self.bell.queue(bells);
        }
        // The policy borrows the host's state and the sound policy's own field,
        // which a whole-endpoint borrow through `live_mut` could not split.
        let live = endpoint.host.live_mut().sound_live(snapshot.as_deref());
        self.sound.poll(
            &mut endpoint.sounds,
            live,
            index == self.selected_endpoint && self.active,
            Instant::now(),
            |event| {
                silenced.notice(
                    event.workspace_id.as_deref(),
                    event.tab_id.as_deref(),
                    event.pane_id.as_deref(),
                )
            },
        );
        polled.changed = polled.changed.max(updated);
        if endpoint.may_dial() && Instant::now() >= endpoint.retry_at() {
            endpoint.connection.remember_idle(cx);
            endpoint.connect(self.options, index == 0 && self.selected_endpoint == 0);
            polled.selected_changed |= index == self.selected_endpoint;
            polled.changed = Redraw::Window;
        }
        // Only a requested surface flushes, which in practice is the
        // selected endpoint's, so its error is the one the window shows.
        if let Err(error) = endpoint.flush_config_reload()
            && index == self.selected_endpoint
        {
            self.notices.show(
                crate::notice::Cause::Configuration,
                fl!("endpoint-reload-config-failed", error = error.to_string()),
            );
        }
    }

    /// Takes the selected endpoint's state once it moved on, and holds the
    /// picture while its connection is out.
    fn sync_selected_endpoint(&mut self, selected_changed: bool, cx: &mut Context<Self>) {
        let generation = self.endpoints[self.selected_endpoint].generation;
        if self.selected_generation != generation {
            self.reset_after_retry(cx);
        }
        let endpoint = &mut self.endpoints[self.selected_endpoint];
        if selected_changed {
            let budget = self
                .live
                .activation
                .deadline()
                .filter(|_| !endpoint.initial_surface);
            // A focus-change fence deferred while the reader held the inbox
            // still needs `queue_retry_activation` to send its barrier once
            // this pre-fence update lands.
            let deferred_retry = match &self.live.activation {
                crate::state::activation::Fence::Retry { boot, focus }
                    if allows_deferred_focus_retry(&endpoint.live().activation) =>
                {
                    Some((boot.clone(), focus.clone()))
                }
                _ => None,
            };
            self.live = endpoint.live().clone();
            if let Some(deadline) = budget {
                self.live
                    .activation
                    .transition(crate::state::activation::Transition::Select(deadline));
            }
            if let Some((boot, focus)) = deferred_retry {
                self.live
                    .activation
                    .transition(crate::state::activation::Transition::Queued {
                        result: Err(spaceport_client::Error::Full),
                        boot,
                        focus,
                        active: true,
                        now: Instant::now(),
                    });
                self.live.invalidate_surface();
            }
            if !self.live.status.is_connected() {
                self.notices.clear();
            }
        }
        if endpoint.outage().is_some() {
            self.presentation.hold();
        } else {
            self.presentation.resume();
        }
        // Records captured anywhere but a connection's own thread name the
        // connection the window has selected; see `spaceport_client::correlation`.
        spaceport_client::correlation::publish(
            self.endpoints[self.selected_endpoint].correlation(),
        );
    }

    /// Renews the activation an endpoint that is down or still handshaking
    /// needs, and waits on the one whose surface is not requested yet.
    fn renew_activation(&mut self) {
        let endpoint = &mut self.endpoints[self.selected_endpoint];
        // Activation is timed from the snapshot it needs. An endpoint that is
        // down or still handshaking is retried in place, never given up for Local.
        // The handle stops before the disconnect state reaches the inbox, so
        // `live` can still hold the lost connection's snapshot for a poll; the
        // outage is recorded as soon as the stop is seen.
        //
        // A remote's surface is held the same way while it is loading: over a
        // slow link the resize, its answer, and the first full frame of a
        // large window can take longer than one barrier's budget, and giving
        // the barrier up then dropped a healthy host for Local mid-click, so
        // the person's choice read as ignored. It still ends: an answer that
        // refuses the barrier fails it at once, and a link that stops
        // answering is reported down by its health pings. Local keeps its
        // quick reconnect.
        let loading = self.selected_endpoint != 0 && awaiting_surface(&self.live.activation);
        if self.live.snapshot.is_none() || endpoint.outage().is_some() || loading {
            let now = Instant::now();
            self.live
                .activation
                .transition(crate::state::activation::Transition::Renew(now));
            if let Ok(mut state) = endpoint.connection.inbox.try_lock() {
                state
                    .activation
                    .transition(crate::state::activation::Transition::Renew(now));
            }
        }
        if !endpoint.initial_surface && !endpoint.detached() {
            if let Some(deadline) = self.live.activation.deadline()
                && let Ok(mut state) = endpoint.connection.inbox.try_lock()
            {
                state
                    .activation
                    .transition(crate::state::activation::Transition::Select(deadline));
            }
            self.live
                .activation
                .transition(crate::state::activation::Transition::Wait(Instant::now()));
            if let Ok(mut state) = endpoint.connection.inbox.try_lock() {
                state
                    .activation
                    .transition(crate::state::activation::Transition::Wait(Instant::now()));
            }
        }
    }

    /// Queues the activation a retried fence still needs, or boots the inbox
    /// onto the snapshot's boot. Returns whether the window must repaint.
    fn queue_retry_activation(&mut self) -> bool {
        self.pending_releases
            .retain_mut(|release| !release.resolved());
        let retry = match &self.live.activation {
            crate::state::activation::Fence::Retry { boot, focus, .. } => {
                Some((boot.clone(), focus.clone()))
            }
            _ => None,
        };
        let endpoint = &mut self.endpoints[self.selected_endpoint];
        if (!endpoint.initial_surface || retry.is_some())
            && self.pending_releases.is_empty()
            && let (Some(handle), Some(snapshot)) =
                (&endpoint.connection.handle, &endpoint.live().snapshot)
            && let Ok(mut state) = endpoint.connection.inbox.try_lock()
        {
            // A newer inbox transition can supersede this window's retry.
            // Any active inbox fence here means `fence_focus_change` deferred
            // while the reader held the inbox, so this retry must send.
            let current_retry = retry.as_ref().is_none_or(|(boot, focus)| {
                allows_deferred_focus_retry(&state.activation)
                    || matches!(
                        &state.activation,
                        crate::state::activation::Fence::Retry { boot: current, focus: target, .. }
                            if current == boot && target == focus
                    )
            });
            if current_retry
                && retry
                    .as_ref()
                    .is_some_and(|(boot, _)| *boot != snapshot.boot_id)
            {
                state
                    .activation
                    .transition(crate::state::activation::Transition::Boot(
                        &snapshot.boot_id,
                    ));
            } else if current_retry {
                let result = if endpoint.initial_surface {
                    Ok(())
                } else {
                    handle.resize(&snapshot.boot_id, self.options)
                }
                .and_then(|()| handle.set_surface_active(&snapshot.boot_id, true));
                let queued = result.is_ok();
                if let Err(error) = &result
                    && !matches!(error, spaceport_client::Error::Full)
                {
                    self.notices.show(
                        crate::notice::Cause::Activation,
                        fl!("endpoint-activate-failed", error = error.to_string()),
                    );
                }
                state.invalidate_surface();
                state
                    .activation
                    .transition(crate::state::activation::Transition::Queued {
                        result,
                        boot: snapshot.boot_id.clone(),
                        focus: retry.and_then(|(_, focus)| focus),
                        active: true,
                        now: Instant::now(),
                    });
                if queued {
                    endpoint.initial_surface = true;
                    self.last_queued_options = Some(self.options);
                    self.sent_focus = None;
                }
            }
            state.dirty = true;
            self.live = state.clone();
            // take_update already moved this response out of the inbox.
            self.live.dialog_response = endpoint.live().dialog_response.clone();
            return true;
        }
        false
    }

    /// Opens the activation's surface and runs what waited for it, or expires
    /// it and recovers. Returns whether the window must repaint.
    fn settle_navigation(&mut self, cx: &mut Context<Self>) -> bool {
        if self.navigation_ready() {
            if let Ok(mut state) = self.endpoints[self.selected_endpoint]
                .connection
                .inbox
                .try_lock()
                && state.activation.request() == self.live.activation.request()
            {
                state
                    .activation
                    .transition(crate::state::activation::Transition::Opened);
            }
            self.live
                .activation
                .transition(crate::state::activation::Transition::Opened);
            if let Some(id) = self.pending_toast {
                self.navigate_toast(id, cx);
            } else if let Some(target) = self.pending_navigation.take() {
                self.dispatch_navigation(target.as_deref(), cx);
            }
            return false;
        }
        let now = Instant::now();
        if let Ok(mut state) = self.endpoints[self.selected_endpoint]
            .connection
            .inbox
            .try_lock()
            && state.activation.request() == self.live.activation.request()
        {
            state
                .activation
                .transition(crate::state::activation::Transition::Expire(now));
        }
        self.live
            .activation
            .transition(crate::state::activation::Transition::Expire(now));
        if !self.live.activation.failed() {
            return false;
        }
        let device = self.endpoints[self.selected_endpoint].label.clone();
        let error = match self.live.notices.text() {
            Some(reason) => fl!(
                "endpoint-activation-failed-because",
                device = device,
                reason = reason
            ),
            None => fl!("endpoint-activation-failed", device = device),
        };
        if self.selected_endpoint != 0 {
            let _ = self.switch_endpoint(LOCAL, cx);
        } else {
            // Recover Local with a fresh active handshake, even if the
            // previous surface lane or its acknowledgement was unavailable.
            self.reconnect(cx);
        }
        self.notices.show(crate::notice::Cause::Activation, error);
        true
    }

    /// Scan local sessions while the popup asks for them, and ask the saved
    /// devices for their own sessions on their own slower interval. Probing is
    /// I/O to the disk and to each host, so both run on workers and only this
    /// page starts one; results are cached between opens.
    pub(crate) fn poll_sessions(&mut self, cx: &mut Context<Self>) {
        if self.endpoints.is_empty() {
            return;
        }
        let development = self.local_development();
        let open = self.menu.page == Some(crate::menu::Page::Devices)
            && self.menu.unfolded_device.is_some();
        let now = Instant::now();
        let targets = self.probe_targets();
        self.sessions.devices.forget_replaced(&targets);
        // Hold the catalog steady through the mutation and its successful exit
        // animation. Workers stay bounded; finished answers wait in their inbox.
        if self.sessions.mutation.is_some() {
            if open && self.sessions.departure.is_some() {
                cx.notify();
            }
            return;
        }
        // New answers add or take away rows under the unfolded device; the
        // keys stay on the row they were on, not on its old place.
        // Only the unfolded device shows its sessions, so only it is asked.
        let unfolded = self.menu.unfolded_device.clone().filter(|_| open);
        let local = unfolded.as_deref() == Some(self.endpoints[0].id.as_str());
        let changed = self.keep_picker_selection(|this| {
            let scanned = this.sessions.poll(development, local, now);
            let wanted = unfolded.as_deref().filter(|_| !local);
            this.sessions.devices.poll(&targets, wanted, now) || scanned
        });
        if changed {
            cx.notify();
        }
    }

    /// The devices this window may ask for their sessions: every enabled saved
    /// device on an SSH host or in a WSL distribution. One the user disabled is
    /// never dialled, and the local endpoint has no host to ask.
    pub(crate) fn probe_targets(&self) -> Vec<(String, RemoteHost)> {
        self.endpoints
            .iter()
            .skip(1)
            .filter(|endpoint| endpoint.enabled())
            .filter_map(|endpoint| {
                Some((
                    endpoint.id.clone(),
                    endpoint.connection.target.remote_host()?,
                ))
            })
            .collect()
    }
}
