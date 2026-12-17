// ABOUTME: Use Add Device for Rex and reconnect saved devices from the existing picker.
// ABOUTME: Keep one verified observation per target and never replay a connection after a loss.
use super::super::catalog_keys::Action as CatalogAction;
use super::{Runtime, Step};
use crate::{
    SpaceportWindow,
    i18n::fl,
    rex::{
        Key, Monitor, Ready,
        hosts::{self, Host},
    },
};
use gpui::{prelude::*, *};
use spaceport_control_protocol::protocol::rex::Failure;
use spaceport_rex_client::device::Target;
use std::sync::{Arc, Weak};
mod manage;
#[cfg(all(target_os = "macos", feature = "integration-test"))]
mod native;
#[cfg(test)]
mod tests;

pub(in crate::menu) use manage::Manage as RexDevice;

fn device_lines(target: &str, label: &str) -> (String, String) {
    // Shorten generated labels only. Keep the original target for every action.
    let mut title = label.to_owned();
    let detail = match Target::parse(target) {
        Some(Target::Local(None)) => {
            if label == target {
                title = fl!("devices-this-device");
            }
            fl!("devices-local-default")
        }
        Some(Target::Local(Some(path))) => {
            if label == target
                && let Some(file) = path.file_name()
            {
                title = file.to_string_lossy().into_owned();
            }
            fl!("devices-local", target = path.display().to_string())
        }
        Some(Target::Tailscale(host)) => {
            if label == target
                && let Some((name, _)) = host.split_once('.')
            {
                title = name.to_owned();
            }
            fl!("devices-tailscale", target = host)
        }
        Some(Target::Ssh(host)) => fl!("devices-ssh", target = host),
        None => fl!("add-device-rex-invalid"),
    };
    (title, detail)
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::menu::devices) enum Action {
    Connect,
    Reconnect,
    Disconnect,
}

impl Action {
    fn primary(target: &str, cx: &App) -> Self {
        match Monitor::find(Some(target), cx) {
            None => Self::Connect,
            Some(m) if m.stale_device().is_some() => Self::Reconnect,
            Some(_) => Self::Disconnect,
        }
    }

    fn label(self) -> String {
        match self {
            Self::Connect => fl!("add-device-rex-connect"),
            Self::Reconnect => fl!("sidebar-rex-reconnect"),
            Self::Disconnect => fl!("add-device-rex-disconnect"),
        }
    }
}

#[derive(Default)]
pub(crate) struct Devices {
    pub(crate) background: Vec<Monitor>,
    error: Option<String>,
    hosts: Vec<Host>,
    input_workers: Vec<futures_channel::oneshot::Receiver<()>>,
    pending: Option<Pending>,
}

/// Why opening a device ended: the words the picker shows, and the class the
/// doctor reports.
struct Refusal {
    failure: Failure,
    message: String,
}

impl Refusal {
    fn new(failure: Failure, message: String) -> Self {
        Self { failure, message }
    }
}

/// Opens one device off the UI thread: reload the saved record it must still
/// match, verify the identity, and save a new device once both streams and its
/// first roster pass. Run on the background executor.
async fn open_rex(
    target: String,
    label: String,
    saved: Option<Host>,
    add: bool,
    request: Weak<()>,
) -> Result<Ready, Refusal> {
    if request.strong_count() == 0 {
        return Err(Refusal::new(
            Failure::Unreachable,
            fl!("add-device-rex-failed"),
        ));
    }
    let records = hosts::load()
        .map_err(|_| Refusal::new(Failure::Unreachable, fl!("add-device-rex-load")))?;
    let record = records.iter().find(|h| h.target == target);
    if saved.as_ref() != record {
        return Err(Refusal::new(
            if saved.is_some() {
                Failure::ChangedIdentity
            } else {
                Failure::Unreachable
            },
            if add {
                fl!("add-device-rex-duplicate")
            } else {
                fl!("add-device-rex-failed")
            },
        ));
    }
    let ready = Ready::connect(&target, &label, saved.as_ref(), request.clone());
    #[cfg(feature = "integration-test")]
    if let Err(error) = &ready {
        // i18n: data
        eprintln!("Rex connection failed: {error}");
    }
    // The class of this failure is what the doctor reports later.
    let ready = ready.map_err(|error| {
        Refusal::new(
            crate::rex::doctor::failure(&error),
            fl!("add-device-rex-failed"),
        )
    })?;
    if add {
        let _approved = request
            .upgrade()
            .ok_or_else(|| Refusal::new(Failure::Unreachable, fl!("add-device-rex-failed")))?;
        ready
            .save()
            .map_err(|_| Refusal::new(Failure::Unreachable, fl!("add-device-rex-store")))?;
    }
    Ok(ready)
}

