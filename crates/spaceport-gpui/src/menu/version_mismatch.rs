//! The notice that a daemon refused this app's handshake and which side must
//! be updated. The update command is shown and copied, never run: updating a
//! daemon may stop its sessions, so the user decides when.

// i18n: migrated
use super::Page;
use crate::i18n::fl;
use crate::{
    SpaceportWindow, controls::Command, fonts::StyledFont, notifications::safe_text, window::Flash,
};
use gpui::{prelude::*, *};
use spaceport_client::{ConnectTarget, MIN_HERDR_VERSION, VersionMismatch};

pub(crate) const UPDATE_COMMAND: &str = "herdr update"; // i18n: data

/// The socket this app attaches to, as the runtime names it beside its own.
const CLIENT_SOCKET: &str = "herdr-client.sock"; // i18n: data

/// Whether this endpoint dialled a socket path that is not a session's client
/// socket, so a refused handshake may mean the wrong socket rather than an
/// old daemon: `herdr status server` prints its own `herdr.sock`, which this
/// app cannot attach to (A52 finding 2, issue #1178).
pub(super) fn dialled_other_socket(target: &ConnectTarget) -> bool {
    matches!(target, ConnectTarget::Socket(path)
        if path.file_name() != Some(std::ffi::OsStr::new(CLIENT_SOCKET)))
}

/// What this platform offers a reader whose app is older than its daemon:
/// macOS has Sparkle, and the other platforms have the releases page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ClientUpdate {
    Check,
    Releases,
}

pub(crate) fn client_update() -> ClientUpdate {
    if cfg!(target_os = "macos") {
        ClientUpdate::Check
    } else {
        ClientUpdate::Releases
    }
}

/// The primary action's words for [`ClientUpdate`].
pub(crate) fn client_update_label() -> String {
    match client_update() {
        ClientUpdate::Check => fl!("commands-check-for-updates"),
        ClientUpdate::Releases => fl!("version-mismatch-open-releases"),
    }
}

/// What the open notice describes, captured as it opens so a retry that
/// resets the connection cannot change the text under the reader.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Notice {
    /// The SSH host's label, or `None` for this device.
    pub(crate) host: Option<String>,
    pub(crate) mismatch: VersionMismatch,
    /// The endpoint dialled a path that is not a session's client socket, so
    /// the body also names the socket this app needs.
    pub(crate) other_socket: bool,
}

impl Notice {
    pub(crate) fn title(&self) -> String {
        match self.mismatch {
            VersionMismatch::DaemonOutdated { .. } => fl!("version-mismatch-daemon-title"),
            VersionMismatch::ClientOutdated { .. } => fl!(
                "version-mismatch-client-title",
                app = crate::constants::WINDOW_TITLE
            ),
        }
    }

    pub(crate) fn body(&self) -> String {
        let (place, host) = match &self.host {
            Some(host) => ("host", safe_text(host, 64)),
            None => ("local", String::new()),
        };
        // Releases before the endpoint protocol report no version to this
        // app, so only the requirement can be stated, not their age.
        let mut body = match (&self.mismatch, self.mismatch.server_version()) {
            (VersionMismatch::DaemonOutdated { .. }, Some(version)) => fl!(
                "version-mismatch-daemon-old",
                place = place,
                host = host,
                version = version,
            ),
            (VersionMismatch::DaemonOutdated { .. }, None) => fl!(
                "version-mismatch-daemon-silent",
                place = place,
                host = host,
                minimum = MIN_HERDR_VERSION,
            ),
            (VersionMismatch::ClientOutdated { .. }, Some(version)) => fl!(
                "version-mismatch-client-old",
                place = place,
                host = host,
                version = version,
            ),
            (VersionMismatch::ClientOutdated { .. }, None) => fl!(
                "version-mismatch-client-old-unknown",
                place = place,
                host = host,
            ),
        };
        if self.other_socket {
            body.push('\n');
            body.push_str(&fl!("version-mismatch-other-socket"));
        }
        body
    }
}

impl SpaceportWindow {
    /// Announces the selected endpoint's refused handshake once, when no other
    /// popup is open; retries that are refused again stay quiet.
    pub(crate) fn announce_version_mismatch(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self
            .endpoints
            .get(self.selected_endpoint)
            .and_then(|endpoint| endpoint.version_mismatch())
            .is_none()
        {
            self.version_notice_shown = false;
        } else if !self.version_notice_shown && self.menu.page.is_none() {
            self.version_notice_shown = true;
            self.show_version_mismatch(window, cx);
        }
    }

