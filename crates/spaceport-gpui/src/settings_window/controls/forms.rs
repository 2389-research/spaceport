//! Form pieces used by the appearance controls: a labelled switch row, from
//! `spaceport-settings-window`'s kit, with this window's rows around it.
// i18n: migrated
use super::*;
use spaceport_settings_window::forms;

impl SettingsWindow {
    /// A clickable row with `label` and a switch; the caller adds `.on_click`
    /// when `enabled`.
    pub(in crate::settings_window) fn control_switch(
        &self,
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        checked: bool,
        enabled: bool,
    ) -> Stateful<Div> {
        forms::control_switch(&self.theme, id, label, checked, enabled)
    }
}
