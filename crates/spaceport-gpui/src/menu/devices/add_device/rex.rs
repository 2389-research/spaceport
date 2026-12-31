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
        restore::{self, Resume},
    },
};
use gpui::{prelude::*, *};
use spaceport_control_protocol::protocol::rex::Failure;
use spaceport_rex_client::device::Target;
use std::{
    collections::{BTreeSet, VecDeque},
    sync::{Arc, Weak},
};
mod abilities;
mod jobs;
mod link;
mod manage;
#[cfg(all(target_os = "macos", feature = "integration-test"))]
mod native;
mod presets;
pub(in crate::menu) mod propose;
mod reopen;
mod settle;
mod startup;
#[cfg(test)]
mod tests;
mod version;

pub(crate) use link::LinkAnswer as RexLinkAnswer;
pub(crate) use link::LinkSlot as RexLinkSlot;
pub(in crate::menu) use manage::Manage as RexDevice;
pub(crate) use reopen::{Keys, Landing};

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
    /// The newest catalog write an answer has been applied from. A write whose
    /// answer resumes after a later one is already superseded on disk, so it
    /// has nothing to put back.
    catalog_applied: u64,
    /// The number of the catalog write a panel is starting, which every answer
    /// is compared against so only the newest list reaches the window.
    catalog_writes: u64,
    /// The devices ended in this app run, which automation must not reopen:
    /// their saved record and automatic preference stay as they were, and only
    /// a later manual Connect clears the entry.
    detached: BTreeSet<String>,
    error: Option<String>,
    hosts: Vec<Host>,
    input_workers: Vec<futures_channel::oneshot::Receiver<()>>,
    /// Whether this run has already written the layout it leaves. A last
    /// window that closes before the app quits saves it, and the quit that
    /// follows must not write the empty state shutdown left in its place.
    layout_saved: bool,
    /// The slot a parked call for one saved device's connection reads, set
    /// while that attempt runs and dropped when the request answers or leaves.
    link: Option<link::LinkSlot>,
    pending: Option<Pending>,
    /// The saved presets read beside the saved devices, and the preview the
    /// panel draws for the one opened.
    presets: presets::Panel,
    /// A verified SSH target a local caller proposed, while Add Device holds
    /// its confirmation and until the request that proposed it reads the answer.
    proposal: Option<propose::Proposal>,
    /// How many proposals this run has put: each new one takes the next round,
    /// so a request can tell a record that answered after it began from one
    /// that settled before it.
    proposal_rounds: u64,
    /// The proposal checks a test answers itself: nothing in a test reads
    /// this machine's saved devices or dials an SSH alias.
    #[cfg(test)]
    proposes: Vec<futures_channel::oneshot::Sender<propose::Checked>>,
    /// The preset reads a test answers itself: nothing in a test reads this
    /// machine's preset file or checks what its file system holds.
    #[cfg(test)]
    reads: Vec<futures_channel::oneshot::Sender<presets::Read>>,
    /// The layout the last quit saved, read once at startup. Each device's
    /// entry is checked against its own verified roster before it is opened.
    restore: Option<restore::Record>,
    /// The automatic devices this launch still has to open, in catalog order.
    startup: VecDeque<String>,
    /// The catalog jobs a test answers itself: nothing in a test dials the
    /// address a readdress checks or writes this machine's saved devices.
    #[cfg(test)]
    writes: Vec<futures_channel::oneshot::Sender<Result<Vec<Host>, hosts::Error>>>,
}

/// One request to open a device: what to open, the saved record it must still
/// match, and who asked.
struct Opening {
    /// The server ID and account a proposal verified before the person accepted.
    expected: Option<(String, String)>,
    keys: Keys,
    label: String,
    /// Whether this is a person's own Connect that began after the device was
    /// detached, which is the one answer that reopens it. An attempt that
    /// began before a detach does not.
    reopens: bool,
    saved: Option<Host>,
    target: String,
}

impl Opening {
    /// Whether this request adds a saved device rather than opening one.
    fn adds(&self) -> bool {
        self.saved.is_none()
    }
}

/// Why opening a device ended: the words the picker shows, and the class the
/// doctor reports.
struct Refusal {
    failure: Failure,
    message: String,
    review: bool,
}

impl Refusal {
    fn new(failure: Failure, message: String) -> Self {
        Self {
            failure,
            message,
            review: false,
        }
    }

    fn connection(error: spaceport_rex_client::Error) -> Self {
        Self {
            failure: crate::rex::doctor::failure(&error),
            message: fl!("add-device-rex-failed"),
            review: matches!(error, spaceport_rex_client::Error::Ssh(_))
                && !error.retryable_transport(),
        }
    }
}

