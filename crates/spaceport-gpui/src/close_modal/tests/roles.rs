//! Checks the confirmation's two buttons reach a screen reader as buttons,
//! named by the words they draw, so a listener can tell them apart and use one.
use super::*;
use crate::sidebar::layout_tests::{fixture_window, full_draw};
use std::sync::Arc;

/// The last frame's accessibility tree, from a window showing `w1:t1`'s
/// confirmation.
fn a11y_tree(cx: &mut TestAppContext) -> String {
    let (_view, cx) = cx.add_window_view(|window, cx| {
        let mut view = fixture_window(window, cx);
        let snapshot: ClientShellSnapshot = serde_json::from_str(include_str!(
            "../../../../spaceport-protocol/tests/fixtures/endpoint-snapshot-v1.json"
        ))
        .unwrap();
        view.menu.close = CloseConfirmation::capture_tab(&snapshot, "w1:t1");
        view.menu.page = Some(Page::ConfirmClose);
        view.live.snapshot = Some(Arc::new(snapshot));
        view
    });
    cx.simulate_accessibility_activation();
    cx.update(|window, cx| {
        full_draw(window, cx).clear(cx);
    });
    cx.update(|window, _| window.debug_a11y_tree_json())
        .unwrap_or_else(|| panic!("accessibility was not activated"))
}

/// One node of `tree`, from its `accesskit_id` to the next node's.
fn nodes(tree: &str) -> impl Iterator<Item = &str> {
    tree.split("\"accesskit_id\": \"").skip(1)
}

/// The one node drawn for the element with debug id `id`.
fn element<'a>(tree: &'a str, id: &str) -> &'a str {
    let id = format!("\"element_id\": \"Name(\\\"{id}\\\")\"");
    let found = nodes(tree)
        .filter(|node| node.contains(&id))
        .collect::<Vec<_>>();
    assert_eq!(found.len(), 1, "{id} is drawn {} times", found.len());
    found[0]
}

/// Each button is a Button named by its own words, so pressing it is a
/// choice a listener can make rather than an unnamed click target.
#[gpui::test]
fn the_confirm_and_cancel_buttons_are_named_buttons(cx: &mut TestAppContext) {
    let tree = a11y_tree(cx);
    for (id, label) in [
        ("close-cancel", fl!("close-modal-cancel")),
        ("close-confirm", fl!("close-modal-close-tab")),
    ] {
        let button = element(&tree, id);
        assert!(
            button.contains("\"role\": \"Button\""),
            "{id} is a button: {button}"
        );
        let name = format!("\"label\": \"{label}\"");
        assert!(button.contains(&name), "{id} is named {label}: {button}");
    }
}
