//! The Settings row's layout, and the heading and note that frame a page's
//! rows: one path for a title, the description or disabled reason under it and
//! the controls on its trailing edge.
//!
//! A catalogued row ([`crate::ui::row`]) and a row built from data
//! ([`data_row`]) both build through [`Row`], so the two cannot lay out
//! differently. This module reads no catalog entry, words no source tag of its
//! own, draws no selector and writes no preference: the entry lookup, the tag's
//! words, the selectors and the window's saves are their own. A tag arrives as
//! the value a row was given, and `source` draws it.
use super::source::{self, Source};
use gpui::{prelude::*, *};
use spaceport_settings::Theme;
use spaceport_widgets::controls::ROW_HEIGHT;
use spaceport_widgets::direction::Logical;

/// A section heading, with the tag of the app that holds its settings where
/// `tag` names one.
pub fn section(theme: &Theme, title: &str, tag: Option<Source>) -> Div {
    div()
        .row()
        .items_center()
        .gap(px(6.))
        .mt(px(22.))
        .pb(px(6.))
        .border_b_1()
        .border_color(rgb(theme.active))
        .text_size(px(11.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(theme.subtext()))
        .child(title.to_uppercase())
        .children(tag.map(|held| source::tag(theme, held)))
}

/// A line of explanation under the controls it describes.
pub fn note(theme: &Theme, text: impl Into<SharedString>) -> Div {
    div()
        .min_w_0()
        .text_color(rgb(theme.muted))
        .child(text.into())
}

pub struct Row {
    theme: Theme,
    id: SharedString,
    title: SharedString,
    description: Option<SharedString>,
    tag: Option<Source>,
    disabled: Option<SharedString>,
    controls: Vec<AnyElement>,
}

/// A row the catalog does not list because it is built from data: a search
/// result, or one row per SSH host.
pub fn data_row(theme: &Theme, id: impl Into<SharedString>, title: impl Into<SharedString>) -> Row {
    Row {
        theme: theme.clone(),
        id: id.into(),
        title: title.into(),
        description: None,
        tag: None,
        disabled: None,
        controls: Vec::new(),
    }
}

impl Row {
    /// Sets the text under the title. On a catalogued row this replaces the
    /// entry's description, for a page that reports state or data there.
    pub fn description(mut self, text: impl Into<SharedString>) -> Self {
        self.description = Some(text.into());
        self
    }
    pub fn tag(mut self, source: Source) -> Self {
        self.tag = Some(source);
        self
    }
    /// Dims the row's text and shows `reason` in place of the description.
    /// Its controls dim themselves when the caller builds them disabled.
    pub fn disabled(mut self, reason: impl Into<SharedString>) -> Self {
        self.disabled = Some(reason.into());
        self
    }
    pub fn control(mut self, control: impl IntoElement) -> Self {
        self.controls.push(control.into_any_element());
        self
    }
    /// A switch, named for a screen reader by the row's title.
    pub fn switch(self, switch: Stateful<Div>) -> Self {
        let title = self.title.clone();
        self.control(switch.aria_label(title))
    }
}

/// A row is a group named by its title, with its description as the help a
/// screen reader reads after it, so its unnamed controls are heard in context.
impl IntoElement for Row {
    type Element = Stateful<Div>;
    fn into_element(self) -> Stateful<Div> {
        let id = self.id.clone();
        let title = self.title.clone();
        let help = self.disabled.clone().or_else(|| self.description.clone());
        self.into_div()
            .id(ElementId::Name(format!("{id}-row").into()))
            .role(Role::Group)
            .aria_label(title)
            .when_some(help, |row, help| row.aria_description(help))
    }
}

impl Row {
    /// The row without its group, for a caller that makes the whole row one
    /// control, as search results do.
    pub fn into_div(self) -> Div {
        let theme = &self.theme;
        let id = self.id.clone();
        let title_id = format!("{id}-title");
        let desc_id = format!("{id}-description");
        let tag_id = format!("{id}-tag");
        let dimmed = self.disabled.is_some();
        let tracked = id.clone();
        let reason_id = format!("{id}-reason");
        // A disabled row shows its reason instead of the description.
        let (description, desc_id) = match self.disabled {
            Some(reason) => (Some(reason), reason_id),
            None => (self.description, desc_id),
        };
        div()
            .debug_selector(move || id.to_string())
            .relative()
            .row()
            .items_center()
            .gap(px(16.))
            .min_h(px(ROW_HEIGHT))
            .py(px(6.))
            .border_b_1()
            .border_color(rgb(theme.active))
            .child(crate::bounds::track_bounds(tracked))
            .child(
                // Only the text dims: a control a disabled row cannot use is
                // built disabled and dims itself, and GPUI multiplies nested
                // opacity, so dimming the whole row would show it at 25 %.
                div()
                    .flex_1()
                    .min_w_0()
                    .when(dimmed, |text| text.opacity(0.5))
                    .child(
                        div()
                            .debug_selector(move || title_id.clone())
                            .row()
                            .items_center()
                            .gap(px(6.))
                            .text_size(px(12.))
                            .font_weight(FontWeight::MEDIUM)
                            .child(self.title)
                            .children(self.tag.map(|held| {
                                source::tag(theme, held).debug_selector(move || tag_id.clone())
                            })),
                    )
                    .children(description.map(|text| {
                        div()
                            .debug_selector(move || desc_id.clone())
                            .text_size(px(11.))
                            .line_height(px(15.))
                            .text_color(rgb(theme.subtext()))
                            .child(text)
                    })),
            )
            .child(
                div()
                    .row()
                    .items_center()
                    .gap(px(8.))
                    .flex_none()
                    .children(self.controls),
            )
    }
}

#[cfg(test)]
mod tests;