/// What a proposed device's accept must still hold before it is saved: the
/// request that asked for it is live, and the identity that answered is still
/// the one the proposal verified, so a changed server is refused before
/// anything is written. Returns the handle that keeps the request live while
/// the save runs.
fn approved(
    request: &Weak<()>,
    expected: &Option<(String, String)>,
    host: &Host,
) -> Result<Arc<()>, Refusal> {
    propose::enrollable(expected, host)?;
    request
        .upgrade()
        .ok_or_else(|| Refusal::new(Failure::Unreachable, fl!("add-device-rex-failed")))
}

/// Opens one device off the UI thread: reload the saved record it must still
/// match, verify the identity, and save a new device once both streams and its
/// first roster pass. Run on the background executor.
async fn open_rex(
    target: String,
    label: String,
    saved: Option<Host>,
    add: bool,
    expected: Option<(String, String)>,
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
    let ready = ready.map_err(Refusal::connection)?;
    if add {
        let _approved = approved(&request, &expected, &ready.host)?;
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

    #[cfg(test)]
    pub(crate) fn with_restore(record: restore::Record) -> Self {
        Self {
            restore: Some(record),
            ..Self::default()
        }
    }

    /// A device the launch opted into beside the layout the last quit saved,
    /// as a restart holds both.
    #[cfg(test)]
    pub(crate) fn with_saved(hosts: Vec<Host>, record: restore::Record) -> Self {
        Self {
            hosts,
            restore: Some(record),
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
    /// Whether a request this run is still making owns the window, so no other
    /// window opens over the device it will land in. A device already open
    /// reserves nothing: every window holds its own place in its roster, and a
    /// workspace can be moved between them.
    pub(crate) fn reserves_window(cx: &App) -> bool {
        match cx.try_global::<Self>().and_then(|d| d.pending.as_ref()) {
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
        let load = cx.background_spawn(async { (hosts::load(), restore::load()) });
        cx.spawn(async move |cx| {
            let (hosts, restore) = load.await;
            cx.update(|cx| {
                {
                    let devices = cx.global_mut::<Self>();
                    // A record a newer Spaceport wrote, or one the disk tore, is
                    // nothing to restore rather than a failure at startup.
                    devices.restore = restore.ok().flatten();
                    match hosts {
                        Ok(hosts) => {
                            for host in hosts {
                                devices.remember(host)
                            }
                            devices.queue_startup();
                        }
                        Err(_) => devices.error = Some(fl!("add-device-rex-load")),
                    }
                }
                // The catalog is what a launch's automatic devices come from.
                Self::start_next(cx);
                // A preset's preview resolves against that catalog, so the
                // list is read once the saved devices are in.
                cx.update_global::<Self, _>(|devices, cx| devices.refresh_presets(cx));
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
        if self.input_workers.len() >= crate::rex::budget::INPUT_WORKERS {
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
                // Closing the last window ends the run's Rex state before the
                // quit it asks for, so the layout is read while it is here.
                Self::remember_layout(cx).detach();
                Self::shutdown(cx);
            }
        })
        .detach();
        cx.on_app_quit(|cx| {
            // The record is read from the monitors, so it is captured before
            // shutdown drops them, and written while the app waits.
            let save = Self::remember_layout(cx);
            let input = Self::finish_input(cx);
            Self::shutdown(cx);
            async move {
                input.await;
                save.await;
            }
        })
        .detach();
    }

    /// Writes the layout the next launch should open, once per run. Run on the
    /// background executor: the atomic replace leaves the previous record
    /// whole if the process is forced out mid-write, and neither a closing
    /// window nor a quit waits on the disk.
    fn remember_layout(cx: &mut App) -> Task<()> {
        let record = (!cx.global_mut::<Self>().layout_saved).then(|| {
            cx.global_mut::<Self>().layout_saved = true;
            restore::capture(cx)
        });
        cx.background_spawn(async move {
            let Some(record) = record else {
                return;
            };
            if let Err(error) = restore::save(&record) {
                tracing::info!(%error, "Rex layout not saved");
            }
        })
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
        Monitor::shutdown(cx);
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
        if let Some(target) = Monitor::try_current(cx)
            .and_then(|m| m.device.as_ref())
            .map(|target| target.as_str())
        {
            report["target"] = json!(target);
        }
        report["devices"] = crate::rex::catalog::walk(cx)
            .iter()
            .filter_map(|candidate| {
                let saved = candidate.saved?;
                let sessions = candidate
                    .monitor
                    .and_then(|m| m.observation.as_ref())
                    .map(|o| o.spaces.len());
                // The state and every ability come from the one candidate the
                // doctor reports, so `rex list` and `rex doctor` agree.
                Some(json!({"label":saved.label,"target":saved.target,"transport":crate::rex::doctor::transport_of(&saved.target),"state":candidate.state(),"sessions":sessions,"abilities":candidate.abilities}))
            })
            .collect();
        report
    }

    fn remember(&mut self, host: Host) {
        if !self.hosts.iter().any(|h| h.target == host.target) {
            self.hosts.push(host);
        }
    }

    /// What the saved layout and the roster this connection verified say about
    /// the pane the device should open. Asked after the connect, before
    /// anything is shown, so a reused ID is refused while nothing is on screen.
    fn resume(&self, target: &str, cx: &App) -> Resume {
        let Some(record) = &self.restore else {
            return Resume::None;
        };
        let Some(observation) =
            Monitor::find(Some(target), cx).and_then(|monitor| monitor.observation.as_ref())
        else {
            return Resume::None;
        };
        record.resume(target, observation)
    }
}

/// Whether the catalog still holds the record a saved device's connect was
/// started from. A rename or an automatic switch leaves the device as it was;
/// an address move or a forget does not.
fn still_saved(devices: &Devices, host: &Host) -> bool {
    devices.hosts.iter().any(|held| held.same_device(host))
}

fn can_install(ready: &Ready, reconnecting: bool, cx: &App) -> bool {
    match Monitor::find(Some(&ready.host.target), cx) {
        None => !reconnecting,
        Some(m) => reconnecting && m.stale_device().is_some(),
    }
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
        let input = form.fields[0].read(cx).text().trim().to_owned();
        let label = form.fields[1].read(cx).text().trim().to_owned();
        let Ok(target) = hosts::address(&input) else {
            self.set_device_error(Some(fl!("add-device-rex-invalid")));
            cx.notify();
            return;
        };
        self.join_rex(target, label, None, Keys::Person, window, cx);
    }

    fn disconnect_rex(&mut self, target: &str, cx: &mut Context<Self>) {
        Devices::mark_detached(cx, target);
        if Monitor::try_current(cx).and_then(|m| m.device.as_deref()) == Some(target) {
            self.clear_pending_input();
            // A shared window that was showing the device keeps the Rex
            // surface with nothing selected, so the next key cannot land in
            // the Herdr shell it was covering. A window already on Herdr was
            // given it by the user, and a Rex-only window has no shell behind
            // it to fall into.
            let shared = Monitor::try_current(cx).is_some_and(|m| !m.standalone() && m.visible());
            // The device is gone: its record leaves the fleet, and the device
            // left behind it, if any, stands in front.
            Monitor::forget(Some(target), cx);
            if shared {
                let surface = self.window_id;
                Monitor::choosing(surface).register(cx);
                Monitor::foreground(None, cx);
            }
        } else {
            Monitor::forget(Some(target), cx);
        }
        cx.global_mut::<Devices>().error = None;
        cx.notify();
    }

    pub(crate) fn rex_recovery(&self, cx: &Context<Self>) -> AnyElement {
        let devices = cx.global::<Devices>();
        let message = Monitor::current(cx)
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
        keys: Keys,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if !self.rex_enabled || self.device_setup_unavailable().is_some() {
            return false;
        }
        let Some(devices) = cx.try_global::<Devices>() else {
            return false;
        };
        let add = saved.is_none();
        let connected = Monitor::find(Some(&target), cx);
        // A request claims its surface when the device lands: a window that
        // already holds it keeps it, and this window claims its own place
        // beside it, so another open window never refuses the request.
        let refusal = if devices.pending.is_some() {
            Some(fl!("add-device-rex-busy"))
        } else if connected.is_some_and(|m| add || m.stale_device().is_none()) {
            Some(fl!("add-device-rex-duplicate"))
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
            return false;
        }
        // A record whose address moved is a trust decision the person has not
        // made yet, so it is asked before anything is dialled. The question is
        // raised here, where the saved record is in hand, so the row, its
        // keyboard action and a pane's Reconnect all reach it. The launch never
        // does: a readdress turns the automatic connection off, and the launch
        // opens only devices that are turned on.
        if saved.as_ref().is_some_and(|host| host.unconfirmed) {
            if keys == Keys::Person {
                self.ask_rex_connect(&target, window, cx);
            }
            return false;
        }
        let reopens = cx
            .try_global::<Devices>()
            .is_some_and(|devices| settle::reopens(devices, keys, &target));
        let ticket = self.begin_rex(add, window, cx);
        if let Some(monitor) = Monitor::find_mut(Some(&target), cx) {
            monitor.attempting();
        }
        self.connect_rex(
            Opening {
                expected: add
                    .then(|| propose::expectation(cx, self.window_id, &target))
                    .flatten(),
                keys,
                label,
                reopens,
                saved,
                target,
            },
            ticket,
            window,
            cx,
        );
        true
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
        opening: Opening,
        ticket: Weak<()>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let add = opening.adds();
        let saved_device = opening.saved.is_some();
        let moved = opening.saved.as_ref().is_some_and(Host::moved);
        let Opening {
            expected,
            keys,
            label,
            reopens,
            saved,
            target,
        } = opening;
        let reconnecting = Monitor::find(Some(&target), cx).is_some();
        let restore = self.rex_pane_key(cx).filter(|_| {
            reconnecting && Monitor::current(cx).device.as_deref() == Some(target.as_str())
        });
        let destination = target.clone();
        let name = label.clone();
        let app = cx.to_async();
        let job = cx.update_global::<Devices, _>(|devices, cx| {
            devices.start_connect_job(
                open_rex(target, label, saved, add, expected, ticket.clone()),
                cx,
            )
        });
        cx.spawn_in(window, async move |this, cx| {
            let result = job.await;
            let outcome =
                app.update(|cx| settle::settle_outcome(cx, &ticket, result, saved_device, reopens));
            let Some(result) = outcome else {
                return;
            };
            let _ = this.update_in(cx, |this, window, cx| {
                if add
                    && !matches!(this.menu.device_setup.as_ref().map(|f|&f.step),
                    Some(Step::RexConnecting(id)) if Weak::ptr_eq(&Arc::downgrade(id),&ticket))
                {
                    return;
                }
                match result {
                    Ok(ready) if can_install(&ready, reconnecting, cx) => {
                        let shown = this.rex_pane_key(cx);
                        let old = Monitor::find(Some(&destination), cx);
                        let visible = old.is_some_and(Monitor::visible);
                        let resume = keys == Keys::Nobody
                            && restore.is_some()
                            && shown == restore
                            && this.rex_can_focus(window, cx)
                            && old.is_some_and(|old| {
                                old.shows(this.window_id) && ready.may_resume(old)
                            });
                        ready.install(cx);
                        // Asked of the roster this connection just verified, so
                        // a device that answered before is not opened blind.
                        let resumed = cx
                            .try_global::<Devices>()
                            .map_or(Resume::None, |devices| devices.resume(&destination, cx));
                        if resume {
                            this.resume_rex_input(&destination, shown.as_ref(), window, cx);
                        } else if keys == Keys::Startup {
                            // The launch connects and selects; it never claims
                            // a surface or a page someone else holds.
                            this.resume_rex_startup(&destination, resumed, cx);
                        } else {
                            this.finish_rex_reconnect(
                                Landing {
                                    keys,
                                    moved_to: moved.then(|| destination.clone()),
                                    resumed,
                                    restore,
                                    shown,
                                    target: destination,
                                },
                                add,
                                visible,
                                window,
                                cx,
                            );
                        }
                    }
                    outcome => {
                        let refusal = outcome.err().unwrap_or_else(|| {
                            Refusal::new(Failure::Unreachable, fl!("add-device-rex-failed"))
                        });
                        if add && let Some(form) = &mut this.menu.device_setup {
                            form.step = Step::Form;
                            form.error = Some(refusal.message);
                            let focus = form.fields[0].read(cx).focus.clone();
                            window.focus(&focus, cx);
                        } else {
                            this.refuse_rex(&destination, &name, keys, refusal, cx);
                        }
                    }
                }
                // One device does not hold up the next the launch opted into.
                this.continue_rex_startup(window, cx);
                cx.notify();
            });
        })
        .detach();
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
                Keys::Person,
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
        // The presets follow the saved devices in the same row language, and
        // keep showing what the catalog resolves for them.
        list = list.child(self.render_rex_presets(cx));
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
        let row = self.saved_device_row(index, host, &title, &detail, action, cx);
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

    /// One saved device's own row: what the device connects to, the version it
    /// answered with, what the connection offers, and the tag that says
    /// Spaceport opens it by itself.
    fn saved_device_row(
        &self,
        index: usize,
        host: &Host,
        title: &str,
        detail: &str,
        action: Action,
        cx: &App,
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
                            // A disabled device keeps its automatic switch and
                            // does not act on it, so the row claims nothing.
                            .when(host.automatic_active(), |line| {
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
                    )
                    .when_some(
                        self.render_rex_version(index, &host.target, cx),
                        |column, version| column.child(version),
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
