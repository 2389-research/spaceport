// ABOUTME: Attach only the selected terminal on the observed Rex device and server instance.
// ABOUTME: Reuse idle streams on the same device without keeping hidden input enabled.
use super::{Health, Key, Monitor, budget};
use crate::{
    SpaceportWindow,
    core_terminals::{CoreTerminalView, worker},
    i18n::fl,
};
use gpui::{App, Context, Entity, Window, prelude::*};
use spaceport_backend::{
    Backend, ClientPaneInputEvent, PaneSurfaceScrollMetrics, Refusal, Role, Size, SurfaceUpdate,
    Terminal as BackendTerminal, TerminalId,
};
use spaceport_rex_client::control::Terminal;
use spaceport_rex_runtime::{
    session::Session,
    terminal::{Attachment, Error},
};
use std::sync::Arc;
#[cfg(all(target_os = "macos", feature = "integration-test"))]
use std::sync::OnceLock;
use std::time::Duration;

#[cfg(test)]
mod tests;

struct Device {
    attachment: Arc<Attachment>,
    /// The generation this request saw, as the connection record the runtime
    /// checks before it dials. The worker thread cannot read `Monitor` (a GPUI
    /// global needs the UI thread), so GPUI's live invalidation stays the
    /// cancel ticket and the mailbox stop: a device that ends its connection
    /// releases its input attachment, which kills the ticket before this
    /// attachment can dial.
    session: Session,
    #[cfg(all(target_os = "macos", feature = "integration-test"))]
    socket: Arc<OnceLock<std::os::unix::net::UnixStream>>,
    _finished: futures_channel::oneshot::Sender<()>,
}

impl Backend for Device {
    type Error = Error;
    type Terminal = Attached;
    fn attach(&self, id: &TerminalId, _size: Size, role: Role) -> Result<Attached, Error> {
        self.attachment.open(&self.session, id, role).map(Attached)
    }
}

/// The opened terminal over the worker seam: the attachment's refusal is the
/// one error type the worker sees, and every client failure keeps its source.
struct Attached(Terminal);

impl BackendTerminal for Attached {
    type Error = Error;

    fn input(&mut self, input: &ClientPaneInputEvent) -> Result<(), Error> {
        self.0.input(input).map_err(Error::from)
    }

    fn try_input(&mut self, input: &ClientPaneInputEvent) -> Result<bool, Error> {
        self.0.try_input(input).map_err(Error::from)
    }

    fn resize(&mut self, size: Size) -> Result<(), Error> {
        self.0.resize(size).map_err(Error::from)
    }

    fn resize_refused(&self, error: &Error) -> Option<Refusal> {
        match error {
            Error::Client(error) => self.0.resize_refused(error),
            Error::Stale { .. } => None,
        }
    }

    fn focus(&mut self, focused: bool) -> Result<(), Error> {
        self.0.focus(focused).map_err(Error::from)
    }

    fn scroll_metrics(&mut self) -> Option<PaneSurfaceScrollMetrics> {
        self.0.scroll_metrics()
    }

    fn scroll_to(&mut self, offset: u64) {
        self.0.scroll_to(offset);
    }

    fn next(&mut self, timeout: Duration) -> Result<Vec<SurfaceUpdate>, Error> {
        self.0.next(timeout).map_err(Error::from)
    }
}

pub(super) fn terminal_view(
    host: &SpaceportWindow,
    id: TerminalId,
    link: worker::Link,
    cx: &mut Context<SpaceportWindow>,
) -> Entity<CoreTerminalView> {
    let look = host.core_look();
    let painter = host.painter.clone();
    cx.new(|cx| {
        let mut view = CoreTerminalView::new(id, link, look, painter, false, cx);
        view.wait_for_frame = true;
        view
    })
}

