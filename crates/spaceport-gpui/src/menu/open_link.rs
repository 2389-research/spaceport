//! Asks before opening a terminal hyperlink whose scheme is not one that
//! opens directly, or whose text names another site than it opens. Terminal
//! output is untrusted, so the user sees the whole address first and nothing
//! opens unless they say so.

// i18n: migrated
use super::Page;
use crate::{
    SpaceportWindow,
    disguise::{DisguisedLink, Promise},
    fonts::StyledFont,
    i18n::fl,
    terminal::ExternalUrl,
};
use gpui::{prelude::*, *};

/// The link a question is about, and why it asks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum LinkQuestion {
    /// Its text breaks a promise.
    Disguised(DisguisedLink),
    /// It starts another application.
    External(ExternalUrl),
}

impl LinkQuestion {
    fn address(&self) -> &str {
        match self {
            Self::Disguised(link) => link.url.as_str(),
            Self::External(url) => url.as_str(),
        }
    }
}

impl SpaceportWindow {
    /// Shows the question for `link`, unless another page holds the window.
    pub(crate) fn ask_to_open_link(
        &mut self,
        link: LinkQuestion,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.menu.page.is_some() || !self.open_menu(window, cx) {
            return;
        }
        self.menu.open_link = Some(link);
        self.menu.page = Some(Page::OpenLink);
    }

    /// Answers the question as its first button does. A link that hides where
    /// it goes puts cancelling first, so a hurried Enter opens nothing.
    pub(in crate::menu) fn answer_open_link(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match self.menu.open_link {
            Some(LinkQuestion::Disguised(_)) => self.dismiss_menu(window, cx),
            Some(LinkQuestion::External(_)) | None => self.confirm_open_link(window, cx),
        }
    }

    /// Opens the address the question is about, and closes the question.
    pub(in crate::menu) fn confirm_open_link(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let link = self.menu.open_link.take();
        self.dismiss_menu(window, cx);
        if let Some(link) = link {
            cx.open_url(link.address());
        }
    }

    pub(in crate::menu) fn render_open_link(&self, cx: &mut Context<Self>) -> Div {
        match &self.menu.open_link {
            None => div(),
            Some(LinkQuestion::Disguised(link)) => self.render_disguised_link(link, cx),
            Some(LinkQuestion::External(url)) => div()
                .debug_selector(|| "open-link".into())
                .child(question_title(fl!("open-link-title")))
                .child(div().px(px(8.)).child(self.link_box(url.to_string())))
                .child(self.link_note(fl!("open-link-note")))
                .child(
                    button_row()
                        .child(self.open_link_button(fl!("open-link-yes"), true, cx))
                        .child(self.keep_link_button(fl!("open-link-no"), false, cx)),
                ),
        }
    }

    /// The site stands on its own line: a long user name before it, or a long
    /// path after it, cannot push it out of view.
    fn render_disguised_link(&self, link: &DisguisedLink, cx: &mut Context<Self>) -> Div {
        let (title, note, open) = match link.broken {
            Promise::Secure => (
                fl!("open-link-insecure-title"),
                fl!("open-link-insecure-note"),
                fl!("open-link-insecure-yes"),
            ),
            Promise::Site => (
                fl!("open-link-site-title"),
                fl!("open-link-site-note"),
                fl!("open-link-site-yes"),
            ),
        };
        let danger = crate::menu::danger(&self.theme);
        let address = link.url.as_str();
        let warned = match link.broken {
            Promise::Secure => 0.."http".len(),
            Promise::Site => link.url.host_range(),
        };
        let highlight = HighlightStyle {
            color: Some(danger.into()),
            font_weight: Some(FontWeight::BOLD),
            ..Default::default()
        };
        let row = |label: String, value: Div| {
            div()
                .px(px(8.))
                .pb(px(8.))
                .child(div().text_color(rgb(self.theme.muted)).child(label))
                .child(value)
        };
        let lookalike = link
            .url
            .host()
            .split('.')
            .any(|part| part.starts_with("xn--"));
        div()
            .debug_selector(|| "open-link".into())
            .child(question_title(title))
            .child(row(fl!("open-link-text"), self.link_box(link.text.clone())))
            .child(row(
                fl!("open-link-site"),
                self.link_box(link.url.host().to_owned())
                    .debug_selector(|| "open-link-site".into())
                    .font_weight(FontWeight::BOLD)
                    .when(link.broken == Promise::Site, |site| site.text_color(danger)),
            ))
            .child(row(
                fl!("open-link-url"),
                self.link_box(
                    StyledText::new(address.to_owned()).with_highlights([(warned, highlight)]),
                )
                .max_h(px(self.config.ui.line_height() * 5.)),
            ))
            .child(self.link_note(note))
            .when(lookalike, |panel| {
                panel.child(
                    self.link_note(fl!("open-link-lookalike-note"))
                        .debug_selector(|| "open-link-lookalike".into()),
                )
            })
            .child(
                button_row()
                    .child(self.keep_link_button(fl!("open-link-cancel"), true, cx))
                    .child(self.open_link_button(open, false, cx)),
            )
    }

    fn link_box(&self, value: impl IntoElement) -> Div {
        div()
            .debug_selector(|| "open-link-url".into())
            .rounded(px(crate::config::corners::CONTROL))
            .bg(rgb(self.theme.active))
            .px(px(10.))
            .py(px(6.))
            .overflow_hidden()
            .text_font(&self.config.terminal)
            .child(value)
    }

    fn link_note(&self, note: String) -> Div {
        div()
            .p(px(8.))
            .text_color(rgb(self.theme.muted))
            .child(note)
    }

    fn open_link_button(
        &self,
        label: String,
        primary: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        self.link_button("open-link-yes", label, primary)
            .on_click(cx.listener(|this, _, window, cx| {
                cx.stop_propagation();
                this.confirm_open_link(window, cx);
            }))
    }

    fn keep_link_button(
        &self,
        label: String,
        primary: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        self.link_button("open-link-no", label, primary)
            .on_click(cx.listener(|this, _, window, cx| {
                cx.stop_propagation();
                this.dismiss_menu(window, cx);
            }))
    }

    fn link_button(&self, id: &'static str, label: String, primary: bool) -> Stateful<Div> {
        let active = rgb(self.theme.active);
        div()
            .id(id)
            .debug_selector(move || id.into())
            .role(Role::Button)
            .aria_label(label.clone())
            .p(px(8.))
            .rounded(px(crate::config::corners::CONTROL))
            .when(primary, |button| button.bg(active))
            .when(!primary, |button| button.hover(|s| s.bg(active)))
            .cursor_pointer()
            .child(label)
    }
}

fn question_title(title: String) -> Div {
    div()
        .p(px(8.))
        .font_weight(FontWeight::SEMIBOLD)
        .child(title)
}

fn button_row() -> Div {
    div().flex().flex_wrap().gap(px(8.)).p(px(8.))
}
