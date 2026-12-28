use super::*;
use crate::config::ClosePrompt;
use spaceport_client::Method;

/// Chooses Close from the pane menu of `pane`, for `endpoint::lifecycle_tests`,
/// which owns the connected fixture.
#[cfg(unix)]
pub(crate) fn close_from_menu(
    view: &mut SpaceportWindow,
    pane: &str,
    window: &mut Window,
    cx: &mut Context<SpaceportWindow>,
) {
    view.open_pane_menu(pane, Point::default(), window, cx);
    assert_eq!(view.menu.page, Some(Page::Pane));
    view.activate_pane_menu(Action::Close, window, cx);
}

#[gpui::test]
fn close_from_the_pane_menu_asks_while_confirmation_is_on(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|window, cx| {
        let mut view = crate::sidebar::layout_tests::fixture_window(window, cx);
        view.live.snapshot = Some(Arc::new(snapshot()));
        view
    });
    cx.update(|window, cx| {
        view.update(cx, |v, cx| {
            assert_eq!(v.config.confirm_close_pane, ClosePrompt::Always);
            v.open_pane_menu("inactive", Point::default(), window, cx);
            v.activate_pane_menu(Action::Close, window, cx);
            assert_eq!(v.menu.page, Some(Page::ConfirmClose));
            let close = v.menu.close.as_ref().unwrap();
            assert!(!close.confirming());
            assert_eq!(
                close.request(v.live.snapshot.as_ref().unwrap()).unwrap(),
                (Method::PaneClose, json!({"pane_id": "inactive"}))
            );
        })
    });
}

#[gpui::test]
fn refused_close_from_the_pane_menu_stays_visible_without_confirmation(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|window, cx| {
        let mut view = crate::sidebar::layout_tests::fixture_window(window, cx);
        view.live.snapshot = Some(Arc::new(snapshot()));
        view
    });
    cx.update(|window, cx| {
        view.update(cx, |v, cx| {
            v.config.confirm_close_pane = ClosePrompt::Never;
            v.open_pane_menu("inactive", Point::default(), window, cx);
            v.activate_pane_menu(Action::Close, window, cx);
            // The disconnected fixture attempts the close at once and refuses
            // it, so the dialog stays open carrying the refusal.
            assert_eq!(v.menu.page, Some(Page::ConfirmClose));
            assert!(v.menu.close.as_ref().unwrap().confirming());
        })
    });
}