pub(super) struct Active {
    key: Key,
    mailbox: Arc<worker::Mailbox>,
    /// The window whose place in the roster this attachment follows, so a
    /// second window picking a pane never inherits these keys.
    pub(super) surface: gpui::WindowId,
    pub(crate) view: Entity<CoreTerminalView>,
    window: Arc<str>,
    /// The stream ended after its program exited. Its worker stops, so the
    /// pane takes no keys, but the last screen stays on view.
    ended: bool,
    _pending: Arc<()>,
    #[cfg(all(target_os = "macos", feature = "integration-test"))]
    socket: Arc<OnceLock<std::os::unix::net::UnixStream>>,
}

impl Active {
    /// Whether this attachment still has a screen to draw: a live stream, or
    /// the last screen of one whose program ended.
    fn shown(&self) -> bool {
        self.ended || !self.mailbox.stopped()
    }
}

impl Drop for Active {
    fn drop(&mut self) {
        self.mailbox.stop();
    }
}

#[derive(Default)]
pub(super) enum Input {
    #[default]
    Off,
    Attached(Active),
    Failed,
}

impl Input {
    pub(super) fn focus(&self, cx: &App) -> Option<gpui::FocusHandle> {
        let Self::Attached(active) = self else {
            return None;
        };
        Some(active.view.read(cx).focus_handle().clone())
    }

    pub(super) fn release(&mut self) {
        *self = Self::Off;
    }
    /// The window the input attachment follows, when one is open.
    pub(super) fn surface(&self) -> Option<gpui::WindowId> {
        match self {
            Self::Attached(active) => Some(active.surface),
            _ => None,
        }
    }

    /// The window a live stream of `key` types from, when one window holds it:
    /// a device has one attachment per pane, so `(target, session, block)` is
    /// typed into from exactly one window.
    pub(super) fn owner(&self, key: &Key) -> Option<gpui::WindowId> {
        Some(self.stream(key)?.surface)
    }

    /// The live view of `key`, for the window that types into it. Another
    /// window showing the same pane gets none: it takes the keys by claiming
    /// this attachment, never by typing beside it.
    pub(super) fn view(
        &self,
        key: &Key,
        window: gpui::WindowId,
    ) -> Option<&Entity<CoreTerminalView>> {
        let active = self.stream(key)?;
        (active.surface == window).then_some(&active.view)
    }

    /// The same stream for a window that does not type into it, so the second
    /// view of one pane paints what the owner's keys reach and types nothing.
    pub(super) fn watched(
        &self,
        key: &Key,
        window: gpui::WindowId,
    ) -> Option<&Entity<CoreTerminalView>> {
        let active = self.stream(key)?;
        (active.surface != window).then_some(&active.view)
    }

    /// The live view of `key`, whichever window types into it, for a reader
    /// that records the pane rather than drawing it.
    pub(super) fn streaming(&self, key: &Key) -> Option<&Entity<CoreTerminalView>> {
        Some(&self.stream(key)?.view)
    }

    /// The attachment streaming `key`, while it still has a screen to draw.
    fn stream(&self, key: &Key) -> Option<&Active> {
        match self {
            Self::Attached(active) if &active.key == key && active.shown() => Some(active),
            _ => None,
        }
    }

    /// The selected pane's state and whether its keys would reach the shell.
    /// Nothing before an attachment is opened.
    fn pane(&self, cx: &App) -> Option<(Health, bool)> {
        let (live, held) = match self {
            Self::Off => return None,
            Self::Failed => return Some((Health::Error, true)),
            Self::Attached(active) if active.mailbox.stopped() => {
                let health = if active.mailbox.read_loss().is_some() {
                    Health::Connecting
                } else {
                    Health::Stale
                };
                return Some((health, true));
            }
            Self::Attached(active) => {
                let view = active.view.read(cx);
                (view.live_frame().is_some(), view.holds_input())
            }
        };
        Some(attached_state(live, held))
    }

    /// The attachment's state, and nothing before one is opened.
    pub(super) fn health(&self, cx: &App) -> Option<Health> {
        Some(self.pane(cx)?.0)
    }

