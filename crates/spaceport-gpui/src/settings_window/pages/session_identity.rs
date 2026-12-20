//! Session identity: the page's six controls and its preview are drawn by
//! `spaceport-settings-window`; this hands it the values the window's draft
//! holds, and writes them when its controls report a confirm.
// i18n: migrated
use super::{PageState, SettingsWindow};
use gpui::{Context, Div};
use spaceport_settings::session_identity_draft::save;
use spaceport_settings::{SessionIdentity, SessionIdentityDraft};
use spaceport_settings_window::pages::session_identity::{self, Preview, Report, Values};

impl SettingsWindow {
    pub(in crate::settings_window) fn render_session_identity(
        &self,
        page: &PageState<'_>,
        cx: &mut Context<Self>,
    ) -> Div {
        let view = cx.entity().downgrade();
        session_identity::session_identity(
            page.look,
            Values {
                failed: self.session_identity_asked.is_some(),
                identity: self.session_identity.shown(),
            },
            // No pane's badge is painted yet, so the page draws its labelled
            // samples; the live preview follows the window's identity map.
            |_: &SessionIdentity| -> Option<Preview> { None },
            move |report, _, cx| {
                let _ = view.update(cx, |this, cx| this.answer_session_identity(report, cx));
            },
        )
    }

    /// Answers what one of the page's controls reported.
    pub(super) fn answer_session_identity(&mut self, report: Report, cx: &mut Context<Self>) {
        match report {
            // An arrow, a hover or a control's own pick draws the values and
            // writes nothing.
            Report::Preview(change) => {
                self.session_identity.preview(change);
                cx.notify();
            }
            // The page draws the file's values again at once; a refusal leaves
            // the values asked for in `session_identity_asked`, which the page
            // reads as its retry.
            Report::Confirm => {
                let wanted = self.session_identity.shown();
                self.session_identity.revert();
                self.session_identity_asked = Some(wanted);
                self.write_session_identity(wanted, cx);
            }
            Report::Retry => {
                if let Some(wanted) = self.session_identity_asked {
                    self.write_session_identity(wanted, cx);
                }
            }
        }
    }

    /// Writes `wanted` over the file's values through the managed path, off the
    /// UI thread, and keeps it for a retry unless the write lands.
    fn write_session_identity(&mut self, wanted: SessionIdentity, cx: &mut Context<Self>) {
        let committed = self.session_identity.committed();
        let load = self.loader(cx);
        self.save_with_completion(
            move || {
                let path = spaceport_settings::Config::path().map_err(crate::Error::from)?;
                save(&path, &committed, &wanted).map_err(crate::Error::from)
            },
            load,
            false,
            move |this| {
                // The reload reads the values back; nothing waits to be retried.
                this.session_identity_asked = None;
            },
            cx,
        );
    }
}
