// ABOUTME: Verifies Core-only windows and peer Legacy windows never panic on empty endpoints.
// ABOUTME: Covers menus, commands, tab cards, follow_focus, and non-blocking focus fences.
use super::*;
use crate::{
    controls::Command,
    endpoint::Step,
    sidebar::layout_tests::fixture_core_window,
    window::{MockPeer, Refusal},
};
use spaceport_client::protocol::SemanticNotificationKind;
use std::time::Instant;

#[gpui::test]
fn core_only_window_handles_menus_commands_and_tab_cards_without_endpoints(
    cx: &mut gpui::TestAppContext,
) {
    let (view, cx) = cx.add_window_view(|window, cx| {
        let mut view = fixture_core_window(window, cx);
        view.endpoints.clear();
        view.live.snapshot = None;
        view
    });
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            assert!(view.endpoints.is_empty());
            assert_eq!(view.device_setup_unavailable(), None);
            assert!(view.open_menu(window, cx));
            assert!(view.menu_target_current());
            view.reload_daemon_config();
            view.dismiss_menu(window, cx);

            assert_eq!(
                view.run_command(Command::Reconnect, window, cx),
                Err(Refusal::NotConnected)
            );
            assert_eq!(view.run_command(Command::Detach, window, cx), Ok(()));
            assert_eq!(
                view.run_command(Command::SplitRight, window, cx),
                Err(Refusal::NotConnected)
            );

            view.open_sessions(gpui::point(gpui::px(8.), gpui::px(8.)), window, cx);
            view.dismiss_menu(window, cx);
            view.show_tab_panes(window, cx);
            view.poll_tab_card(Instant::now(), window, cx);
            view.follow_focus(view.window_id, Instant::now(), cx);
            view.show_toast_preview(SemanticNotificationKind::NeedsAttention, cx);
            view.show_system_notification_preview(window, cx);
            assert!(!view.can_travel(Step::Back));
            view.travel(Step::Back, window, cx);
            view.fence_focus_change(None);
        });
    });
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
}

#[gpui::test]
fn legacy_window_follow_focus_ignores_peer_core_only_window(cx: &mut gpui::TestAppContext) {
    let (core_view, _) = cx.add_window_view(|window, cx| {
        let mut view = fixture_core_window(window, cx);
        view.endpoints.clear();
        view.live.snapshot = None;
        view
    });
    let (legacy_view, legacy_cx) = cx.add_window_view(|window, cx| {
        let mut view = fixture_window(window, cx);
        let mut homelab = crate::endpoint::Endpoint::new(
            "ssh:homelab".into(),
            "Homelab".into(),
            spaceport_client::ConnectTarget::Ssh {
                target: "me@homelab".into(),
                session: "default".into(),
            },
            true,
        );
        homelab.never_connect();
        view.endpoints.push(homelab);
        view
    });
    let deliver = |view: &SpaceportWindow, tab: &str, revision: u64| {
        let mut snap = snapshot(1);
        snap.focused_tab_id = Some(tab.into());
        snap.revision = revision;
        view.endpoints[1].connection.inbox.lock().unwrap().apply(
            spaceport_client::ClientEvent::Snapshot(Arc::new(snap)),
            crate::state::describe,
            crate::state::localize,
        );
    };
    legacy_cx.update(|window, cx| {
        assert!(core_view.read(cx).endpoints.is_empty());
        legacy_view.update(cx, |view, cx| {
            deliver(view, "t0", 1);
            view.tick(window, cx);
            assert_eq!(view.selected_endpoint, 0);
            deliver(view, "t1", 2);
            view.tick(window, cx);
            assert_eq!(view.selected_endpoint, 1);
        });
    });
}

#[gpui::test]
fn fence_focus_change_never_blocks_and_preserves_drained_dialog_response(
    cx: &mut gpui::TestAppContext,
) {
    let peer = MockPeer::advertising(&[]);
    let (view, cx) = cx.add_window_view(|window, cx| {
        let mut view = fixture_window(window, cx);
        peer.prepare(&mut view, cx);
        view.live.supports_surface = true;
        view
    });
    let inbox = view.read_with(cx, |view, _| view.endpoints[0].connection.inbox.clone());
    // Holding the inbox mutex must never block the UI thread; instead the
    // window fences its local copy in Retry so the next poll queues it.
    let held = inbox.lock().unwrap();
    cx.update(|_, cx| {
        view.update(cx, |view, _| {
            view.fence_focus_change(None);
            assert!(matches!(
                view.live.activation,
                crate::state::activation::Fence::Retry { .. }
            ));
            assert!(view.live.surface.is_none());
        });
    });
    drop(held);

    // When the inbox is free, cloning it back into `self.live` must not drop a
    // one-shot `dialog_response` already drained by `take_update`.
    let drained = Some((
        "dlg-1".to_owned(),
        Some(Ok(serde_json::json!({"ok": true}))),
    ));
    inbox.lock().unwrap().dialog_response = Some(("dlg-1".to_owned(), None));
    cx.update(|_, cx| {
        view.update(cx, |view, _| {
            view.live.dialog_response = drained.clone();
            view.fence_focus_change(None);
            assert_eq!(
                view.live.dialog_response.as_ref().map(|(id, res)| (
                    id.as_str(),
                    res.as_ref().and_then(|r| r.as_ref().ok()).cloned()
                )),
                Some(("dlg-1", Some(serde_json::json!({"ok": true}))))
            );
        });
    });
}
