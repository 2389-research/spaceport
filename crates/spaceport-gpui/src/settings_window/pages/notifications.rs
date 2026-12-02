//! Notifications: the page's rows are drawn by `spaceport-settings-window`;
//! this hands it Herdr's delivery, toast and sound values, Spaceport's own
//! overrides, the number fields being typed into, and answers what its controls
//! report.
// i18n: migrated
use super::{PageState, SettingsWindow, ui};
use crate::{herdr_settings::Edit, settings_window::inputs::NumberField};
use gpui::{Context, Div, Window};
use spaceport_settings::notifications::NotificationConfig;
use spaceport_settings_window::pages::notifications::{self, Herdr, Report, Values};

impl SettingsWindow {
    pub(in crate::settings_window) fn render_notifications(
        &self,
        page: &PageState<'_>,
        cx: &mut Context<Self>,
    ) -> Div {
        let overrides = page.config.notification_overrides;
        let shared = page.shared;
        let gate = page.shared_gate();
        let values = Values {
            delay: page.config.notifications.delay_seconds as f32,
            delay_overridden: overrides.delay_seconds().is_some(),
            finished: page.config.notifications.finished,
            gate: gate.as_deref(),
            herdr: Herdr {
                delivery: shared.map(|shared| shared.toast_delivery),
                position: shared.map_or(NotificationConfig::default().position, |shared| {
                    shared.toast_position
                }),
                sound: shared.is_some_and(|shared| shared.sound_enabled),
            },
            open: self.dropdown.as_ref(),
            overrides,
            ready: self.controls_shared_ready(),
            source_alive: self.source.upgrade().is_some(),
            volume: self.number_value(
                NumberField::SoundVolume,
                f32::from(page.config.sound.volume),
            ),
        };
        let view = cx.entity().downgrade();
        notifications::notifications(
            page.theme,
            values,
            |field| ui::editing(self.number_edit_for(field)),
            move |report, window, cx| {
                let _ = view.update(cx, |this, cx| this.answer_notifications(report, window, cx));
            },
        )
    }

    /// Answers what one of the Notifications page's controls reported.
    fn answer_notifications(
        &mut self,
        report: Report,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match report {
            Report::Delivery(delivery) => self.save_shared(Edit::Toasts(delivery), cx),
            Report::Dropdown(open) => self.answer_dropdown(open, window, cx),
            Report::Number(field, change) => self.commit_number(field, change, cx),
            Report::Preference(preference) => self.save_preference(preference, cx),
            Report::PreviewSound => {
                if let Some(source) = self.source.upgrade() {
                    source.read(cx).sound.preview();
                }
            }
            Report::Shared(edit) => self.save_shared(edit, cx),
            Report::TypeNumber(field, value) => self.begin_number_edit(field, value, window, cx),
        }
    }
}
