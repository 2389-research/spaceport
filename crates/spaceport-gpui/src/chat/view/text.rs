//! Selection for prepared fallback lines and the plain text of activity cards.

use super::{
    rich::open_web_link,
    selection::{Fragment, Scope},
};
use crate::chat::selection::{Cell, Region};
use crate::{SpaceportWindow, browser::WebUrl, release_notes};
use gpui::{prelude::*, *};
use spaceport_chat_protocol::EntryId;

impl SpaceportWindow {
    pub(in crate::chat) fn chat_text_scope<'a>(
        &'a self,
        pane_id: &'a str,
        entry: EntryId,
        region: Region,
    ) -> Option<Scope<'a>> {
        let chat = self.chats.pane(pane_id)?;
        Some(Scope::new(
            pane_id,
            entry,
            region,
            chat.prepared.text(),
            &chat.selection,
            &chat.text_geometry,
        ))
    }

    /// The selection document's text at `cell` of `region`, drawn
    /// selectable: what is drawn is what is selected and copied. `None`
    /// where the document holds no text.
    pub(super) fn render_chat_segment(
        &self,
        pane_id: &str,
        entry: EntryId,
        region: Region,
        cell: Cell,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        let scope = self.chat_text_scope(pane_id, entry, region)?;
        let fragment = scope.fragment(cell)?;
        let text = SharedString::from(scope.segment(cell)?.shared());
        let styled = fragment.styled(text, [], &self.theme);
        let layout = styled.layout().clone();
        Some(fragment.wrap(div().min_w_0().child(styled), layout, cx))
    }

    /// One run of an entry's plain text, at `cell` of `region`: the
    /// document's segment. The document is projected whenever the transcript
    /// or a card's fold changes, before the row is drawn; `fallback` is what
    /// the row shows, plain, should the document hold no text there, so a
    /// row is never blank.
    pub(super) fn render_chat_text(
        &self,
        pane_id: &str,
        entry: EntryId,
        region: Region,
        cell: Cell,
        fallback: impl FnOnce() -> String,
        cx: &mut Context<Self>,
    ) -> Div {
        self.render_chat_segment(pane_id, entry, region, cell, cx)
            .unwrap_or_else(|| {
                // Nothing prepared yet: the plain text keeps the rhythm the
                // prepared prose is set in, so the row does not shift when
                // its parts land.
                div()
                    .line_height(relative(super::rich::rhythm::LINE_HEIGHT))
                    .child(fallback())
            })
    }

    pub(super) fn render_chat_lines(
        &self,
        id: &'static str,
        scope: Option<Scope<'_>>,
        lines: &[release_notes::Line],
        cx: &mut Context<Self>,
    ) -> Div {
        let accent = self.theme.ink(self.theme.palette[4]);
        div()
            .flex()
            .flex_col()
            .gap(px(2.))
            .min_w_0()
            .children(lines.iter().enumerate().map(|(index, line)| {
                let fragment = scope
                    .as_ref()
                    .and_then(|scope| scope.fragment(Cell::row(index)));
                let content = if let Some(fragment) = fragment {
                    let styled = fragment.styled(
                        line.text.clone(),
                        release_notes::line_highlights(line, &self.theme, accent),
                        &self.theme,
                    );
                    let layout = styled.layout().clone();
                    let inner = chat_line_content(
                        ("chat-line-link", index),
                        styled,
                        line,
                        Some(fragment.clone()),
                        cx.entity().downgrade(),
                    );
                    fragment
                        .wrap(div().min_w_0().child(inner), layout, cx)
                        .into_any_element()
                } else if matches!(
                    line.kind,
                    release_notes::Kind::Heading
                        | release_notes::Kind::Code
                        | release_notes::Kind::Table
                ) {
                    line.text.clone().into_any_element()
                } else {
                    let styled = StyledText::new(line.text.clone())
                        .with_highlights(release_notes::line_highlights(line, &self.theme, accent));
                    chat_line_content((id, index), styled, line, None, cx.entity().downgrade())
                };
                release_notes::line_with(
                    id,
                    index,
                    line,
                    &self.theme,
                    &self.config.terminal,
                    content,
                )
            }))
    }
}

fn chat_line_content(
    id: (&'static str, usize),
    styled: StyledText,
    line: &release_notes::Line,
    guard: Option<Fragment>,
    view: WeakEntity<SpaceportWindow>,
) -> AnyElement {
    if line.links.is_empty() {
        return styled.into_any_element();
    }
    let links = line.links.clone();
    let text = line.text.clone();
    InteractiveText::new(id, styled)
        .on_click(
            links.iter().map(|link| link.range.clone()).collect(),
            move |clicked, window, cx| {
                if !guard.as_ref().is_none_or(Fragment::allows_link) {
                    return;
                }
                let Some(link) = links.get(clicked) else {
                    return;
                };
                let shown = text.get(link.range.clone()).unwrap_or_default();
                if let Ok(url) = WebUrl::try_from(link.url.as_str()) {
                    open_web_link(&view, &url, shown, window, cx);
                }
            },
        )
        .into_any_element()
}
