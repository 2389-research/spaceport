// ABOUTME: Closes real AppKit windows with the observer macOS crashes on.
// ABOUTME: Proves Settings and main-window closes still let AppKit unregister it.
use crate::smoke::*;
use crate::SpaceportWindow;
use gpui::{App, WindowHandle};

/// Entry: Settings closes with the red button and again through Cmd-W with a
/// pending theme save, another main window closes, then the last one. Needs an
/// active macOS desktop and the `integration-test` feature.
pub(crate) fn start(handle: WindowHandle<SpaceportWindow>, cx: &mut App) {
    // A run that dies before its verdict must not look like a pass.
    set_exit_code(1);
    cx.spawn(async move |cx| {
        let verdict = || {
            conclude(
                "WINDOW CLOSE native",
                "Settings closed twice with AppKit's nextResponder observer intact, \
                 Cmd-W saved the theme, and two main windows closed without an exception",
                Ok(()),
            )
        };
        match crate::settings_window::verify_native_close(handle, verdict, cx).await {
            Ok(()) => {}
            Err(error) => conclude("WINDOW CLOSE native", "", Err(error)),
        }
    })
    .detach();
}
