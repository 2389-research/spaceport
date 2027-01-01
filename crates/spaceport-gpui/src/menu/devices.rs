// ABOUTME: Presents device scope and shared entry points to device setup.
// ABOUTME: Keeps device setup available when either SSH runtime is enabled.
// i18n: migrated
//! The sidebar's device footer and the device picker that scopes the sidebar
//! to one device, several, or all of them, or opens the Add Device dialog.
//! Device scope is presentation state, so it lives in
//! `spaceport_sidebar::device_scope`; connection ownership stays in `endpoint`.
mod activity_card;
mod add_device;
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub(crate) use add_device::rex::Devices as RexDevices;
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub(in crate::menu) use add_device::rex::RexDevice;
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub(crate) use add_device::rex::propose::{
    Answer as RexProposalAnswer, Checked as RexProposalCheck,
};
/// What a verified connection lands on and who asked for it, for the restore
/// focus proofs.
#[cfg(all(test, any(target_os = "macos", target_os = "linux")))]
pub(crate) use add_device::rex::{Keys as RexKeys, Landing as RexLanding};
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub(crate) use add_device::rex::{RexLinkAnswer, RexLinkSlot};
pub(super) mod catalog_keys;
mod core_catalog;
pub(crate) use add_device::enter;
mod host_menu;
pub(super) mod picker;
pub(super) mod rail;
mod wsl;

pub(super) use add_device::Setup;
pub(crate) use host_menu::HostMenu;
pub(super) use wsl::WslSetup;

use super::{Page, colors};
use crate::i18n::fl;
use crate::{Command, SpaceportWindow};
use gpui::{prelude::*, *};
use spaceport_client::ConnectTarget;
use spaceport_menu::chrome::{DEVICES_MENU_GAP, MENU_MARGIN};
use spaceport_sidebar::device_scope::DeviceScope;

/// How the picker says several devices can be listed at once.
fn multi_select_hint() -> String {
    if cfg!(target_os = "macos") {
        fl!("devices-multi-select-macos")
    } else {
        fl!("devices-multi-select")
    }
}

/// Why Add Device cannot open in this window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SetupUnavailable {
    /// The window talks to an explicit socket, which has no device catalog.
    Socket,
    /// The window shows a development catalog.
    Development,
}

impl SetupUnavailable {
    pub(crate) fn text(self) -> String {
        match self {
            Self::Socket => fl!("devices-unavailable-socket"),
            Self::Development => fl!("devices-unavailable-development"),
        }
    }
}

impl From<SetupUnavailable> for SharedString {
    fn from(reason: SetupUnavailable) -> Self {
        reason.text().into()
    }
}

/// How tall the device picker's list may be, measured from the origin of the
/// control that opened it, so it never grows over the terminal: the room
/// above, less what the activity card above it takes when the window is too
/// short for both.
fn device_list_height(anchor_y: Pixels) -> Pixels {
    (room_above(anchor_y) - px(activity_card::ROOM))
        .max(px(48.))
        .min(px(420.))
}

fn room_above(anchor_y: Pixels) -> Pixels {
    let chrome = crate::titlebar::HEIGHT;
    anchor_y - px(chrome + DEVICES_MENU_GAP + MENU_MARGIN + 12.)
}

pub(crate) struct SettingsHint {
    pub(crate) text: SharedString,
    pub(crate) foreground: u32,
    pub(crate) surface: u32,
}

impl Render for SettingsHint {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .px(px(8.))
            .py(px(4.))
            .rounded(px(crate::config::corners::CONTROL))
            .shadow_md()
            .text_size(px(12.))
            .text_color(rgb(self.foreground))
            .bg(rgb(self.surface))
            .child(self.text.clone())
    }
}

impl SpaceportWindow {
    /// The Devices page's body: the picker, or the one form that has replaced
    /// it — a session's create or delete, or a saved Rex device's own panel.
    pub(in crate::menu) fn render_devices_page(&self, cx: &mut Context<Self>) -> AnyElement {
        if self.menu.session_edit.is_some() {
            return self.render_session_edit(cx).into_any_element();
        }
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        if self.menu.rex_device.is_some() {
            return self.render_rex_device(cx).into_any_element();
        }
        self.render_devices(cx).into_any_element()
    }

