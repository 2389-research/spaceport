// ABOUTME: Builds device picker rows and maintains their keyboard selection.
// ABOUTME: Shows Core setup only when the running session enables Core.
// i18n: migrated
//! The device picker's list: All Devices, each device with the session it is
//! on, the sessions of the one device unfolded beneath it, and Add Device.
//! Selection is an ordinal over the lines that can be chosen, so with nothing
//! unfolded it is the device row's own index.

use super::super::sessions::{Entry, Row, target_session};
use super::super::{Page, colors};
use super::{SetupUnavailable, device_list_height, multi_select_hint};
use crate::SpaceportWindow;
use crate::i18n::fl;
use gpui::{prelude::*, *};
use spaceport_client::ConnectTarget;
use spaceport_sidebar::device_scope::DeviceScope;

use super::rail::add_device_offer;

pub(in crate::menu) use spaceport_menu::picker::{Folding, Line, Pick};
use spaceport_menu::picker::{Reveal, session_block, stepped};

impl SpaceportWindow {
    /// Every line of the picker, in paint order.
    pub(in crate::menu) fn picker_lines(&self) -> Vec<Line> {
        let unfolded = self.unfolded_device_index();
        let sessions = unfolded.map_or_else(Vec::new, |index| self.device_session_entries(index));
        spaceport_menu::picker::lines(
            self.endpoints.len(),
            unfolded,
            &sessions,
            self.core_enabled(),
        )
    }

    /// Which of the window's devices is unfolded to its sessions.
    fn unfolded_device_index(&self) -> Option<usize> {
        let unfolded = self.menu.unfolded_device.as_deref()?;
        self.endpoints
            .iter()
            .position(|endpoint| endpoint.id == unfolded)
    }

    fn pick(&self, line: &Line) -> Option<Pick> {
        Some(match line {
            Line::All => Pick::All,
            Line::Device(index) => Pick::Device(self.endpoints.get(*index)?.id.clone()),
            Line::Session(Entry::Row { row, .. }) => Pick::Session(row.clone()),
            Line::Session(_) => return None,
            Line::AddDevice => Pick::AddDevice,
        })
    }

    /// Runs `update`, which may add or take away the picker's rows, and when
    /// it reports a change keeps the keys on the line they were on. A line
    /// that went away leaves nothing selected rather than its neighbour.
    pub(crate) fn keep_picker_selection(&mut self, update: impl FnOnce(&mut Self) -> bool) -> bool {
        let before = self
            .menu
            .selected
            .filter(|_| self.menu.page == Some(Page::Devices))
            .and_then(|ordinal| {
                let lines = self.picker_lines();
                let line = lines.iter().filter(|line| line.selectable()).nth(ordinal)?;
                self.pick(line)
            });
        let changed = update(self);
        if changed && let Some(before) = before {
            self.menu.selected =
                self.picker_ordinal(|line| self.pick(line).as_ref() == Some(&before));
        }
        changed
    }

    /// The ordinal of the first selectable line `accepts`.
    pub(in crate::menu) fn picker_ordinal(&self, accepts: impl Fn(&Line) -> bool) -> Option<usize> {
        spaceport_menu::picker::ordinal(&self.picker_lines(), accepts)
    }

    /// Unfolds device `index` to its sessions, folding any other, and selects
    /// its row. Unfolding is what asks the device for its sessions again.
    pub(in crate::menu) fn unfold_device(&mut self, index: usize) {
        let Some(id) = self
            .endpoints
            .get(index)
            .map(|endpoint| endpoint.id.clone())
        else {
            return;
        };
        let now = crate::motion::now();
        // Sessions still closing reopen from where they are.
        let from = self
            .menu
            .folding
            .take()
            .filter(|folding| folding.device == id)
            .and_then(|folding| folding.shown(now))
            .unwrap_or(0.);
        if self.menu.unfolded_device.as_ref() != Some(&id) {
            self.start_folding(now);
        }
        self.menu.unfolded_device = Some(id);
        self.menu.unfold_from = from;
        // The list from the last unfold paints at once, so it is never blank
        // while the new scan runs.
        self.sessions.refresh();
        self.select_device_line(index);
        // Bring the unfolded lines into view, which can fall below the list's
        // bottom.
        self.menu
            .devices_reveal
            .set(session_block(&self.picker_lines()));
        self.menu.unfolded_since = Some(now);
    }

