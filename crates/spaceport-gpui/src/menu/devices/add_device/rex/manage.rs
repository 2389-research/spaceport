// ABOUTME: The saved Rex device panel: its name, address, automatic connection, order and removal.
// ABOUTME: Refuse a change here first, then show the catalog the background write answered with.
use super::{Devices, device_lines};
use crate::rex::Monitor;
use crate::rex::hosts::{self, Host, Mutation};
use crate::search_input::SearchInput;
use crate::{SpaceportWindow, i18n::fl};
use gpui::{prelude::*, *};
use spaceport_widgets::{accessibility, controls::checkbox_row};

/// Which question the panel is asking about the device it was opened for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::menu) enum Step {
    /// Its name, automatic connection and place in the saved list.
    Manage,
    /// The address it is reached at, which is checked before it is saved.
    Address,
    /// Confirming that the saved device should be forgotten.
    Forget,
}

/// One saved device, open in the panel that changes it. The label is a name
/// and the target is the identity: they are shown separately, and changing one
/// never changes the other.
pub(in crate::menu) struct Manage {
    pub(super) target: String,
    pub(super) label: String,
    pub(super) input: Entity<SearchInput>,
    /// The address typed in the panel's own step. It is checked against its
    /// server before anything is written, so it never lands in a record first.
    pub(super) address: Entity<SearchInput>,
    pub(super) step: Step,
    /// A catalog write this panel began, still running. The panel takes no
    /// keys until it answers, so one change is written at a time.
    pub(super) writing: bool,
    pub(super) error: Option<String>,
}

impl Manage {
    /// Whether the panel is asking to forget the device rather than to change
    /// it.
    pub(super) fn forgetting(&self) -> bool {
        self.step == Step::Forget
    }
}

/// What a running write was asked for, so its answer is applied to the panel
/// that asked: a name or a switch keeps the device's address, and a checked
/// address moves it to the record that answered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::menu) enum Change {
    Edit,
    Forget,
    Readdress { address: String },
}

