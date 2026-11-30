// ABOUTME: Paints General preferences from the rows spaceport-settings-window draws.
// ABOUTME: Keeps the skill install, chat-env field, launch at login and the saves.
//! General: the page's rows are drawn by `spaceport-settings-window`; this
//! hands it the values being edited and the rows the window owns (General >
//! Language, the `[chat.env]` field and launch at login), and answers what its
//! controls report.
// i18n: migrated
use super::{PageState, SettingsWindow};
use crate::{
    agent_skill::{AgentSkill, Choice},
    config::ClipboardToast,
    core_feature,
    settings_window::inputs::NumberField,
};
use gpui::{prelude::*, *};
use spaceport_settings_window::pages::general::{self, Report};
use spaceport_settings_window::ui::Editing;

impl SettingsWindow {
    pub(in crate::settings_window) fn render_general(
        &self,
        page: &PageState<'_>,
        cx: &mut Context<Self>,
    ) -> Div {
        let enabled = !self.persistence.quitting() && !self.persistence.closing();
        let shared_gate = page.shared_gate();
        let shared = page
            .shared
            .map_or_else(ClipboardToast::default, |shared| ClipboardToast {
                enabled: shared.clipboard.enabled,
                position: shared.clipboard.position,
            });
        let values = general::Values {
            chat: general::Chat {
                glide: page.config.chat.glide,
                launcher: page.config.chat.launcher,
                layout: page.config.chat.layout,
                max_width: page.config.chat.max_width,
                preview: self.number_preview,
            },
            clipboard: general::Clipboard {
                copy_on_select: page.shared.is_none_or(|shared| shared.copy_on_select),
                editable: self.controls_shared_ready(),
                gate: shared_gate.as_deref(),
                herdr: shared,
                overrides: page.config.clipboard_overrides,
            },
            enabled,
            features: page.config.features,
            herdr_core_enabled: page.config.herdr_core_enabled,
            open: self.dropdown.as_ref(),
            restart_required: core_feature::restart_required(page.config.herdr_core_enabled, cx),
            show_listening_ports: page.config.show_listening_ports,
            show_window_controls: page.config.show_window_controls,
            skill_installed: AgentSkill::choice(cx) == Some(Choice::Installed),
            smooth_scroll: page.config.smooth_scroll,
        };
        let supplied = general::Supplied {
            chat_env: self
                .render_chat_env_controls(cx)
                .map(IntoElement::into_any_element),
            language: self.language_row(page, cx).into_any_element(),
            startup: self.startup_rows(page, cx),
        };
        let editing = self
            .number_edit_for(NumberField::ChatMaxWidth)
            .map(|edit| Editing {
                input: edit.input.clone().into_any_element(),
                invalid: edit.invalid,
            });
        let view = cx.entity().downgrade();
        general::general(
            page.theme,
            values,
            editing,
            supplied,
            move |report, window, cx| {
                let _ = view.update(cx, |this, cx| this.answer_general(report, window, cx));
            },
        )
    }

    /// Answers what one of the page's controls reported.
    fn answer_general(&mut self, report: Report, window: &mut Window, cx: &mut Context<Self>) {
        match report {
            Report::Dismiss => self.close_dropdown(window, cx),
            Report::Open(field, options, selected) => {
                self.open_dropdown(field, options, selected, window, cx);
            }
            Report::Pick(field, index) => {
                self.pick_dropdown(field, index, cx);
                window.focus(&self.focus, cx);
            }
            Report::Preference(preference) => self.save_preference(preference, cx),
            Report::Shared(edit) => self.save_shared(edit, cx),
            Report::Skill(installed) => {
                let choice = if installed {
                    Choice::Installed
                } else {
                    Choice::Declined
                };
                self.save_skill(choice, cx);
            }
            Report::TypeWidth(value) => {
                self.begin_number_edit(NumberField::ChatMaxWidth, value, window, cx);
            }
            Report::Width(change) => self.commit_number(NumberField::ChatMaxWidth, change, cx),
        }
    }

    /// Windows' **Launch at login**; other platforms have no such setting yet.
    fn startup_rows(&self, page: &PageState<'_>, cx: &mut Context<Self>) -> Vec<AnyElement> {
        #[cfg(windows)]
        return self.launch_at_login_rows(page, cx);
        #[cfg(not(windows))]
        {
            let _ = (page, cx);
            Vec::new()
        }
    }

    pub(in crate::settings_window) fn save_skill(
        &mut self,
        choice: Choice,
        cx: &mut Context<Self>,
    ) {
        self.save_skill_with(
            choice,
            move || {
                let home = crate::config::home()?;
                match choice {
                    Choice::Installed => {
                        let text =
                            crate::agent_skill::text(crate::agent_skill::executable().as_deref());
                        crate::agent_skill::install(&home, &text)?;
                    }
                    Choice::Declined => {
                        crate::agent_skill::remove(&home)?;
                    }
                }
                Ok(())
            },
            self.loader(cx),
            cx,
        );
    }

    pub(in crate::settings_window) fn save_skill_with(
        &mut self,
        choice: Choice,
        operation: impl FnOnce() -> crate::Result<()> + Send + 'static,
        load: impl FnOnce() -> crate::Result<super::super::Loaded> + Send + 'static,
        cx: &mut Context<Self>,
    ) {
        self.save_with_completion(
            operation,
            load,
            false,
            move |cx| AgentSkill::choose(choice, cx),
            cx,
        );
    }
}
