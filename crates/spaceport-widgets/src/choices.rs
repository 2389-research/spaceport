//! Single-choice strips: a group of options where at most one is chosen. Each
//! option is a radio button that reports its state; the caller owns the
//! selection and maps a picked index to its value. The framed look is the
//! Settings strip and the inline look is a chat card's wrapping buttons.

use crate::accessibility;
use crate::direction::Logical;
use gpui::{prelude::*, *};
use spaceport_settings::{Theme, corners};
use std::rc::Rc;

/// One option of a choice strip: its visible words and whether it can be
/// picked.
#[derive(Clone, Debug)]
pub struct Choice {
    pub label: SharedString,
    pub enabled: bool,
}

/// How a strip paints its options: the framed Settings strip or a card's
/// inline buttons.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StripLook {
    Framed,
    Inline,
}

/// A strip of options where at most one is chosen. A named group wraps the
/// strip in a `Role::Group`; an unnamed part of a larger row draws none. The
/// strip never stores a selection: a click on an enabled, unchosen option
/// reports its index, and the caller decides what that pick means.
#[allow(
    clippy::too_many_arguments,
    reason = "2026-12-19: the settled choice-strip API names identity, look, state and options"
)]
pub fn strip(
    theme: &Theme,
    id: impl Into<SharedString>,
    group: Option<SharedString>,
    look: StripLook,
    enabled: bool,
    options: &[Choice],
    selected: Option<usize>,
    on_pick: impl Fn(usize, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let id = id.into();
    let selected = selected.filter(|&index| index < options.len());
    let on_pick = Rc::new(on_pick);
    let frame_id = ElementId::Name(format!("{id}-strip").into());
    let frame = match look {
        StripLook::Framed => div()
            .id(frame_id)
            .row()
            .flex_none()
            .p(px(2.))
            .rounded(px(corners::CONTROL))
            .border_1()
            .border_color(rgb(theme.active))
            .bg(rgb(theme.surface)),
        StripLook::Inline => div().id(frame_id).flex().flex_wrap().gap(px(6.)),
    };
    let frame = frame
        .when(!enabled, |frame| frame.opacity(0.5))
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .children(options.iter().enumerate().map(|(index, choice)| {
            let chosen = selected == Some(index);
            let option = match look {
                StripLook::Framed => framed_option(theme, &id, index, choice, chosen, enabled),
                StripLook::Inline => inline_option(theme, &id, index, choice, chosen, enabled),
            };
            let on_pick = on_pick.clone();
            let live = enabled && choice.enabled;
            option.when(live && !chosen, move |option| {
                option.on_click(move |_, window, cx| on_pick(index, window, cx))
            })
        }));
    match group {
        Some(name) if !options.is_empty() => div()
            .id(ElementId::Name(format!("{id}-group").into()))
            .role(Role::Group)
            .aria_label(name)
            .child(frame),
        _ => frame,
    }
}

/// The framed Settings segment: the chosen one fills with the active color,
/// the others show subtext on the strip's surface.
fn framed_option(
    theme: &Theme,
    id: &str,
    index: usize,
    choice: &Choice,
    chosen: bool,
    enabled: bool,
) -> Stateful<Div> {
    let option_id = format!("{id}-{index}");
    let live = enabled && choice.enabled;
    let segment = div()
        .id(ElementId::Name(option_id.clone().into()))
        .debug_selector(move || option_id)
        .role(Role::RadioButton)
        .aria_label(choice.label.clone())
        .aria_toggled(if chosen {
            Toggled::True
        } else {
            Toggled::False
        });
    accessibility::disabled(segment, !live)
        .px(px(10.))
        .py(px(3.))
        .rounded(px(corners::SMALL))
        .whitespace_nowrap()
        .text_color(rgb(if chosen {
            theme.foreground
        } else {
            theme.subtext()
        }))
        .when(chosen, |segment| segment.bg(rgb(theme.active)))
        .when(live, |segment| segment.cursor_pointer())
        .when(enabled && !choice.enabled, |segment| segment.opacity(0.5))
        .child(choice.label.clone())
}

/// The card's inline option: a chosen one fills with the theme's primary color
/// and takes the contrasting ink; an unchosen one sits on the surface with the
/// card's foreground and active border.
fn inline_option(
    theme: &Theme,
    id: &str,
    index: usize,
    choice: &Choice,
    chosen: bool,
    enabled: bool,
) -> Stateful<Div> {
    let fill = if chosen {
        theme.primary()
    } else {
        theme.surface
    };
    let text = if chosen {
        spaceport_settings::contrast::ink(theme.text_on(fill), &[fill], 4.5)
    } else {
        theme.foreground
    };
    let option_id = format!("{id}-{index}");
    let live = enabled && choice.enabled;
    let option = div()
        .id(ElementId::Name(option_id.clone().into()))
        .debug_selector(move || option_id)
        .role(Role::RadioButton)
        .aria_label(choice.label.clone())
        .aria_toggled(if chosen {
            Toggled::True
        } else {
            Toggled::False
        });
    accessibility::disabled(option, !live)
        .px(px(12.))
        .py(px(7.))
        .rounded(px(corners::CONTROL))
        .border_1()
        .border_color(rgb(if chosen { fill } else { theme.active }))
        .bg(rgb(fill))
        .text_color(rgb(text))
        .when(live, |option| option.cursor_pointer())
        .when(live, |option| {
            option.hover(move |option| option.border_color(rgb(text)))
        })
        .when(enabled && !choice.enabled, |option| option.opacity(0.5))
        .child(choice.label.clone())
}

#[cfg(test)]
mod tests;
