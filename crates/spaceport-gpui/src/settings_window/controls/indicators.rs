//! Agent status indicators: which of this client's sets draws status, and
//! the edge rail. The Indicators page draws the choice in
//! `spaceport-settings-window`; this keeps how a pick is saved.
// i18n: migrated
use super::*;
use crate::config::{StatusIcons, preferences::Preference};

impl SettingsWindow {
    /// Picks the set status is drawn with. The set already in use saves
    /// nothing. A retired `rail` value turned the rail on with no `edge_rail`
    /// key, so an on rail is written with the set to stay on once that value
    /// is replaced.
    pub(in crate::settings_window) fn choose_status_icons(
        &mut self,
        icons: StatusIcons,
        cx: &mut Context<Self>,
    ) {
        if self.config.status_icons == icons {
            return;
        }
        let edits: Vec<Preference> = self
            .config
            .edge_rail
            .then_some(Preference::EdgeRail(true))
            .into_iter()
            .chain([Preference::StatusIcons(icons)])
            .collect();
        #[cfg(test)]
        if let Some(io) = self.controls.preference_io.clone() {
            let load = io.load.clone();
            self.save_with(
                move || edits.into_iter().try_for_each(|edit| (io.write)(edit)),
                move || load(),
                false,
                cx,
            );
            return;
        }
        self.save_native(
            move || {
                edits
                    .into_iter()
                    .try_for_each(|edit| Config::save_preference(edit).map_err(crate::Error::from))
            },
            cx,
        );
    }
}