/// Why a catalog write was refused, in the panel's words. Matched by variant,
/// never by its message: the log's sentence is not the panel's.
fn save_failure(error: &hosts::Error) -> String {
    match error {
        hosts::Error::Conflict => fl!("add-device-rex-label-taken"),
        hosts::Error::Missing => fl!("add-device-rex-missing"),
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

/// A small control in the panel. It only takes the pointer while `live`, since
/// a write already running owns the device.
fn panel_button(
    theme: &crate::config::Theme,
    id: (&'static str, &'static str),
    label: String,
    live: bool,
) -> Stateful<Div> {
    let (id, selector) = id;
    let button = div()
        .id(id)
        .debug_selector(move || selector.into())
        .role(Role::Button)
        .aria_label(label.clone())
        .px(px(12.))
        .py(px(6.))
        .rounded(px(crate::config::corners::CONTROL))
        .border_1()
        .border_color(rgb(theme.active))
        .when(live, |button| {
            button.cursor_pointer().hover(|s| s.bg(rgb(theme.active)))
        })
        .when(!live, |button| button.text_color(rgb(theme.muted)));
    // A control the device cannot take yet reads as unavailable to assistive
    // technology; its caller leaves the click off for the same reason.
    accessibility::disabled(button, !live).child(label)
}

impl SpaceportWindow {
    /// Opens the panel for the saved device `target`. A device that is no
    /// longer saved has nothing to manage.
    pub(in crate::menu) fn open_rex_device(
        &mut self,
        target: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.menu.session_edit.is_some() {
            return;
        }
        let Some(host) = cx
            .try_global::<Devices>()
            .and_then(|devices| devices.hosts.iter().find(|h| h.target == target))
            .cloned()
        else {
            return;
        };
        let input = cx.new(SearchInput::new);
        input.update(cx, |input, cx| {
            input.set_appearance(self.config.ui.clone(), self.theme.clone(), cx);
            // An empty name falls back to the address, as when adding one.
            input.set_placeholder(&host.target, cx);
            input.set_text_selected(&host.label, cx);
        });
        let address = cx.new(SearchInput::new);
        address.update(cx, |input, cx| {
            input.set_appearance(self.config.ui.clone(), self.theme.clone(), cx);
            input.set_placeholder(&fl!("add-device-rex-placeholder"), cx);
        });
        window.focus(&input.read(cx).focus.clone(), cx);
        self.menu.rex_device = Some(Manage {
            target: host.target,
            label: host.label,
            input,
            address,
            step: Step::Manage,
            writing: false,
            error: None,
        });
        cx.notify();
    }

    fn close_rex_device(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.menu.rex_device = None;
        window.focus(&self.menu.focus, cx);
        cx.notify();
    }

    /// Keys for the open panel. The field a step draws takes typing and
    /// composition itself; only the panel's submit and cancel keys are the
    /// panel's.
    pub(in crate::menu) fn rex_device_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(manage) = &self.menu.rex_device else {
            return;
        };
        if manage.writing {
            // A write that is running owns the panel: no second change and no
            // way to leave it half-open.
            cx.stop_propagation();
            window.prevent_default();
            return;
        }
        let (step, composing) = (
            manage.step,
            match manage.step {
                Step::Address => manage.address.read(cx).is_composing(),
                Step::Manage | Step::Forget => manage.input.read(cx).is_composing(),
            },
        );
        let key = event.keystroke.key.as_str();
        if matches!(step, Step::Manage | Step::Address)
            && (composing || !matches!(key, "enter" | "escape"))
        {
            return;
        }
        cx.stop_propagation();
        window.prevent_default();
        match (key, step) {
            ("enter", Step::Manage) => self.rename_rex_device(window, cx),
            ("enter", Step::Address) => self.check_rex_address(window, cx),
            ("enter", Step::Forget) => self.forget_rex_device(window, cx),
            ("escape", Step::Address | Step::Forget) => self.set_rex_step(Step::Manage, window, cx),
            ("escape", Step::Manage) => self.close_rex_device(window, cx),
            _ => {}
        }
    }

    fn rex_device_error(&mut self, error: String, cx: &mut Context<Self>) {
        if let Some(manage) = self.menu.rex_device.as_mut() {
            manage.error = Some(error);
        }
        cx.notify();
    }

    /// Writes the typed name, unless it is the one the device already has or
    /// another saved device's.
    fn rename_rex_device(&mut self, window: &mut Window, cx: &mut Context<Self>) {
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

    /// Moves the panel to `step`. The field a step types into takes the keys, and
    /// a step that only asks a question takes the panel's own focus.
    fn set_rex_step(&mut self, step: Step, window: &mut Window, cx: &mut Context<Self>) {
        let panel_focus = self.menu.focus.clone();
        let Some(manage) = self.menu.rex_device.as_mut() else {
            return;
        };
        manage.step = step;
        manage.error = None;
        let focus = match step {
            Step::Manage => manage.input.read(cx).focus.clone(),
            Step::Address => manage.address.read(cx).focus.clone(),
            Step::Forget => panel_focus,
        };
        window.focus(&focus, cx);
        cx.notify();
    }

    /// Opens the address step with the saved address in the field, so a change
    /// starts from what the record holds rather than from an empty box.
    fn ask_rex_address(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(manage) = self.menu.rex_device.as_ref() else {
            return;
        };
        let (target, address) = (manage.target.clone(), manage.address.clone());
        address.update(cx, |input, cx| input.set_text_selected(&target, cx));
        self.set_rex_step(Step::Address, window, cx);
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
    fn check_rex_address(&mut self, window: &mut Window, cx: &mut Context<Self>) {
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
        let job = cx.background_spawn(async move {
            let addressed = hosts::readdress(&checking, &typed)?;
            hosts::update(Mutation::Readdress {
                addressed,
                target: checking,
            })
        });
        self.await_rex_device_write(target, Change::Readdress { address }, job, window, cx);
    }

    fn forget_rex_device(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(manage) = &self.menu.rex_device else {
            return;
        };
        let target = manage.target.clone();
        self.write_rex_device(Mutation::Forget { target }, window, cx);
    }

    fn toggle_rex_automatic(&mut self, window: &mut Window, cx: &mut Context<Self>) {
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

    fn move_rex_device(&mut self, up: bool, window: &mut Window, cx: &mut Context<Self>) {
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
            Mutation::Forget { .. } => Change::Forget,
            _ => Change::Edit,
        };
        let job = cx.background_spawn(async move { hosts::update(mutation) });
        self.await_rex_device_write(target, change, job, window, cx);
    }

    /// Holds the panel while `job` runs and hands its answer to the panel that
    /// asked, so one change is written at a time and no key reaches a device the
    /// catalog is already rewriting.
    fn await_rex_device_write(
        &mut self,
        target: String,
        change: Change,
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
                this.rex_device_written(&target, change, result, window, cx)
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
        result: Result<Vec<Host>, hosts::Error>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let open = self
            .menu
            .rex_device
            .as_ref()
            .is_some_and(|manage| manage.target == target);
        // Where the device sits now: a checked address replaces the record at
        // the address that answered, so the panel follows it there.
        let at = match &change {
            Change::Readdress { address } => address.clone(),
            Change::Edit | Change::Forget => target.to_owned(),
        };
        match result {
            Ok(saved) => {
                {
                    let devices = cx.global_mut::<Devices>();
                    devices.hosts = saved;
                    devices.error = None;
                }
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
                    // because forgetting is this client's record alone.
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
            }
            Err(error) => {
                if open && let Some(manage) = self.menu.rex_device.as_mut() {
                    manage.writing = false;
                    manage.error = Some(match change {
                        Change::Readdress { .. } => address_failure(&error),
                        Change::Edit | Change::Forget => save_failure(&error),
                    });
                }
            }
        }
        cx.notify();
    }

    /// The saved row the panel is about, as the window last read it.
    fn rex_device_saved<'a>(&self, cx: &'a App) -> Option<&'a Host> {
        let target = &self.menu.rex_device.as_ref()?.target;
        cx.try_global::<Devices>()?
            .hosts
            .iter()
            .find(|host| host.target == *target)
    }

    /// The device's place in the saved list, and how long that list is.
    fn rex_device_place(&self, cx: &App) -> Option<(usize, usize)> {
        let target = &self.menu.rex_device.as_ref()?.target;
        let hosts = &cx.try_global::<Devices>()?.hosts;
        Some((
            hosts.iter().position(|host| host.target == *target)?,
            hosts.len(),
        ))
    }

    /// Whether the device at `position` has somewhere to go. A move from
    /// either end of the saved list changes nothing, so the control says so.
    fn rex_device_moves(&self, position: Option<usize>, count: usize, up: bool) -> bool {
        position.is_some_and(|index| if up { index > 0 } else { index + 1 < count })
    }

    /// The panel the picker opens instead of its list, drawn like a device
    /// form: the name and its identity, the switch, the order, and removal.
    pub(in crate::menu) fn render_rex_device(&self, cx: &mut Context<Self>) -> Div {
        let Some(manage) = &self.menu.rex_device else {
            return div();
        };
        let theme = &self.theme;
        let body = match manage.step {
            Step::Manage => self.rex_device_manage_body(cx),
            Step::Address => self.rex_device_address_body(cx),
            Step::Forget => self.rex_device_forget_body(cx),
        };
        let footer = self.rex_device_footer(cx);
        div()
            .flex()
            .flex_col()
            .min_h_0()
            .child(
                div()
                    .flex_none()
                    .p(px(16.))
                    .border_b_1()
                    .border_color(rgb(theme.active))
                    .text_size(px(self.config.ui.size * 1.35))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(match manage.step {
                        Step::Manage => fl!("add-device-rex-manage-title"),
                        Step::Address => fl!("add-device-rex-address-title"),
                        Step::Forget => fl!("add-device-rex-forget-title"),
                    }),
            )
            .child(body)
            .child(footer)
    }

    /// The panel's two ways out, worded for the step that is open: a step that
    /// asks something goes back to the device, and the device goes back to the
    /// picker. Neither button does anything while a write is running.
    fn rex_device_footer(&self, cx: &mut Context<Self>) -> Div {
        let Some(manage) = &self.menu.rex_device else {
            return div();
        };
        let theme = &self.theme;
        let (cancel, submit) = match manage.step {
            Step::Manage => (
                fl!("host-menu-close"),
                if manage.writing {
                    fl!("host-menu-renaming")
                } else {
                    fl!("host-menu-rename-submit")
                },
            ),
            Step::Address => (
                fl!("host-menu-cancel"),
                if manage.writing {
                    fl!("add-device-rex-address-checking")
                } else {
                    fl!("add-device-rex-address-submit")
                },
            ),
            Step::Forget => (
                fl!("host-menu-cancel"),
                if manage.writing {
                    fl!("add-device-rex-forgetting")
                } else {
                    fl!("add-device-rex-forget-submit")
                },
            ),
        };
        div()
            .debug_selector(|| "rex-device-footer".into())
            .flex_none()
            .p(px(16.))
            .border_t_1()
            .border_color(rgb(theme.active))
            .flex()
            .justify_end()
            .gap(px(8.))
            .child(
                panel_button(
                    theme,
                    ("rex-device-cancel", "rex-device-cancel"),
                    cancel,
                    true,
                )
                .on_click(cx.listener(|this, _, window, cx| {
                    // Escape's own step: a question goes back to the device,
                    // and the device goes back to the picker.
                    let step = this.menu.rex_device.as_ref().map(|manage| manage.step);
                    match step {
                        Some(Step::Manage) | None => this.close_rex_device(window, cx),
                        Some(_) => this.set_rex_step(Step::Manage, window, cx),
                    }
                })),
            )
            .child(
                panel_button(
                    theme,
                    ("rex-device-submit", "rex-device-submit"),
                    submit,
                    !manage.writing,
                )
                .bg(rgb(theme.active))
                .when(manage.forgetting(), |button| {
                    button.text_color(crate::menu::danger(theme))
                })
                .when(!manage.writing, |button| {
                    button.on_click(cx.listener(|this, _, window, cx| {
                        let step = this.menu.rex_device.as_ref().map(|manage| manage.step);
                        match step {
                            Some(Step::Address) => this.check_rex_address(window, cx),
                            Some(Step::Forget) => this.forget_rex_device(window, cx),
                            Some(Step::Manage) | None => this.rename_rex_device(window, cx),
                        }
                    }))
                }),
            )
    }

    /// The name, the identity it never changes and the reason a write was
    /// refused, which both steps show.
    fn rex_device_identity(&self, cx: &App) -> Div {
        let Some(manage) = &self.menu.rex_device else {
            return div();
        };
        div()
            .debug_selector(|| "rex-device".into())
            .min_h_0()
            .p(px(16.))
            .flex()
            .flex_col()
            .gap(px(12.))
            .child(
                div()
                    .debug_selector(|| "rex-device-label".into())
                    .font_weight(FontWeight::SEMIBOLD)
                    .truncate()
                    .child(manage.label.clone()),
            )
            .child(
                div()
                    .text_color(rgb(self.theme.muted))
                    .child(device_lines(&manage.target, &manage.label).1),
            )
            .child(self.render_rex_abilities(&manage.target, cx))
            .when_some(manage.error.clone(), |body, error| {
                body.child(
                    div()
                        .text_color(crate::menu::danger(&self.theme))
                        .child(error),
                )
            })
    }

    /// What the panel changes: the name, whether Spaceport connects by itself,
    /// where the device sits in the saved list, and the way out.
    fn rex_device_manage_body(&self, cx: &mut Context<Self>) -> Div {
        let Some(manage) = &self.menu.rex_device else {
            return div();
        };
        let theme = &self.theme;
        let muted = px(self.config.ui.size * 0.85);
        let automatic = self.rex_device_saved(cx).is_some_and(|host| host.automatic);
        let field = if manage.writing {
            div()
                .child(manage.input.read(cx).text().to_owned())
                .into_any_element()
        } else {
            manage.input.clone().into_any_element()
        };
        let name = fl!("add-device-rex-automatic");
        self.rex_device_identity(cx)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.))
                    .child(fl!("host-menu-rename-name"))
                    .child(field),
            )
            .child(
                checkbox_row(
                    theme,
                    div()
                        .id("rex-device-automatic")
                        .debug_selector(|| "rex-device-automatic".into()),
                    name.clone(),
                    automatic,
                    self.config.ui.size + 2.,
                    Role::CheckBox,
                )
                .when(!manage.writing, |row| {
                    row.on_click(
                        cx.listener(|this, _, window, cx| this.toggle_rex_automatic(window, cx)),
                    )
                })
                .child(div().min_w_0().truncate().child(name)),
            )
            .child(
                div()
                    .text_size(muted)
                    .text_color(rgb(theme.muted))
                    .child(fl!("add-device-rex-automatic-note")),
            )
            .child(self.rex_device_order(cx))
            .child(
                panel_button(
                    theme,
                    ("rex-device-address", "rex-device-address"),
                    fl!("add-device-rex-change-address"),
                    !manage.writing,
                )
                .when(!manage.writing, |button| {
                    button.on_click(
                        cx.listener(|this, _, window, cx| this.ask_rex_address(window, cx)),
                    )
                }),
            )
            .child(
                div()
                    .text_size(muted)
                    .text_color(rgb(theme.muted))
                    .child(fl!("add-device-rex-address-hint")),
            )
            .child(
                panel_button(
                    theme,
                    ("rex-device-forget", "rex-device-forget"),
                    fl!("add-device-rex-forget"),
                    !manage.writing,
                )
                .text_color(crate::menu::danger(theme))
                .when(!manage.writing, |button| {
                    button.on_click(cx.listener(|this, _, window, cx| {
                        this.set_rex_step(Step::Forget, window, cx)
                    }))
                }),
            )
            .child(
                div()
                    .text_size(muted)
                    .text_color(rgb(theme.muted))
                    .child(fl!("add-device-rex-forget-hint")),
            )
    }

    /// What the address step changes: the address the device is reached at, and
    /// the check that has to pass before it is saved.
    fn rex_device_address_body(&self, cx: &mut Context<Self>) -> Div {
        let Some(manage) = &self.menu.rex_device else {
            return div();
        };
        let theme = &self.theme;
        let muted = px(self.config.ui.size * 0.85);
        let field = if manage.writing {
            div()
                .child(manage.address.read(cx).text().to_owned())
                .into_any_element()
        } else {
            manage.address.clone().into_any_element()
        };
        self.rex_device_identity(cx)
            .child(
                div()
                    .debug_selector(|| "rex-device-address-field".into())
                    .flex()
                    .flex_col()
                    .gap(px(6.))
                    .child(fl!("add-device-rex-address"))
                    .child(field),
            )
            .child(
                div()
                    .debug_selector(|| "rex-device-address-note".into())
                    .text_size(muted)
                    .text_color(rgb(theme.muted))
                    .child(fl!(
                        "add-device-rex-address-note",
                        device = manage.label.clone(),
                    )),
            )
    }

    /// The two moves and the device's place between them: a first device
    /// cannot move up and a last cannot move down.
    fn rex_device_order(&self, cx: &mut Context<Self>) -> Div {
        let theme = &self.theme;
        let muted = px(self.config.ui.size * 0.85);
        let writing = self
            .menu
            .rex_device
            .as_ref()
            .is_some_and(|manage| manage.writing);
        let place = self.rex_device_place(cx);
        let position = place.map(|(index, _)| index);
        let count = place.map_or(0, |(_, count)| count);
        let mut row = div().flex().flex_wrap().items_center().gap(px(8.));
        for (name, label, up) in [
            ("rex-device-up", fl!("add-device-rex-move-up"), true),
            ("rex-device-down", fl!("add-device-rex-move-down"), false),
        ] {
            let can = self.rex_device_moves(position, count, up);
            let button = panel_button(theme, (name, name), label, can);
            row = row.child(button.when(can && !writing, |button| {
                button.on_click(
                    cx.listener(move |this, _, window, cx| this.move_rex_device(up, window, cx)),
                )
            }));
        }
        row.when_some(position, |row, index| {
            row.child(
                div()
                    .text_size(muted)
                    .text_color(rgb(theme.muted))
                    .child(fl!(
                        "add-device-rex-order",
                        index = index + 1,
                        count = count
                    )),
            )
        })
    }

    /// What forgetting removes, and what it leaves running.
    fn rex_device_forget_body(&self, cx: &App) -> Div {
        let Some(manage) = &self.menu.rex_device else {
            return div();
        };
        self.rex_device_identity(cx).child(
            div()
                .debug_selector(|| "rex-device-forget-note".into())
                .text_color(rgb(self.theme.subtext()))
                .child(fl!(
                    "add-device-rex-forget-note",
                    device = manage.label.clone(),
                    target = manage.target.clone(),
                )),
        )
    }
}