    pub(crate) fn device_visible(&self, id: &str) -> bool {
        self.device_filter.shows(id) && self.device_tag_visible(id)
    }

    /// Whether the tag switch lists `id`. The device on screen is always
    /// listed, as it is for a device scope.
    fn device_tag_visible(&self, id: &str) -> bool {
        self.device_tag_filter
            .as_deref()
            .is_none_or(|tag| self.device_tags.has(id, tag))
            || self
                .endpoints
                .get(self.selected_endpoint)
                .is_some_and(|endpoint| endpoint.id == id)
    }

    /// Lists `scope`'s devices in the sidebar, from the top: the rows a scroll
    /// or reveal kept belong to the old list.
    pub(super) fn set_device_scope(&mut self, scope: DeviceScope) {
        self.device_filter = scope;
        for scroll in &self.sidebar_scroll {
            scroll.set_offset(Point::default());
        }
        for revealed in &self.sidebar_revealed {
            revealed.set(None);
        }
        // The row a reveal left for the next frame is in the old list.
        self.sidebar_pin_reveal.set(None);
    }

    pub(crate) fn device_setup_unavailable(&self) -> Option<SetupUnavailable> {
        let target = &self.endpoints.first()?.connection.target;
        match target {
            ConnectTarget::Socket(_) => Some(SetupUnavailable::Socket),
            ConnectTarget::Session {
                development: true, ..
            } => Some(SetupUnavailable::Development),
            _ => None,
        }
    }

    /// Whether the sidebar draws the device footer, per `[sidebar]
    /// device_footer`.
    pub(crate) fn device_footer_shown(&self) -> bool {
        self.config
            .sidebar_style
            .device_footer
            .shown(self.endpoints.len())
    }

    /// Where the Sessions shortcut opens the picker while the footer is
    /// hidden: the sidebar's bottom-left corner, where the footer's picker
    /// would sit.
    pub(crate) fn render_sessions_anchor(&self) -> impl IntoElement {
        let anchor = self.sessions_anchor.clone();
        canvas(
            |_, _, _| (),
            move |bounds, _, _, _| {
                anchor.set(point(bounds.left() + px(8.), bounds.bottom()));
            },
        )
        .absolute()
        .inset_0()
        .size_full()
    }

