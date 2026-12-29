//! Checks the close dialog's keyboard walk and what a screen reader hears:
//! Tab reaches the checkbox with its ring while Cancel stays the default, the
//! arrows walk the same stops, and the warning is the dialog's description.
use super::*;
use crate::sidebar::layout_tests::{fixture_window, full_draw};
use std::sync::Arc;

fn snapshot() -> ClientShellSnapshot {
    serde_json::from_str(include_str!(
        "../../../../spaceport-protocol/tests/fixtures/endpoint-snapshot-v1.json"
    ))
    .unwrap()
}

fn fixture(cx: &mut TestAppContext) -> (Entity<SpaceportWindow>, &mut VisualTestContext) {
    cx.add_window_view(|window, cx| {
        let mut view = fixture_window(window, cx);
        view.live.snapshot = Some(Arc::new(snapshot()));
        view
    })
}

fn key(typed: &'static str) -> KeyDownEvent {
    KeyDownEvent {
        keystroke: Keystroke::parse(typed).unwrap(),
        is_held: false,
        prefer_character_input: false,
    }
}

fn focused(view: &SpaceportWindow) -> CloseStop {
    view.menu.close.as_ref().unwrap().focused()
}

/// The last frame's accessibility tree, drawn with accessibility on.
fn a11y_tree(cx: &mut VisualTestContext) -> Value {
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    let raw = cx
        .update(|window, _| window.debug_a11y_tree_json())
        .unwrap_or_else(|| panic!("accessibility was not activated"));
    serde_json::from_str(&raw).unwrap()
}

/// The node of `tree` the dialog's overlay draws.
fn overlay_node(tree: &Value) -> &Value {
    tree["nodes"]
        .as_object()
        .unwrap_or_else(|| panic!("the tree holds nodes"))
        .values()
        .find(|node| node["element_id"] == "Name(\"menu-overlay\")")
        .unwrap_or_else(|| panic!("the dialog overlay is in the tree"))
}

/// The warning line's node in `tree`.
fn warning_node(tree: &Value) -> &Value {
    tree["nodes"]
        .as_object()
        .unwrap_or_else(|| panic!("the tree holds nodes"))
        .values()
        .find(|node| node["element_id"] == "Name(\"close-interrupts\")")
        .unwrap_or_else(|| panic!("the warning line is in the tree"))
}

/// The node of `tree` the keyboard holds as the active descendant.
fn active_node(tree: &Value) -> &Value {
    let id = tree["active_descendant_focus"]
        .as_str()
        .unwrap_or_else(|| panic!("the dialog's stop is announced: {tree}"));
    &tree["nodes"][id]
}

#[gpui::test]
fn tab_reaches_the_ringed_checkbox_while_cancel_stays_the_default(cx: &mut TestAppContext) {
    let (view, cx) = fixture(cx);
    cx.simulate_accessibility_activation();
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.open_close_confirmation(Command::ClosePane, window, cx);
            assert_eq!(focused(view), CloseStop::Cancel);
            // The ring the chrome draws is on the stop the keyboard holds and
            // on no other stop.
            let ring = spaceport_widgets::focus::ring(&view.theme);
            let mut cancel = view.close_cancel_stop(true, cx);
            assert_eq!(
                cancel.style().box_shadow,
                Some(ring.clone()),
                "Cancel is focused"
            );
            let mut confirm = view.close_confirm_stop("Close".into(), false, cx);
            assert!(confirm.style().box_shadow.is_none(), "Close is not");
            let mut checkbox =
                view.close_only_when_busy_stop("Ask only when busy".into(), false, true, cx);
            assert_eq!(checkbox.style().box_shadow, Some(ring), "the checkbox is");
            let mut plain =
                view.close_only_when_busy_stop("Ask only when busy".into(), false, false, cx);
            assert!(plain.style().box_shadow.is_none(), "and plain otherwise");
            // Tab moves the keyboard from Cancel to the checkbox.
            view.close_confirmation_key(&key("tab"), window, cx);
            assert_eq!(focused(view), CloseStop::OnlyWhenBusy);
        });
    });
    let tree = a11y_tree(cx);
    let overlay = overlay_node(&tree);
    assert_eq!(overlay["aria"]["role"], "Dialog");
    assert_eq!(
        active_node(&tree)["element_id"],
        "Name(\"close-only-when-busy\")",
        "a screen reader hears the checkbox as the focused stop"
    );
    // Enter on the checkbox keeps Cancel's safe answer rather than closing.
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.close_confirmation_key(&key("enter"), window, cx);
            assert!(view.menu.page.is_none(), "the dialog is gone");
            assert_eq!(view.live.snapshot.as_ref().unwrap().panes.len(), 1);
        });
    });
}