    pub(super) fn fold_device(&mut self, index: usize) {
        self.start_folding(crate::motion::now());
        self.select_device_line(index);
    }

    /// Folds the unfolded device, whose sessions close from however open
    /// they had come.
    fn start_folding(&mut self, now: std::time::Instant) {
        let Some(device) = self.menu.unfolded_device.take() else {
            return;
        };
        self.menu.folding = Some(Folding::closing(
            device,
            self.menu.unfolded_since,
            now,
            self.menu.unfold_from,
            self.menu.unfolded_height.get().into(),
        ));
    }

    fn select_device_line(&mut self, index: usize) {
        self.menu.selected =
            self.picker_ordinal(|line| matches!(line, Line::Device(device) if *device == index));
    }

    fn toggle_unfolded(&mut self, index: usize, cx: &mut Context<Self>) {
        let unfolded = self
            .endpoints
            .get(index)
            .is_some_and(|endpoint| self.menu.unfolded_device.as_ref() == Some(&endpoint.id));
        if unfolded {
            self.fold_device(index);
        } else {
            self.unfold_device(index);
        }
        cx.notify();
    }

    /// The device index a picker line stands for in [`Self::choose_device`]:
    /// All Devices first, then each device, then Add Device.
    fn device_row(&self, line: &Line) -> Option<usize> {
        spaceport_menu::picker::row(line, self.endpoints.len())
    }

    fn device_detail(target: &ConnectTarget) -> String {
        // Names: the host, machine, or distribution. The session is the chip
        // beside it.
        match target {
            ConnectTarget::Ssh { target, .. } => target.clone(),
            // i18n: data
            ConnectTarget::Wsl { distro, .. } => format!("WSL {distro}"),
            ConnectTarget::Socket(path) => path.display().to_string(),
            ConnectTarget::Session { .. } | ConnectTarget::Local => fl!("devices-this-device"),
        }
    }

