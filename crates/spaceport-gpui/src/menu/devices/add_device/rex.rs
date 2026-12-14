// ABOUTME: Use Add Device for Rex and reconnect saved devices from the existing picker.
// ABOUTME: Keep one verified observation per app and never replay a connection after a loss.
use super::{Runtime, Step};
use crate::{
    SpaceportWindow,
    i18n::fl,
    rex::{
        Monitor, Ready,
        hosts::{self, Host},
    },
};
use gpui::{prelude::*, *};
use std::sync::{Arc, Weak};
#[cfg(all(target_os = "macos", feature = "integration-test"))]
mod native;
#[cfg(test)]
mod tests;

#[derive(Default)]
pub(crate) struct Devices {
    error: Option<String>,
    hosts: Vec<Host>,
    input_workers: Vec<futures_channel::oneshot::Receiver<()>>,
    pending: Option<Pending>,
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
        cx.global_mut::<Self>().pending = None;
        if cx
            .try_global::<Monitor>()
            .is_some_and(|m| m.device.is_some())
        {
            cx.remove_global::<Monitor>();
        }
    }

    pub(crate) fn report(&self, observation: Option<serde_json::Value>) -> serde_json::Value {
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
        report["devices"] = self
            .hosts
            .iter()
            .map(|host| json!({"label":host.label,"target":host.target}))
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
    match cx.try_global::<Monitor>() {
        None => !reconnecting,
        Some(m) => reconnecting && m.stale_device() == Some(&ready.host.target),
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
        let target = form.fields[0].read(cx).text().trim().to_owned();
        let label = form.fields[1].read(cx).text().trim().to_owned();
        if !spaceport_rex_client::ssh::valid_target(&target) {
            self.set_device_error(Some(fl!("add-device-rex-invalid")));
            cx.notify();
            return;
        }
        self.join_rex(target, label, None, window, cx);
    }

    fn disconnect_rex(&mut self, target: &str, cx: &mut Context<Self>) {
        if cx.try_global::<Monitor>().and_then(|m| m.device.as_deref()) == Some(target) {
            self.clear_pending_input();
            cx.remove_global::<Monitor>();
            cx.global_mut::<Devices>().error = None;
            cx.notify();
        }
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
        let message = devices
            .error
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
        let busy = cx
            .try_global::<Monitor>()
            .is_some_and(|m| add || m.stale_device() != Some(&target));
        let refusal = if busy || devices.pending.is_some() {
            Some(fl!("add-device-rex-busy"))
        } else if !single_window(cx) {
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
        let reconnecting = cx
            .try_global::<Monitor>()
            .and_then(|m| m.stale_device())
            .is_some();
        let restore = self.rex_pane_key(cx).filter(|_| reconnecting);
        let request = ticket.clone();
        let app = cx.to_async();
        let job = cx.background_spawn(async move {
            if request.strong_count() == 0 {
                return Err(fl!("add-device-rex-failed"));
            }
            let records = hosts::load().map_err(|_| fl!("add-device-rex-load"))?;
            let record = records.iter().find(|h| h.target == target);
            if saved.as_ref() != record {
                return Err(if add {
                    fl!("add-device-rex-duplicate")
                } else {
                    fl!("add-device-rex-failed")
                });
            }
            let ready = Ready::connect(&target, &label, saved.as_ref(), request.clone());
            #[cfg(feature = "integration-test")]
            if let Err(error) = &ready {
                // i18n: data
                eprintln!("Rex connection failed: {error}");
            }
            let ready = ready.map_err(|_| fl!("add-device-rex-failed"))?;
            if add {
                let _approved = request
                    .upgrade()
                    .ok_or_else(|| fl!("add-device-rex-failed"))?;
                ready.save().map_err(|_| fl!("add-device-rex-store"))?;
            }
            Ok(ready)
        });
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
                        let visible = cx.try_global::<Monitor>().is_some_and(Monitor::visible);
                        if reconnecting {
                            cx.remove_global::<Monitor>();
                        }
                        ready.install(cx);
                        if visible {
                            this.restore_rex_pane(shown.as_ref(), restore == shown, window, cx);
                        }
                        if add || this.menu.page == Some(super::Page::Devices) {
                            this.dismiss_menu(window, cx);
                        }
                    }
                    outcome => {
                        let error = outcome
                            .err()
                            .unwrap_or_else(|| fl!("add-device-rex-window"));
                        if add && let Some(form) = &mut this.menu.device_setup {
                            form.step = Step::Form;
                            form.error = Some(error);
                            let focus = form.fields[0].read(cx).focus.clone();
                            window.focus(&focus, cx);
                        } else {
                            cx.global_mut::<Devices>().error = Some(error);
                        }
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(in crate::menu::devices) fn render_rex_devices(
        &self,
        cx: &mut Context<Self>,
    ) -> Option<Stateful<Div>> {
        if !self.rex_enabled || self.device_setup_unavailable().is_some() {
            return None;
        }
        let devices = cx.try_global::<Devices>()?;
        let active = cx.try_global::<Monitor>().and_then(|m| m.device.as_deref());
        let mut list = div()
            .id("rex-devices")
            .flex()
            .flex_col()
            .gap_1()
            .border_t_1()
            .border_color(rgb(self.theme.active))
            .pt_2()
            .px_2()
            .child(
                div()
                    .text_color(rgb(self.theme.muted))
                    .child(fl!("add-device-rex")),
            );
        if let Some(error) = devices.error.clone() {
            list = list.child(
                div()
                    .text_color(crate::menu::danger(&self.theme))
                    .child(error),
            );
        } else if devices.pending.is_some() {
            list = list.child(fl!("add-device-submit-checking"));
        } else if devices.hosts.is_empty() {
            list = list.child(fl!("add-device-rex-empty"));
        }
        for (index, host) in devices.hosts.iter().enumerate() {
            let connected = Some(host.target.as_str()) == active;
            let enabled = devices.pending.is_none() && (active.is_none() || connected);
            let button = if connected {
                fl!("add-device-rex-disconnect")
            } else {
                fl!("add-device-rex-connect")
            };
            let host = host.clone();
            list = list.child(
                div()
                    .id(("rex-device", index))
                    .debug_selector(move || format!("rex-device-{index}"))
                    .role(Role::Button)
                    .aria_label(format!("{} {}", button, host.label))
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .py_1()
                    .min_w_0()
                    .child(
                        div()
                            .min_w_0()
                            .child(div().truncate().child(host.label.clone()))
                            .child(
                                div()
                                    .truncate()
                                    .text_color(rgb(self.theme.muted))
                                    .child(host.target.clone()),
                            ),
                    )
                    .child(div().flex_none().child(button))
                    .when(!enabled, |b| b.opacity(0.5))
                    .when(enabled, |b| {
                        b.cursor_pointer()
                            .on_click(cx.listener(move |this, _, window, cx| {
                                cx.stop_propagation();
                                if connected {
                                    this.disconnect_rex(&host.target, cx);
                                } else {
                                    this.join_rex(
                                        host.target.clone(),
                                        host.label.clone(),
                                        Some(host.clone()),
                                        window,
                                        cx,
                                    );
                                }
                            }))
                    }),
            );
        }
        Some(list)
    }
}