    /// Opens the notice for the selected endpoint's refused handshake.
    pub(crate) fn show_version_mismatch(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(endpoint) = self.endpoints.get(self.selected_endpoint) else {
            return;
        };
        let Some(mismatch) = endpoint.version_mismatch().cloned() else {
            return;
        };
        let host = matches!(
            endpoint.connection.target,
            ConnectTarget::Ssh { .. } | ConnectTarget::Wsl { .. }
        )
        .then(|| endpoint.label.clone());
        // A refused handshake on a path that is not a client socket is
        // likelier the wrong socket than an old daemon, so the body says so.
        let other_socket = dialled_other_socket(&endpoint.connection.target);
        if !self.open_menu(window, cx) {
            return;
        }
        self.menu.version_notice = Some(Notice {
            host,
            mismatch,
            other_socket,
        });
        self.menu.page = Some(Page::VersionMismatch);
    }

    /// The notice's primary action, also bound to Enter.
    pub(super) fn act_on_version_mismatch(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(notice) = &self.menu.version_notice else {
            return;
        };
        match notice.mismatch {
            VersionMismatch::DaemonOutdated { .. } => {
                cx.write_to_clipboard(ClipboardItem::new_string(UPDATE_COMMAND.into()));
                self.show_flash(
                    Flash::success(fl!("version-mismatch-copied", command = UPDATE_COMMAND)),
                    cx,
                );
                self.dismiss_menu(window, cx);
            }
            // The app is the side to update, and only it can start that.
            VersionMismatch::ClientOutdated { .. } => {
                self.dismiss_menu(window, cx);
                match client_update() {
                    ClientUpdate::Check => {
                        self.command(Command::CheckForUpdates, window, cx);
                    }
                    ClientUpdate::Releases => {
                        cx.open_url(crate::updates::RELEASES_PAGE);
                    }
                }
            }
        }
    }

    pub(super) fn render_version_mismatch(&self, cx: &mut Context<Self>) -> Div {
        let theme = &self.theme;
        let Some(notice) = &self.menu.version_notice else {
            return div();
        };
        let button = |id: &'static str, label: String, primary: bool| {
            div()
                .id(id)
                .debug_selector(move || id.into())
                .p(px(8.))
                .rounded(px(crate::config::corners::CONTROL))
                .when(primary, |button| button.bg(rgb(theme.active)))
                .when(!primary, |button| button.hover(|s| s.bg(rgb(theme.active))))
                .cursor_pointer()
                .child(label)
        };
        let daemon = matches!(notice.mismatch, VersionMismatch::DaemonOutdated { .. });
        let primary = if daemon {
            fl!("version-mismatch-copy")
        } else {
            client_update_label()
        };
        div()
            .debug_selector(|| "version-mismatch".into())
            .child(
                div()
                    .debug_selector(|| "version-mismatch-title".into())
                    .p(px(8.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(notice.title()),
            )
            .child(
                div()
                    .debug_selector(|| "version-mismatch-body".into())
                    .p(px(8.))
                    .child(notice.body()),
            )
            .when(daemon, |notice| {
                notice.child(
                    div()
                        .debug_selector(|| "version-mismatch-command".into())
                        .mx(px(8.))
                        .p(px(8.))
                        .rounded(px(crate::config::corners::CONTROL))
                        .bg(rgb(theme.active))
                        .text_font(&self.config.terminal)
                        .child(UPDATE_COMMAND),
                )
            })
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(8.))
                    .p(px(8.))
                    .child(
                        button("version-mismatch-action", primary, true).on_click(cx.listener(
                            |this, _, window, cx| {
                                cx.stop_propagation();
                                this.act_on_version_mismatch(window, cx);
                            },
                        )),
                    )
                    .child(
                        button(
                            "version-mismatch-dismiss",
                            fl!("version-mismatch-dismiss"),
                            false,
                        )
                        .on_click(cx.listener(|this, _, window, cx| {
                            cx.stop_propagation();
                            this.dismiss_menu(window, cx);
                        })),
                    ),
            )
    }
}
