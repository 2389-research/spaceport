// ABOUTME: The saved Rex device panel: its name, automatic connection, order and removal.
// ABOUTME: Refuse a change here first, then show the catalog the background write answered with.
use super::{Devices, device_lines};
use crate::rex::hosts::{self, Host, Mutation};
use crate::search_input::SearchInput;
use crate::{SpaceportWindow, i18n::fl};
use gpui::{prelude::*, *};
use spaceport_widgets::{accessibility, controls::checkbox_row};

/// Which question the panel is asking about the device it was opened for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Step {
    /// Its name, automatic connection and place in the saved list.
    Manage,
    /// Confirming that the saved device should be forgotten.
    Forget,
}

/// One saved device, open in the panel that changes it. The label is a name
/// and the target is the identity: they are shown separately and only the
/// label is ever edited.
pub(in crate::menu) struct Manage {
    pub(super) target: String,
    pub(super) label: String,
    pub(super) input: Entity<SearchInput>,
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

/// Why a catalog write was refused, in the panel's words. Matched by variant,
/// never by its message: the log's sentence is not the panel's.
fn save_failure(error: &hosts::Error) -> String {
    match error {
        hosts::Error::Conflict => fl!("add-device-rex-label-taken"),
        hosts::Error::Missing => fl!("add-device-rex-missing"),
        _ => fl!("add-device-rex-store"),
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
        window.focus(&input.read(cx).focus.clone(), cx);
        self.menu.rex_device = Some(Manage {
            target: host.target,
            label: host.label,
            input,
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

    /// Keys for the open panel. Its name field takes typing and composition
    /// itself; only the panel's submit and cancel keys are the panel's.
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
        let (step, composing) = (manage.step, manage.input.read(cx).is_composing());
        let key = event.keystroke.key.as_str();
        if step == Step::Manage && (composing || !matches!(key, "enter" | "escape")) {
            return;
        }
        cx.stop_propagation();
        window.prevent_default();
        match (key, step) {
            ("enter", Step::Manage) => self.rename_rex_device(window, cx),
            ("enter", Step::Forget) => self.forget_rex_device(window, cx),
            ("escape", Step::Forget) => self.ask_rex_forget(false, window, cx),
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

    fn ask_rex_forget(&mut self, ask: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(manage) = self.menu.rex_device.as_mut() else {
            return;
        };
        manage.step = if ask { Step::Forget } else { Step::Manage };
        manage.error = None;
        // The name field is drawn only while the panel offers a name, so the
        // keys follow the step: confirming takes the panel's own focus, and
        // changing one's mind gives the field back.
        let focus = if ask {
            self.menu.focus.clone()
        } else {
            manage.input.read(cx).focus.clone()
        };
        window.focus(&focus, cx);
        cx.notify();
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
        let Some(manage) = self.menu.rex_device.as_mut() else {
            return;
        };
        let target = mutation.target().to_owned();
        let forgets = matches!(mutation, Mutation::Forget { .. });
        manage.writing = true;
        manage.error = None;
        cx.notify();
        let job = cx.background_spawn(async move { hosts::update(mutation) });
        cx.spawn_in(window, async move |this, cx| {
            let result = job.await;
            let _ = this.update_in(cx, |this, window, cx| {
                this.rex_device_written(&target, forgets, result, window, cx)
            });
        })
        .detach();
    }

    /// Applies a write's answer: the saved list replaces the window's, so the
    /// picker shows what the catalog holds rather than what was asked for. A
    /// refusal leaves the saved device exactly as it was and says why. A panel
    /// that closed meanwhile still gets the saved list, and loses only the
    /// errors it is no longer there to show.
    fn rex_device_written(
        &mut self,
        target: &str,
        forgets: bool,
        result: Result<Vec<Host>, hosts::Error>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let open = self
            .menu
            .rex_device
            .as_ref()
            .is_some_and(|manage| manage.target == target);
        match result {
            Ok(saved) => {
                let renamed = saved
                    .iter()
                    .find(|host| host.target == target)
                    .map(|host| host.label.clone());
                let devices = cx.global_mut::<Devices>();
                devices.hosts = saved;
                devices.error = None;
                if forgets {
                    // The saved device is gone, whether or not the panel that
                    // asked is still open: its view detaches and its
                    // reconnects stop. Its server and shells keep running,
                    // because forgetting is this client's record alone.
                    if open {
                        self.menu.rex_device = None;
                        window.focus(&self.menu.focus, cx);
                    }
                    self.disconnect_rex(target, cx);
                } else if open && let Some(manage) = self.menu.rex_device.as_mut() {
                    // A panel that closed meanwhile still replaced the list;
                    // it has only stopped showing the saved name in.
                    manage.writing = false;
                    manage.error = None;
                    if let Some(label) = renamed {
                        manage.label = label;
                    }
                }
            }
            Err(error) => {
                if open && let Some(manage) = self.menu.rex_device.as_mut() {
                    manage.writing = false;
                    manage.error = Some(save_failure(&error));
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
        let (cancel, submit) = match manage.step {
            Step::Manage => (
                fl!("host-menu-close"),
                if manage.writing {
                    fl!("host-menu-renaming")
                } else {
                    fl!("host-menu-rename-submit")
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
        let body = match manage.step {
            Step::Manage => self.rex_device_manage_body(cx),
            Step::Forget => self.rex_device_forget_body(cx),
        };
        let footer = div()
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
                    // Escape's own step: a confirmation goes back to the
                    // device, and the device goes back to the picker.
                    let forgetting = this
                        .menu
                        .rex_device
                        .as_ref()
                        .is_some_and(|manage| manage.forgetting());
                    if forgetting {
                        this.ask_rex_forget(false, window, cx);
                    } else {
                        this.close_rex_device(window, cx);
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
                        let forgetting = this
                            .menu
                            .rex_device
                            .as_ref()
                            .is_some_and(|manage| manage.forgetting());
                        if forgetting {
                            this.forget_rex_device(window, cx);
                        } else {
                            this.rename_rex_device(window, cx);
                        }
                    }))
                }),
            );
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
                        Step::Forget => fl!("add-device-rex-forget-title"),
                    }),
            )
            .child(body)
            .child(footer)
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
                    ("rex-device-forget", "rex-device-forget"),
                    fl!("add-device-rex-forget"),
                    !manage.writing,
                )
                .text_color(crate::menu::danger(theme))
                .when(!manage.writing, |button| {
                    button.on_click(
                        cx.listener(|this, _, window, cx| this.ask_rex_forget(true, window, cx)),
                    )
                }),
            )
            .child(
                div()
                    .text_size(muted)
                    .text_color(rgb(theme.muted))
                    .child(fl!("add-device-rex-forget-hint")),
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
