// ABOUTME: Builds the window options shared by the auxiliary singleton windows.
// ABOUTME: Carries the Linux app id that lets a hidden singleton be raised.
//! Window options shared by the auxiliary singleton windows: Settings and the
//! log console.
use gpui::{Bounds, Pixels, Size, WindowBounds, WindowOptions};

/// Builds the `WindowOptions` for an auxiliary window opened as a singleton.
///
/// The app id is not decoration: Wayland only honours activation tokens for
/// windows that carry one, so without it `Window::activate_window` silently
/// does nothing and a singleton hidden behind another window can never be
/// brought back to the front.
pub(crate) fn options(
    bounds: Bounds<Pixels>,
    min_size: Size<Pixels>,
    title: &str,
) -> WindowOptions {
    WindowOptions {
        app_id: Some(crate::constants::LINUX_APP_ID.into()),
        app_owns_titlebar_drag: cfg!(target_os = "macos"),
        titlebar: Some(crate::titlebar::options(title)),
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        window_min_size: Some(min_size),
        ..Default::default()
    }
}

#[cfg(test)]
mod tests;
