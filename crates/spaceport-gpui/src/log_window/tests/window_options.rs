use super::*;
use core::prelude::v1::test;

/// The console is a singleton, so its window must carry the app id that lets a
/// compositor raise the window it already has instead of opening another.
#[test]
fn log_window_options_carry_the_app_id() {
    let options = window_options(Bounds::default());
    assert_eq!(
        options.app_id.as_deref(),
        Some(crate::constants::LINUX_APP_ID)
    );
    assert_eq!(
        options.window_bounds,
        Some(WindowBounds::Windowed(Bounds::default()))
    );
    assert_eq!(options.window_min_size, Some(size(px(620.), px(360.))));
    let title = crate::i18n::fl!("log-window-title");
    assert_eq!(
        options
            .titlebar
            .and_then(|titlebar| titlebar.title)
            .as_deref(),
        Some(title.as_str())
    );
}
