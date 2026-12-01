//! Configuration: the page's rows are drawn by `spaceport-settings-window`;
//! this hands it the files behind these settings and answers what its buttons
//! report, handing a path to the platform or reading both files again.
// i18n: migrated
use super::{PageState, SettingsWindow};
#[cfg(any(target_os = "macos", target_os = "linux"))]
use gpui::App;
use gpui::{Context, Div};
use spaceport_settings_window::pages::configuration::{self, Report};
#[cfg(any(target_os = "macos", target_os = "linux"))]
use std::path::PathBuf;

/// Reveals `path` in the file manager, or opens it in the default editor.
/// Spawned on the background executor: waiting on the helper never blocks the UI.
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub(in crate::settings_window) fn open_path(reveal: bool, path: PathBuf, cx: &mut App) {
    cx.background_executor()
        .spawn(async move {
            #[cfg(target_os = "macos")]
            let mut command = {
                let mut command = spaceport_client::new_command("open");
                if reveal {
                    command.arg("-R");
                }
                command.arg(&path);
                command
            };
            #[cfg(target_os = "linux")]
            let mut command = {
                let mut command = spaceport_client::new_command("xdg-open");
                command.arg(if reveal {
                    path.parent().unwrap_or(&path)
                } else {
                    &path
                });
                command
            };
            if let Err(error) = command.status() {
                tracing::warn!("Unable to open {}: {error}", path.display());
            }
        })
        .detach();
}

impl SettingsWindow {
    pub(in crate::settings_window) fn render_configuration(
        &self,
        page: &PageState<'_>,
        cx: &mut Context<Self>,
    ) -> Div {
        let gate = page.shared_gate();
        let values = configuration::Values {
            gate: gate.as_deref(),
            local_file: self.controls.local_file.as_deref(),
            local_path: &self.controls.local_path,
            shared: page.shared.map(|shared| shared.path.as_path()),
        };
        let view = cx.entity().downgrade();
        configuration::configuration(page.theme, values, move |report, _, cx| {
            let _ = view.update(cx, |this, cx| this.answer_configuration(report, cx));
        })
    }

    /// Answers what one of the page's buttons reported.
    fn answer_configuration(&mut self, report: Report, cx: &mut Context<Self>) {
        match report {
            Report::Reload => self.reload(cx),
            #[cfg(any(target_os = "macos", target_os = "linux"))]
            Report::Open(file) => open_path(false, file, cx),
            #[cfg(any(target_os = "macos", target_os = "linux"))]
            Report::Reveal(file) => open_path(true, file, cx),
            // The page draws neither button where this build has nothing to
            // hand a file's path to.
            #[cfg(not(any(target_os = "macos", target_os = "linux")))]
            Report::Open(_) | Report::Reveal(_) => {}
        }
    }
}
