//! Closing the last main window quits Spaceport even while the log or
//! Settings window is open: those windows show what a main window's work did,
//! and close with it. Herdr and its terminals keep running.

use super::SpaceportWindow;
use crate::app::no_main_window_left;
use gpui::{Context, IntoElement, Render, TestAppContext, Window, div};
use spaceport_client::ConnectTarget;

/// A window that is not a main one, as the log and Settings windows are.
struct Auxiliary;

impl Render for Auxiliary {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

/// The headless platform's quit does nothing, so this covers the condition
/// the quit branch reads, not the quit: only a desktop run can show the app
/// leaving with its log and Settings windows.
#[gpui::test]
fn closing_the_last_main_window_quits_with_a_log_or_settings_window_open(cx: &mut TestAppContext) {
    let main = cx.add_window(|window, cx| {
        SpaceportWindow::new(
            ConnectTarget::Socket("/unused-quit-test.sock".into()),
            window,
            cx,
            true,
        )
    });
    // The log window, or Settings, open beside it.
    cx.add_window(|_, _| Auxiliary);
    assert!(!cx.read(no_main_window_left));
    main.update(cx, |_, window, _| window.remove_window())
        .unwrap();
    cx.run_until_parked();
    assert!(
        cx.read(no_main_window_left),
        "an auxiliary window counted as a main one"
    );
    // The auxiliary window is still open, which is why the app has to look
    // for a main window rather than for any window at all.
    assert_eq!(
        cx.read(|cx| cx.windows().len()),
        1,
        "the auxiliary window went with the main one"
    );
}
