//! The behaviour pages: one module per Settings page, each rebuilt from the
//! shared row and control builders in `ui`.
mod configuration;
mod fonts;
mod general;
mod indicators;
mod language;
mod notifications;
mod session_identity;
pub(super) mod sharing;
mod sidebar;
mod status_bar;
mod tabs;
mod theme;
mod window;

use super::{PageState, SettingsWindow, catalog, ui};
use gpui::{prelude::*, *};
pub(super) use language::language_choices;
use spaceport_settings_window::ui::DropdownReport;
// Only the appearance-words test reads a padding row here: the Theme page
// draws the rows themselves in `spaceport-settings-window`.
pub(super) use spaceport_settings::fields::Spacing;
#[cfg(test)]
pub(super) use spaceport_settings::fields::padding_ids;

#[cfg(any(target_os = "macos", target_os = "linux"))]
pub(in crate::settings_window) use configuration::open_path;

impl SettingsWindow {
    /// Answers what an override dropdown's list reported: opening it at the
    /// entry it shows, picking one, or closing it.
    pub(super) fn answer_dropdown(
        &mut self,
        report: DropdownReport,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match report {
            DropdownReport::Dismiss => self.close_dropdown(window, cx),
            DropdownReport::Open(field, options, selected) => {
                self.open_dropdown(field, options, selected, window, cx);
            }
            DropdownReport::Pick(field, index) => {
                self.pick_dropdown(field, index, cx);
                window.focus(&self.focus, cx);
            }
        }
    }
}

#[cfg(test)]
impl SettingsWindow {
    /// Why rows that edit Herdr's shared file are disabled, if they are. The
    /// pages read [`PageState::shared_gate`]; a test holding this window
    /// reads the same rule.
    pub(in crate::settings_window) fn shared_gate(&self) -> Option<String> {
        super::page_state::shared_gate(self.shared.as_ref())
    }
}
