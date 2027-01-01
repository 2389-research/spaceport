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
            assert!(!view.selected_is_remote());
            assert!(!view.accepts_remote_images());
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

#[gpui::test]
fn deferred_focus_fence_polls_and_sends_barrier_across_active_inbox_states(
    cx: &mut gpui::TestAppContext,
) {
    use crate::navigation::NavigationTarget;
    use crate::state::activation::{Fence, SurfaceActivation, Transition};

    let cases: [(&str, fn(&str) -> Fence, bool); 6] = [
        ("open", |_| Fence::Open, false),
        ("open-with-update", |_| Fence::Open, true),
        (
            "ready-active",
            |boot| {
                Fence::for_test(
                    SurfaceActivation {
                        request: "prev-ready".into(),
                        boot: boot.into(),
                        focus: None,
                        active: true,
                    },
                    Some(1),
                )
            },
            true,
        ),
        (
            "acknowledged-active",
            |boot| {
                Fence::for_test(
                    SurfaceActivation {
                        request: "prev-ack".into(),
                        boot: boot.into(),
                        focus: Some(NavigationTarget::Pane("p0".into())),
                        active: true,
                    },
                    Some(1),
                )
            },
            false,
        ),
        (
            "acknowledged-active-with-update",
            |boot| {
                Fence::for_test(
                    SurfaceActivation {
                        request: "prev-ack-dirty".into(),
                        boot: boot.into(),
                        focus: Some(NavigationTarget::Pane("p0".into())),
                        active: true,
                    },
                    Some(1),
                )
            },
            true,
        ),
        (
            "sent-active-with-update",
            |boot| {
                Fence::for_test(
                    SurfaceActivation {
                        request: "prev-sent".into(),
                        boot: boot.into(),
                        focus: Some(NavigationTarget::Pane("p0".into())),
                        active: true,
                    },
                    None,
                )
            },
            true,
        ),
    ];

    for (label, initial_fence, dirty_update) in cases {
        let peer = MockPeer::advertising(&[]);
        let (view, cx) = cx.add_window_view(|window, cx| {
            let mut view = fixture_window(window, cx);
            peer.prepare(&mut view, cx);
            view.live.supports_surface = true;
            view.endpoints[0].request_surface_for_test();
            *view.endpoints[0].live_mut() = view.live.clone();
            *view.endpoints[0].connection.inbox.lock().unwrap() = view.live.clone();
            view
        });
        let (inbox, boot) = view.read_with(cx, |view, _| {
            (
                view.endpoints[0].connection.inbox.clone(),
                view.live.snapshot.as_ref().unwrap().boot_id.clone(),
            )
        });
        let target = NavigationTarget::Pane("p1".into());
        {
            let mut state = inbox.lock().unwrap();
            state.activation = initial_fence(&boot);
            state.dirty = dirty_update;
            // Contend the inbox lock so `fence_focus_change` defers to Retry.
            cx.update(|_, cx| {
                view.update(cx, |view, _| {
                    view.fence_focus_change(Some(target.clone()));
                    assert!(
                        matches!(view.live.activation, Fence::Retry { .. }),
                        "{label}: expected deferred Retry"
                    );
                });
            });
        }
        // Now the inbox lock is released; polling must preserve the deferred
        // retry across any pre-fence update and queue the fresh Sent barrier.
        cx.update(|_, cx| {
            view.update(cx, |view, cx| {
                view.poll_endpoints(cx);
                match &view.live.activation {
                    Fence::Sent { request, .. } => {
                        assert!(request.active, "{label}: expected active barrier");
                        assert_eq!(request.boot, boot, "{label}: boot mismatch");
                        assert_eq!(
                            request.focus.as_ref(),
                            Some(&target),
                            "{label}: focus target dropped"
                        );
                    }
                    other => panic!("{label}: expected Sent barrier after poll, got {other:?}"),
                }
            });
        });
        let inbox_fence = inbox.lock().unwrap().activation.clone();
        assert!(
            matches!(inbox_fence, Fence::Sent { ref request, .. } if request.focus.as_ref() == Some(&target)),
            "{label}: inbox did not record Sent barrier: {inbox_fence:?}"
        );
    }

    // A Failed or inactive Acknowledged inbox state must NOT be overwritten by
    // a deferred Retry.
    let peer = MockPeer::advertising(&[]);
    let (view, cx) = cx.add_window_view(|window, cx| {
        let mut view = fixture_window(window, cx);
        peer.prepare(&mut view, cx);
        view.live.supports_surface = true;
        view
    });
    let (inbox, boot) = view.read_with(cx, |view, _| {
        (
            view.endpoints[0].connection.inbox.clone(),
            view.live.snapshot.as_ref().unwrap().boot_id.clone(),
        )
    });
    let inactive_ack = Fence::for_test(
        SurfaceActivation {
            request: "release-1".into(),
            boot: boot.clone(),
            focus: Some(NavigationTarget::Pane("p0".into())),
            active: false,
        },
        Some(1),
    );
    {
        let mut state = inbox.lock().unwrap();
        state.activation = inactive_ack.clone();
        state.dirty = true;
        cx.update(|_, cx| {
            view.update(cx, |view, _| {
                view.fence_focus_change(Some(NavigationTarget::Pane("p1".into())));
            });
        });
    }
    cx.update(|_, cx| {
        view.update(cx, |view, cx| {
            view.poll_endpoints(cx);
            assert!(
                matches!(
                    &view.live.activation,
                    Fence::Acknowledged { request, .. } if !request.active
                ),
                "inactive Acknowledged release should not be overwritten: {:?}",
                view.live.activation
            );
        });
    });

    let mut failed = Fence::for_test(
        SurfaceActivation {
            request: "bad-1".into(),
            boot,
            focus: None,
            active: true,
        },
        None,
    );
    failed.transition(Transition::Rejected("bad-1"));
    {
        let mut state = inbox.lock().unwrap();
        state.activation = failed;
        state.dirty = true;
        cx.update(|_, cx| {
            view.update(cx, |view, _| {
                view.fence_focus_change(Some(NavigationTarget::Pane("p2".into())));
            });
        });
    }
    cx.update(|_, cx| {
        view.update(cx, |view, cx| {
            view.poll_endpoints(cx);
            assert!(
                !matches!(
                    &view.live.activation,
                    Fence::Sent { request, .. }
                        if request.focus == Some(NavigationTarget::Pane("p2".into()))
                ),
                "Failed activation must not be overwritten by deferred retry: {:?}",
                view.live.activation
            );
        });
    });
}
