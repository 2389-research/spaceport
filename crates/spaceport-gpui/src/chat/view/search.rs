// ABOUTME: Draws the chat view's search bar: field, count, excerpt, controls and notice.
// ABOUTME: Plain text only: excerpts and notices are drawn, never executed.

use super::{super::ChatStep, *};

/// What a bar button does.
#[derive(Clone, Copy)]
enum BarAction {
    Previous,
    Next,
    Refresh,
}

/// One icon control of the bar, named for a screen reader.
fn bar_button(
    theme: &Theme,
    pane_id: &str,
    cx: &mut Context<SpaceportWindow>,
    id: &'static str,
    icon: &'static str,
    label: String,
    action: BarAction,
) -> Stateful<Div> {
    let pane = pane_id.to_owned();
    div()
        .id(id)
        .debug_selector(move || id.into())
        .role(Role::Button)
        .aria_label(label)
        .flex_none()
        .size(px(22.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(corners::CONTROL))
        .cursor_pointer()
        .hover(|button| button.bg(rgb(theme.active)))
        .child(
            svg()
                .path(icon)
                .size(px(13.))
                .text_color(rgb(theme.foreground)),
        )
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
            cx.stop_propagation();
            match action {
                BarAction::Previous => this.step_chat_search(&pane, ChatStep::Previous, cx),
                BarAction::Next => this.step_chat_search(&pane, ChatStep::Next, cx),
                BarAction::Refresh => this.refresh_chat_search(&pane, cx),
            }
        }))
}

impl SpaceportWindow {
    /// The chat's search bar, drawn inline between the header and the
    /// transcript list while the search is open: the field, the count, the
    /// shown hit's line, the step and Refresh controls, and the notice line.
    pub(super) fn render_chat_search(
        &self,
        chat: &ChatPane,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let search = &chat.search;
        let input = search.input()?.clone();
        let theme = &self.theme;
        let pane_id = chat.target.pane_id.clone();
        let count = search.count();
        let excerpt = search.excerpt();
        let notice = search.notice();
        let refresh = search.refresh_offered();
        let row = div()
            .flex()
            .items_center()
            .gap(px(6.))
            .child(div().flex_1().min_w_0().child(input))
            .children(count.map(|count| {
                div()
                    .debug_selector(|| "chat-search-count".into())
                    .flex_none()
                    .text_color(rgb(theme.subtext()))
                    .child(count)
            }))
            .child(bar_button(
                theme,
                &pane_id,
                cx,
                "chat-search-previous",
                "icons/chevron-up.svg",
                fl!("chat-search-previous"),
                BarAction::Previous,
            ))
            .child(bar_button(
                theme,
                &pane_id,
                cx,
                "chat-search-next",
                "icons/chevron-down.svg",
                fl!("chat-search-next"),
                BarAction::Next,
            ))
            .when(refresh, |row| {
                row.child(bar_button(
                    theme,
                    &pane_id,
                    cx,
                    "chat-search-refresh",
                    "icons/refresh.svg",
                    fl!("chat-search-refresh"),
                    BarAction::Refresh,
                ))
            });
        Some(
            div()
                .id("chat-search-bar")
                .debug_selector(|| "chat-search".into())
                .role(Role::Region)
                .aria_label(fl!("chat-search-label"))
                .flex_none()
                .flex()
                .flex_col()
                .gap(px(4.))
                .px(px(12.))
                .py(px(6.))
                .border_b_1()
                .border_color(rgb(theme.active))
                .text_size(px((self.chat_text_size() - 2.).max(10.)))
                .child(row)
                .children(excerpt.map(|excerpt| {
                    div()
                        .debug_selector(|| "chat-search-excerpt".into())
                        .min_w_0()
                        .truncate()
                        .text_color(rgb(theme.subtext()))
                        .child(excerpt)
                }))
                .children(notice.map(|notice| {
                    div()
                        .debug_selector(|| "chat-search-notice".into())
                        .min_w_0()
                        .text_color(rgb(theme.subtext()))
                        .child(notice)
                }))
                .into_any_element(),
        )
    }
}
