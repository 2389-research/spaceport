//! Explicit rich-text links use the pane's existing document-opening policy.
//! Paths from SSH conversations stay visible and never address this laptop.
//! Web links whose text names another site ask first, as terminal links do.

use super::*;
use crate::{
    browser::WebUrl,
    chat::{Target, rich::remote_content},
    menu::LinkQuestion,
    terminal::{PaneLink, RowLink, file_target},
};
use spaceport_chat_protocol::Cursor;
use std::borrow::Cow;

#[derive(Clone)]
pub(super) struct Links {
    view: WeakEntity<SpaceportWindow>,
    target: Option<Target>,
    cursor: Option<Cursor>,
    selection_epoch: u64,
    local: bool,
}

impl Links {
    pub(super) fn new(
        view: &SpaceportWindow,
        pane_id: &str,
        cx: &Context<SpaceportWindow>,
    ) -> Self {
        let pane = view.chats.pane(pane_id);
        Self {
            view: cx.entity().downgrade(),
            target: pane.map(|pane| pane.target.clone()),
            cursor: pane.and_then(|pane| pane.session.since()),
            selection_epoch: view.selection_epoch,
            local: pane.is_some_and(|pane| pane.target.is_local()),
        }
    }

    pub(super) fn content<'a>(&self, content: &'a [Inline]) -> Cow<'a, [Inline]> {
        if self.local {
            Cow::Borrowed(content)
        } else {
            remote_content(content)
        }
    }

    pub(super) fn open(&self, destination: &str, text: &str, window: &mut Window, cx: &mut App) {
        if let Ok(url) = WebUrl::try_from(destination) {
            open_web_link(&self.view, &url, text, window, cx);
            return;
        }
        let Some(target) = self.target.as_ref().filter(|_| self.local) else {
            return;
        };
        let Some(link) = file_target(destination) else {
            return;
        };
        let _ = self.view.update(cx, |view, cx| {
            let current = view
                .chats
                .pane(&target.pane_id)
                .is_some_and(|pane| pane.is_current(target, self.cursor));
            if !current || view.selected_is_remote() || view.selection_epoch != self.selection_epoch
            {
                return;
            }
            let Some(file) = view.file_link(PaneLink {
                pane_id: target.pane_id.clone(),
                link: RowLink {
                    target: link,
                    row: 0,
                    columns: 0..0,
                    continued: Vec::new(),
                },
            }) else {
                return;
            };
            view.open_file_link(file, cx);
        });
    }
}

/// Opens a chat web link, asking first when its shown text names another
/// site; the question is the one terminal links use.
pub(in crate::chat::view) fn open_web_link(
    view: &WeakEntity<SpaceportWindow>,
    url: &WebUrl,
    text: &str,
    window: &mut Window,
    cx: &mut App,
) {
    if let Some(link) = crate::disguise::DisguisedLink::from_text(text, url) {
        let _ = view.update(cx, |view, cx| {
            view.ask_to_open_link(LinkQuestion::Disguised(link), window, cx);
        });
        return;
    }
    cx.open_url(url.as_str());
}

/// The visible text of the link at `at`, joined from the neighbouring pieces
/// with the same destination: a label may be split into styled pieces, such
/// as code or bold text, that still read as one address.
pub(super) fn link_text(content: &[Inline], at: usize, url: &str) -> String {
    let linked = |part: &Inline| match part {
        Inline::Text(_, style) => style.link.as_deref() == Some(url),
        Inline::Break => true,
        Inline::Math { .. } => false,
    };
    let mut start = content[..at]
        .iter()
        .rposition(|part| !linked(part))
        .map_or(0, |index| index + 1);
    let mut end = content[at..]
        .iter()
        .position(|part| !linked(part))
        .map_or(content.len(), |index| at + index);
    while start < end && matches!(content[start], Inline::Break) {
        start += 1;
    }
    while end > start && matches!(content[end - 1], Inline::Break) {
        end -= 1;
    }
    content[start..end]
        .iter()
        .filter_map(|part| match part {
            Inline::Text(text, _) => Some(text.as_str()),
            Inline::Break => Some(" "),
            Inline::Math { .. } => None,
        })
        .collect()
}

#[cfg(test)]
mod tests;
