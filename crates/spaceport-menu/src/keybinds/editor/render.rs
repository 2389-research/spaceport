//! The shortcut editor as it draws: the heading that names the command, the
//! field the app built, the two lines that say how a shortcut is written and
//! what it replaces, the refusal the last save earned, and the buttons that
//! save the draft, unbind it, reset it or close it.
//!
//! The app keeps the keymap, the field, its focus and every save; what is here
//! is the layout, the paint, and the element ids the editor and its controls
//! are found by: `shortcut-editor`, `shortcut-save`, `shortcut-unbind`,
//! `shortcut-reset`, `shortcut-cancel`, and `shortcut-error` for a refused
//! draft.

use super::{Action, Hosts};
use gpui::prelude::*;
use gpui::*;
use spaceport_settings::{Theme, corners};

/// The editor, from its heading to its buttons. `input` is the field the app
/// typed the draft into, `danger` the colour a refusal draws in, and `interact`
/// takes a button back wired with what pressing it does: the button it is given
/// is the editor's own, so the window adds the press and nothing else.
///
/// While a save is on its way the three editing buttons are handed back
/// unwired, so a second press cannot start a second save.
pub fn panel(
    theme: &Theme,
    danger: Rgba,
    hosts: Hosts<'_>,
    input: AnyElement,
    mut interact: impl FnMut(Action, Stateful<Div>) -> Stateful<Div>,
) -> Div {
    let words = hosts.words;
    let buttons = [
        ("shortcut-save", words.save.as_str(), Action::Save),
        ("shortcut-unbind", words.unbind.as_str(), Action::Unbind),
        ("shortcut-reset", words.reset.as_str(), Action::Reset),
    ]
    .map(|(id, label, action)| {
        let button = div()
            .id(id)
            .debug_selector(move || id.into())
            .px(px(8.))
            .py(px(4.))
            .rounded(px(corners::CONTROL))
            .bg(rgb(theme.active))
            .child(label.to_owned());
        if hosts.saving {
            button
        } else {
            interact(action, button.cursor_pointer())
        }
    });
    let cancel = interact(
        Action::Cancel,
        div()
            .id("shortcut-cancel")
            .debug_selector(|| "shortcut-cancel".into())
            .px(px(8.))
            .py(px(4.))
            .cursor_pointer()
            .child(words.cancel.clone()),
    );
    div()
        .debug_selector(|| "shortcut-editor".into())
        .flex_none()
        .py(px(8.))
        .border_b_1()
        .border_color(rgb(theme.active))
        .child(
            div()
                .font_weight(FontWeight::SEMIBOLD)
                .child(words.title.clone()),
        )
        .child(input)
        .child(
            div()
                .text_color(rgb(theme.muted))
                .debug_selector(|| "shortcut-hint".into())
                .child(words.hint.clone()),
        )
        .children((!words.inherited.is_empty()).then(|| {
            div()
                .text_color(rgb(theme.muted))
                .debug_selector(|| "shortcut-inherited".into())
                .child(words.inherited.clone())
        }))
        .child(
            div()
                .text_color(rgb(theme.muted))
                .debug_selector(|| "shortcut-note".into())
                .child(words.note.clone()),
        )
        .children(hosts.error.map(|error| {
            div()
                .debug_selector(|| "shortcut-error".into())
                .text_color(danger)
                .child(error.to_owned())
        }))
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap(px(8.))
                .mt(px(6.))
                .children(buttons)
                .child(cancel)
                .when(hosts.saving, |row| row.child(words.saving.clone())),
        )
}
