#![allow(clippy::unwrap_used)]
mod version_guidance;
mod wrong_socket;

use super::{
    Page, VersionNotice,
    version_mismatch::{
        ClientUpdate, UPDATE_COMMAND, client_update, client_update_label, dialled_other_socket,
    },
};
use crate::{
    i18n::{Localize, fl},
    sidebar::layout_tests::{fixture_window, full_draw},
};
use spaceport_client::VersionMismatch;

fn outdated(version: Option<&str>) -> VersionMismatch {
    VersionMismatch::DaemonOutdated {
        server_version: version.map(Into::into),
    }
}

/// A message without the isolation marks Fluent puts around each placeable.
fn plain(text: String) -> String {
    text.replace(['\u{2068}', '\u{2069}'], "")
}

#[test]
fn notice_names_the_side_to_update_and_where() {
    let local = VersionNotice {
        host: None,
        mismatch: outdated(Some("0.8.2")),
        other_socket: false,
    };
    assert_eq!(local.title(), "Herdr needs an update");
    assert_eq!(
        plain(local.body()),
        "The Herdr daemon on this device (version 0.8.2) is too old for this app. Run this command in a terminal; the app reconnects once the updated daemon is running."
    );

    let remote = VersionNotice {
        host: Some("build box".into()),
        mismatch: outdated(None),
        other_socket: false,
    };
    assert_eq!(
        plain(remote.body()),
        "The Herdr daemon on build box did not answer this app's handshake. This app needs Herdr 0.9.0 or newer. Run this command on build box; the app reconnects once the updated daemon is running."
    );

    let newer = VersionNotice {
        host: Some("build box".into()),
        mismatch: VersionMismatch::ClientOutdated {
            server_version: Some("2.0.0".into()),
        },
        other_socket: false,
    };
    assert_eq!(plain(newer.title()), "Spaceport needs an update");
    assert_eq!(
        plain(newer.body()),
        "The Herdr daemon on build box (version 2.0.0) is newer than this app supports. Update this app to connect."
    );
}

#[gpui::test]
fn a_refused_handshake_is_announced_once_and_copies_the_command(cx: &mut gpui::TestAppContext) {
    let (view, cx) = cx.add_window_view(fixture_window);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            // Nothing to announce for an endpoint that was never refused.
            view.announce_version_mismatch(window, cx);
            assert_eq!(view.menu.page, None);
            let selected = view.selected_endpoint;
            view.endpoints[selected].set_version_mismatch_for_test(Some(outdated(Some("0.8.2"))));
            view.announce_version_mismatch(window, cx);
            assert_eq!(view.menu.page, Some(Page::VersionMismatch));
            assert_eq!(
                view.menu.version_notice.as_ref().map(|n| &n.mismatch),
                Some(&outdated(Some("0.8.2")))
            );
        });
        full_draw(window, cx).clear(cx);
    });
    for selector in [
        "version-mismatch-title",
        "version-mismatch-body",
        "version-mismatch-command",
        "version-mismatch-action",
        "version-mismatch-dismiss",
    ] {
        assert!(cx.debug_bounds(selector).is_some(), "missing {selector}");
    }
    cx.simulate_keystrokes("enter");
    cx.update(|window, cx| {
        assert_eq!(
            cx.read_from_clipboard().and_then(|item| item.text()),
            Some(UPDATE_COMMAND.into())
        );
        view.update(cx, |view, cx| {
            assert_eq!(view.menu.page, None);
            assert_eq!(view.menu.version_notice, None);
            // Retries refused again do not reopen it.
            view.announce_version_mismatch(window, cx);
            assert_eq!(view.menu.page, None);
            // An accepted handshake rearms it for a later refusal.
            let selected = view.selected_endpoint;
            view.endpoints[selected].set_version_mismatch_for_test(None);
            view.announce_version_mismatch(window, cx);
            view.endpoints[selected].set_version_mismatch_for_test(Some(outdated(None)));
            view.announce_version_mismatch(window, cx);
            assert_eq!(view.menu.page, Some(Page::VersionMismatch));
        });
    });
}

/// The app is the side to update, so the notice's primary action is the one
/// this platform can reach: Sparkle's check on macOS, the releases page
/// where no in-app updater exists.
#[test]
fn the_client_update_action_follows_the_platform() {
    if cfg!(target_os = "macos") {
        assert_eq!(client_update(), ClientUpdate::Check);
        assert_eq!(client_update_label(), fl!("commands-check-for-updates"));
    } else {
        assert_eq!(client_update(), ClientUpdate::Releases);
        assert_eq!(client_update_label(), fl!("version-mismatch-open-releases"));
    }
}

#[gpui::test]
fn a_newer_daemon_offers_the_update_this_platform_can_run(cx: &mut gpui::TestAppContext) {
    let (view, cx) = cx.add_window_view(fixture_window);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            let selected = view.selected_endpoint;
            view.endpoints[selected].set_version_mismatch_for_test(Some(
                VersionMismatch::ClientOutdated {
                    server_version: Some("2.0.0".into()),
                },
            ));
            view.announce_version_mismatch(window, cx);
        });
        full_draw(window, cx).clear(cx);
    });
    // Nothing to copy: this side's Herdr is fine, the app is old.
    assert!(cx.debug_bounds("version-mismatch-command").is_none());
    assert!(cx.debug_bounds("version-mismatch-action").is_some());
    cx.simulate_keystrokes("enter");
    cx.update(|_, cx| {
        assert_eq!(view.read(cx).menu.page, None);
        // macOS ran the update command, and this build has no Sparkle to run.
        // The other platforms opened the releases page instead and said nothing.
        if cfg!(target_os = "macos") {
            assert_eq!(
                view.read(cx)
                    .notices
                    .text()
                    .map(|text| plain(text.to_owned())),
                Some(plain(crate::updates::Error::Unsupported.localize()))
            );
        }
    });
}
