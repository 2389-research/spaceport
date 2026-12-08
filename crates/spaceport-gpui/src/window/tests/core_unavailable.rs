// ABOUTME: Checks core unavailable behavior with isolated application fixtures.
// ABOUTME: Makes Core opt-in explicit while preserving retained behavior checks.
use crate::{
    i18n::leak_tests::{draw, under_en_xa},
    state::ConnectionStatus,
};

#[test]
fn missing_legacy_daemon_does_not_show_herdr_install_in_status() {
    under_en_xa("Core fallback status", |cx, recorder| {
        let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_core_window);
        view.update(cx, |view, cx| {
            view.live.status = ConnectionStatus::Disconnected;
            view.live.missing_installation = true;
            view.live.notices.show(
                crate::notice::Cause::Connection,
                "Herdr is not installed: missing. Install Herdr and use Terminal > Reconnect."
                    .into(),
            );
            cx.notify();
        });
        draw(cx);
        let shown = recorder.take();
        assert!(
            !shown.iter().any(|line| line.contains("Install Herdr")),
            "legacy install instruction reached the window: {shown:?}"
        );
    });
}

#[test]
fn connecting_and_unavailable_core_show_the_same_guidance() {
    for unavailable in [false, true] {
        under_en_xa("Core not connected status", |cx, recorder| {
            let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_core_window);
            view.update(cx, |view, cx| {
                view.live.status = ConnectionStatus::Disconnected;
                view.live.missing_installation = true;
                if unavailable {
                    view.core_terminals
                        .hub
                        .set_unavailable_for_test(crate::core_terminals::Error::NotInstalled);
                } else {
                    view.core_terminals.hub.set_connecting_for_test();
                }
                cx.notify();
            });
            draw(cx);
            let expected = crate::i18n::fl!("status-bar-core-not-connected");
            let shown = recorder.take();
            assert!(
                shown.iter().any(|line| line.contains(&expected)),
                "Core guidance missing from the window: {shown:?}"
            );
        });
    }
}

#[test]
fn a_too_old_core_names_its_version_in_the_core_pane() {
    use crate::browser::{CoreGroupKey, Store};
    use spaceport_core_client::{Error as CoreError, hello::Mismatch, wire::Doc};

    let group = uuid::Uuid::from_u128(42);
    under_en_xa("too-old Core pane", move |cx, recorder| {
        // The join a handshake refuses, as the hub holds it.
        let error = crate::core_terminals::Error::Core(CoreError::Compat(Mismatch::TooOld {
            have: "0.1.12".into(),
        }));
        let expected = error.to_string();
        let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_core_window);
        cx.update(|window, cx| {
            crate::core_terminals::set_document_for_test_as(cx, "fixture-core", Doc {
                value: serde_json::json!({"schema_version":1,"workspaces":[{"id":group,"label":"Core"}]}),
                version: 1,
            });
            let key = CoreGroupKey::new("fixture-core", None, "spaceport", group).unwrap();
            let tab = Store::update(cx, |store| store.open_core(&key, None)).unwrap();
            view.update(cx, |view, cx| {
                assert!(view.show_core_group(&key, cx));
                view.core_terminals.hub.set_unavailable_for_test(error);
                view.show_browser_tab(tab, window, cx);
            });
        });
        draw(cx);
        assert!(cx.debug_bounds("core-terminal-placeholder").is_some());
        let shown = recorder.take();
        assert!(
            shown.iter().any(|line| line.contains(&expected)),
            "the pane did not name the too-old Core: {shown:?}"
        );
    });
}

#[test]
fn ready_core_status_names_only_the_terminal_fallback() {
    assert_eq!(
        super::super::status_bar::core_fallback_status(true),
        "Herdr 2 connected (terminal fallback)"
    );
}