// Closing the form cancels its request. A reconnect belongs to the main window.
enum Pending {
    Add(Weak<()>),
    Reconnect(Arc<()>),
}

impl Pending {
    fn matches(&self, ticket: &Weak<()>) -> bool {
        match self {
            Self::Add(id) => Weak::ptr_eq(id, ticket),
            Self::Reconnect(id) => Weak::ptr_eq(&Arc::downgrade(id), ticket),
        }
    }
}

impl Global for Devices {}

impl Devices {
    /// The saved Rex devices, in the order they were added. No device is
    /// loaded while Rex is off, so a read-only answer lists none.
    pub(crate) fn saved(cx: &App) -> &[Host] {
        cx.try_global::<Self>()
            .map_or(&[], |devices| &devices.hosts)
    }

    #[cfg(test)]
    pub(crate) fn with_hosts(hosts: Vec<Host>) -> Self {
        Self {
            hosts,
            ..Self::default()
        }
    }

    pub(crate) fn header(
        target: &str,
        cx: &App,
    ) -> (String, spaceport_sidebar::origin::Origin, String) {
        use spaceport_sidebar::origin::Origin;
        let label = cx
            .try_global::<Self>()
            .and_then(|devices| devices.hosts.iter().find(|h| h.target == target))
            .map_or(target, |h| h.label.as_str());
        let (title, detail) = device_lines(target, label);
        let origin = match Target::parse(target) {
            Some(Target::Local(_)) => Origin::Local,
            Some(Target::Tailscale(_)) => Origin::Tailscale,
            _ => Origin::Ssh,
        };
        (title, origin, detail)
    }
    pub(crate) fn reserves_window(cx: &App) -> bool {
        cx.has_global::<Monitor>()
            || match cx.try_global::<Self>().and_then(|d| d.pending.as_ref()) {
                Some(Pending::Add(ticket)) => ticket.strong_count() > 0,
                Some(Pending::Reconnect(_)) => true,
                None => false,
            }
    }

    pub(crate) fn install(cx: &mut App) {
        if !crate::rex_feature::enabled(cx) || cx.has_global::<Self>() {
            return;
        }
        cx.set_global(Self::default());
        let load = cx.background_spawn(async { hosts::load() });
        cx.spawn(async move |cx| {
            let result = load.await;
            cx.update(|cx| {
                let devices = cx.global_mut::<Self>();
                match result {
                    Ok(hosts) => {
                        for host in hosts {
                            devices.remember(host)
                        }
                    }
                    Err(_) => devices.error = Some(fl!("add-device-rex-load")),
                }
            });
        })
        .detach();
        Self::observe_windows(cx);
    }

    // Bound simultaneous SSH setups while a user moves quickly between panes.
    pub(crate) fn track_input(&mut self) -> Option<futures_channel::oneshot::Sender<()>> {
        self.input_workers
            .retain_mut(|done| matches!(done.try_recv(), Ok(None)));
        // Allow two evicted workers to finish detaching off the UI thread.
        if self.input_workers.len() >= crate::rex::input::OPEN_PANES + 2 {
            return None;
        }
        let (finished, done) = futures_channel::oneshot::channel();
        self.input_workers.push(done);
        Some(finished)
    }

