//! The sessions a device unfolds in the device picker: the named sessions on
//! this machine, or the ones a saved device reports, each under the device it
//! runs on.
//! Both lists are probes — a session socket outlives its daemon, and a device's
//! sessions cost an SSH round trip — so only an unfolded device asks.
// i18n: migrated
use super::{Page, colors};
use crate::i18n::fl;
use crate::{SpaceportWindow, endpoint::Endpoint};
use gpui::{prelude::*, *};
use spaceport_client::ConnectTarget;
use spaceport_sidebar::device_scope::DeviceScope;
mod management;

pub(super) use management::Edit;
pub(super) use spaceport_menu::sessions::{Entry, Machine, Row, SavedDevice, Spec, Target, Words};

/// The session a saved device attaches to. Asking the host what else it runs
/// would be an SSH round trip this popup does not take.
pub(super) fn target_session(target: &ConnectTarget) -> String {
    match target {
        ConnectTarget::Ssh { session, .. }
        | ConnectTarget::Wsl { session, .. }
        | ConnectTarget::Session { name: session, .. } => session.clone(),
        ConnectTarget::Socket(path) => path.display().to_string(),
        ConnectTarget::Local => "default".to_owned(),
    }
}

impl SpaceportWindow {
    pub(super) fn finish_session_departure(&mut self) {
        // Selection is an ordinal shared with keyboard navigation. Once a row
        // disappears it must not transfer to the action now occupying its slot.
        if self.sessions.departure.is_some() && self.menu.page == Some(Page::Devices) {
            self.menu.selected = None;
        }
        self.sessions.finish_departure();
    }

    /// Opens the device picker with the device this window is on unfolded to
    /// its sessions, anchored where the footer's picker sits.
    pub(crate) fn open_sessions(
        &mut self,
        anchor: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.open_menu(window, cx) {
            return;
        }
        // Anchor to the control, not the pointer: every click position leaves the
        // same clear gap above the button.
        self.menu.anchor = anchor;
        self.menu.page = Some(Page::Devices);
        self.unfold_device(self.selected_endpoint);
        // The keys start on the session this window is on, among the others
        // they are opened to choose from.
        let current = spaceport_menu::picker::checked(&self.picker_lines());
        if current.is_some() {
            self.menu.selected = current;
        }
    }

    /// The socket this window's local endpoint would dial. `Local` resolves
    /// through the environment, so no session name can say which one is current.
    fn local_socket(&self) -> Option<std::path::PathBuf> {
        self.endpoints.first()?.connection.target.socket_path().ok()
    }

    /// The lines device `index` unfolds: its sessions, the notes that explain
    /// them, and its Add Session row. Index 0 is this machine.
    pub(super) fn device_session_entries(&self, index: usize) -> Vec<Entry> {
        let words = self.session_words();
        let mut entries: Vec<Entry> = self
            .sessions
            .mutation_error
            .iter()
            .cloned()
            .map(Entry::Error)
            .collect();
        if index == 0 {
            entries.extend(spaceport_menu::sessions::this_machine(
                &Machine {
                    sessions: &self.sessions.entries,
                    scanning: self.sessions.scanning,
                    current: self.local_socket().as_deref(),
                },
                &words,
            ));
            entries.push(self.add_session_entry(Target::Local));
            // This machine's scan error belongs to its own sessions, not to a
            // saved device's.
            entries.extend(self.sessions.error.iter().cloned().map(Entry::Error));
        } else if let Some(endpoint) = self.endpoints.get(index) {
            self.device_entries(&mut entries, endpoint, index, &words);
        }
        entries
    }

    /// One saved device's sessions, under the device's own row, and its Add
    /// Session row when it has a host to create one on.
    fn device_entries(
        &self,
        entries: &mut Vec<Entry>,
        endpoint: &Endpoint,
        index: usize,
        words: &Words,
    ) {
        let session = target_session(&endpoint.connection.target);
        let state = endpoint.live().status.to_string();
        entries.extend(spaceport_menu::sessions::saved_device(
            &SavedDevice {
                id: &endpoint.id,
                session: &session,
                enabled: endpoint.enabled(),
                attached: self.selected_endpoint == index,
                state: &state,
                connected: endpoint.live().status.is_connected(),
                scan: self.sessions.devices.answers.get(&endpoint.id),
            },
            words,
        ));
        if let Some(host) = endpoint.connection.target.remote_host() {
            entries.push(self.add_session_entry(Target::Device {
                id: endpoint.id.clone(),
                host,
            }));
        }
    }

