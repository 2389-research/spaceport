//! The chrome's generic controls: a bordered text button, the switch a setting
//! is flipped with, alone as its track or with a label in its row, and the row
//! one independent checkbox choice sits in. Each takes the theme and the values
//! it draws; the caller names it, words it and adds `.on_click` for what
//! pressing it does.

use crate::accessibility;
use crate::direction::Logical;
use crate::toggles;
use gpui::{prelude::*, *};
use spaceport_settings::{Theme, corners};

/// The height a row of controls keeps, so rows with and without one line up.
pub const ROW_HEIGHT: f32 = 38.;

/// A bordered text button; the caller adds `.on_click` when it is enabled.
pub fn button(
    theme: &Theme,
    id: impl Into<SharedString>,
    label: impl Into<SharedString>,
    enabled: bool,
) -> Stateful<Div> {
    let id = id.into();
    let label = label.into();
    let button = div()
        .id(ElementId::Name(id.clone()))
        .debug_selector(move || id.to_string())
        .role(Role::Button)
        .aria_label(label.clone());
    accessibility::disabled(button, !enabled)
        .flex_none()
        .whitespace_nowrap()
        .px(px(10.))
        .py(px(3.))
        .rounded(px(corners::CONTROL))
        .border_1()
        .border_color(rgb(theme.active))
        .bg(rgb(theme.surface))
        .when(enabled, |button| {
            button
                .cursor_pointer()
                .hover(|style| style.bg(rgb(theme.active)))
        })
        .when(!enabled, |button| button.opacity(0.5))
        .child(label)
}

/// Only the track is interactive. The caller supplies the accessible name
/// from the row or field label and adds `.on_click` when enabled.
pub fn switch_track(
    theme: &Theme,
    id: impl Into<SharedString>,
    checked: bool,
    enabled: bool,
) -> Stateful<Div> {
    let id = id.into();
    let track = toggles::switch(theme, 20., checked)
        .id(ElementId::Name(id.clone()))
        .debug_selector(move || id.to_string())
        .role(Role::Switch)
        .aria_toggled(if checked {
            Toggled::True
        } else {
            Toggled::False
        });
    accessibility::disabled(track, !enabled)
        .when(enabled, |track| track.cursor_pointer())
        .when(!enabled, |track| track.opacity(0.5))
}

/// A clickable row with `label` beside the switch; the whole row is the
/// switch and the track inside only draws it. The caller adds `.on_click`
/// when `enabled`. `label_size` is the size the label is drawn at, a caller's
/// UI size asked of the row: the widget knows nothing of a window's own.
pub fn switch_row(
    theme: &Theme,
    label_size: Pixels,
    id: impl Into<SharedString>,
    label: impl Into<SharedString>,
    checked: bool,
    enabled: bool,
) -> Stateful<Div> {
    let id = id.into();
    let toggle = format!("{id}-toggle");
    let label = label.into();
    let label_id = format!("{id}-label");
    let row = div()
        .id(ElementId::Name(id.clone()))
        .debug_selector(move || id.to_string())
        .role(Role::Switch)
        .aria_label(label.clone())
        .aria_toggled(if checked {
            Toggled::True
        } else {
            Toggled::False
        });
    accessibility::disabled(row, !enabled)
        .row()
        .items_center()
        .justify_between()
        .gap(px(12.))
        .min_h(px(ROW_HEIGHT))
        .py(px(6.))
        .border_b_1()
        .border_color(rgb(theme.active))
        .when(enabled, |row| row.cursor_pointer())
        .when(!enabled, |row| row.opacity(0.5))
        .child(
            div()
                .debug_selector(move || label_id.clone())
                .min_w_0()
                .text_size(label_size)
                .font_weight(FontWeight::MEDIUM)
                .child(label),
        )
        .child(
            toggles::switch(theme, 20., checked)
                .id(ElementId::Name(toggle.clone().into()))
                .debug_selector(move || toggle.clone()),
        )
}

/// Marks the caller's row as a checkbox for one independent choice: the shared
/// mark first, then the caller's own label child, with the checked state
/// announced. The caller names the row, appends the label it words, adds
/// `.on_click`, and keeps its own height, padding and colors. `size` is the
/// mark's box, a caller's UI size plus two, and `role` says what the row is
/// where it sits: `Role::MenuItemCheckBox` in a menu, `Role::CheckBox` in a
/// dialog.
pub fn checkbox_row(
    theme: &Theme,
    row: Stateful<Div>,
    name: impl Into<SharedString>,
    checked: bool,
    size: f32,
    role: Role,
) -> Stateful<Div> {
    row.role(role)
        .aria_label(name)
        .aria_toggled(if checked {
            Toggled::True
        } else {
            Toggled::False
        })
        .flex()
        .items_center()
        .gap(px(8.))
        .cursor_pointer()
        .child(toggles::checkbox(theme, size, checked))
}

#[cfg(test)]
mod tests;