    fn observe_windows(cx: &mut App) {
        cx.on_window_closed(|cx, _| {
            if !cx
                .windows()
                .iter()
                .any(|w| w.downcast::<SpaceportWindow>().is_some())
            {
                Self::shutdown(cx);
            }
        })
        .detach();
        cx.on_app_quit(|cx| {
            Self::shutdown(cx);
            // GPUI bounds the wait for quit observers with its shutdown timeout.
            Self::finish_input(cx)
        })
        .detach();
    }

    fn finish_input(cx: &mut App) -> impl Future<Output = ()> + use<> {
        let workers = std::mem::take(&mut cx.global_mut::<Self>().input_workers);
        async move {
            for done in workers {
                let _ = done.await;
            }
        }
    }

    fn shutdown(cx: &mut App) {
        let devices = cx.global_mut::<Self>();
        devices.pending = None;
        devices.background.clear();
        if cx
            .try_global::<Monitor>()
            .is_some_and(|m| m.device.is_some() || m.choosing_a_destination())
        {
            cx.remove_global::<Monitor>();
        }
    }

    pub(crate) fn report(
        &self,
        observation: Option<serde_json::Value>,
        cx: &App,
    ) -> serde_json::Value {
        use serde_json::json;
        let state = if self.pending.is_some() {
            "connecting"
        } else if self.error.is_some() {
            "error"
        } else {
            "disconnected"
        };
        let mut report =
            observation.unwrap_or_else(|| json!({"state":state,"observed_at":null,"roster":null}));
        if let Some(target) = cx.try_global::<Monitor>().and_then(|m| m.device.as_ref()) {
            report["target"] = json!(target);
        }
        report["devices"] = self
            .hosts
            .iter()
            .map(|host| {
                let monitor = Monitor::find(Some(&host.target), cx);
                let state = monitor.map_or_else(|| json!("disconnected"), |m| json!(m.health));
                let sessions = monitor
                    .and_then(|m| m.observation.as_ref())
                    .map(|o| o.spaces.len());
                json!({"label":host.label,"target":host.target,"state":state,"sessions":sessions})
            })
            .collect();
        report
    }

    fn remember(&mut self, host: Host) {
        if !self.hosts.iter().any(|h| h.target == host.target) {
            self.hosts.push(host);
        }
    }
}

fn can_install(ready: &Ready, reconnecting: bool, cx: &App) -> bool {
    match Monitor::find(Some(&ready.host.target), cx) {
        None => !reconnecting,
        Some(m) => reconnecting && m.stale_device().is_some(),
    }
}

fn single_window(cx: &App) -> bool {
    cx.windows()
        .iter()
        .filter(|window| window.downcast::<SpaceportWindow>().is_some())
        .count()
        == 1
}

impl SpaceportWindow {
    pub(super) fn submit_rex_device(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(form) = &self.menu.device_setup else {
            return;
        };
        if !self.rex_enabled
            || self.device_setup_unavailable().is_some()
            || form.runtime != Runtime::Rex
            || !matches!(form.step, Step::Form)
        {
            return;
        }
        let input = form.fields[0].read(cx).text().trim();
        let target = spaceport_rex_client::device::address(input);
        let label = form.fields[1].read(cx).text().trim().to_owned();
        if Target::parse(&target).is_none() {
            self.set_device_error(Some(fl!("add-device-rex-invalid")));
            cx.notify();
            return;
        }
        self.join_rex(target, label, None, window, cx);
    }

    fn disconnect_rex(&mut self, target: &str, cx: &mut Context<Self>) {
        if cx.try_global::<Monitor>().and_then(|m| m.device.as_deref()) == Some(target) {
            self.clear_pending_input();
            // A shared window that was showing the device keeps the Rex
            // surface with nothing selected, so the next key cannot land in
            // the Herdr shell it was covering. A window already on Herdr was
            // given it by the user, and a Rex-only window has no shell behind
            // it to fall into.
            if cx
                .try_global::<Monitor>()
                .is_some_and(|m| !m.standalone() && m.visible())
            {
                cx.set_global(Monitor::choosing());
            } else if let Some(next) = cx.global_mut::<Devices>().background.pop() {
                cx.set_global(next);
            } else {
                cx.remove_global::<Monitor>();
            }
        } else {
            cx.global_mut::<Devices>()
                .background
                .retain(|m| m.device.as_deref() != Some(target));
        }
        cx.global_mut::<Devices>().error = None;
        cx.notify();
    }

