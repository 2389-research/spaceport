// ABOUTME: Checks when the sidebar draws the Core groups section at all.
// ABOUTME: A Core it cannot reach and knows no groups from leaves no section.
use super::*;

/// A Core-enabled fixture's sidebar, drawn tall enough to paint the section
/// at the foot of the spaces list.
fn draw(cx: &mut gpui::VisualTestContext) {
    cx.simulate_resize(size(px(900.), px(1400.)));
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
}

#[gpui::test]
fn an_unreached_core_with_no_groups_draws_no_section(cx: &mut gpui::TestAppContext) {
    let (view, cx) = cx.add_window_view(fixture_core_window);
    draw(cx);
    assert!(
        cx.debug_bounds("core-workspaces").is_none(),
        "a Core nobody has reached has no groups to list"
    );
    // What the issue saw: Core unreachable, and its failure line forbidden
    // from standing in for a section with nothing in it.
    view.update(cx, |view, cx| {
        view.core_terminals
            .hub
            .set_unavailable_for_test(crate::core_terminals::Error::NotInstalled);
        cx.notify();
    });
    draw(cx);
    assert!(cx.debug_bounds("core-workspaces").is_none());
    assert!(cx.debug_bounds("core-workspace-status").is_none());
    assert!(cx.debug_bounds("core-workspace-new").is_none());
}

#[gpui::test]
fn a_core_being_joined_draws_the_section_while_it_loads(cx: &mut gpui::TestAppContext) {
    let (view, cx) = cx.add_window_view(fixture_core_window);
    view.update(cx, |view, cx| {
        view.core_terminals.hub.set_connecting_for_test();
        cx.notify();
    });
    draw(cx);
    assert!(cx.debug_bounds("core-workspaces").is_some());
    assert!(cx.debug_bounds("core-workspace-status").is_some());
}

#[gpui::test]
fn a_known_group_draws_the_section(cx: &mut gpui::TestAppContext) {
    let (_, cx) = cx.add_window_view(fixture_core_window);
    let group = uuid::Uuid::from_u128(71);
    cx.update(|_, cx| fixture_core_groups(cx, serde_json::json!([{"id": group, "label": "One"}])));
    draw(cx);
    assert!(cx.debug_bounds("core-workspaces").is_some());
    assert!(cx.debug_bounds("core-workspace-new").is_some());
    assert!(
        cx.debug_bounds(format!("core-workspace-select-{group}").leak())
            .is_some(),
        "a known group is listed"
    );
}

#[gpui::test]
fn a_connected_core_with_no_groups_still_draws_the_section(cx: &mut gpui::TestAppContext) {
    let (_, cx) = cx.add_window_view(fixture_core_window);
    cx.update(|_, cx| fixture_core_groups(cx, serde_json::json!([])));
    draw(cx);
    assert!(cx.debug_bounds("core-workspaces").is_some());
    assert!(cx.debug_bounds("core-workspace-new").is_some());
    assert!(cx.debug_bounds("core-workspace-status").is_none());
}

#[gpui::test]
fn the_sidebar_setting_hides_the_section(cx: &mut gpui::TestAppContext) {
    let (view, cx) = cx.add_window_view(fixture_core_window);
    let group = uuid::Uuid::from_u128(71);
    cx.update(|_, cx| fixture_core_groups(cx, serde_json::json!([{"id": group, "label": "One"}])));
    for shown in [true, false, true] {
        view.update(cx, |view, cx| {
            view.config.show_core_groups = shown;
            cx.notify();
        });
        draw(cx);
        assert_eq!(
            cx.debug_bounds("core-workspaces").is_some(),
            shown,
            "show_core_groups = {shown}"
        );
        assert_eq!(
            cx.debug_bounds(format!("core-workspace-select-{group}").leak())
                .is_some(),
            shown,
            "show_core_groups = {shown}"
        );
    }
}