#[gpui::test]
fn enter_on_cancel_cancels_and_the_stops_walk_both_ways(cx: &mut TestAppContext) {
    let (view, cx) = fixture(cx);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.open_close_confirmation(Command::ClosePane, window, cx);
            assert_eq!(focused(view), CloseStop::Cancel);
            // Enter without moving takes the default, Cancel, and closes
            // nothing.
            view.close_confirmation_key(&key("enter"), window, cx);
            assert!(view.menu.page.is_none());
            assert_eq!(view.live.snapshot.as_ref().unwrap().panes.len(), 1);

            // The pane's dialog has three stops: Cancel, the checkbox, Close.
            view.open_close_confirmation(Command::ClosePane, window, cx);
            assert_eq!(focused(view), CloseStop::Cancel);
            view.close_confirmation_key(&key("shift-tab"), window, cx);
            assert_eq!(focused(view), CloseStop::Confirm, "Shift-Tab wraps back");
            view.close_confirmation_key(&key("left"), window, cx);
            assert_eq!(focused(view), CloseStop::OnlyWhenBusy);
            view.close_confirmation_key(&key("right"), window, cx);
            assert_eq!(focused(view), CloseStop::Confirm);
            view.close_confirmation_key(&key("tab"), window, cx);
            assert_eq!(focused(view), CloseStop::Cancel, "Tab wraps forward");
            // Enter on the destructive button runs the close, which the
            // disconnected fixture refuses in the open dialog.
            for _ in 0..2 {
                view.close_confirmation_key(&key("tab"), window, cx);
            }
            assert_eq!(focused(view), CloseStop::Confirm);
            view.close_confirmation_key(&key("enter"), window, cx);
            assert_eq!(view.menu.page, Some(Page::ConfirmClose));
            assert!(view.menu.close.as_ref().unwrap().error.is_some());

            // A tab close offers no checkbox, so one Tab reaches Close.
            view.dismiss_menu(window, cx);
            view.open_tab_close("w1:t1", window, cx);
            assert_eq!(view.menu.page, Some(Page::ConfirmClose));
            assert_eq!(focused(view), CloseStop::Cancel);
            view.close_confirmation_key(&key("tab"), window, cx);
            assert_eq!(focused(view), CloseStop::Confirm);
            view.close_confirmation_key(&key("tab"), window, cx);
            assert_eq!(focused(view), CloseStop::Cancel);
        });
    });
}

/// The warning the dialog names is the dialog's description, so a screen
/// reader reads it when the dialog takes focus. A status change while it is
/// open changes that description in the next frame.
#[gpui::test]
fn the_warning_is_the_dialogs_accessible_description(cx: &mut TestAppContext) {
    let (view, cx) = fixture(cx);
    cx.simulate_accessibility_activation();
    cx.simulate_resize(size(px(1000.), px(800.)));
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.open_close_confirmation(Command::ClosePane, window, cx);
        });
    });
    let warning = view.read_with(cx, |view, cx| {
        let close = view.menu.close.as_ref().unwrap();
        view.close_warning(close, cx)
    });
    assert_eq!(
        warning.as_deref(),
        Some("\u{2068}Claude\u{2069} is waiting on you.")
    );
    let tree = a11y_tree(cx);
    let overlay = overlay_node(&tree);
    assert_eq!(overlay["aria"]["role"], "Dialog");
    assert_eq!(
        overlay["aria"]["label"],
        crate::i18n::fl!("menu-page-close"),
        "the dialog is named as before"
    );
    assert_eq!(
        overlay["aria"]["description"],
        warning.as_deref().unwrap(),
        "the warning is the dialog's description"
    );
    assert!(
        tree["active_descendant_focus"].is_null(),
        "on open the dialog node holds focus, so a reader reads its description"
    );
    assert_eq!(
        warning_node(&tree)["aria"]["value"],
        warning.as_deref().unwrap(),
        "the warning line carries the words AccessKit reads for a live update"
    );

    // The agent starts working: the warning and the description change with
    // it (GPUI rebuilds the tree each frame; it cannot announce it).
    let mut changed = snapshot();
    changed.agents[0].agent_status = AgentStatus::Working;
    view.update(cx, |view, cx| {
        view.live.snapshot = Some(Arc::new(changed));
        cx.notify();
    });
    let warning = view.read_with(cx, |view, cx| {
        let close = view.menu.close.as_ref().unwrap();
        view.close_warning(close, cx)
    });
    assert_eq!(
        warning.as_deref(),
        Some("\u{2068}Claude\u{2069} is working.")
    );
    let tree = a11y_tree(cx);
    assert_eq!(
        overlay_node(&tree)["aria"]["description"],
        warning.as_deref().unwrap()
    );
    assert_eq!(
        warning_node(&tree)["aria"]["value"],
        warning.as_deref().unwrap(),
        "the live value follows the warning"
    );

    // Nothing to warn about leaves the dialog without a description.
    let mut calm = snapshot();
    calm.agents[0].agent_status = AgentStatus::Idle;
    view.update(cx, |view, cx| {
        view.live.snapshot = Some(Arc::new(calm));
        cx.notify();
    });
    let tree = a11y_tree(cx);
    assert!(
        overlay_node(&tree)["aria"]["description"].is_null(),
        "no warning, no description"
    );
}

/// Only a warning that differs from the one showing when the dialog opened is
/// announced as a live update. The opening words are the dialog's
/// description and are not spoken twice; a confirmation that never went
/// through the dialog has nothing to compare against.
#[::std::prelude::v1::test]
fn a_changed_warning_is_announced_and_the_opening_one_is_not() {
    use crate::close_modal::ShownWarning;
    use gpui::accesskit::Live;
    assert_eq!(
        ShownWarning::Unrecorded.live("Claude is working."),
        Live::Off
    );
    assert_eq!(
        ShownWarning::AtOpen(Some("Claude is working.".into())).live("Claude is working."),
        Live::Off
    );
    assert_eq!(
        ShownWarning::AtOpen(Some("Claude is working.".into())).live("Claude is waiting on you."),
        Live::Polite
    );
    assert_eq!(
        ShownWarning::AtOpen(None).live("Claude is working."),
        Live::Polite
    );
}
