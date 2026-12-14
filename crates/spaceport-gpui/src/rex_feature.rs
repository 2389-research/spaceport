// ABOUTME: Freezes the desktop Rex preference across all windows at app startup.
// ABOUTME: Reports when Settings has saved a change for the next launch.
use gpui::{App, Global};

struct RexFeature(bool);
impl Global for RexFeature {}

pub(crate) fn install(enabled: bool, cx: &mut App) {
    cx.set_global(RexFeature(
        spaceport_settings::catalog::REX_SUPPORTED && enabled,
    ));
}

pub(crate) fn enabled(cx: &App) -> bool {
    cx.try_global::<RexFeature>()
        .is_some_and(|feature| feature.0)
}

pub(crate) fn restart_required(saved: bool, cx: &App) -> bool {
    saved != enabled(cx)
}