    pub(in crate::menu) fn render_devices(&self, cx: &mut Context<Self>) -> impl IntoElement {
        if let Some(child) = self.menu.devices_reveal.get() {
            if self.menu.devices_scroll.bounds().size.height > px(0.) {
                self.menu.devices_scroll.scroll_to_item(child);
                // The sessions grow open: follow them until they are open.
                let opening = self.menu.unfolded_since.is_some_and(|since| {
                    crate::motion::progress(
                        since,
                        crate::motion::now(),
                        crate::motion::duration(crate::motion::ENTER),
                    )
                    .is_some()
                });
                if !opening {
                    self.menu.devices_reveal.set(None);
                }
            } else {
                // Laid out for the first time this frame: reveal on the next.
                cx.notify();
            }
        }
        let mut view = div()
            .id("devices-list")
            .max_h(device_list_height(self.menu.anchor.y))
            .overflow_y_scroll()
            .track_scroll(&self.menu.devices_scroll)
            .flex()
            .flex_col()
            .gap(px(4.))
            .child(
                div()
                    .p(px(8.))
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(8.))
                    .text_color(rgb(self.theme.muted))
                    .child(div().flex_none().child(fl!("devices-heading")))
                    .child(
                        // Wraps rather than cutting a longer language short.
                        div()
                            .min_w_0()
                            .text_size(px(self.config.ui.size * 0.85))
                            .child(multi_select_hint()),
                    ),
            );
        let mut ordinal = 0;
        let mut session_row = 0;
        // The unfolded device's session lines, which open as one block under
        // their device rather than each popping in on its own.
        let mut unfolded: Vec<AnyElement> = Vec::new();
        for line in self.picker_lines() {
            let selected = self.menu.selected == Some(ordinal);
            let element = match &line {
                Line::Session(Entry::Row { row, spec }) => {
                    let element =
                        self.sessions_row(session_row, ordinal, row.clone(), selected, spec, cx);
                    session_row += 1;
                    Some(element)
                }
                Line::Session(entry) => self.session_note(entry),
                _ => self.device_row(&line).map(|index| {
                    self.render_device_row(&line, index, ordinal, selected, cx)
                        .into_any_element()
                }),
            };
            if let Some(element) = element {
                match line {
                    Line::Session(_) => {
                        unfolded.push(
                            session_indent(&self.theme)
                                .child(element)
                                .into_any_element(),
                        );
                    }
                    _ => {
                        view = self.unfolded_sessions(view, &mut unfolded);
                        view = view.child(element);
                        if let Line::Device(index) = line {
                            view = self.folding_sessions(view, index, cx);
                        }
                    }
                }
            }
            if line.selectable() {
                ordinal += 1;
            }
        }
        view = self.unfolded_sessions(view, &mut unfolded);
        view = view.children(self.render_core_machine_catalog(cx));
        // The card stays put above the list, which scrolls on its own.
        div()
            .flex()
            .flex_col()
            .child(self.render_activity_card(cx))
            .child(view)
    }

    /// The unfolded device's session lines, as one block that grows open
    /// under its device; nothing when no device is unfolded. The id follows
    /// the device, so unfolding another plays the opening again.
    fn unfolded_sessions(&self, view: Stateful<Div>, lines: &mut Vec<AnyElement>) -> Stateful<Div> {
        if lines.is_empty() {
            return view;
        }
        let device = self.menu.unfolded_device.clone().unwrap_or_default();
        let rows = self.menu.unfolded_rows.clone();
        view.child(crate::motion::unfold(
            div()
                .flex()
                .flex_col()
                .gap(px(4.))
                .on_children_prepainted(move |bounds, _, _| *rows.borrow_mut() = bounds)
                .children(lines.drain(..)),
            ElementId::Name(format!("device-sessions-{device}").into()),
            self.menu.unfolded_height.clone(),
            self.menu.unfolded_since.unwrap_or_else(crate::motion::now),
            self.menu.unfold_from,
        ))
    }

    /// The sessions of device `index` while they close after it folded.
    /// They are only a picture of what was there: nothing in them takes the
    /// pointer, and the keys never reach them.
    fn folding_sessions(
        &self,
        view: Stateful<Div>,
        index: usize,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        // Unit tests see the fold finished at once.
        if cfg!(test) {
            return view;
        }
        let Some(folding) = self.menu.folding.as_ref().filter(|folding| {
            self.endpoints
                .get(index)
                .is_some_and(|endpoint| endpoint.id == folding.device)
        }) else {
            return view;
        };
        if folding.shown(crate::motion::now()).is_none() {
            return view;
        }
        let mut lines = div().relative().flex().flex_col().gap(px(4.));
        let mut row = 0;
        for entry in self.device_session_entries(index) {
            let element = match &entry {
                Entry::Row { row: choice, spec } => {
                    row += 1;
                    self.sessions_row(row - 1, usize::MAX, choice.clone(), false, spec, cx)
                }
                _ => match self.session_note(&entry) {
                    Some(note) => note,
                    None => continue,
                },
            };
            lines = lines.child(session_indent(&self.theme).child(element));
        }
        view.child(crate::motion::fold(
            lines.child(
                div()
                    .id("device-sessions-folding-cover")
                    .absolute()
                    .inset_0()
                    .occlude(),
            ),
            ElementId::Name(format!("device-sessions-folding-{}", folding.device).into()),
            px(folding.height),
            folding.since,
        ))
    }

    /// All Devices, one device, or Add Device. `index` is the row's place in
    /// [`Self::choose_device`] and names its selectors.
    #[allow(clippy::too_many_lines, reason = "2026-11-27 baseline: 137 lines")]
    fn render_device_row(
        &self,
        line: &Line,
        index: usize,
        ordinal: usize,
        selected: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let endpoint = match line {
            Line::Device(device) => self.endpoints.get(*device),
            _ => None,
        };
        let (label, detail, checked, enabled) = match (line, endpoint) {
            (Line::All, _) => (
                fl!("devices-all"),
                fl!(
                    "devices-all-detail",
                    count = self.endpoints.len(),
                    connected = self
                        .endpoints
                        .iter()
                        .filter(|e| e.live().status.is_connected())
                        .count()
                ),
                self.device_filter == DeviceScope::All,
                true,
            ),
            (_, Some(endpoint)) => (
                endpoint.label.clone(),
                fl!(
                    "devices-row-detail",
                    place = Self::device_detail(&endpoint.connection.target),
                    state = endpoint.status_label()
                ),
                self.device_filter.picks(&endpoint.id),
                endpoint.enabled(),
            ),
            _ => (
                fl!("devices-add"),
                self.device_setup_unavailable()
                    .map_or_else(add_device_offer, SetupUnavailable::text),
                false,
                self.device_setup_unavailable().is_none(),
            ),
        };
        let leading = match line {
            Line::All => Some("icons/devices.svg"),
            Line::AddDevice => Some("icons/plus.svg"),
            _ => None,
        };
        let row = div()
            .id(("device-row", index))
            .debug_selector(move || format!("device-row-{index}"))
            .p(px(8.))
            .rounded(px(crate::config::corners::CONTROL))
            .flex_none()
            .flex()
            .items_center()
            .gap(px(8.))
            .when(selected, |s| s.bg(rgb(self.theme.active)))
            // The current scope is highlighted as a session row marks its
            // current session, rather than with a trailing check.
            .when(checked, |s| s.bg(rgb(self.theme.primary_wash())))
            .when(enabled, |s| s.cursor_pointer())
            .text_color(rgb(if enabled {
                self.theme.foreground
            } else {
                self.theme.muted
            }))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap(px(8.))
                            .when_some(leading, |row, path| {
                                row.child(svg().path(path).size(px(16.)).flex_none().text_color(
                                    rgb(if enabled {
                                        self.theme.foreground
                                    } else {
                                        self.theme.muted
                                    }),
                                ))
                            })
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .truncate()
                                    .when(checked, |label| {
                                        label
                                            .debug_selector(move || {
                                                format!("device-current-{index}")
                                            })
                                            .font_weight(FontWeight::SEMIBOLD)
                                    })
                                    .child(label),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(self.config.ui.size * 0.85))
                            .text_color(rgb(self.theme.muted))
                            .child(detail),
                    ),
            )
            .when_some(endpoint, |row, endpoint| {
                row.child(
                    div()
                        .debug_selector(move || format!("device-dot-{index}"))
                        .size(px(7.))
                        .flex_none()
                        .rounded_full()
                        .bg(rgb(if endpoint.live().status.is_connected() {
                            colors::online(&self.theme)
                        } else {
                            self.theme.muted
                        })),
                )
            })
            .when_some(
                match line {
                    Line::Device(device) => endpoint.map(|endpoint| (*device, endpoint)),
                    _ => None,
                },
                |row, (device, endpoint)| {
                    row.child(self.render_session_chip(device, index, endpoint, cx))
                },
            )
            .on_hover(cx.listener(move |this, hovered, _, cx| {
                if *hovered {
                    this.menu.selected = Some(ordinal);
                    cx.notify();
                }
            }))
            .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                if spaceport_keymap::secondary(&event.modifiers()) {
                    this.toggle_listed_device(index, window, cx);
                } else {
                    this.choose_device(index, window, cx);
                }
            }));
        div().flex_none().child(row)
    }

    /// The session a device is on, which unfolds the device's other sessions
    /// beneath it and folds them away again.
    fn render_session_chip(
        &self,
        device: usize,
        index: usize,
        endpoint: &crate::endpoint::Endpoint,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let theme = &self.theme;
        let unfolded = self.menu.unfolded_device.as_ref() == Some(&endpoint.id);
        div()
            .id(("device-sessions", index))
            .debug_selector(move || format!("device-sessions-{index}"))
            .role(Role::Button)
            .aria_label(fl!(
                "devices-sessions-toggle",
                device = endpoint.label.as_str()
            ))
            .flex_none()
            .max_w(px(96.))
            .flex()
            .items_center()
            .gap(px(4.))
            .pl(px(6.))
            .pr(px(4.))
            .py(px(2.))
            .rounded(px(crate::config::corners::SMALL))
            .cursor_pointer()
            .hover(|s| s.bg(colors::action_hover(theme)))
            .text_size(px(self.config.ui.size * 0.85))
            .text_color(rgb(theme.subtext()))
            .child(match &endpoint.connection.target {
                // An explicit socket names no session of its own.
                ConnectTarget::Socket(_) => svg()
                    .path("icons/sessions.svg")
                    .size(px(12.))
                    .flex_none()
                    .text_color(rgb(theme.subtext()))
                    .into_any_element(),
                target => div()
                    .min_w_0()
                    .truncate()
                    .child(target_session(target))
                    .into_any_element(),
            })
            .child(
                svg()
                    .path(if unfolded {
                        "icons/chevron-up.svg"
                    } else {
                        "icons/chevron-down.svg"
                    })
                    .size(px(10.))
                    .flex_none()
                    .text_color(rgb(theme.muted)),
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                cx.stop_propagation();
                this.toggle_unfolded(device, cx);
            }))
    }

    fn choose_device(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let add_device = spaceport_menu::picker::add_device_row(self.endpoints.len());
        if index > add_device {
            return;
        } else if index == add_device {
            self.open_device_setup(window, cx);
        } else {
            let id = if index == 0 {
                None
            } else {
                let Some(endpoint) = self.endpoints.get(index - 1).filter(|e| e.enabled()) else {
                    return;
                };
                Some(endpoint.id.clone())
            };
            self.dismiss_menu(window, cx);
            if let Some(id) = &id
                && self.select_endpoint(id, cx).is_err()
            {
                return;
            }
            self.set_device_scope(id.map_or(DeviceScope::All, DeviceScope::only));
        }
        cx.notify();
    }

    /// Adds a device to the sidebar's list or takes it away, leaving the picker
    /// open to pick more. Taking away the device on screen selects the first
    /// one still listed, so the terminal always belongs to a listed device;
    /// like any switch of device, that closes the picker.
    fn toggle_listed_device(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        // All Devices and Add Device have nothing to add.
        let Some(endpoint) = index
            .checked_sub(1)
            .and_then(|index| self.endpoints.get(index))
        else {
            return self.choose_device(index, window, cx);
        };
        if !endpoint.enabled() {
            return;
        }
        let enabled = self
            .endpoints
            .iter()
            .filter(|endpoint| endpoint.enabled())
            .map(|endpoint| endpoint.id.as_str());
        let Some(scope) = self.device_filter.toggled(
            &endpoint.id,
            &self.endpoints[self.selected_endpoint].id,
            enabled,
        ) else {
            return;
        };
        if !scope.shows(&self.endpoints[self.selected_endpoint].id) {
            let Some(next) = self
                .displayed_devices()
                .into_iter()
                .find(|(_, endpoint)| endpoint.enabled() && scope.shows(&endpoint.id))
                .map(|(_, endpoint)| endpoint.id.clone())
            else {
                return;
            };
            if self.select_endpoint(&next, cx).is_err() {
                return;
            }
        }
        self.set_device_scope(scope);
        cx.notify();
    }

    pub(in crate::menu) fn devices_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.menu.page == Some(Page::AddDevice) {
            if !self.add_device_key(event, window, cx) {
                return;
            }
        } else {
            self.picker_key(event.keystroke.key.as_str(), window, cx);
        }
        cx.stop_propagation();
        window.prevent_default();
    }

    fn picker_key(&mut self, key: &str, window: &mut Window, cx: &mut Context<Self>) {
        let lines = self.picker_lines();
        let count = lines.iter().filter(|line| line.selectable()).count();
        if matches!(key, "up" | "down") {
            let next = stepped(self.menu.selected, count, key == "up");
            self.menu.selected = next;
            if let Some(next) = next {
                self.reveal_picker_line(&lines, next);
            }
            cx.notify();
            return;
        }
        if key == "escape" {
            return self.dismiss_menu(window, cx);
        }
        // With nothing selected, as after a deleted row, no key acts on a line
        // that merely took its place.
        let Some(ordinal) = self.menu.selected else {
            return;
        };
        let Some(line) = lines.iter().filter(|line| line.selectable()).nth(ordinal) else {
            return;
        };
        // The device a session line sits under, for keys that act on it.
        let parent = lines
            .iter()
            .filter(|line| line.selectable())
            .take(ordinal + 1)
            .filter_map(|line| match line {
                Line::Device(device) => Some(*device),
                _ => None,
            })
            .last();
        match (key, line) {
            ("enter", Line::Session(Entry::Row { row, .. })) => {
                self.choose_session(row.clone(), window, cx);
            }
            ("backspace" | "delete", Line::Session(Entry::Row { row, .. })) => {
                if !matches!(row, Row::Add(_)) {
                    let target = self.management_target(row);
                    self.confirm_session_delete(row.clone(), target, window, cx);
                }
            }
            ("right", Line::Device(device)) => {
                // Already open, it stays as it is rather than opening again.
                let open = self.endpoints.get(*device).is_some_and(|endpoint| {
                    self.menu.unfolded_device.as_ref() == Some(&endpoint.id)
                });
                if !open {
                    self.unfold_device(*device);
                    cx.notify();
                }
            }
            ("left", Line::Device(_) | Line::Session(_)) => {
                if let Some(device) = parent.filter(|_| self.menu.unfolded_device.is_some()) {
                    self.fold_device(device);
                    cx.notify();
                }
            }
            ("enter", line) => {
                if let Some(index) = self.device_row(line) {
                    self.choose_device(index, window, cx);
                }
            }
            ("space", line) => {
                if let Some(index) = self.device_row(line) {
                    self.toggle_listed_device(index, window, cx);
                }
            }
            _ => {}
        }
    }
}

impl SpaceportWindow {
    /// Scrolls the selectable line at `ordinal` into view. A session shares
    /// one child of the list with the rest of its device's block, so it is
    /// brought in by where it last painted; anything else by its `child`.
    fn reveal_picker_line(&self, lines: &[Line], ordinal: usize) {
        let scroll = &self.menu.devices_scroll;
        let Some(Reveal { child, session }) = spaceport_menu::picker::reveal(lines, ordinal) else {
            return;
        };
        let row = session.and_then(|row| self.menu.unfolded_rows.borrow().get(row).copied());
        match row {
            Some(row) => {
                let view = scroll.bounds();
                let mut offset = scroll.offset();
                if row.top() < view.top() {
                    offset.y += view.top() - row.top();
                } else if row.bottom() > view.bottom() {
                    offset.y -= row.bottom() - view.bottom();
                }
                scroll.set_offset(offset);
            }
            None => scroll.scroll_to_item(child),
        }
    }
}

/// Sets a line under the unfolded device in from its row, with a rule that
/// ties it to the device above.
fn session_indent(theme: &crate::config::Theme) -> Div {
    div()
        .flex_none()
        .ml(px(12.))
        .pl(px(6.))
        .border_l_1()
        .border_color(rgb(theme.active))
}
