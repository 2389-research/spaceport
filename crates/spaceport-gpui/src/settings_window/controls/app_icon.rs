//! The app icon: which artwork the Dock shows, saved from the General page's
//! picker and stepped with the arrow keys.
// i18n: migrated
use super::*;
use crate::config::preferences::Preference;
use spaceport_settings::AppIcon;

impl SettingsWindow {
    /// Saves the icon the picker chose. The card already on saves nothing, and
    /// macOS redraws its Dock icon from the reload that follows the write.
    pub(in crate::settings_window) fn choose_app_icon(
        &mut self,
        icon: AppIcon,
        cx: &mut Context<Self>,
    ) {
        if self.config.app_icon == icon {
            return;
        }
        self.save_preference(Preference::AppIcon(icon), cx);
    }

    /// The picker's arrow keys: left and right step one card, wrapping at the
    /// ends, and Home and End take the first and the last. A save leaves the
    /// keyboard alone until it lands, so a held key cannot queue a write for
    /// every repeat.
    pub(in crate::settings_window) fn app_icon_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.busy() {
            return;
        }
        let icons = AppIcon::ALL;
        let current = icons
            .iter()
            .position(|icon| *icon == self.config.app_icon)
            .unwrap_or(0);
        let next = match event.keystroke.key.as_str() {
            "left" | "up" => (current + icons.len() - 1) % icons.len(),
            "right" | "down" => (current + 1) % icons.len(),
            "home" => 0,
            "end" => icons.len() - 1,
            _ => return,
        };
        cx.stop_propagation();
        window.prevent_default();
        self.choose_app_icon(icons[next], cx);
    }
}