    pub(crate) fn reconnect_rex(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(target) = cx.try_global::<Monitor>().and_then(Monitor::stale_device) else {
            return;
        };
        let Some(saved) = cx
            .global::<Devices>()
            .hosts
            .iter()
            .find(|h| h.target == target)
            .cloned()
        else {
            return;
        };
        self.join_rex(
            saved.target.clone(),
            saved.label.clone(),
            Some(saved),
            window,
            cx,
        );
    }

    pub(crate) fn rex_recovery(&self, cx: &Context<Self>) -> AnyElement {
        let devices = cx.global::<Devices>();
        let message = cx
            .global::<Monitor>()
            .reconnect_error
            .clone()
            .unwrap_or_else(|| fl!("sidebar-rex-lost"));
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_2()
            .text_color(rgb(self.theme.muted))
            .child(message)
            .when(devices.pending.is_some(), |d| {
                d.child(fl!("add-device-submit-checking"))
            })
            .when(devices.pending.is_none(), |d| {
                d.child(
                    div()
                        .id("rex-reconnect")
                        .debug_selector(|| "rex-reconnect".into())
                        .role(Role::Button)
                        .aria_label(fl!("sidebar-rex-reconnect"))
                        .cursor_pointer()
                        .px_2()
                        .py_1()
                        .text_color(rgb(self.theme.primary()))
                        .child(fl!("sidebar-rex-reconnect"))
                        .on_click(cx.listener(|this, _, window, cx| {
                            cx.stop_propagation();
                            this.reconnect_rex(window, cx)
                        })),
                )
            })
            .into_any_element()
    }

    fn join_rex(
        &mut self,
        target: String,
        label: String,
        saved: Option<Host>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.rex_enabled || self.device_setup_unavailable().is_some() {
            return;
        }
        let Some(devices) = cx.try_global::<Devices>() else {
            return;
        };
        let add = saved.is_none();
        let connected = Monitor::find(Some(&target), cx);
        let refusal = if devices.pending.is_some() {
            Some(fl!("add-device-rex-busy"))
        } else if connected.is_some_and(|m| add || m.stale_device().is_none()) {
            Some(fl!("add-device-rex-duplicate"))
        } else if !single_window(cx) || Monitor::find(None, cx).is_some() {
            Some(fl!("add-device-rex-window"))
        } else {
            None
        };
        if let Some(error) = refusal {
            if add {
                self.set_device_error(Some(error));
            } else {
                cx.global_mut::<Devices>().error = Some(error);
            }
            cx.notify();
            return;
        }
        let ticket = self.begin_rex(add, window, cx);
        if let Some(monitor) = Monitor::find_mut(Some(&target), cx) {
            monitor.attempting();
        }
        self.connect_rex(target, label, saved, ticket, window, cx);
    }

    fn begin_rex(&mut self, add: bool, window: &mut Window, cx: &mut Context<Self>) -> Weak<()> {
        let ticket = Arc::new(());
        let devices = cx.global_mut::<Devices>();
        devices.pending = Some(if add {
            Pending::Add(Arc::downgrade(&ticket))
        } else {
            Pending::Reconnect(ticket.clone())
        });
        devices.error = None;
        if add && let Some(form) = &mut self.menu.device_setup {
            form.step = Step::RexConnecting(ticket.clone());
            form.error = None;
            window.focus(&self.menu.focus, cx);
        }
        cx.notify();
        Arc::downgrade(&ticket)
    }