    pub(super) fn describe(&self, report: &mut serde_json::Value, cx: &App) {
        let Some(pane) = report.get_mut("selected").filter(|v| v.is_object()) else {
            return;
        };
        let Some((state, read_only)) = self.pane(cx) else {
            return;
        };
        pane["read_only"] = read_only.into();
        if let Self::Attached(active) = self
            && let Some(frame) = active.view.read(cx).live_frame()
        {
            pane["columns"] = frame.width.into();
            pane["rows"] = frame.height.into();
        }
        pane["state"] = serde_json::json!(state);
    }
}

/// A pane of a running attachment: live once its stream painted a frame, and
/// read only until then and while it holds a line back for Ctrl-C.
fn attached_state(live: bool, held: bool) -> (Health, bool) {
    if !live {
        (Health::Connecting, true)
    } else {
        (Health::Live, held)
    }
}
#[cfg(test)]
impl Monitor {
    /// A live attachment with no connection behind it, for a test that needs
    /// a shown stream: the GPUI tests' own streams stop as soon as they spawn.
    pub(crate) fn attach_live_for(
        cx: &mut Context<SpaceportWindow>,
        host: &SpaceportWindow,
        key: &Key,
    ) -> Arc<worker::Mailbox> {
        let Ok(id) = TerminalId::new(key.1.as_ref()) else {
            panic!("a test key is a terminal ID");
        };
        let link = worker::Link::for_test();
        let mailbox = link.mailbox.clone();
        let view = terminal_view(host, id, link, cx);
        let active = Active {
            #[cfg(all(target_os = "macos", feature = "integration-test"))]
            socket: Arc::default(),
            key: key.clone(),
            mailbox: mailbox.clone(),
            surface: host.window_id,
            view,
            window: "w1".into(),
            ended: false,
            _pending: Arc::new(()),
        };
        Monitor::current_mut(cx).activate(active);
        mailbox
    }
}

impl Monitor {
    /// The shared input channel's state, when this device holds one.
    pub(crate) fn input_health(&self, cx: &App) -> Option<Health> {
        self.input.health(cx)
    }

    fn activate(&mut self, active: Active) {
        for pane in &self.parked {
            if pane.key.0 == active.key.0 && pane.window == active.window {
                pane.mailbox.show_sibling();
            }
        }
        // Keep the matching preview until this attachment supplies a frame.
        self.input = Input::Attached(active);
    }

    #[cfg(all(target_os = "macos", feature = "integration-test"))]
    pub(crate) fn terminal_socket(&self) -> Option<Arc<OnceLock<std::os::unix::net::UnixStream>>> {
        let Input::Attached(active) = &self.input else {
            return None;
        };
        active.socket.get()?;
        Some(active.socket.clone())
    }

    pub(crate) fn recovery_scroll(&self, cx: &App) -> Option<(Key, u32)> {
        let Input::Attached(active) = &self.input else {
            return None;
        };
        if let Some((key, offset)) = &self.restore_scroll
            && key == &active.key
        {
            return Some((key.clone(), *offset));
        }
        let offset = u32::try_from(active.view.read(cx).history_offset()?).ok()?;
        (offset > 0).then(|| (active.key.clone(), offset))
    }

    /// Give up the stream under a pane whose tab is moving, without reading
    /// its end as the program's: the tab is in another workspace now, and the
    /// destination's own stream is the one that types.
    pub(super) fn release_moved_input(&mut self) {
        let moved = matches!(&self.input, Input::Attached(active) if self.moving(&active.key));
        if !moved {
            return;
        }
        self.input.release();
        self.park_siblings();
    }

    pub(super) fn mark_replacement(&mut self, key: Option<&Key>) {
        // The worker may already have stopped before the UI gets its next turn.
        if matches!(&self.input, Input::Attached(active) if Some(&active.key) == key) {
            self.terminal_attempt = 1;
        }
    }

