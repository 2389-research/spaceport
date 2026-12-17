// ABOUTME: Checks what a Core group with no terminals shows in its main area.
// ABOUTME: A Core group explains itself and starts its first terminal there.
//! A Core group with no tabs has nothing to draw, so its stand-in says what
//! a Core group holds, and offers the button that starts its first Core
//! terminal. A legacy group with no tabs keeps the hint it always had.
use super::*;
use crate::{
    browser::{CoreGroupKey, Shown},
    controls::Command,
};
use spaceport_core_client::wire::Doc;
use uuid::Uuid;

/// A window showing the Core group `group`, a group of the document that
/// holds no terminal, drawn. The group's Core is observed but not joined,
/// as a window that has not reached it yet.
fn core_group_window(
    cx: &mut TestAppContext,
    group: Uuid,
) -> (Entity<SpaceportWindow>, &mut VisualTestContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_core_window);
    cx.update(|_, cx| {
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
        view.update(cx, |view, cx| {
            assert!(
                view.show_core_group(&key, cx),
                "the Core group was unavailable"
            );
            view.settle_tabs();
        });
    });
    cx.simulate_resize(size(px(1600.), px(600.)));
    for _ in 0..2 {
        draw(cx);
    }
    (view, cx)
}

#[gpui::test]
fn a_core_group_with_no_terminals_offers_the_first_one(cx: &mut TestAppContext) {
    let (view, cx) = core_group_window(cx, Uuid::from_u128(94));
    let shown = cx.update(|_, cx| {
        let view = view.read(cx);
        let [slot] = view.group_slots()[..] else {
            panic!("a Core group draws one group")
        };
        assert!(view.group_tabs(slot.id, cx).is_empty());
        view.group_shown(slot.id, cx)
    });
    assert_eq!(shown, Shown::Empty);
    assert!(cx.debug_bounds("stand-in").is_some());
    // Only a Core group with no tabs draws this button: the stand-in says
    // what a Core group holds, and the button starts its first terminal.
    let button = cx
        .debug_bounds("new-core-terminal")
        .unwrap_or_else(|| panic!("a Core group with no terminals offers no terminal to start"));
    assert!(cx.debug_bounds("flash").is_none());
    // Pressing it asks for a Core terminal, which this window has not joined
    // its group's Core to start, so the window flashes why.
    cx.simulate_click(button.center(), Modifiers::none());
    draw(cx);
    assert!(
        cx.debug_bounds("flash").is_some(),
        "pressing the Core group's button said nothing"
    );
}

#[gpui::test]
fn a_legacy_group_with_no_tabs_keeps_its_hint(cx: &mut TestAppContext) {
    let (view, cx) = shared_tabs(cx, &["a"], "tab_bar_position = 'top'");
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.command(Command::SplitEditor, window, cx);
        });
    });
    draw(cx);
    let shown = cx.update(|_, cx| {
        let view = view.read(cx);
        let [_left, right] = view.group_slots()[..] else {
            panic!("the split draws two groups")
        };
        view.group_shown(right.id, cx)
    });
    assert_eq!(shown, Shown::Empty);
    assert!(cx.debug_bounds("g1-stand-in").is_some());
    assert!(
        cx.debug_bounds("g1-new-core-terminal").is_none(),
        "a legacy group with no tabs offers a Core terminal"
    );
}
