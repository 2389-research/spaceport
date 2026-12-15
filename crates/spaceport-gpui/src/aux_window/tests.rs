use super::*;
use core::prelude::v1::test;
use gpui::{Bounds, point, px, size};

/// An auxiliary window without the app id cannot be raised from the taskbar or
/// activated on Wayland, so dropping it silently breaks "bring to front".
#[test]
fn auxiliary_window_options_carry_the_app_id() {
    let bounds = Bounds::new(point(px(0.), px(0.)), size(px(960.), px(780.)));
    let options = options(bounds, size(px(680.), px(560.)), "title");
    assert_eq!(
        options.app_id.as_deref(),
        Some(crate::constants::LINUX_APP_ID)
    );
    assert_eq!(options.window_bounds, Some(WindowBounds::Windowed(bounds)));
    assert_eq!(options.window_min_size, Some(size(px(680.), px(560.))));
    assert_eq!(
        options.titlebar.and_then(|titlebar| titlebar.title),
        Some("title".into())
    );
}