    pub(crate) fn can_resume_input(&self, cx: &App) -> bool {
        let Input::Attached(active) = &self.input else {
            return false;
        };
        let view = active.view.read(cx);
        (!active.mailbox.stopped() || active.mailbox.read_loss().is_some())
            && !active.mailbox.writes_pending()
            && !view.line_interrupted()
            && !view.ended()
            && (view.received_frame() || self.terminal_attempt > 0)
            && self.drawn(active.surface).is_some_and(|drawn| {
                drawn.key == &active.key && drawn.tab.id.as_ref() == Some(&active.window)
            })
    }

    /// A missed keystroke must never let Return submit the shell's existing prefix.
    pub(crate) fn interrupt_resume(&mut self) {
        self.resume_input = false;
        if matches!(&self.input, Input::Attached(a) if a.mailbox.read_loss().is_some()) {
            self.input = Input::Failed;
        }
    }

    pub(super) fn park_input(&mut self) {
        self.interrupt_resume();
        self.terminal_attempt = 0;
        self.session.release();
        self.park_siblings();
        if let Input::Attached(active) = std::mem::take(&mut self.input) {
            self.screens.frames.remove(&active.key);
            if active.mailbox.park() {
                self.parked.push_back(active);
            }
            // A device keeps only its newest parked streams. An older one
            // reattaches instead, so a device that idled on many tabs still
            // leaves the pool's room to the others.
            while self.parked.len() > budget::PARKED_PER_DEVICE {
                self.parked.pop_front();
            }
        }
    }

    fn park_siblings(&mut self) {
        // Release any pending fit with its membership token before leaving the tab.
        self.parked.retain(|pane| pane.mailbox.park());
    }

    fn take_parked(&mut self, key: &Key, window: &Arc<str>) -> Option<Active> {
        self.parked.retain(|a| !a.mailbox.stopped());
        let index = self
            .parked
            .iter()
            .position(|a| &a.key == key && &a.window == window)?;
        self.parked.remove(index)
    }

    pub(crate) fn sibling_view(&self, key: &Key) -> Option<&Entity<CoreTerminalView>> {
        let parked = self
            .parked
            .iter()
            .find(|a| &a.key == key && !a.mailbox.stopped())?;
        // An explicit passive selection must show the export reported by the
        // CLI, so a pane a window picked is drawn from that window's stream.
        let picked = self.drawn_windows().any(|drawn| drawn.key == key);
        (!picked).then_some(&parked.view)
    }

    pub(crate) fn input_view(&self) -> Option<&Entity<CoreTerminalView>> {
        match &self.input {
            Input::Attached(active) if active.shown() => Some(&active.view),
            _ => None,
        }
    }

    /// The pane this device holds a stream for, whichever window types into
    /// it, so a frame that paints says which stream now types.
    fn streaming_key(&self) -> Option<Key> {
        match &self.input {
            Input::Attached(active) => Some(active.key.clone()),
            _ => None,
        }
    }
    pub(super) fn check_input(&mut self) {
        // Never reuse a worker after the block moved or left the session.
        self.parked.retain(|active| {
            !active.mailbox.stopped()
                && self.observation.as_ref().is_some_and(|o| {
                    o.spaces.iter().any(|s| {
                        s.id == active.key.0
                            && s.tabs.iter().any(|t| {
                                t.id.as_ref() == Some(&active.window)
                                    && t.panes.iter().any(|p| p.key == active.key && p.supported)
                            })
                    })
                })
        });
        if let Input::Attached(active) = &self.input
            && !self.drawn(active.surface).is_some_and(|drawn| {
                drawn.tab.id.as_ref() == Some(&active.window)
                    && drawn.key == &active.key
                    && drawn.pane.supported
            })
        {
            self.input.release();
            self.park_siblings();
        }
    }

