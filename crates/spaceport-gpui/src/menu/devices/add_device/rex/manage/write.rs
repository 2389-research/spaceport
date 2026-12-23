// ABOUTME: Write one saved device's change to the catalog and apply its answer.
// ABOUTME: Hold the panel while the write runs, and follow the device it answers for.
use super::{Change, Devices, Step};
use crate::SpaceportWindow;
use crate::i18n::fl;
use crate::rex::{
    Monitor, hosts,
    hosts::{Host, Mutation},
};
use gpui::{prelude::*, *};

/// Why a catalog write was refused, in the panel's words. Matched by variant,
/// never by its message: the log's sentence is not the panel's.
fn save_failure(error: &hosts::Error) -> String {
    match error {
        hosts::Error::Conflict => fl!("add-device-rex-label-taken"),
        hosts::Error::Decision => fl!("add-device-rex-confirm-stale"),
        hosts::Error::Missing => fl!("add-device-rex-missing"),
        hosts::Error::Unconfirmed => fl!("add-device-rex-confirm-automatic"),
        _ => fl!("add-device-rex-store"),
    }
}

/// Why a checked address was refused. An address is not a name, so every
/// refusal here says what the check found rather than what the name wanted.
fn address_failure(error: &hosts::Error) -> String {
    match error {
        hosts::Error::Conflict => fl!("add-device-rex-address-taken"),
        hosts::Error::Identity => fl!("add-device-rex-address-changed"),
        hosts::Error::Invalid => fl!("add-device-rex-invalid"),
        hosts::Error::Missing => fl!("add-device-rex-missing"),
        _ => fl!("add-device-rex-address-unreached"),
    }
}

impl SpaceportWindow {
    fn rex_device_error(&mut self, error: String, cx: &mut Context<Self>) {
        if let Some(manage) = self.menu.rex_device.as_mut() {
            manage.error = Some(error);
        }
        cx.notify();
    }

    /// Writes the typed name, unless it is the one the device already has or
    /// another saved device's.
    pub(super) fn rename_rex_device(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(manage) = &self.menu.rex_device else {
            return;
        };
        if manage.input.read(cx).is_composing() {
            return;
        }
        let (target, saved) = (manage.target.clone(), manage.label.clone());
        let typed = manage.input.read(cx).text().to_owned();
        let Ok(label) = hosts::label(&typed, &target) else {
            self.rex_device_error(fl!("add-device-rex-label-invalid"), cx);
            return;
        };
        // Nothing to write when the name is the one the device already has.
        if label == saved {
            self.close_rex_device(window, cx);
            return;
        }
        // A name another saved row answers to is refused here, so the refusal
        // costs no write. The catalog checks again under its own lock in case
        // another window renamed a device meanwhile.
        if cx.try_global::<Devices>().is_some_and(|devices| {
            devices
                .hosts
                .iter()
                .any(|host| host.target != target && host.label == label)
        }) {
            self.rex_device_error(fl!("add-device-rex-label-taken"), cx);
            return;
        }
        self.write_rex_device(Mutation::Rename { label, target }, window, cx);
    }

    /// What the address field holds, unless it is still composing: a field mid
    /// composition has nothing to check yet.
    fn typed_rex_address(&self, cx: &App) -> Option<String> {
        let manage = self.menu.rex_device.as_ref()?;
        if manage.address.read(cx).is_composing() {
            return None;
        }
        Some(manage.address.read(cx).text().to_owned())
    }

