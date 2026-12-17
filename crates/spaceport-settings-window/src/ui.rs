//! Shared row and control builders for the Settings pages. Pure rendering:
//! they take the theme and return elements; state and saves stay on the view.
//!
//! The row's layout is its own module: one path for a title, its description
//! or disabled reason and the controls on its trailing edge, which a
//! catalogued row and one built from data both take. The entry lookup, the
//! source tag and the selectors are separate from it, and none of them writes:
//! a control reports what it was asked for, and the window that owns the
//! preference saves it.
//!
//! The words are this crate's: it names its own messages and reads them in the
//! language the window shows. The one word it does not name is a catalogued
//! row's title or description, which arrives as an id and is read through
//! `message`.
use gpui::{prelude::*, *};
use spaceport_settings::{Theme, corners};
use spaceport_widgets::accessibility;
use spaceport_widgets::direction::Logical;
use std::rc::Rc;

mod entry;
mod layout;
mod source;

pub mod number;
pub mod popover;
pub mod swatches;

pub use entry::row;
pub use layout::{Row, data_row, note, section};
pub use number::{
    Editing, Look, Number, NumberChange, NumberFinish, Unit, finish_typed, number, parse_number,
    seed_text,
};
pub use popover::{Dropdown, DropdownReport, Override, VALUE_MARK, dropdown, override_dropdown};
pub use source::Source;
pub use spaceport_settings::fields::Steps;
pub use swatches::{HostColorChange, parse_hex_input, swatch_row};

/// The height a settings row keeps, so rows with and without a control line up.
pub use spaceport_widgets::controls::ROW_HEIGHT;
/// The kit's bordered button; the page adds `.on_click` when it is enabled.
pub use spaceport_widgets::controls::button;
/// The kit's switch track; the row carries the label.
pub use spaceport_widgets::controls::switch_track as toggle;

pub fn segmented<T: Copy + PartialEq + 'static>(
    theme: &Theme,
    id: &'static str,
    options: &[(T, impl Clone + Into<SharedString>)],
    selected: Option<T>,
    enabled: bool,
    on_pick: impl Fn(T, &mut Window, &mut App) + 'static,
) -> Div {
    let names = options
        .iter()
        .map(|(_, label)| Some(label.clone().into()))
        .collect();
    let options = options
        .iter()
        .map(|(value, label)| (*value, label.clone().into().into_any_element()))
        .collect();
    segments(
        theme,
        id,
        (options, names),
        selected,
        enabled,
        |_| true,
        on_pick,
    )
}

/// Like [`segmented`], with an element per segment (e.g. coloured status marks).
/// `live` says which segments respond while the strip is enabled; the others
/// are dimmed and ignore clicks. Only tests build one now.
#[cfg(test)]
pub(crate) fn segmented_elements<T: Copy + PartialEq + 'static>(
    theme: &Theme,
    id: &'static str,
    options: Vec<(T, AnyElement)>,
    selected: Option<T>,
    enabled: bool,
    live: impl Fn(T) -> bool,
    on_pick: impl Fn(T, &mut Window, &mut App) + 'static,
) -> Div {
    let names = vec![None; options.len()];
    segments(
        theme,
        id,
        (options, names),
        selected,
        enabled,
        live,
        on_pick,
    )
}

/// The strip itself: each segment a radio button, named by `names` where
/// its element is more than plain text.
fn segments<T: Copy + PartialEq + 'static>(
    theme: &Theme,
    id: &'static str,
    (options, names): (Vec<(T, AnyElement)>, Vec<Option<SharedString>>),
    selected: Option<T>,
    enabled: bool,
    live: impl Fn(T) -> bool,
    on_pick: impl Fn(T, &mut Window, &mut App) + 'static,
) -> Div {
    let on_pick = Rc::new(on_pick);
    div()
        .row()
        .flex_none()
        .p(px(2.))
        .rounded(px(corners::CONTROL))
        .border_1()
        .border_color(rgb(theme.active))
        .bg(rgb(theme.surface))
        .when(!enabled, |strip| strip.opacity(0.5))
        .children(options.into_iter().zip(names).enumerate().map(
            |(index, ((value, label), name))| {
                let on = selected == Some(value);
                let segment_live = enabled && live(value);
                let on_pick = on_pick.clone();
                let segment = div()
                    .id((id, index))
                    .role(Role::RadioButton)
                    .when_some(name, |segment, name| segment.aria_label(name))
                    .aria_toggled(if on { Toggled::True } else { Toggled::False });
                accessibility::disabled(segment, !segment_live)
                    .debug_selector(move || format!("{id}-{index}"))
                    .px(px(10.))
                    .py(px(3.))
                    .rounded(px(corners::SMALL))
                    .whitespace_nowrap()
                    .text_color(rgb(if on {
                        theme.foreground
                    } else {
                        theme.subtext()
                    }))
                    .when(on, |seg| seg.bg(rgb(theme.active)))
                    .when(enabled && !segment_live, |seg| seg.opacity(0.5))
                    .when(segment_live, |seg| seg.cursor_pointer())
                    .when(segment_live && !on, move |seg| {
                        seg.on_click(move |_, window, cx| on_pick(value, window, cx))
                    })
                    .child(label)
            },
        ))
}

#[cfg(test)]
mod tests;