    pub(super) fn input_status(&self, window: gpui::WindowId, cx: &App) -> Option<String> {
        self.session.pin()?;
        if self.session.health() != Health::Live {
            return None;
        }
        // The pane this window draws decides whose keys it reports.
        let drawn = self.drawn(window)?;
        if !drawn.pane.supported {
            return None;
        }
        Some(match &self.input {
            Input::Attached(active) if !active.mailbox.stopped() => {
                // One window types into the pane, and the other says so.
                if active.surface != window {
                    return Some(fl!("sidebar-rex-input-elsewhere"));
                }
                let view = active.view.read(cx);
                // A pane whose tab moved is reopened through the destination:
                // until that stream paints its first frame, no key reaches
                // the shell, and the pane says so instead of "connecting".
                if !view.received_frame() && self.reopening(&active.key) {
                    return Some(fl!("sidebar-rex-input-reopening"));
                }
                input_message(view.holds_input(), view.live_frame().is_some())
            }
            Input::Off => return None,
            _ => fl!("sidebar-rex-input-failed"),
        })
    }
}

/// The sidebar's word for the selected pane: typing it holds back until
/// Ctrl-C, a stream that types, or one still connecting.
fn input_message(held: bool, live: bool) -> String {
    if held {
        fl!("sidebar-rex-input-held")
    } else if live {
        fl!("sidebar-rex-input-live")
    } else {
        fl!("sidebar-rex-input-start")
    }
}

/// Frees a parked stream for the pane about to open when the shared pool is
/// full, sparing this device's own parked streams.
fn evict_for(target: &spaceport_rex_runtime::device::DeviceKey, cx: &mut Context<SpaceportWindow>) {
    let held = Monitor::all(cx)
        .iter()
        .map(|monitor| (monitor.device.clone(), monitor.parked.len()))
        .collect::<Vec<_>>();
    let parked = held.iter().map(|(_, parked)| *parked).collect::<Vec<_>>();
    if parked.iter().sum::<usize>() < budget::PARKED_STREAMS {
        return;
    }
    let sparing = held
        .iter()
        .position(|(device, _)| device.as_deref() == Some(target.as_str()));
    let victim = budget::evict(&parked, sparing)
        .and_then(|index| held.get(index))
        .and_then(|(device, _)| Monitor::find_mut(device.as_deref(), cx));
    if let Some(victim) = victim {
        victim.parked.pop_front();
    }
}

impl SpaceportWindow {
    pub(crate) fn rex_can_focus(&self, window: &Window, cx: &App) -> bool {
        self.menu.page.is_none() && window.focused(cx).is_none_or(|owner| owner == self.focus)
    }

