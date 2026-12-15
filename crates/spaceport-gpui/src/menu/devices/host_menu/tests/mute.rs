use super::*;
use crate::notification_mutes::Mutes;

fn muted(cx: &gpui::App) -> bool {
    Mutes::of(cx).is_some_and(|mutes| mutes.host(HOST))
}

fn local_muted(cx: &gpui::App) -> bool {
    Mutes::of(cx).is_some_and(|mutes| mutes.host(crate::endpoint::LOCAL))
}

fn window(
    cx: &mut TestAppContext,
) -> (gpui::Entity<crate::SpaceportWindow>, &mut VisualTestContext) {
    let (view, cx) = cx.add_window_view(|window, cx| {
        crate::bind_keys(cx);
        let mut view = fixture_window(window, cx);
        add_host(&mut view);
        view
    });
    cx.simulate_resize(size(px(800.), px(600.)));
    cx.update(|window, cx| crate::sidebar::layout_tests::full_draw(window, cx).clear(cx));
    (view, cx)
}

/// Where `action`'s row is in the saved device's menu.
fn action_index(action: Action) -> usize {
    SSH_ACTIONS
        .iter()
        .position(|(candidate, _)| *candidate == action)
        .unwrap()
}

/// Opens the saved device's menu, draws it, and returns the mute row's bounds
/// once it contains its label.
fn mute_row(
    view: &gpui::Entity<crate::SpaceportWindow>,
    cx: &mut VisualTestContext,
) -> gpui::Bounds<gpui::Pixels> {
    view.update_in(cx, |view, window, cx| {
        view.open_host_menu(HOST, point(px(20.), px(20.)), window, cx)
    });
    cx.update(|window, cx| crate::sidebar::layout_tests::full_draw(window, cx).clear(cx));
    let index = action_index(Action::Mute);
    let row = cx.debug_bounds(menu_row(index)).unwrap();
    let label = cx
        .debug_bounds(format!("host-menu-label-{index}").leak())
        .unwrap();
    // One row: the mark and the label share the whole-row target, and the row
    // stands taller than the label alone, as a menu item does.
    assert!(row.contains(&label.center()), "{label:?} in {row:?}");
    assert!(row.size.height > label.size.height, "{row:?} {label:?}");
    row
}

#[gpui::test]
fn the_mute_row_sets_the_option_in_place_and_marks_the_header(cx: &mut TestAppContext) {
    let (view, cx) = window(cx);
    let mark = "host-muted-ssh:0123456789abcdef0123456789abcdef";
    assert!(cx.debug_bounds(mark).is_none());
    for after in [true, false] {
        let row = mute_row(&view, cx);
        assert_eq!(cx.update(|_, cx| muted(cx)), !after);
        cx.simulate_click(row.center(), Modifiers::default());
        cx.run_until_parked();
        // A checkbox row acts where it is: no page opens and no device is
        // removed, and only the menu's own host changes.
        view.read_with(cx, |view, _| {
            assert_eq!(view.menu.page, Some(Page::Host), "the row acts in place");
            assert_eq!(host(view).id, HOST);
        });
        assert_eq!(cx.update(|_, cx| muted(cx)), after);
        assert!(
            !cx.update(|_, cx| local_muted(cx)),
            "muting one host leaves the other alone"
        );
        view.update_in(cx, |view, window, cx| view.dismiss_menu(window, cx));
        assert!(view.read_with(cx, |view, _| view.menu.page.is_none()));
        cx.update(|window, cx| crate::sidebar::layout_tests::full_draw(window, cx).clear(cx));
        let header = cx.debug_bounds(HOST_HEADER).unwrap();
        let shown = cx.debug_bounds(mark);
        assert_eq!(shown.is_some(), after);
        if let Some(shown) = shown {
            assert!(shown.left() >= header.left() && shown.right() <= header.right());
        }
    }
}

/// The arrow keys reach the same row and Enter sets it, as the pointer does.
#[gpui::test]
fn the_keyboard_reaches_the_mute_row_and_sets_it(cx: &mut TestAppContext) {
    let (view, cx) = window(cx);
    mute_row(&view, cx);
    let keys = format!("{}enter", "down ".repeat(action_index(Action::Mute) + 1));
    cx.simulate_keystrokes(&keys);
    assert!(cx.update(|_, cx| muted(cx)));
    view.read_with(cx, |view, _| {
        assert_eq!(view.menu.page, Some(Page::Host));
        assert_eq!(
            view.menu.host.as_ref().unwrap().selected,
            Some(action_index(Action::Mute))
        );
    });
    // Enter again clears it, still without leaving the menu.
    cx.simulate_keystrokes("enter");
    assert!(!cx.update(|_, cx| muted(cx)));
    assert!(view.read_with(cx, |view, _| view.menu.page == Some(Page::Host)));
}

#[gpui::test]
fn a_finished_removal_forgets_the_mute_after_its_window_closed(cx: &mut TestAppContext) {
    let (view, cx) = window(cx);
    let this = view.downgrade();
    cx.update(|window, cx| {
        view.update(cx, |view, cx| view.set_host_muted(HOST, true, cx));
        window.remove_window();
    });
    drop(view);
    // The window's own context is gone with it.
    let app: &mut TestAppContext = cx;
    app.run_until_parked();
    let finish = |result: crate::Result<()>, app: &mut TestAppContext| {
        app.update(|cx| {
            crate::SpaceportWindow::follow_removal(
                this.clone(),
                gpui::Task::ready(result),
                HOST.into(),
                "m5max-ms".into(),
                cx,
            );
        });
        app.run_until_parked();
        app.update(|cx| muted(cx))
    };
    let failed = Err(spaceport_remote::setup::Error::Busy.into());
    assert!(finish(failed, app), "a failed removal keeps it");
    assert!(!finish(Ok(()), app));
}

#[gpui::test]
fn local_mutes_from_its_menu_and_names_nothing_under_its_label(cx: &mut TestAppContext) {
    let (view, cx) = window(cx);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.open_host_menu(crate::endpoint::LOCAL, point(px(10.), px(10.)), window, cx);
            view.activate_host_menu(Action::Mute, window, cx);
            assert_eq!(view.menu.page, Some(Page::Host));
        });
        assert!(Mutes::of(cx).is_some_and(|mutes| mutes.host(crate::endpoint::LOCAL)));
    });
    cx.update(|window, cx| crate::sidebar::layout_tests::full_draw(window, cx).clear(cx));
    assert!(cx.debug_bounds("host-muted-local").is_some());
    assert!(cx.debug_bounds(menu_row(LOCAL_ACTIONS.len() - 1)).is_some());
    assert!(cx.debug_bounds(menu_row(LOCAL_ACTIONS.len())).is_none());
    view.read_with(cx, |view, _| assert!(host(view).target.is_empty()));
}
