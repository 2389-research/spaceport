//! Sharing: the page's rows are drawn by `spaceport-settings-window`; this
//! hands it the presence worker's peer snapshot and the window's paste field,
//! keeps the refusal the page shows, and answers what its controls report.
// i18n: migrated
use super::{PageState, SettingsWindow};
use crate::config::Config;
use crate::i18n::fl;
use crate::presence::{self, PeersView};
use crate::search_input::{Changed, SearchInput};
use crate::settings_window::Section;
use gpui::{prelude::*, *};
use spaceport_client::LocalNetworkAccess;
use spaceport_control_protocol::presence::InstanceKey;
use spaceport_settings_window::pages::sharing::{self, Claim, Lapsed, Report, Supplied, Values};

/// The macOS settings pane that holds Spaceport's Local Network switch.
#[cfg(target_os = "macos")]
const LOCAL_NETWORK_PANE: &str =
    // i18n: data
    "x-apple.systempreferences:com.apple.preference.security?Privacy_LocalNetwork";

/// The snapshot before the presence worker's first tick: sharing off, so the
/// page draws its off state and reads nothing.
fn off_view() -> PeersView {
    PeersView {
        sharing: false,
        instance: InstanceKey::from_bytes([0; 32]),
        ticket: None,
        connectivity: LocalNetworkAccess::Allowed,
        claims: Vec::new(),
        lapsed: Vec::new(),
        unreachable: 0,
        unreadable: 0,
        skipped: 0,
    }
}

/// What a ticket row shows: the endpoint id shortened, then the first address
/// it names, or the whole text when it does not parse.
pub(in crate::settings_window) fn short_ticket(text: &str) -> String {
    let Ok(address) = spaceport_constellation::parse_ticket(text) else {
        return text.to_owned();
    };
    let id = address.id.to_string();
    let mut short: String = id.chars().take(8).collect();
    short.push('…');
    match address.addrs.first() {
        Some(first) => format!("{short}@{first}"),
        None => short,
    }
}

#[cfg(test)]
#[derive(Clone)]
pub(in crate::settings_window) struct SharingIo {
    pub(in crate::settings_window) write:
        std::sync::Arc<dyn Fn(String) -> crate::Result<()> + Send + Sync>,
    pub(in crate::settings_window) load:
        std::sync::Arc<dyn Fn() -> crate::Result<super::super::Loaded> + Send + Sync>,
}

/// The Sharing page's paste field, what its last Add refused, the ticket an
/// in-flight save is writing, and the snapshot the last frame drew.
#[derive(Default)]
pub(in crate::settings_window) struct SharingSettings {
    pub(in crate::settings_window) input: Option<Entity<SearchInput>>,
    _changed: Option<Subscription>,
    /// The field's text, as its last change reported it.
    pub(in crate::settings_window) paste: String,
    /// Why the last Add was refused, in the window's words.
    pub(in crate::settings_window) refused: Option<String>,
    /// The exact ticket an in-flight save is writing.
    pub(in crate::settings_window) saving: Option<String>,
    /// The snapshot the last frame drew, so the window repaints only when the
    /// presence worker's view changes.
    shown: Option<PeersView>,
    #[cfg(test)]
    pub(in crate::settings_window) view: Option<PeersView>,
    #[cfg(test)]
    pub(in crate::settings_window) io: Option<SharingIo>,
}

impl SharingSettings {
    /// The peer snapshot the page draws: a test's own while one is set, else
    /// the app's, and the off state before the worker's first tick.
    fn peers_view(&self, cx: &App) -> PeersView {
        #[cfg(test)]
        if let Some(view) = &self.view {
            return view.clone();
        }
        presence::peers_view(cx).unwrap_or_else(off_view)
    }
}

impl SettingsWindow {
    pub(in crate::settings_window) fn render_sharing(
        &self,
        _window: &Window,
        page: &PageState<'_>,
        cx: &mut Context<Self>,
    ) -> Div {
        let view = self.sharing.peers_view(cx);
        let shown_ticket = view.ticket.as_deref().map(short_ticket);
        let claims: Vec<Claim> = view
            .claims
            .iter()
            .map(|claim| Claim {
                instance: claim.instance,
                counts: claim.counts,
                renews_in: claim.renews_in,
            })
            .collect();
        let lapsed: Vec<Lapsed> = view
            .lapsed
            .iter()
            .map(|row| Lapsed {
                instance: row.instance,
                claimed_ago: row.claimed_ago,
            })
            .collect();
        let values = Values {
            enabled: !self.persistence.quitting() && !self.persistence.closing() && !self.busy(),
            sharing: view.sharing,
            instance: view.instance,
            ticket: shown_ticket.as_deref(),
            connectivity: view.connectivity,
            claims: &claims,
            lapsed: &lapsed,
            unreachable: view.unreachable,
            refused: self.sharing.refused.as_deref(),
        };
        let field = self
            .sharing
            .input
            .clone()
            .map_or_else(|| div().into_any_element(), IntoElement::into_any_element);
        let handle = cx.entity().downgrade();
        sharing::sharing(
            page.look,
            values,
            Supplied { field },
            move |report, _, cx| {
                let _ = handle.update(cx, |this, cx| this.answer_sharing(report, cx));
            },
        )
    }

