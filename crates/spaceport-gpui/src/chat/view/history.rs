//! The top of a conversation the program has trimmed: the entries dropped to
//! keep the transcript bounded are named above the oldest one kept, so nothing
//! is silently missing. The program reports that entries went, not how many,
//! so the boundary says only that.

use super::*;
use crate::fonts::StyledFont;

/// Space between the boundary's rule and its note, in ems of the text.
const GAP: f32 = 0.55;

impl SpaceportWindow {
    /// The boundary above the oldest entry kept, when the program dropped
    /// earlier entries to keep the transcript bounded. `None` while the
    /// transcript holds its whole history.
    pub(super) fn render_chat_history(&self, chat: &ChatPane) -> Option<AnyElement> {
        if !chat.session.transcript().truncated {
            return None;
        }
        let theme = &self.theme;
        let note = history_note();
        let rule = |id: &'static str| {
            div()
                .id(id)
                .flex_1()
                .min_w(px(8.))
                .h(px(1.))
                .bg(rgb(theme.active))
        };
        let pane = chat.target.pane_id.clone();
        Some(
            self.chat_column(
                div()
                    .id(SharedString::from(format!("chat-history-{pane}")))
                    .debug_selector(|| "chat-history-boundary".into())
                    .role(Role::Label)
                    .aria_label(note.clone())
                    .flex()
                    .items_center()
                    .gap(px(self.chat_text_size() * GAP))
                    .px(px(12.))
                    .py(px(6.))
                    .min_w_0()
                    .text_size(self.chat_small_text())
                    .text_font(&self.config.ui)
                    .text_color(rgb(theme.subtext()))
                    .child(rule("chat-history-rule-leading"))
                    .child(div().min_w_0().text_align(TextAlign::Center).child(note))
                    .child(rule("chat-history-rule-trailing")),
            )
            .into_any_element(),
        )
    }
}

/// What the boundary says. It names no count: the program reports that
/// entries were dropped, never how many, and a number this window cannot
/// know would be a lie.
pub(super) fn history_note() -> String {
    fl!("chat-history-dropped")
}

#[cfg(test)]
mod tests;