    fn connect_rex(
        &mut self,
        target: String,
        label: String,
        saved: Option<Host>,
        ticket: Weak<()>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let add = saved.is_none();
        let reconnecting = Monitor::find(Some(&target), cx).is_some();
        let restore = self
            .rex_pane_key(cx)
            .filter(|_| reconnecting && cx.global::<Monitor>().device.as_ref() == Some(&target));
        let destination = target.clone();
        let app = cx.to_async();
        let job = cx.background_spawn(open_rex(target, label, saved, add, ticket.clone()));
        cx.spawn_in(window, async move |this, cx| {
            let result = job.await;
            let current = app.update(|cx| {
                let devices = cx.global_mut::<Devices>();
                if !devices
                    .pending
                    .as_ref()
                    .is_some_and(|pending| pending.matches(&ticket))
                {
                    return false;
                }
                devices.pending = None;
                if let Ok(ready) = &result {
                    devices.remember(ready.host.clone());
                }
                true
            });
            if !current {
                return;
            }
            let _ = this.update_in(cx, |this, window, cx| {
                if add
                    && !matches!(this.menu.device_setup.as_ref().map(|f|&f.step),
                    Some(Step::RexConnecting(id)) if Weak::ptr_eq(&Arc::downgrade(id),&ticket))
                {
                    return;
                }
                match result {
                    Ok(ready) if single_window(cx) && can_install(&ready, reconnecting, cx) => {
                        let shown = this.rex_pane_key(cx);
                        let visible =
                            Monitor::find(Some(&destination), cx).is_some_and(Monitor::visible);
                        ready.install(cx);
                        this.finish_rex_reconnect(shown, restore, add, visible, window, cx);
                    }
                    outcome => {
                        let refusal = outcome.err().unwrap_or_else(|| {
                            Refusal::new(Failure::Unreachable, fl!("add-device-rex-window"))
                        });
                        let error = refusal.message;
                        if add && let Some(form) = &mut this.menu.device_setup {
                            form.step = Step::Form;
                            form.error = Some(error);
                            let focus = form.fields[0].read(cx).focus.clone();
                            window.focus(&focus, cx);
                        } else {
                            if let Some(monitor) = Monitor::find_mut(Some(&destination), cx) {
                                monitor.reconnect_error = Some(error.clone());
                                monitor.fail(refusal.failure);
                            }
                            cx.global_mut::<Devices>().error = Some(error);
                        }
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// Ends a verified reconnect: the picker that asked for it closes before
    /// the pane it came from claims the keys, so the dismissal's focus return
    /// cannot land on top of the restored terminal. A page the user opened
    /// while the request was pending keeps the keys it was given, and the
    /// pane only comes back on screen.
    fn finish_rex_reconnect(
        &mut self,
        shown: Option<Key>,
        restore: Option<Key>,
        add: bool,
        visible: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if add || self.menu.page == Some(super::Page::Devices) {
            self.dismiss_menu(window, cx);
        }
        if !visible {
            return;
        }
        if self.menu.page.is_none() {
            // Only the pane the request started from takes the keys back.
            self.restore_rex_pane(shown.as_ref(), restore == shown, window, cx);
        } else {
            self.show_rex_pane(shown.as_ref(), cx);
        }
    }

    pub(in crate::menu::devices) fn rex_device_action(
        &mut self,
        target: &str,
        action: Action,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(devices) = cx.try_global::<Devices>().filter(|d| d.pending.is_none()) else {
            return;
        };
        let Some(host) = devices.hosts.iter().find(|h| h.target == target).cloned() else {
            return;
        };
        let primary = Action::primary(target, cx);
        if action == Action::Disconnect && primary != Action::Connect {
            self.disconnect_rex(target, cx);
        } else if action == primary {
            self.join_rex(
                host.target.clone(),
                host.label.clone(),
                Some(host),
                window,
                cx,
            );
        }
    }

    pub(in crate::menu::devices) fn render_rex_devices(
        &self,
        cx: &mut Context<Self>,
    ) -> Option<Stateful<Div>> {
        if !self.rex_enabled || self.device_setup_unavailable().is_some() {
            return None;
        }
        let devices = cx.try_global::<Devices>()?;
        let error = devices.error.clone();
        let pending = devices.pending.is_some();
        // The rows own their saved records, so a row's catalog lookup cannot
        // collide with this read of it.
        let saved = devices.hosts.clone();
        let mut list = div()
            .id("rex-devices")
            .flex_none()
            .flex()
            .flex_col()
            .gap_1()
            .border_t_1()
            .border_color(rgb(self.theme.active))
            .pt_2()
            .px_2()
            .child(self.runtime_heading(fl!("add-device-rex")));
        if let Some(error) = error {
            list = list.child(
                div()
                    .text_color(crate::menu::danger(&self.theme))
                    .child(error),
            );
        } else if pending {
            list = list.child(fl!("add-device-submit-checking"));
        } else if saved.is_empty() {
            list = list.child(fl!("add-device-rex-empty"));
        }
        for (index, host) in saved.iter().enumerate() {
            list = list.children(self.saved_device_rows(index, host, pending, cx));
        }
        Some(list)
    }

    /// A saved device's rows: the connection it offers, the disconnect it
    /// offers while reconnecting, and the panel that renames or forgets it. A
    /// request in flight makes them a picture of what was there.
    fn saved_device_rows(
        &self,
        index: usize,
        host: &Host,
        pending: bool,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let (title, detail) = device_lines(&host.target, &host.label);
        let action = Action::primary(&host.target, cx);
        let row = self.saved_device_row(index, host, &title, &detail, action);
        if pending {
            return vec![row.opacity(0.5).into_any_element()];
        }
        let mut rows = vec![
            self.catalog_row(row, CatalogAction::Rex(host.target.clone(), action), cx)
                .into_any_element(),
        ];
        if action == Action::Reconnect {
            let label = Action::Disconnect.label();
            let disconnect = device_action_row(index, "rex-disconnect", format!("{label} {title}"));
            rows.push(
                self.catalog_row(
                    disconnect,
                    CatalogAction::Rex(host.target.clone(), Action::Disconnect),
                    cx,
                )
                .into_any_element(),
            );
        }
        let manage = device_action_row(
            index,
            "rex-manage",
            fl!("add-device-rex-manage", device = title),
        );
        rows.push(
            self.catalog_row(manage, CatalogAction::RexManage(host.target.clone()), cx)
                .into_any_element(),
        );
        rows
    }

    /// One saved device's own row: what the device connects to, what the
    /// connection offers, and the tag that says Spaceport opens it by itself.
    fn saved_device_row(
        &self,
        index: usize,
        host: &Host,
        title: &str,
        detail: &str,
        action: Action,
    ) -> Stateful<Div> {
        let button = action.label();
        let foreground = self.theme.foreground;
        let surface = self.theme.surface;
        let text = SharedString::from(host.target.clone());
        div()
            .id(("rex-device", index))
            .debug_selector(move || format!("rex-device-{index}"))
            .role(Role::Button)
            .aria_label(format!("{button} {title} · {text}"))
            .tooltip(move |_, cx| {
                cx.new(|_| crate::hint::Hint {
                    text: text.clone(),
                    foreground,
                    surface,
                })
                .into()
            })
            .flex()
            .items_center()
            .justify_between()
            .gap_2()
            .py_1()
            .min_w_0()
            .child(
                div()
                    .min_w_0()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_1()
                            .min_w_0()
                            .child(div().truncate().child(title.to_owned()))
                            .when(host.automatic, |line| {
                                line.child(
                                    div()
                                        .flex_none()
                                        .text_size(px(self.config.ui.size * 0.75))
                                        .text_color(rgb(self.theme.primary()))
                                        .child(fl!("add-device-rex-auto-badge")),
                                )
                            }),
                    )
                    .child(
                        div()
                            .truncate()
                            .text_color(rgb(self.theme.muted))
                            .text_size(px(self.config.ui.size * 0.85))
                            .child(detail.to_owned()),
                    ),
            )
            .child(div().flex_none().child(button))
    }
}

/// A picker row that acts on the saved device above it.
fn device_action_row(index: usize, name: &'static str, label: String) -> Stateful<Div> {
    div()
        .id((name, index))
        .debug_selector(move || format!("{name}-{index}"))
        .role(Role::Button)
        .aria_label(label.clone())
        .py_1()
        .truncate()
        .child(label)
}