    pub(super) fn request_rex_input(&self, key: &Key, window: &mut Window, cx: &mut Context<Self>) {
        let monitor = Monitor::current(cx);
        let Some((pin, target)) = monitor.session.identity().zip(monitor.device.clone()) else {
            return;
        };
        let Some(drawn) = monitor.drawn(self.window_id) else {
            return;
        };
        let Some(window_id) = drawn.tab.id.clone() else {
            return;
        };
        if monitor.session.health() != Health::Live || !drawn.pane.supported || drawn.key != key {
            return;
        }
        // A terminal opens only under the generation the device holds now, so a
        // session that holds none gives an attachment none.
        let Some(epoch) = monitor.session.epoch().cloned() else {
            return;
        };
        let monitor = Monitor::current_mut(cx);
        if let Some(mut active) = monitor.take_parked(key, &window_id) {
            // The window picking now holds the resumed stream, whatever window
            // parked it: the attachment follows this window's place.
            active.surface = self.window_id;
            active.view.update(cx, |view, cx| view.resume_shared(cx));
            window.focus(&active.view.read(cx).focus_handle().clone(), cx);
            Monitor::current_mut(cx).activate(active);
            cx.notify();
            return;
        }
        // The pool is shared by every device (`budget`). The selected pane is
        // already parked, so this counts its stream too.
        evict_for(&target, cx);
        // Start with the server grid. Only the visible text pane requests a fit.
        let (Ok(id), Ok(size)) = (TerminalId::new(key.1.as_ref()), Size::new(80, 24)) else {
            return;
        };
        let restore_scroll = {
            let monitor = Monitor::current_mut(cx);
            match monitor.restore_scroll.as_ref() {
                Some((saved, offset)) if saved == key => Some(*offset),
                _ => None,
            }
        };
        let pending = Arc::new(());
        let Some(finished) = cx
            .global_mut::<crate::menu::devices::RexDevices>()
            .track_input()
        else {
            Monitor::current_mut(cx).input = Input::Failed;
            return;
        };
        #[cfg(all(target_os = "macos", feature = "integration-test"))]
        let socket = Arc::new(OnceLock::new());
        let attachment = Attachment::new(
            target.to_string(),
            pin,
            key.clone(),
            window_id.clone(),
            epoch.clone(),
            Arc::downgrade(&pending),
        );
        #[cfg(all(target_os = "macos", feature = "integration-test"))]
        let attachment = attachment.with_socket(socket.clone());
        // The worker carries the generation this request was made under: the
        // thread it runs on cannot read `Monitor`'s live session record.
        let mut session = Session::new(target);
        session.connect(epoch);
        let backend = Device {
            attachment: Arc::new(attachment),
            session,
            #[cfg(all(target_os = "macos", feature = "integration-test"))]
            socket,
            _finished: finished,
        };
        // The window keeps the handle on the channel the native fixture cuts.
        #[cfg(all(target_os = "macos", feature = "integration-test"))]
        let socket = backend.socket.clone();
        let Ok(link) = worker::spawn_with(
            backend,
            id.clone(),
            size,
            Role::Active,
            worker::Writes::GroupText,
        ) else {
            Monitor::current_mut(cx).input = Input::Failed;
            return;
        };
        let mailbox = link.mailbox.clone();
        // A restored pane comes back at the history offset the last quit
        // recorded. The attachment clamps it to the history the server still
        // holds, so an offset past the end lands at the oldest row, and the
        // pane's own status says the rows behind it are gone.
        if let Some(offset) = restore_scroll {
            // A failed attachment drops the queued command. Keep the offset until first paint.
            link.send(worker::Command::ScrollTo(u64::from(offset)));
        }
        let view = terminal_view(self, id, link, cx);
        view.update(cx, |view, _| {
            view.shared_grid = Some((self.config.terminal.size, self.terminal_theme().clone()))
        });
        window.focus(&view.read(cx).focus_handle().clone(), cx);
        Monitor::current_mut(cx).activate(Active {
            key: key.clone(),
            mailbox,
            surface: self.window_id,
            view,
            window: window_id,
            ended: false,
            _pending: pending,
            #[cfg(all(target_os = "macos", feature = "integration-test"))]
            socket,
        });
        cx.notify();
    }
}