    /// Checks the typed address against its server and saves only what answered.
    pub(super) fn check_rex_address(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(manage) = &self.menu.rex_device else {
            return;
        };
        let target = manage.target.clone();
        let Some(typed) = self.typed_rex_address(cx) else {
            return;
        };
        // The same rule the Add Device form runs, so the two cannot disagree
        // about what an address is.
        let Ok(address) = hosts::address(&typed) else {
            self.rex_device_error(fl!("add-device-rex-invalid"), cx);
            return;
        };
        // The address the device already has is nothing to check.
        if address == target {
            self.set_rex_step(Step::Manage, window, cx);
            return;
        }
        // An address another saved row answers to is refused here, before the
        // check opens anything. The catalog checks again under its own lock in
        // case another window saved that address meanwhile.
        if cx
            .try_global::<Devices>()
            .is_some_and(|devices| devices.hosts.iter().any(|host| host.target == address))
        {
            self.rex_device_error(fl!("add-device-rex-address-taken"), cx);
            return;
        }
        // A readdress ends this device's live connection (its key stops
        // matching anything saved), so the new address must not be one a
        // connection is already open on: that would leave two live monitors
        // for one server, and no row to disconnect the first from.
        if Monitor::find(Some(&address), cx).is_some() {
            self.rex_device_error(fl!("add-device-rex-address-connected"), cx);
            return;
        }
        self.write_rex_address(target, address, window, cx);
    }

    /// One background job: read the new address, then write the record it
    /// proved. Nothing between the two reads the panel's own state, so a check
    /// that fails cannot leave half a change behind.
    fn write_rex_address(
        &mut self,
        target: String,
        address: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (checking, typed) = (target.clone(), address.clone());
        let write = cx.global_mut::<Devices>().begin_catalog_write();
        let job = cx.update_global::<Devices, _>(|devices, cx| {
            devices.start_catalog_job(
                async move {
                    let addressed = hosts::readdress(&checking, &typed)?;
                    hosts::update(Mutation::Readdress {
                        addressed,
                        target: checking,
                    })
                },
                cx,
            )
        });
        self.await_rex_device_write(
            target,
            Change::Readdress { address },
            write,
            job,
            window,
            cx,
        );
    }

    pub(super) fn forget_rex_device(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(manage) = &self.menu.rex_device else {
            return;
        };
        let target = manage.target.clone();
        self.write_rex_device(Mutation::Forget { target }, window, cx);
    }

    /// Saves the person's answer to the question a readdress left. The answer
    /// is written before the Connect it answers, so the connect reads a record
    /// with nothing left to ask about, and a refused write dials nothing.
    pub(super) fn confirm_rex_connect(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(manage) = &self.menu.rex_device else {
            return;
        };
        if manage.writing {
            return;
        }
        let target = manage.target.clone();
        // The answer names the move the question showed, so the catalog can
        // refuse one that has since been replaced (#1469).
        let decision = manage.decision.clone();
        self.write_rex_device(Mutation::ConfirmConnect { decision, target }, window, cx);
    }

    pub(super) fn toggle_rex_automatic(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(target) = self
            .menu
            .rex_device
            .as_ref()
            .map(|manage| manage.target.clone())
        else {
            return;
        };
        let Some(on) = cx
            .try_global::<Devices>()
            .and_then(|devices| devices.hosts.iter().find(|host| host.target == target))
            .map(|host| !host.automatic)
        else {
            return;
        };
        self.write_rex_device(Mutation::SetAutomatic { on, target }, window, cx);
    }

    /// Switches the device off, or back on. A disabled device keeps its record,
    /// its automatic preference and the question a readdress left; switching it
    /// back on restores exactly the device it was.
    pub(super) fn toggle_rex_enabled(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(target) = self
            .menu
            .rex_device
            .as_ref()
            .map(|manage| manage.target.clone())
        else {
            return;
        };
        let Some(on) = cx
            .try_global::<Devices>()
            .and_then(|devices| devices.hosts.iter().find(|host| host.target == target))
            .map(|host| !host.enabled)
        else {
            return;
        };
        self.write_rex_device(Mutation::SetEnabled { on, target }, window, cx);
    }

    pub(super) fn move_rex_device(
        &mut self,
        up: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(target) = self
            .menu
            .rex_device
            .as_ref()
            .map(|manage| manage.target.clone())
        else {
            return;
        };
        self.write_rex_device(Mutation::Move { target, up }, window, cx);
    }

