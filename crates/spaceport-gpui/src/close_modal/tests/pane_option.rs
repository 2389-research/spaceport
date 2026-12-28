use super::*;

fn fixture(cx: &mut TestAppContext) -> (Entity<SpaceportWindow>, &mut VisualTestContext) {
    cx.add_window_view(|window, cx| {
        let mut view = crate::sidebar::layout_tests::fixture_window(window, cx);
        view.live.snapshot = Some(Arc::new(
            serde_json::from_str(include_str!(
                "../../../../spaceport-protocol/tests/fixtures/endpoint-snapshot-v1.json"
            ))
            .unwrap(),
        ));
        view
    })
}

fn ticked(view: &SpaceportWindow) -> bool {
    view.menu.close.as_ref().unwrap().only_when_busy
}

fn focused(view: &SpaceportWindow) -> CloseStop {
    view.menu.close.as_ref().unwrap().focused()
}

fn key(typed: &'static str) -> KeyDownEvent {
    KeyDownEvent {
        keystroke: Keystroke::parse(typed).unwrap(),
        is_held: false,
        prefer_character_input: false,
    }
}

#[gpui::test]
fn disabled_pane_confirmation_closes_at_once_and_keeps_connection_checks(cx: &mut TestAppContext) {
    let (view, cx) = fixture(cx);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.config.confirm_close_pane = ClosePrompt::Never;
            view.open_close_confirmation(Command::ClosePane, window, cx);
            // The disconnected fixture attempts the close at once and refuses it.
            assert!(view.menu.close.as_ref().unwrap().error.is_some());
            view.dismiss_menu(window, cx);
            // Tabs keep their own option.
            view.open_close_confirmation(Command::CloseTab, window, cx);
            assert!(view.menu.close.as_ref().unwrap().error.is_none());
        })
    });
}

#[gpui::test]
fn only_when_busy_is_a_pane_only_checkbox_and_a_refused_close_saves_nothing(
    cx: &mut TestAppContext,
) {
    let (view, cx) = fixture(cx);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.open_close_confirmation(Command::CloseTab, window, cx);
            view.close_confirmation_key(&key("space"), window, cx);
            assert!(!ticked(view));
        })
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("close-only-when-busy").is_none());

    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.dismiss_menu(window, cx);
            view.open_close_confirmation(Command::ClosePane, window, cx);
            assert!(!ticked(view));
            // Space does nothing from Cancel, the safe default: the box it
            // would tick is not the stop the keyboard holds.
            view.close_confirmation_key(&key("space"), window, cx);
            assert!(!ticked(view), "Space on Cancel ticks nothing");
            assert_eq!(
                view.menu.page,
                Some(Page::ConfirmClose),
                "and closes nothing"
            );
            assert_eq!(focused(view), CloseStop::Cancel);
            // Tab walks the dialog's stops: Cancel, the checkbox and Close,
            // and wraps back to Cancel.
            view.close_confirmation_key(&key("tab"), window, cx);
            assert_eq!(focused(view), CloseStop::OnlyWhenBusy);
            // Space on the checkbox stop ticks it, without closing the pane
            // or moving the keyboard off the stop.
            view.close_confirmation_key(&key("space"), window, cx);
            assert!(ticked(view));
            assert_eq!(
                view.menu.page,
                Some(Page::ConfirmClose),
                "Space on the checkbox closes nothing"
            );
            assert_eq!(focused(view), CloseStop::OnlyWhenBusy);
            view.close_confirmation_key(&key("tab"), window, cx);
            assert_eq!(focused(view), CloseStop::Confirm);
            assert!(ticked(view), "Tab moves the keyboard, not the box");
            view.close_confirmation_key(&key("tab"), window, cx);
            assert_eq!(focused(view), CloseStop::Cancel);
            // Shift-Tab walks back, and the arrows walk the same stops.
            view.close_confirmation_key(&key("shift-tab"), window, cx);
            assert_eq!(focused(view), CloseStop::Confirm);
            view.close_confirmation_key(&key("left"), window, cx);
            assert_eq!(focused(view), CloseStop::OnlyWhenBusy);
            view.close_confirmation_key(&key("right"), window, cx);
            assert_eq!(focused(view), CloseStop::Confirm);
        })
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let checkbox = cx.debug_bounds("close-only-when-busy").unwrap().center();
    cx.simulate_click(checkbox, Modifiers::default());
    view.read_with(cx, |view, _| assert!(!ticked(view)));
    cx.simulate_click(checkbox, Modifiers::default());
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            assert!(ticked(view));
            // The clicks set the option and closed nothing.
            assert_eq!(view.menu.page, Some(Page::ConfirmClose));
            assert_eq!(view.send_close(window, cx), None);
            assert!(view.menu.close.as_ref().unwrap().error.is_some());
            assert_eq!(view.config.confirm_close_pane, ClosePrompt::Always);
            view.dismiss_menu(window, cx);
        })
    });
    // The keyboard comes back to the window, not to the closed panel.
    cx.update(|window, cx| assert!(view.read(cx).focus.is_focused(window)));
}

#[gpui::test]
fn refused_immediate_pane_close_does_not_offer_only_when_busy(cx: &mut TestAppContext) {
    let (view, cx) = fixture(cx);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.config.confirm_close_pane = ClosePrompt::Never;
            view.open_close_confirmation(Command::ClosePane, window, cx);
            // The refusal falls back to the dialog, whose option is already off.
            assert!(view.menu.close.as_ref().unwrap().error.is_some());
            view.close_confirmation_key(&key("space"), window, cx);
            assert!(!ticked(view));
        })
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("close-only-when-busy").is_none());
}
