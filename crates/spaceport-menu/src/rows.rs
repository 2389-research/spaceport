//! The rows a menu page lists: the words and selectors the app prepared, and
//! the one way every page paints a row — an item, the dimmed text beside it,
//! and the mark before it.
//!
//! A row carries no message and no window: the app words every label and
//! names every selector its tests read, and hands back what resting on a row
//! and pressing it do through `interact`.

use crate::chrome::Text;
use crate::keybinds::render::keycaps;
use gpui::prelude::*;
use gpui::*;
use spaceport_settings::{Theme, corners};
use spaceport_widgets::direction::Logical;

/// How large a row's mark draws, and the room a row without one keeps so its
/// labels line up with a row that has one.
pub const MARK_SIZE: f32 = 14.;

/// The mark a row draws before its label.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    /// An icon, by its asset path.
    Icon(&'static str),
    /// The room an icon takes, for a page that keeps its labels in line.
    Room,
}

/// The dimmed text a row shows after its label.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Detail {
    /// The text's own debug selector, which the app's tests read.
    pub selector: String,
    /// What it says.
    pub text: String,
    /// The widest it may draw, for a page that caps it to keep its rows
    /// narrow.
    pub max_width: Option<f32>,
}

/// A row's second line, under its label: the command the row runs, or why a
/// row has no command to be.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sub {
    /// The line's own debug selector, which the app's tests read.
    pub selector: String,
    /// What it says.
    pub text: String,
    /// Whether the line draws in the accent colour, for a row that names no
    /// catalog command.
    pub accent: bool,
}

/// A row a page lists, as the app prepared it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Row {
    /// What the row shows.
    pub label: String,
    /// The row's debug selector, which also names its element.
    pub selector: String,
    /// The label's own debug selector, where a page's tests read one.
    pub label_selector: Option<String>,
    /// The dimmed text after the label.
    pub detail: Option<Detail>,
    /// The mark before the label.
    pub mark: Option<Mark>,
    /// The second line under the label, which makes the row two lines tall.
    pub sub: Option<Sub>,
    /// The shortcut the row runs by, drawn as keycaps beside its label, in the
    /// keymap's own spelling (`cmd-shift-p`).
    pub shortcut: Option<String>,
    /// What a reader hears about the row beyond its label: the shortcut in
    /// words, or why the row has no command.
    pub description: Option<String>,
    /// Whether the selected row draws the keyboard focus ring.
    pub focus_ring: bool,
}

/// One row, painted, before the page wires what resting on it and pressing it
/// do. `text` is the chrome's font, so a row is as tall as the page's others.
pub fn line(text: &Text, theme: &Theme, row: &Row, selected: bool) -> Stateful<Div> {
    let selector = row.selector.clone();
    let stacked = row.sub.is_some();
    let line = div()
        .id(selector.clone())
        .debug_selector(move || selector)
        .role(Role::MenuItem)
        .aria_label(row.label.clone())
        .when_some(row.description.clone(), |line, words| {
            line.aria_description(words)
        })
        .when_some(row.shortcut.clone(), |line, keys| {
            line.aria_keyshortcuts(keys)
        })
        .when(selected, |line| line.aria_active_descendant())
        .min_h(px(if stacked { 38. } else { text.line_height + 12. }))
        .px(px(8.))
        .row()
        .gap(px(8.))
        .cursor_pointer()
        .when(selected, |line| line.bg(rgb(theme.active)))
        .when(selected && row.focus_ring, |line| {
            line.shadow(spaceport_widgets::focus::ring(theme))
        })
        .hover(|line| line.bg(rgb(theme.active)))
        .when(!stacked, |line| line.items_center())
        .when(stacked, |line| line.items_start().py(px(4.)));
    let line = match row.mark {
        Some(Mark::Icon(path)) => line.child(
            svg()
                .path(path)
                .size(px(MARK_SIZE))
                .flex_none()
                .text_color(rgb(theme.muted)),
        ),
        Some(Mark::Room) => line.child(div().size(px(MARK_SIZE)).flex_none()),
        None => line,
    };
    let label = row_label(row);
    let line = match &row.sub {
        Some(sub) => line.child(sub_column(text, theme, label, sub)),
        None => line.child(label.flex_grow(1.)),
    };
    let line = match &row.detail {
        Some(detail) => line.child(detail_line(theme, detail)),
        None => line,
    };
    match &row.shortcut {
        Some(shortcut) if !shortcut.is_empty() => {
            line.child(shortcut_caps(text, theme, row, shortcut))
        }
        _ => line,
    }
}

