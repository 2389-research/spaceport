// ABOUTME: Checks a command chosen from a menu bar over an open popup.
// ABOUTME: Keeps a keystroke behind a popup the popup's own.
use super::*;

/// A keystroke behind a popup belongs to the popup, but a menu bar is outside
/// it: choosing an item closes the popup and then runs the command.
#[gpui::test]
fn a_menu_bar_command_closes_the_open_popup_and_then_runs(cx: &mut gpui::TestAppContext) {
    let (view, cx) = cx.add_window_view(fixture_window);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| assert!(view.open_menu(window, cx)));
        assert!(view.read(cx).menu.page.is_some());
        // A menu bar's action travels through the drawn dispatch tree.
        window.refresh();
        window.draw(cx).clear(cx);
        window.dispatch_action(
            Box::new(crate::MenuCommand {
                command: Command::About,
            }),
            cx,
        );
    });
    // About is a page of its own: the command ran over the closed popup.
    view.read_with(cx, |view, _| {
        assert_eq!(view.menu.page, Some(crate::menu::Page::About));
    });
}

/// A keystroke behind a popup stays the popup's: its command neither closes
/// the popup nor runs.
#[gpui::test]
fn a_keyboards_command_does_nothing_while_a_popup_is_open(cx: &mut gpui::TestAppContext) {
    let (view, cx) = cx.add_window_view(fixture_window);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| assert!(view.open_menu(window, cx)));
        window.refresh();
        window.draw(cx).clear(cx);
        window.dispatch_action(
            Box::new(crate::RunCommand {
                command: Command::About,
            }),
            cx,
        );
    });
    view.read_with(cx, |view, _| {
        assert_eq!(view.menu.page, Some(crate::menu::Page::Menu));
    });
}