    /// The words one device's list is built from: what a session's state says
    /// of itself, and what a list that is empty, arriving or unreadable says.
    fn session_words(&self) -> Words {
        Words {
            running: fl!("sessions-menu-running"),
            stopped: fl!("sessions-menu-stopped"),
            scanning: fl!("sessions-menu-checking"),
            no_sessions: fl!("sessions-menu-no-local-sessions"),
            stopped_note: fl!("sessions-menu-stopped-note"),
            no_device_sessions: fl!("sessions-menu-no-device-sessions"),
            disabled: fl!("sessions-menu-disabled"),
        }
    }

    /// One session row under its device. `row` counts the session rows painted
    /// so far and names the row's selectors; `ordinal` is its place among the
    /// picker's selectable lines, which hover and the keys address.
    #[allow(clippy::too_many_lines, reason = "2026-11-27 baseline: 150 lines")]
    pub(super) fn sessions_row(
        &self,
        row: usize,
        ordinal: usize,
        choice: Row,
        selected: bool,
        spec: &Spec,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = &self.theme;
        let font = &self.config.ui;
        let matches_target = |target: &ConnectTarget| match (&choice, target) {
            (Row::Local(name), ConnectTarget::Session { name: deleted, .. }) => name == deleted,
            (Row::Device { id, session }, target) if target.is_remote() => {
                target.remote_session() == Some(session.as_str())
                    && self.endpoints.iter().any(|endpoint| {
                        endpoint.id == *id
                            && endpoint.connection.target.remote_host() == target.remote_host()
                    })
            }
            _ => false,
        };
        let deleting = self
            .sessions
            .mutation_target
            .as_ref()
            .is_some_and(matches_target);
        let remaining = self
            .sessions
            .departure
            .as_ref()
            .filter(|departure| matches_target(&departure.target))
            .map(|departure| departure.remaining(crate::motion::now()));
        // Two lines plus padding; a wrapped note makes the row taller.
        let height = font.line_height() * 2. + 16.;
        let removal = choice.clone();
        let removal_target = self.management_target(&choice);
        let removable = !matches!(choice, Row::Add(_));
        let deletion_color = if self.session_delete_reason(&choice).is_none() {
            colors::danger(theme)
        } else if selected || spec.checked {
            rgb(theme.foreground)
        } else {
            rgb(theme.muted)
        };
        let view = div()
            .id(("session-entry", row))
            .debug_selector(move || format!("sessions-row-{row}"))
            .p(px(8.))
            .min_h(px(height))
            .line_height(px(font.line_height()))
            .rounded(px(crate::config::corners::CONTROL))
            .flex_none()
            .flex()
            .items_center()
            .gap(px(8.))
            .when(selected, |s| s.bg(rgb(theme.active)))
            .when(spec.checked, |s| s.bg(rgb(theme.primary_wash())))
            .when(spec.enabled, |s| s.cursor_pointer())
            .text_color(rgb(if spec.enabled {
                theme.foreground
            } else {
                theme.muted
            }))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .min_w_0()
                            .truncate()
                            .when(spec.checked, |label| {
                                label
                                    .debug_selector(move || format!("sessions-current-{row}"))
                                    .font_weight(FontWeight::SEMIBOLD)
                            })
                            .child(spec.label.clone()),
                    )
                    .child(
                        // Wraps rather than cutting a note short: the popup's
                        // width is the device list's, not the note's.
                        div()
                            .debug_selector(move || format!("sessions-detail-{row}"))
                            .min_w_0()
                            .text_size(px(font.size * 0.85))
                            .text_color(rgb(theme.muted))
                            .child(if deleting {
                                fl!("sessions-menu-deleting")
                            } else {
                                spec.detail.clone()
                            }),
                    ),
            )
            .when(removable, |container| {
                container.child(
                    div()
                        .debug_selector(move || format!("sessions-dot-{row}"))
                        .size(px(7.))
                        .flex_none()
                        .rounded_full()
                        .bg(rgb(if spec.online {
                            colors::online(theme)
                        } else {
                            theme.muted
                        })),
                )
            })
            .when(removable, |container| {
                container.child(
                    super::action_icon(
                        "icons/trash.svg",
                        format!("sessions-delete-icon-{row}"),
                        deletion_color,
                        rgb(theme.foreground),
                    )
                    .id(("session-delete", row))
                    .debug_selector(move || format!("sessions-delete-{row}"))
                    .hover(|s| s.bg(colors::action_hover(theme)))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        cx.stop_propagation();
                        this.confirm_session_delete(
                            removal.clone(),
                            removal_target.clone(),
                            window,
                            cx,
                        );
                    })),
                )
            })
            // Sits in the trash column; the whole row is the click target.
            .when(!removable, |container| {
                let color = rgb(if spec.enabled {
                    theme.foreground
                } else {
                    theme.muted
                });
                container.child(super::action_icon(
                    "icons/plus.svg",
                    format!("sessions-add-icon-{row}"),
                    color,
                    color,
                ))
            })
            .on_hover(cx.listener(move |this, hovered, _, cx| {
                if *hovered {
                    this.menu.selected = Some(ordinal);
                    cx.notify();
                }
            }))
            .on_click(cx.listener(move |this, _, window, cx| {
                // Keep the painted identity even if the catalog refreshes.
                this.choose_session(choice.clone(), window, cx);
            }));
        if let Some(remaining) = remaining {
            div()
                .debug_selector(move || format!("sessions-departing-{row}"))
                // Keep the anchored popup's height and every row position stable
                // until the fade finishes; then remove the row in one update.
                // The row sizes the wrapper, so a wrapped note keeps its height.
                .flex_none()
                .opacity(remaining)
                .child(view)
                .into_any_element()
        } else {
            view.into_any_element()
        }
    }

    /// A note under an unfolded device: why its list is empty or partial, or
    /// what went wrong. `None` for a row, which [`Self::sessions_row`] paints.
    pub(super) fn session_note(&self, entry: &Entry) -> Option<AnyElement> {
        let theme = &self.theme;
        let font = &self.config.ui;
        let note = div().px(px(8.)).py(px(2.)).text_size(px(font.size * 0.85));
        match entry {
            Entry::Muted { selector, text } => {
                let selector = selector.clone();
                Some(
                    note.debug_selector(move || selector.clone())
                        .text_color(rgb(theme.muted))
                        .child(text.clone())
                        .into_any_element(),
                )
            }
            Entry::Error(text) => Some(
                note.debug_selector(|| "sessions-error".into())
                    .text_color(colors::danger(theme))
                    .child(text.clone())
                    .into_any_element(),
            ),
            Entry::Row { .. } => None,
        }
    }

    /// Attach to a row's session. The row is what the caller painted, not an
    /// index into a list computed again here: a device list that refreshed in
    /// between would otherwise have the click name a different session.
    pub(super) fn choose_session(&mut self, row: Row, window: &mut Window, cx: &mut Context<Self>) {
        if self.sessions.mutation.is_some() {
            return;
        }
        match row {
            Row::Add(target) => self.open_session_create(target, window, cx),
            Row::Local(name) => {
                self.dismiss_menu(window, cx);
                self.select_local_session(&name, cx);
                // The picker's own follow-up: the sidebar follows the host that
                // was just chosen, and another session's tree is not this one's.
                if let Some(id) = self.endpoints.first().map(|endpoint| endpoint.id.clone()) {
                    self.set_device_scope(DeviceScope::only(id));
                }
            }
            // A device row is one of that device's sessions, so it retargets the
            // device rather than adding an endpoint for every session it runs.
            Row::Device { id, session } => {
                // A disabled device has nothing to attach to, and the picker
                // refuses the same click. Filtering the sidebar to it would leave
                // the host list empty, so the menu stays as it is.
                if !self
                    .endpoints
                    .iter()
                    .any(|endpoint| endpoint.id == id && endpoint.enabled())
                {
                    return;
                }
                self.dismiss_menu(window, cx);
                self.select_device_session(&id, &session, cx);
                // The local branch's own follow-up: the sidebar follows the host
                // that was just chosen, and another session's tree is not this
                // one's.
                self.set_device_scope(DeviceScope::only(id));
            }
        }
    }

    /// Keys for the open Add Session or Delete Session form.
    pub(super) fn sessions_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if matches!(&self.menu.session_edit, Some(Edit::Create { input, .. })
            if input.read(cx).is_composing() || !matches!(event.keystroke.key.as_str(), "enter" | "escape"))
        {
            return;
        }
        cx.stop_propagation();
        window.prevent_default();
        self.session_edit_key(event, window, cx);
    }
}
