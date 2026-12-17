// ABOUTME: Checks a Core group's strip against the session shown before it.
// ABOUTME: Keeps the previous workspace's Herdr tabs out of a Core group.
//! A Core group is a workspace of its own, so its strip lists the group's
//! tabs only. The Herdr tabs of the session the window showed before stay
//! out, even while that session's snapshot is still the window's newest.
use super::*;
use crate::browser::{CoreGroupKey, Store};
use spaceport_core_client::wire::Doc;
use uuid::Uuid;

/// A debug selector for one frame, named as the strip names it.
fn leak(selector: &str) -> &'static str {
    Box::leak(selector.to_owned().into_boxed_str())
}

/// A Core group holding one Core terminal, shown in a window whose legacy
/// session still reports two Herdr tabs of the workspace it had in front.
#[gpui::test]
fn a_core_group_strip_lists_no_tab_of_the_session_before_it(cx: &mut TestAppContext) {
    let group = Uuid::from_u128(91);
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_core_window);
    let tab = cx.update(|window, cx| {
        crate::core_terminals::set_document_for_test_as(
            cx,
            "hub-a",
            Doc {
                value: serde_json::json!({"schema_version": 1, "workspaces": [
                    {"id": group, "label": "Core group"}
                ]}),
                version: 3,
            },
        );
        let key = CoreGroupKey::new("hub-a", None, "spaceport", group).unwrap();
        let tab = Store::update(cx, |store| store.open_core(&key, None)).unwrap();
        view.update(cx, |view, cx| {
            assert!(view.show_core_group(&key, cx));
            // The session the window showed before the group is still
            // connected, as the Herdr 1 daemon is while the app runs, with
            // its workspace and tab in front.
            let mut before = crate::sidebar::layout_tests::snapshot(1);
            before.focused_workspace_id = Some("w0".into());
            before.focused_tab_id = Some("t0".into());
            view.live.snapshot = Some(Arc::new(before));
            view.show_browser_tab(tab, window, cx);
            view.settle_tabs();
        });
        tab
    });
    cx.simulate_resize(size(px(1600.), px(600.)));
    for _ in 0..2 {
        draw(cx);
    }
    assert!(
        cx.debug_bounds(leak(&format!("browser-tab-{tab}")))
            .is_some(),
        "the Core group's own tab is not drawn"
    );
    for herdr in ["tab-t0", "tab-t1"] {
        assert!(
            cx.debug_bounds(herdr).is_none(),
            "{herdr} is the previous session's tab, drawn in the Core group"
        );
    }
}
