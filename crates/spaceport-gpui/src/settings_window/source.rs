// ABOUTME: Captures the source window's appearance and connection targets for Settings.
// ABOUTME: Follows live changes without replacing the user's drafts.
//! What Settings reads of the window it was opened from.
//!
//! Settings is opened from a main window and shows facts that window owns: the
//! config, keymap and theme it started editing, Herdr's shared settings it
//! loaded, the target a new window would connect to, whether its own
//! integrations listing is in flight, and the hosts it is connected to.
//! Settings reads them here instead of through the window entity, so no page or
//! control holds that window.
//!
//! The window observes its source (`SettingsWindow::source_changed`), and that
//! callback follows the facts that keep changing. The appearance it starts from
//! does not: what Settings edits from it is its own draft, and re-reading it
//! would undo the draft under the user's hands.

use crate::SpaceportWindow;
use crate::config::{Config, Theme};
use crate::identity::{measure::Rect, state::Commit};
use spaceport_client::ConnectTarget;
use spaceport_keymap::Keymap;

/// The focused pane's identity and the room it leaves, read for the Session
/// identity page's live preview.
pub(super) struct SourceIdentity {
    /// The corner anchor's right edge, in logical pixels.
    pub(super) anchor_right: f32,
    /// The corner anchor's top edge, in logical pixels.
    pub(super) anchor_top: f32,
    /// The label, host, tab, code and art the focused pane would draw.
    pub(super) commit: Commit,
    /// Every surface that could stand in the corner, before a style's band
    /// filters them: the preview filters with the treatment it is showing.
    pub(super) reserved: Vec<Rect>,
    /// The pane's usable bounds in logical pixels.
    pub(super) usable: Rect,
}

/// One connected endpoint, as the pages that list hosts show it.
pub(super) struct SourceHost {
    /// The name the sidebar's host header shows, and the key its colour is
    /// saved under.
    pub(super) label: String,
    /// What that endpoint connects to, which names an SSH host's config file.
    pub(super) target: ConnectTarget,
}

/// The window Settings was opened from, as one value.
pub(super) struct SourceWindow {
    /// The config it was showing when Settings opened, which the editable
    /// draft starts from.
    pub(super) config: Config,
    /// The keymap that config resolved into, so a published appearance carries
    /// a settings and keymap pair that always agree.
    pub(super) keymap: Keymap,
    /// The theme it was showing when Settings opened.
    pub(super) theme: Theme,
    /// Herdr's shared settings as it had loaded them.
    pub(super) shared: Option<crate::herdr_settings::Settings>,
    /// The last observed target for "New window" once the source closes.
    pub(super) target: Option<ConnectTarget>,
    /// The local daemon that accepts shared config reloads, even when inactive.
    pub(super) local_target: Option<ConnectTarget>,
    /// Whether its own integrations listing is in flight, which fences
    /// retargeting away from it mid-listing.
    pub(super) integrations_busy: bool,
    /// The endpoints it is connected to, in window order.
    pub(super) hosts: Vec<SourceHost>,
    /// The focused pane's identity and room for the Session identity page's
    /// live preview, or none when no focused pane can hold a badge.
    pub(super) identity: Option<SourceIdentity>,
}

impl SourceWindow {
    /// Everything Settings reads of `window`, for the moment it opens.
    pub(super) fn of(window: &SpaceportWindow) -> Self {
        Self {
            config: window.config.clone(),
            keymap: window.keymap.clone(),
            theme: window.theme.clone(),
            shared: window.settings.shared.clone(),
            target: window.legacy_new_window_target(),
            local_target: local_target(window),
            integrations_busy: window.integrations.busy,
            hosts: hosts(window),
            identity: source_identity(window),
        }
    }

    /// The app's published appearance, for a Settings window whose source is
    /// gone before it opened: there is no window left to read.
    pub(super) fn from_appearance(appearance: &crate::app::InitialAppearance) -> Self {
        Self {
            config: appearance.shown.config.clone(),
            keymap: appearance.keymap.clone(),
            theme: appearance.shown.theme.clone(),
            shared: None,
            target: None,
            local_target: None,
            integrations_busy: false,
            hosts: Vec::new(),
            identity: None,
        }
    }

    /// The facts that follow `window` while Settings is open. The appearance
    /// above stays as it was when Settings opened; these are what it shows now.
    /// `identity` reads the focused pane's identity for the Session identity
    /// preview; the other pages pass false, so their source updates do not
    /// clone the identity maps or shape labels.
    pub(super) fn follow(&mut self, window: &SpaceportWindow, identity: bool) {
        self.target = window.legacy_new_window_target();
        self.local_target = local_target(window);
        self.integrations_busy = window.integrations.busy;
        self.hosts = hosts(window);
        self.identity = identity.then(|| source_identity(window)).flatten();
    }

    /// The window has closed. Nothing is listed as connected any more, and the
    /// appearance and target it left behind stay readable.
    pub(super) fn release(&mut self) {
        self.integrations_busy = false;
        self.local_target = None;
        self.hosts.clear();
        self.identity = None;
    }
}

fn local_target(window: &SpaceportWindow) -> Option<ConnectTarget> {
    window
        .endpoints
        .iter()
        .map(|endpoint| &endpoint.connection.target)
        .find(|target| !target.is_remote())
        .cloned()
}

/// The focused pane's identity for Settings' live preview, read without
/// allocating in the window's map or writing anything.
fn source_identity(window: &SpaceportWindow) -> Option<SourceIdentity> {
    let preview = window.identity_preview()?;
    Some(SourceIdentity {
        anchor_right: preview.anchor_right,
        anchor_top: preview.anchor_top,
        commit: preview.commit,
        reserved: preview.reserved,
        usable: preview.usable,
    })
}

/// The endpoints that are connected, which are the hosts a page may colour or
/// write a config file on.
fn hosts(window: &SpaceportWindow) -> Vec<SourceHost> {
    window
        .endpoints
        .iter()
        .filter(|endpoint| endpoint.live().status.is_connected())
        .map(|endpoint| SourceHost {
            label: endpoint.label.clone(),
            target: endpoint.connection.target.clone(),
        })
        .collect()
}