    /// Runs one catalog write on the background executor and applies the
    /// catalog it answers. A panel that closed meanwhile, or moved to another
    /// device, drops the answer.
    fn write_rex_device(
        &mut self,
        mutation: Mutation,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let target = mutation.target().to_owned();
        let change = match mutation {
            Mutation::ConfirmConnect { .. } => Change::Confirm,
            Mutation::Forget { .. } => Change::Forget,
            Mutation::SetEnabled { on: false, .. } => Change::Disable,
            _ => Change::Edit,
        };
        let write = cx.global_mut::<Devices>().begin_catalog_write();
        let job = cx.update_global::<Devices, _>(|devices, cx| {
            devices.start_catalog_job(async move { hosts::update(mutation) }, cx)
        });
        self.await_rex_device_write(target, change, write, job, window, cx);
    }

    /// Holds the panel while `job` runs and hands its answer to the panel that
    /// asked, so one change is written at a time and no key reaches a device the
    /// catalog is already rewriting. `write` is the job's number, which tells a
    /// late answer from the newest one.
    fn await_rex_device_write(
        &mut self,
        target: String,
        change: Change,
        write: u64,
        job: Task<Result<Vec<Host>, hosts::Error>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(manage) = self.menu.rex_device.as_mut() {
            manage.writing = true;
            manage.error = None;
        }
        cx.notify();
        cx.spawn_in(window, async move |this, cx| {
            let result = job.await;
            let _ = this.update_in(cx, |this, window, cx| {
                this.rex_device_written(&target, change, write, result, window, cx)
            });
        })
        .detach();
    }