    /// Answers what one of the Sharing page's controls reported.
    pub(in crate::settings_window) fn answer_sharing(
        &mut self,
        report: Report,
        cx: &mut Context<Self>,
    ) {
        match report {
            Report::Preference(preference) => self.save_preference(preference, cx),
            // The field is the window's own entity: its change arrives here as
            // the page's Paste report. Editing again replaces the refusal of
            // the text it replaces.
            Report::Paste(text) => {
                self.sharing.paste = text;
                self.sharing.refused = None;
                cx.notify();
            }
            Report::AddPeer => self.add_peer(cx),
            Report::CopyTicket => self.copy_ticket(cx),
            Report::OpenLocalNetwork => self.open_local_network(cx),
        }
    }

    /// Creates the paste field when the Sharing page opens, then keeps its
    /// face and placeholder with the window's theme and language.
    pub(in crate::settings_window) fn open_sharing(&mut self, cx: &mut Context<Self>) {
        if self.sharing.input.is_none() {
            let input = cx.new(SearchInput::new);
            input.update(cx, |input, cx| {
                input.set_debug_selector("sharing-paste-field", cx);
                input.set_placeholder_with(
                    || crate::i18n::fl!("settings-sharing-paste-placeholder"),
                    cx,
                );
                input.set_appearance(self.config.ui.clone(), self.theme.clone(), cx);
            });
            let changed = cx.subscribe(&input, |this, input, _: &Changed, cx| {
                let text = input.read(cx).text().to_owned();
                this.answer_sharing(Report::Paste(text), cx);
            });
            self.sharing.input = Some(input);
            self.sharing._changed = Some(changed);
        }
        self.sync_sharing_field(cx);
    }

    /// Keeps the paste field's face and placeholder current, as a reload or a
    /// theme change draws it again.
    pub(in crate::settings_window) fn sync_sharing_field(&mut self, cx: &mut Context<Self>) {
        let Some(input) = self.sharing.input.clone() else {
            return;
        };
        let ui = self.config.ui.clone();
        let theme = self.theme.clone();
        input.update(cx, |input, cx| {
            input.set_placeholder_with(
                || crate::i18n::fl!("settings-sharing-paste-placeholder"),
                cx,
            );
            input.set_appearance(ui, theme, cx);
        });
    }

    /// Notifies the window when the presence worker's snapshot differs from
    /// the one the last Sharing frame drew. The config watch ticks this four
    /// times a second, so the page follows the peer poll without its own timer.
    pub(in crate::settings_window) fn refresh_sharing(&mut self, cx: &mut Context<Self>) {
        if self.section != Section::Sharing {
            return;
        }
        let view = self.sharing.peers_view(cx);
        if self.sharing.shown.as_ref() != Some(&view) {
            self.sharing.shown = Some(view);
            cx.notify();
        }
    }

    /// Validates the pasted ticket here, where a refusal costs no file read,
    /// and writes it to `share_peers` on the window's background save path.
    fn add_peer(&mut self, cx: &mut Context<Self>) {
        if self.busy() || self.persistence.quitting() || self.persistence.closing() {
            return;
        }
        let ticket = self.sharing.paste.trim().to_owned();
        if let Err(error) = spaceport_constellation::parse_ticket(&ticket) {
            self.sharing.refused = Some(fl!("settings-sharing-refused", error = error.to_string()));
            cx.notify();
            return;
        }
        self.sharing.refused = None;
        self.sharing.saving = Some(ticket.clone());
        #[cfg(test)]
        if let Some(io) = self.sharing.io.clone() {
            self.save_with(move || (io.write)(ticket), move || (io.load)(), false, cx);
            return;
        }
        self.save_native(
            move || {
                let path = Config::path()?;
                let daemon = crate::config::view_settings_path(spaceport_client::local_var);
                crate::control::add_peer_at(&path, &daemon, &ticket).map(drop)
            },
            cx,
        );
    }

    /// Puts this launch's whole ticket text on the clipboard.
    fn copy_ticket(&mut self, cx: &mut Context<Self>) {
        let Some(ticket) = self.sharing.peers_view(cx).ticket else {
            return;
        };
        cx.write_to_clipboard(ClipboardItem::new_string(ticket));
    }

    /// Opens the system's Local Network settings, where macOS decides whether
    /// Spaceport may reach the local network. Spawned off the UI thread, as
    /// every process this window starts is.
    fn open_local_network(&mut self, cx: &mut Context<Self>) {
        #[cfg(target_os = "macos")]
        {
            cx.background_executor()
                .spawn(async move {
                    let mut command = spaceport_client::new_command("open");
                    command.arg(LOCAL_NETWORK_PANE);
                    if let Err(error) = command.status() {
                        tracing::warn!("Unable to open Local Network settings: {error}");
                    }
                })
                .detach();
        }
        #[cfg(not(target_os = "macos"))]
        let _ = cx;
    }

    /// A completed save acknowledges only the ticket it wrote: waiting for
    /// this one keeps a newer edit as a draft and a refusal beside the field.
    pub(in crate::settings_window) fn finish_sharing_save(
        &mut self,
        refused: Option<String>,
        cx: &mut Context<Self>,
    ) {
        let Some(submitted) = self.sharing.saving.take() else {
            return;
        };
        match refused {
            Some(error) => {
                self.sharing.refused = Some(fl!("settings-sharing-refused", error = error))
            }
            None => {
                self.sharing.refused = None;
                if self.sharing.paste == submitted {
                    self.sharing.paste.clear();
                    if let Some(input) = self.sharing.input.clone() {
                        input.update(cx, |input, cx| input.clear(cx));
                    }
                }
            }
        }
        cx.notify();
    }
}
