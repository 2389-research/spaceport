// ABOUTME: The saved Rex device panel: its name, address, automatic connection, order and removal.
// ABOUTME: Refuse a change here first, then show the catalog the background write answered with.
use super::{Devices, device_lines};
use crate::menu::Page;
use crate::rex::hosts::Host;
use crate::search_input::SearchInput;
use crate::{SpaceportWindow, i18n::fl};
use gpui::{prelude::*, *};
use spaceport_widgets::{accessibility, controls::checkbox_row};

mod write;

/// Which question the panel is asking about the device it was opened for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::menu) enum Step {
    /// Its name, whether it is enabled, its automatic connection and place in
    /// the saved list.
    Manage,
    /// The address it is reached at, which is checked before it is saved.
    Address,
    /// Confirming that the saved device should be forgotten.
    Forget,
    /// Confirming the next Connect to a device whose address moved. A
    /// readdress is a new trust decision, so the person answers it before
    /// anything is dialled, and their answer is saved.
    Confirm,
}

/// One saved device, open in the panel that changes it. The label is a name
/// and the target is the identity: they are shown separately, and changing one
/// never changes the other.
pub(in crate::menu) struct Manage {
    pub(super) target: String,
    pub(super) label: String,
    /// The verified identity the question is about, captured when the ask
    /// opened. A move or a rename changes the address and the name but not
    /// this, so a refused ask's reread finds the same device wherever it
    /// stands now (#1469).
    pub(super) account: String,
    pub(super) device_id: String,
    /// The move this panel's question is about, captured from the record when
    /// the ask opened. The answer sends it, so a move that lands after the ask
    /// was drawn cannot be answered by it (#1469).
    pub(super) decision: Option<String>,
    pub(super) input: Entity<SearchInput>,
    /// The address typed in the panel's own step. It is checked against its
    /// server before anything is written, so it never lands in a record first.
    pub(super) address: Entity<SearchInput>,
    pub(super) step: Step,
    /// Whether the picker was opened only to ask this panel's question, which
    /// is how a Connect from a pane's own Reconnect arrives. Closing the panel
    /// then gives the keyboard back to the pane rather than to the picker.
    pub(super) return_to_pane: bool,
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
    /// The person answered the question a readdress left.
    Confirm,
    Readdress {
        address: String,
    },
    /// The saved device was switched off. It stays in the catalog and nothing
    /// opens it, so a connection it had ends here; switching it back on is an
    /// `Edit`, because there is nothing left of that connection to stop.
    Disable,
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
            target: host.target.clone(),
            label: host.label.clone(),
            account: host.account().to_owned(),
            device_id: host.host_id().to_owned(),
            decision: None,
            input,
            address,
            step: Step::Manage,
            return_to_pane: false,
            writing: false,
            error: None,
        });
        cx.notify();
    }

    /// Opens the panel on the question a readdress left, for the Connect that
    /// reached it. Nothing is dialled until the question is answered. A Connect
    /// from a pane's own Reconnect has no picker behind it, and the panel is
    /// drawn, and given the keys, only on the Devices page, so the question
    /// opens that page first; a Connect from the picker itself finds it open.
    pub(in crate::menu) fn ask_rex_connect(
        &mut self,
        target: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let from_a_pane = self.menu.page != Some(Page::Devices);
        if from_a_pane {
            if !self.open_menu(window, cx) {
                return;
            }
            self.menu.page = Some(Page::Devices);
            self.menu.anchor = self.sessions_anchor.get();
        }
        self.open_rex_device(target, window, cx);
        if self.menu.rex_device.is_none() {
            return;
        }
        if let Some(manage) = self.menu.rex_device.as_mut() {
            manage.return_to_pane = from_a_pane;
            // The answer carries the move the question was drawn from, so a
            // newer move cannot be answered by an older question (#1469).
            manage.decision = cx
                .try_global::<Devices>()
                .and_then(|devices| devices.hosts.iter().find(|host| host.target == target))
                .and_then(|host| host.decision.clone());
        }
        self.set_rex_step(Step::Confirm, window, cx);
    }

    /// Closes the panel. A question the app opened the picker for gives the
    /// keyboard back to the pane the Connect started in; a panel opened from
    /// the picker returns to the picker.
    fn close_rex_device(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let return_to_pane = self
            .menu
            .rex_device
            .as_ref()
            .is_some_and(|manage| manage.return_to_pane);
        self.menu.rex_device = None;
        if return_to_pane {
            self.dismiss_menu(window, cx);
        } else {
            window.focus(&self.menu.focus, cx);
        }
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
                // A question with no field of its own takes no typing.
                Step::Confirm => false,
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
            // A held Enter is the key that opened the question still
            // repeating: an answer to a trust decision takes a fresh press.
            ("enter", Step::Confirm) if !event.is_held => self.confirm_rex_connect(window, cx),
            ("enter", Step::Confirm) => {}
            ("escape", Step::Confirm) => self.close_rex_device(window, cx),
            ("escape", Step::Address | Step::Forget) => self.set_rex_step(Step::Manage, window, cx),
            ("escape", Step::Manage) => self.close_rex_device(window, cx),
            _ => {}
        }
    }

    /// Moves the panel to `step`. The field a step types into takes the keys, and
    /// a step that only asks a question takes the panel's own focus.
    pub(super) fn set_rex_step(&mut self, step: Step, window: &mut Window, cx: &mut Context<Self>) {
        let panel_focus = self.menu.focus.clone();
        let Some(manage) = self.menu.rex_device.as_mut() else {
            return;
        };
        manage.step = step;
        manage.error = None;
        let focus = match step {
            Step::Manage => manage.input.read(cx).focus.clone(),
            Step::Address => manage.address.read(cx).focus.clone(),
            Step::Forget | Step::Confirm => panel_focus,
        };
        window.focus(&focus, cx);
        cx.notify();
    }

    /// Opens the address step with the saved address in the field, so a change
    /// starts from what the record holds rather than from an empty box.
    pub(super) fn ask_rex_address(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(manage) = self.menu.rex_device.as_ref() else {
            return;
        };
        let (target, address) = (manage.target.clone(), manage.address.clone());
        address.update(cx, |input, cx| input.set_text_selected(&target, cx));
        self.set_rex_step(Step::Address, window, cx);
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
            Step::Confirm => self.rex_device_confirm_body(cx),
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
                        Step::Confirm => fl!("add-device-rex-confirm-title"),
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
            Step::Confirm => (
                fl!("host-menu-cancel"),
                if manage.writing {
                    fl!("add-device-submit-checking")
                } else {
                    fl!("add-device-rex-connect")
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
                // A write that is running owns the panel, as it does the keys:
                // leaving mid-write would leave the answer half-given.
                panel_button(
                    theme,
                    ("rex-device-cancel", "rex-device-cancel"),
                    cancel,
                    !manage.writing,
                )
                .when(!manage.writing, |button| {
                    button.on_click(cx.listener(|this, _, window, cx| {
                        // Escape's own step: a question goes back to the device,
                        // and the device goes back to the picker. The
                        // confirmation a Connect raised answers no question by
                        // closing, so it leaves and dials nothing.
                        let step = this.menu.rex_device.as_ref().map(|manage| manage.step);
                        match step {
                            Some(Step::Manage | Step::Confirm) | None => {
                                this.close_rex_device(window, cx)
                            }
                            Some(_) => this.set_rex_step(Step::Manage, window, cx),
                        }
                    }))
                }),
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
                            Some(Step::Confirm) => this.confirm_rex_connect(window, cx),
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

    /// What the panel changes: the name, whether a launch, a retry or a restart
    /// may open the device, whether it connects by itself, where the device
    /// sits in the saved list, and the way out.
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
            .child(self.rex_device_enabled_switch(cx))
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

    /// The switch that decides whether a launch, a retry or a restart may open
    /// the device, and the note that says what it does while it is off.
    fn rex_device_enabled_switch(&self, cx: &mut Context<Self>) -> Div {
        let Some(manage) = &self.menu.rex_device else {
            return div();
        };
        let theme = &self.theme;
        let enabled = self.rex_device_saved(cx).is_some_and(|host| host.enabled);
        let name = fl!("add-device-rex-enabled");
        div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(
                checkbox_row(
                    theme,
                    div()
                        .id("rex-device-enabled")
                        .debug_selector(|| "rex-device-enabled".into()),
                    name.clone(),
                    enabled,
                    self.config.ui.size + 2.,
                    Role::CheckBox,
                )
                .when(!manage.writing, |row| {
                    row.on_click(
                        cx.listener(|this, _, window, cx| this.toggle_rex_enabled(window, cx)),
                    )
                })
                .child(div().min_w_0().truncate().child(name)),
            )
            .child(
                div()
                    .debug_selector(|| "rex-device-enabled-note".into())
                    .text_size(px(self.config.ui.size * 0.85))
                    .text_color(rgb(theme.muted))
                    .child(fl!("add-device-rex-enabled-note")),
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

    /// What the confirmation asks: the device, the address it answers at now,
    /// and why the question is here at all. The name and that address are in
    /// the sentence as well as above it, because this is the decision the move
    /// left for the person to make.
    fn rex_device_confirm_body(&self, cx: &App) -> Div {
        let Some(manage) = &self.menu.rex_device else {
            return div();
        };
        self.rex_device_identity(cx).child(
            div()
                .debug_selector(|| "rex-device-confirm-note".into())
                .text_color(rgb(self.theme.subtext()))
                .child(fl!(
                    "add-device-rex-confirm-note",
                    device = manage.label.clone(),
                    target = manage.target.clone(),
                )),
        )
    }
}