    /// Applies a write's answer: the saved list replaces the window's, so the
    /// picker shows what the catalog holds rather than what was asked for. A
    /// refusal leaves the saved device exactly as it was and says why. A panel
    /// that closed meanwhile still gets the saved list, and loses only the
    /// errors it is no longer there to show.
    pub(in crate::menu) fn rex_device_written(
        &mut self,
        target: &str,
        change: Change,
        write: u64,
        result: Result<Vec<Host>, hosts::Error>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // Only the newest catalog write has anything to say. One that resumes
        // after a later write is already superseded on disk, and the panel
        // waits for the write still running rather than putting back a list
        // the newest one replaced or showing a refusal already answered.
        if !cx.global_mut::<Devices>().catalog_answer_is_newest(write) {
            cx.notify();
            return;
        }
        let open = self
            .menu
            .rex_device
            .as_ref()
            .is_some_and(|manage| manage.target == target);
        // Where the device sits now: a checked address replaces the record at
        // the address that answered, so the panel follows it there.
        let at = match &change {
            Change::Readdress { address } => address.clone(),
            Change::Edit | Change::Forget | Change::Confirm | Change::Disable => target.to_owned(),
        };
        match result {
            Ok(saved) => {
                {
                    let devices = cx.global_mut::<Devices>();
                    devices.hosts = saved;
                    devices.error = None;
                }
                // A preview resolves the preset's binding against the saved
                // devices, so the list is read again after a catalog change.
                self.refresh_rex_presets(cx);
                let remembered = cx.try_global::<Devices>().and_then(|devices| {
                    devices
                        .hosts
                        .iter()
                        .find(|host| host.target == at)
                        .map(|host| host.label.clone())
                });
                if change == Change::Forget {
                    // The saved device is gone, whether or not the panel that
                    // asked is still open: its view detaches and its
                    // reconnects stop. Its server and shells keep running,
                    // because forgetting is this client's record alone. Its
                    // layout leaves this run's record too, so a device added
                    // again at that address starts from nothing, not from the
                    // pane a forgotten one left.
                    if let Some(record) = cx.global_mut::<Devices>().restore.as_mut() {
                        record.devices.retain(|saved| saved.target != *at);
                    }
                    if open {
                        self.menu.rex_device = None;
                        window.focus(&self.menu.focus, cx);
                    }
                    self.disconnect_rex(target, cx);
                }
                if matches!(change, Change::Readdress { .. }) {
                    // The saved layout belongs to the device, not the address
                    // it was saved under: move it, so the next connect at the
                    // new address offers the pane back instead of nothing,
                    // and nothing stays behind under an address the catalog
                    // no longer names. An entry that already sat at the new
                    // address described the same server — the address step
                    // proved that — so the pane this run's last save verified
                    // is the one that keeps. The disk record catches up at
                    // the next quit's capture, which writes only live
                    // devices.
                    if let Some(record) = cx.global_mut::<Devices>().restore.as_mut() {
                        record.devices.retain(|saved| saved.target != *at);
                        for saved in &mut record.devices {
                            if saved.target == *target {
                                saved.target = at.clone();
                            }
                        }
                    }
                }
                if open && let Some(manage) = self.menu.rex_device.as_mut() {
                    // A panel that closed meanwhile still replaced the list;
                    // it has only stopped showing the saved name in.
                    manage.writing = false;
                    manage.error = None;
                    if let Some(label) = remembered {
                        manage.label = label;
                    }
                    if let Change::Readdress { address } = &change {
                        // The device is saved at the address that checked: the
                        // panel shows that address from now on, and offers the
                        // name and the switches again rather than the field it
                        // has already used.
                        manage.target = address.clone();
                        manage.step = Step::Manage;
                        let fallback = address.clone();
                        manage
                            .input
                            .update(cx, |input, cx| input.set_placeholder(&fallback, cx));
                        let focus = manage.input.read(cx).focus.clone();
                        window.focus(&focus, cx);
                    }
                }
                // A readdress the check proved: the saved record moved to the
                // new address, so a connection that was open under the old one
                // is not the device's connection any more — its key names an
                // address nothing in the catalog answers for, which leaves it
                // unreachable by the picker, unreconnectable, and unrecorded
                // at quit (#1210). The address step verified that the new
                // address answers as the SAME server under the same account,
                // so ending the live connection here is not a service outage:
                // the same server keeps running, and the row now offers
                // Connect at the new address, which opens the same device
                // again. Whether or not the panel that asked is still open:
                // the connection is not the panel's. This follows Forget's
                // proven path instead of re-keying the live monitor, because
                // the observation and screen tasks hold the old key and no way
                // to re-feed them from the held transport exists. A rename,
                // reorder or automatic-connect toggle leaves the address
                // alone, so the connection keeps running.
                if matches!(change, Change::Readdress { .. }) {
                    self.disconnect_rex(target, cx);
                }
                if change == Change::Disable {
                    // The device stays saved and stops being opened: the layout
                    // this run would restore for it leaves the record, and the
                    // connection it had ends through the same path a person's
                    // Disconnect takes, so no observation, screen task or armed
                    // retry outlives the switch. Its Rex server and the shells
                    // running there keep going, because the switch is this
                    // client's own.
                    if let Some(record) = cx.global_mut::<Devices>().restore.as_mut() {
                        record.devices.retain(|saved| saved.target != *at);
                    }
                    self.disconnect_rex(target, cx);
                }
                if change == Change::Confirm {
                    self.rex_confirm_join(target, at, window, cx);
                }
            }
            Err(error) => {
                // A confirm is refused as `Decision` when the record moved
                // again and carries a newer question, or as `Missing` when its
                // address is gone because the device moved away (or was
                // removed). Either way the catalog is read again so the ask
                // can follow the device by the identity it captured (#1469).
                let reread = change == Change::Confirm
                    && matches!(&error, hosts::Error::Decision | hosts::Error::Missing);
                if open && let Some(manage) = self.menu.rex_device.as_mut() {
                    manage.writing = false;
                    manage.error = Some(match change {
                        Change::Readdress { .. } => address_failure(&error),
                        Change::Edit | Change::Forget | Change::Confirm | Change::Disable => {
                            save_failure(&error)
                        }
                    });
                }
                if open && reread {
                    self.refresh_rex_confirm(target.to_owned(), window, cx);
                }
            }
        }
        cx.notify();
    }