    #[allow(clippy::too_many_lines, reason = "2026-11-27 baseline: 173 lines")]
    pub(crate) fn render_device_footer(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let button_bounds = std::rc::Rc::new(std::cell::Cell::new(Bounds::<Pixels>::default()));
        let painted_bounds = button_bounds.clone();
        // The window owns this cell, so the Sessions shortcut opens the list
        // where the picker opens, and it outlives this frame's rebuild.
        let painted_sessions = self.sessions_anchor.clone();
        let hint: SharedString = self
            .keymap
            .shortcuts(Command::Settings)
            .next()
            .map_or_else(
                || fl!("devices-settings"),
                |shortcut| fl!("devices-settings-shortcut", shortcut = shortcut.to_string()),
            )
            .into();
        let foreground = self.theme.foreground;
        let surface = self.theme.surface;
        let picked = self.device_filter.picked().count();
        let label = match self.device_filter.picked().next() {
            Some(id) if picked == 1 => self
                .endpoints
                .iter()
                .find(|endpoint| endpoint.id == id)
                .map_or_else(|| fl!("devices-all"), |e| e.label.clone()),
            Some(_) => fl!("devices-picked", count = picked),
            None => fl!("devices-all"),
        };
        let connected = self.endpoints.iter().any(|endpoint| {
            self.device_visible(&endpoint.id) && endpoint.live().status.is_connected()
        });
        // Beside the activity bar, which carries Settings, the picker leads
        // with the device's initials and says how many hosts there are.
        let bar = self.activity_bar_shown();
        let hosts = self.endpoints.len();
        let initials: String = label
            .split_whitespace()
            .filter_map(|word| word.chars().next())
            .take(2)
            .flat_map(char::to_uppercase)
            .collect();
        div()
            .id("device-footer")
            .debug_selector(|| "device-footer".into())
            .h(px(crate::sidebar::DEVICE_FOOTER_HEIGHT))
            .flex_none()
            .flex()
            .items_center()
            .gap(px(6.))
            .px(px(8.))
            .border_t_1()
            .border_color(rgb(self.theme.active))
            .child(
                div()
                    .id("device-picker")
                    .role(Role::Button)
                    .aria_label(if connected {
                        fl!("devices-picker-connected", device = label.as_str())
                    } else {
                        fl!("devices-picker-disconnected", device = label.as_str())
                    })
                    .map(|picker| {
                        self.chrome_stop(crate::window::chrome_focus::Region::Sidebar, picker)
                    })
                    .relative()
                    .debug_selector(|| "device-picker".into())
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .p(px(6.))
                    .rounded(px(crate::config::corners::CONTROL))
                    .cursor_pointer()
                    .hover(|s| s.bg(rgb(self.theme.active)))
                    .child(div().relative().flex_none().map(|icon| {
                        if bar {
                            icon.child(
                                div()
                                    .debug_selector(|| "device-footer-initials".into())
                                    .size(px(22.))
                                    .rounded_full()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .bg(rgb(self.theme.active))
                                    .text_size(px(10.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(initials),
                            )
                        } else {
                            icon.child(
                                svg()
                                    .path("icons/devices.svg")
                                    .size(px(16.))
                                    .text_color(rgb(self.theme.foreground)),
                            )
                        }
                    }))
                    .child(div().flex_1().min_w_0().truncate().child(label.to_owned()))
                    .when(bar && hosts > 1, |picker| {
                        picker.child(
                            div()
                                .flex_none()
                                .text_size(px(11.))
                                .text_color(rgb(self.theme.muted))
                                .child(fl!("devices-hosts", count = hosts)),
                        )
                    })
                    .child(
                        div()
                            .size(px(6.))
                            .flex_none()
                            .rounded_full()
                            .bg(rgb(if connected {
                                colors::online(&self.theme)
                            } else {
                                self.theme.muted
                            })),
                    )
                    .child(
                        svg()
                            .path("icons/chevron-up.svg")
                            .size(px(12.))
                            .flex_none()
                            .text_color(rgb(self.theme.muted)),
                    )
                    .child(
                        canvas(
                            |_, _, _| (),
                            move |bounds, _, _, _| {
                                painted_bounds.set(bounds);
                                painted_sessions.set(bounds.origin);
                            },
                        )
                        .absolute()
                        .inset_0()
                        .size_full(),
                    )
                    .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                        if this.open_menu(window, cx) {
                            // Anchor to the control, not the pointer: every click
                            // position leaves the same clear gap above the button.
                            this.menu.anchor = button_bounds.get().origin;
                            this.menu.page = Some(Page::Devices);
                            this.menu.selected = Some(0);
                        }
                    })),
            )
            .when(!bar, |footer| {
                footer.child(
                    div()
                        .id("device-settings")
                        .debug_selector(|| "device-settings".into())
                        .size(px(28.))
                        .flex_none()
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(crate::config::corners::CONTROL))
                        .cursor_pointer()
                        .tooltip(move |_, cx| {
                            cx.new(|_| SettingsHint {
                                text: hint.clone(),
                                foreground,
                                surface,
                            })
                            .into()
                        })
                        .hover(|s| s.bg(rgb(self.theme.active)))
                        .child(
                            svg()
                                .path("icons/settings.svg")
                                .size(px(18.))
                                .text_color(rgb(self.theme.foreground)),
                        )
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.command(Command::Settings, window, cx);
                        })),
                )
            })
    }

    pub(crate) fn device_setup_enabled(&self) -> bool {
        self.core_enabled() || self.rex_enabled
    }

    /// Shared by the picker and overview, including isolated-window guards.
    pub(crate) fn open_device_setup(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.device_setup_enabled() {
            return;
        }
        if let Some(reason) = self.device_setup_unavailable() {
            tracing::info!(category = "device_setup", ?reason, "Add Device unavailable");
            return;
        }
        tracing::info!(category = "device_setup", "Opening Add Device");
        self.open_add_device(window, cx);
        cx.notify();
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests;