/// The row's label, with a page's own selector where it reads one.
fn row_label(row: &Row) -> Div {
    let label = div().min_w_0().truncate().child(row.label.clone());
    match &row.label_selector {
        Some(selector) => {
            let selector = selector.clone();
            label.debug_selector(move || selector)
        }
        None => label,
    }
}

/// The label with a row's second line under it, in a column of its own.
fn sub_column(text: &Text, theme: &Theme, label: Div, sub: &Sub) -> Div {
    let selector = sub.selector.clone();
    let colour = if sub.accent {
        theme.primary()
    } else {
        theme.muted
    };
    div()
        .flex()
        .flex_col()
        .flex_grow(1.)
        .min_w_0()
        .child(label)
        .child(
            div()
                .debug_selector(move || selector)
                .truncate()
                .text_size(px(text.size * 0.78))
                .text_color(rgb(colour))
                .child(sub.text.clone()),
        )
}

/// The dimmed text a row shows after its label.
fn detail_line(theme: &Theme, detail: &Detail) -> Div {
    let selector = detail.selector.clone();
    div()
        .debug_selector(move || selector)
        .flex_none()
        .when_some(detail.max_width, |detail, width| detail.max_w(px(width)))
        .truncate()
        .text_color(rgb(theme.muted))
        .child(detail.text.clone())
}

/// The shortcut a row runs by, drawn as keycaps beside its label.
fn shortcut_caps(text: &Text, theme: &Theme, row: &Row, shortcut: &str) -> Div {
    let selector = format!("{}-keys", row.selector);
    div()
        .debug_selector(move || selector)
        .flex_none()
        .flex()
        .gap(px(3.))
        .pt(px(2.))
        .children(keycaps(shortcut).map(|key| {
            div()
                .flex_none()
                .px(px(6.))
                .py(px(2.))
                .rounded(px(corners::SMALL))
                .border_1()
                .border_color(rgb(theme.active))
                .bg(rgb(theme.background))
                .text_size(px(text.size * 0.85))
                .font_weight(FontWeight::MEDIUM)
                .child(key)
        }))
}

/// A section's heading, above the rows that list under it. `id` is the
/// heading's own stable name, so its element id reads the same in every
/// language.
pub fn heading(text: &Text, theme: &Theme, id: &str, heading: &str) -> Stateful<Div> {
    div()
        .id(SharedString::from(format!("menu-heading-{id}")))
        .pt(px(9.))
        .pb(px(3.))
        .px(px(8.))
        .text_size(px(text.size * 0.78))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(theme.muted))
        .role(Role::Label)
        .aria_label(heading.to_owned())
        .child(heading.to_owned())
}

/// `rows` in order, each an item `interact` takes back wired with what resting
/// on it and pressing it do, which only the window knows.
pub fn list<'a>(
    text: &'a Text,
    theme: &'a Theme,
    rows: &'a [Row],
    selected: Option<usize>,
    mut interact: impl FnMut(usize, Stateful<Div>) -> Stateful<Div> + 'a,
) -> impl Iterator<Item = Stateful<Div>> + 'a {
    rows.iter().enumerate().map(move |(index, row)| {
        let line = line(text, theme, row, Some(index) == selected);
        interact(index, line)
    })
}
