use super::*;
use crate::menu::{Page, WorkspaceAction};
use gpui::{
    Entity, Modifiers, MouseButton, MouseDownEvent, MouseUpEvent, VisualTestContext, point, px,
};

/// Opens `w3`'s Rename dialog over the layout fixture and lays its field out.
fn rename_dialog(
    cx: &mut gpui::TestAppContext,
) -> (Entity<SpaceportWindow>, &mut VisualTestContext) {
    let (view, cx) = cx.add_window_view(sidebar::layout_tests::fixture_window);
    cx.simulate_resize(gpui::size(px(800.), px(600.)));
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            let snapshot = std::sync::Arc::make_mut(view.live.snapshot.as_mut().unwrap());
            snapshot.workspaces = sidebar::layout_tests::snapshot(7).workspaces;
            view.live.status = crate::state::ConnectionStatus::Connected;
            view.menu.reset();
            view.open_workspace_menu("w3", point(px(120.), px(140.)), window, cx);
            view.open_workspace_dialog(WorkspaceAction::Rename, cx);
        });
        window.draw(cx).clear(cx);
    });
    (view, cx)
}

/// The name the dialog's field holds, and where its selection starts and ends.
fn draft(
    view: &Entity<SpaceportWindow>,
    cx: &mut VisualTestContext,
) -> (String, std::ops::Range<usize>) {
    view.read_with(cx, |view, _| {
        let input = view.menu.input.as_ref().unwrap();
        (input.text.clone(), input.selection())
    })
}

/// A press in the field places the caret, and the second press of a
/// double-click selects the whole name, so one keystroke replaces it.
#[gpui::test]
fn double_clicking_a_dialog_field_selects_its_whole_text(cx: &mut gpui::TestAppContext) {
    let (view, cx) = rename_dialog(cx);
    let (name, selection) = draft(&view, cx);
    assert!(!name.is_empty());
    // The title it proposes is selected as the dialog opens, so typing
    // replaces it without a press first.
    assert_eq!(selection, 0..name.len());
    let field = cx.debug_bounds("dialog-input").unwrap();
    // Past the name's end, so a single press would leave the caret there.
    let position = point(field.right() - px(6.), field.center().y);

    cx.simulate_click(position, Modifiers::default());
    assert_eq!(draft(&view, cx).1, name.len()..name.len());

    for click_count in 1..=2 {
        cx.simulate_event(MouseDownEvent {
            position,
            button: MouseButton::Left,
            click_count,
            ..Default::default()
        });
        cx.simulate_event(MouseUpEvent {
            position,
            button: MouseButton::Left,
            click_count,
            ..Default::default()
        });
        cx.update(|window, cx| window.draw(cx).clear(cx));
    }
    assert_eq!(draft(&view, cx).1, 0..name.len());
    // The dialog still targets the workspace it opened for.
    view.read_with(cx, |view, _| {
        assert_eq!(target_id(view), Some("w3"));
        assert_eq!(view.menu.page, Some(Page::Dialog(WorkspaceAction::Rename)));
    });
}
