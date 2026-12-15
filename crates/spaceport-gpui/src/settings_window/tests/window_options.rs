use super::*;
use core::prelude::v1::test;

/// Settings is a singleton the gear icon raises, so its window must carry the
/// app id a Wayland compositor checks before honouring an activation token.
#[test]
fn settings_window_options_carry_the_app_id() {
    let options = window_options(Bounds::default());
    assert_eq!(
        options.app_id.as_deref(),
        Some(crate::constants::LINUX_APP_ID)
    );
    assert_eq!(
        options.window_bounds,
        Some(WindowBounds::Windowed(Bounds::default()))
    );
    assert_eq!(options.window_min_size, Some(size(px(680.), px(560.))));
    let title = crate::i18n::fl!("settings-title");
    assert_eq!(
        options
            .titlebar
            .and_then(|titlebar| titlebar.title)
            .as_deref(),
        Some(title.as_str())
    );
}
