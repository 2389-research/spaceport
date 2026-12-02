//! The theme page as it draws: the header naming the device with the Close
//! button, the field the app typed a filter into, the rows the picker lists,
//! and the footer that says what the keys do or why the last choice was
//! refused.
//!
//! The app lists the rows, scrolls them, words every line, and keeps what
//! resting on a row and pressing it do; what is here is the layout, the paint,
//! and the element ids the page and its rows are found by: `device-theme`,
//! `device-theme-close`, `device-theme-row-{i}`, `device-theme-current-{i}`
//! (the Current word on the saved row), and `device-theme-status`.

use crate::chrome::Text;
use gpui::prelude::*;
use gpui::*;
use spaceport_settings::{Theme, corners};

/// The room a row takes beyond its line. Every row of the page takes the same
/// room, which a list that scrolls measures once and draws the rest at.
const ROW_ROOM: f32 = 20.;

/// What the page says, as the app worded it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Words {
    /// The Close button's word.
    pub close: String,
    /// The word after the row whose theme the device already saves.
    pub current: String,
    /// What the footer says: the refusal the last choice earned, or what the
    /// keys do to the row they are on.
    pub status: String,
    /// What the header says, naming the device the page is for.
    pub title: String,
}

/// What pressing one of the page's controls asks the window to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// Close the page without choosing a row.
    Close,
}

/// One row of the page, as the app prepared it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Line<'a> {
    /// The word drawn after the row when the device already saves this theme,
    /// so the page says which one it is on.
    pub current: Option<&'a str>,
    /// The theme's name, or the word that stands for the app's own theme.
    pub label: &'a str,
    /// Whether the keys are on this row.
    pub selected: bool,
}

/// One row of the page, painted before the app wires what resting on it and
/// pressing it do: the label at `index`, and the word `line.current` after it
/// when the device already saves that theme.
pub fn row(text: &Text, theme: &Theme, index: usize, line: Line<'_>) -> Stateful<Div> {
    div()
        .id(index)
        .debug_selector(move || format!("device-theme-row-{index}"))
        .w_full()
        .h(px(text.line_height + ROW_ROOM))
        .px(px(16.))
        .flex()
        .items_center()
        .gap(px(8.))
        .cursor_pointer()
        .when(line.selected, |row| row.bg(rgb(theme.active)))
        .hover(|row| row.bg(rgb(theme.active)))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .child(line.label.to_owned()),
        )
        .children(line.current.map(|current| {
            div()
                .debug_selector(move || format!("device-theme-current-{index}"))
                .text_color(rgb(theme.muted))
                .child(current.to_owned())
        }))
}

/// The page around `list`: its header, carrying `search` — the field the app
/// built — and the Close button `interact` takes back wired with what pressing
/// it does, the rows `list` holds, and the footer that says what the keys do.
pub fn frame(
    text: &Text,
    theme: &Theme,
    words: &Words,
    search: AnyElement,
    list: AnyElement,
    mut interact: impl FnMut(Action, Stateful<Div>) -> Stateful<Div>,
) -> Div {
    let close = interact(
        Action::Close,
        div()
            .id("device-theme-close")
            .debug_selector(|| "device-theme-close".into())
            .px_2()
            .py_1()
            .cursor_pointer()
            .rounded(px(corners::CONTROL))
            .hover(|button| button.bg(rgb(theme.active)))
            .child(words.close.clone()),
    );
    let header = div()
        .flex_none()
        .p(px(16.))
        .border_b_1()
        .border_color(rgb(theme.active))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(12.))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .text_size(px(text.size * 1.35))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(words.title.clone()),
                )
                .child(close),
        )
        .child(div().pt(px(12.)).child(search));
    div()
        .debug_selector(|| "device-theme".into())
        .flex()
        .flex_col()
        .size_full()
        .min_h_0()
        .child(header)
        .child(list)
        .child(
            div()
                .debug_selector(|| "device-theme-status".into())
                .flex_none()
                .px(px(16.))
                .py(px(10.))
                .border_t_1()
                .border_color(rgb(theme.active))
                .text_color(rgb(theme.muted))
                .child(words.status.clone()),
        )
}