    /// Reads the catalog again for a question whose answer was refused, and
    /// redraws the ask on the record as the catalog holds it now. The ask stays
    /// open; nothing is dialled and nothing is answered.
    fn refresh_rex_confirm(&mut self, target: String, window: &mut Window, cx: &mut Context<Self>) {
        // A write started after this read would answer with a newer catalog;
        // the read then has nothing to redraw.
        let asked = cx.global::<Devices>().catalog_writes;
        let job = cx.update_global::<Devices, _>(|devices, cx| {
            devices.start_catalog_job(async { hosts::load() }, cx)
        });
        cx.spawn_in(window, async move |this, cx| {
            let loaded = job.await;
            let _ = this.update_in(cx, |this, window, cx| {
                this.rex_confirm_refreshed(&target, asked, loaded, window, cx)
            });
        })
        .detach();
    }

    /// Applies the refreshed catalog to a question that is still open on the
    /// device it was drawn for: the ask now names the record's current address
    /// and carries its current decision, so the next answer names the move the
    /// person is looking at. A moved device is found by the identity the ask
    /// captured; one removed from the catalog says so, and two saved records
    /// that both carry it are refused rather than guessed between. A read that
    /// failed leaves the ask as it was; the next answer is refused again and
    /// reads once more.
    fn rex_confirm_refreshed(
        &mut self,
        target: &str,
        asked: u64,
        loaded: Result<Vec<Host>, hosts::Error>,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Ok(saved) = loaded else {
            return;
        };
        {
            let devices = cx.global_mut::<Devices>();
            if devices.catalog_writes != asked {
                // A write started after the read: its own answer governs the
                // panel and the list.
                cx.notify();
                return;
            }
            devices.hosts = saved;
            devices.error = None;
        }
        // The catalog the previews resolve against changed, so a preset bound
        // to this device reads resolved (or stale) without reopening the picker.
        self.refresh_rex_presets(cx);
        // The question follows the device, and the device keeps its verified
        // identity through a move and a rename: the address it was asked at
        // may now name nothing or another device, and the name may have
        // changed, so the refreshed record is found by the identity captured
        // when the ask opened (#1469).
        let Some((account, device_id)) = self
            .menu
            .rex_device
            .as_ref()
            .map(|manage| (manage.account.clone(), manage.device_id.clone()))
        else {
            cx.notify();
            return;
        };
        let matched: Vec<Host> = cx.try_global::<Devices>().map_or_else(Vec::new, |devices| {
            devices
                .hosts
                .iter()
                .filter(|host| host.account() == account && host.host_id() == device_id)
                .cloned()
                .collect()
        });
        let Some(manage) = self.menu.rex_device.as_mut().filter(|manage| {
            manage.step == Step::Confirm && manage.target == target && !manage.writing
        }) else {
            cx.notify();
            return;
        };
        match matched.as_slice() {
            [host] => {
                manage.target = host.target.clone();
                manage.label = host.label.clone();
                manage.decision = host.decision.clone();
                // The refusal described the answer the catalog refused; the
                // ask now names the move the person is looking at, so its
                // words go.
                manage.error = None;
            }
            // The device is gone from the catalog: the ask says so.
            [] => manage.error = Some(save_failure(&hosts::Error::Missing)),
            // Two saved records can carry the same verified identity, and the
            // catalog cannot say which one the question was about: refuse the
            // match rather than redirect the ask to the first of them.
            _ => manage.error = Some(fl!("add-device-rex-confirm-ambiguous")),
        }
        cx.notify();
    }

    /// The question is answered, and the answer is committed: the Connect the
    /// person pressed goes ahead against the record the catalog now holds. A
    /// write owns the panel while it runs, so the question cannot be dismissed
    /// half-answered; one something else dismissed still lands on the answer
    /// the person has already given.
    fn rex_confirm_join(
        &mut self,
        target: &str,
        at: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let asking = self
            .menu
            .rex_device
            .as_ref()
            .is_some_and(|manage| manage.target == target);
        if asking {
            self.menu.rex_device = None;
            window.focus(&self.menu.focus, cx);
        }
        let record = cx
            .try_global::<Devices>()
            .and_then(|devices| devices.hosts.iter().find(|host| host.target == at).cloned());
        if let Some(host) = record {
            self.join_rex(
                host.target.clone(),
                host.label.clone(),
                Some(host),
                super::super::Keys::Person,
                window,
                cx,
            );
        }
    }
}