pub(crate) fn poll(host: &SpaceportWindow, window: &mut Window, cx: &mut Context<SpaceportWindow>) {
    let Some(monitor) = Monitor::try_current(cx).filter(|m| m.shows(host.window_id)) else {
        return;
    };
    let siblings = monitor
        .drawn(host.window_id)
        .into_iter()
        .flat_map(|drawn| &drawn.tab.panes)
        .filter_map(|pane| {
            // A parked stream, or the live one another window types into: both
            // paint here and take no keys, so this window reads their frames.
            monitor
                .sibling_view(&pane.key)
                .or_else(|| monitor.input.watched(&pane.key, host.window_id))
        })
        .cloned()
        .collect::<Vec<_>>();
    for view in siblings {
        // A shown pane's cursor blinks on its own clock, which the daemon's
        // frames do not tick while the pane is idle.
        view.update(cx, |view, cx| view.poll_blink(cx));
        if view.read(cx).changed() || view.read(cx).recheck_grid() {
            view.update(cx, |view, cx| view.poll(cx));
            cx.notify();
        }
    }
    let monitor = Monitor::current(cx);
    let Input::Attached(active) = &monitor.input else {
        return;
    };
    // Only the window the attachment follows fits it, takes its output and
    // retires it. Another window drawing the same pane paints its cells; its
    // own size must not rewrite the shared grid the keys go to.
    if active.surface != host.window_id {
        return;
    }
    if active.mailbox.stopped() {
        if active.ended {
            return;
        }
        // The tab moved to another workspace: this stream ended with it, so
        // the pane is released rather than retried or reported as an exit.
        let moved = active.key.clone();
        if monitor.moving(&moved) {
            let monitor = Monitor::current_mut(cx);
            monitor.moved_away(&moved);
            monitor.input.release();
            monitor.park_siblings();
            cx.notify();
            return;
        }
        if let Some((lost, jitter)) = active.mailbox.read_loss()
            && monitor.can_resume_input(cx)
        {
            // Give a simultaneous roster loss first chance to replace the whole connection.
            let attempt = monitor.terminal_attempt.saturating_add(1);
            if lost.elapsed() < super::recovery::delay(attempt, jitter)
                || monitor.session.health() == Health::Connecting
            {
                return;
            }
            if monitor.session.health() == Health::Live {
                // Wait for the owning window. An explicit interruption or
                // navigation revokes the attachment while we wait.
                if host.menu.page.is_some()
                    || !(host.rex_can_focus(window, cx)
                        || active.view.read(cx).focus_handle().is_focused(window))
                {
                    return;
                }
                let key = active.key.clone();
                let scroll = monitor.recovery_scroll(cx);
                let monitor = Monitor::current_mut(cx);
                monitor.restore_scroll = scroll;
                monitor.terminal_attempt = attempt;
                monitor.input.release();
                host.request_rex_input(&key, window, cx);
                return;
            }
        }
        // A worker prepares its last screen before it stops. Take that screen
        // once, so a program that exited keeps its output on view instead of
        // blanking the pane.
        let view = active.view.clone();
        view.update(cx, |view, cx| view.poll(cx));
        if view.read(cx).changed() {
            return;
        }
        let ended = view.read(cx).ended();
        let monitor = Monitor::current_mut(cx);
        if ended {
            if let Input::Attached(active) = &mut monitor.input {
                active.ended = true;
            }
        } else {
            monitor.input = Input::Failed;
        }
        monitor.park_siblings();
        cx.notify();
        return;
    }
    let view = active.view.clone();
    view.update(cx, |view, cx| view.poll_blink(cx));
    if view.read(cx).recheck_grid() {
        cx.notify();
    }
    let look = host.core_look();
    let size = host.config.terminal.size;
    let theme = host.terminal_theme();
    if !view.read(cx).shared_look_matches(&look, size, theme) {
        view.update(cx, |view, cx| {
            view.shared_grid = Some((size, theme.clone()));
            view.set_look(look, cx);
        });
    }
    poll_frame(cx);
}

// Take output at display refresh as well as on the idle timer. The terminal
// redraws itself. Only the first frame changes the window's connection label.
pub(crate) fn poll_frame(cx: &mut Context<SpaceportWindow>) {
    let Some(view) = Monitor::try_current(cx)
        .and_then(Monitor::input_view)
        .filter(|v| v.read(cx).changed())
        .cloned()
    else {
        return;
    };
    let starting = view.read(cx).live_frame().is_none();
    if view.update(cx, |view, cx| view.poll(cx)) && starting {
        let live = view.read(cx).live_frame().is_some();
        let attached = Monitor::try_current(cx).and_then(|monitor| monitor.streaming_key());
        let monitor = Monitor::current_mut(cx);
        if live {
            monitor.terminal_attempt = 0;
            // A reopened stream painted, so the pane types through it: it is
            // no longer a stream waiting for its first frame.
            if let Some(key) = attached {
                monitor.reopened(&key);
            }
        }
        if let Input::Attached(active) = &monitor.input {
            if live
                && monitor
                    .restore_scroll
                    .as_ref()
                    .is_some_and(|(key, _)| key == &active.key)
            {
                monitor.restore_scroll = None;
            }
            monitor.screens.frames.remove(&active.key);
        }
        cx.notify();
    }
}
