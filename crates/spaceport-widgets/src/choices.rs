//! Single-choice strips: a group of options where at most one is chosen. Each
//! option is a radio button that reports its state; the caller owns the
//! selection and maps a picked index to its value. The framed look is the
//! Settings strip and the inline look is a chat card's wrapping buttons.

use crate::accessibility;
use crate::direction::Logical;
use crate::focus;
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

/// A strip of options where at most one is chosen. The strip is a
/// `Role::RadioGroup`, named when its caller names the row it sits in. The
/// framed Settings strip is also a tab stop while it is enabled: the arrows
/// move to the neighbouring enabled option and report its index as a click
/// does, and the chosen option is the group's active descendant while the
/// strip holds the keyboard. The inline look (a chat card's buttons) leaves
/// the keyboard where it is. The strip never stores a selection: a pick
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
    let ring = focus::ring(theme);
    let pickable: Vec<bool> = options.iter().map(|choice| choice.enabled).collect();
    // The framed Settings strip is the one that holds the keyboard: the
    // options, their group role, a tab stop with the ring, and the arrows.
    // The inline look is a chat card's buttons, where the keyboard belongs to
    // the composer; it keeps the group role and names its options, and a
    // click there never takes the keys. The strip is a child of the frame a
    // press stops at, so a click focuses this before the frame keeps the
    // press from the surface beneath it.
    let framed = look == StripLook::Framed;
    let frame_id = ElementId::Name(format!("{id}-strip").into());
    let frame = div()
        .id(frame_id)
        .flex()
        .flex_wrap()
        .min_w_0()
        .when(!framed, |frame| frame.gap(px(6.)))
        .when(!options.is_empty(), |frame| {
            frame
                .role(Role::RadioGroup)
                .when_some(group, |frame, name| frame.aria_label(name))
                .when(enabled && framed, |frame| {
                    let pick = on_pick.clone();
                    frame
                        .tab_index(0)
                        .focus_visible(move |style| style.shadow(ring))
                        .on_key_down(move |event, window, cx| {
                            let back = match event.keystroke.key.as_str() {
                                "left" => true,
                                "right" => false,
                                _ => return,
                            };
                            let Some(next) = neighbour(&pickable, selected, back) else {
                                return;
                            };
                            cx.stop_propagation();
                            window.prevent_default();
                            pick(next, window, cx);
                        })
                })
        })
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
    let frame_id = ElementId::Name(format!("{id}-group").into());
    let wrapper = match look {
        StripLook::Framed => div()
            .id(frame_id)
            .row()
            .flex_none()
            .p(px(2.))
            .rounded(px(corners::CONTROL))
            .border_1()
            .border_color(rgb(theme.active))
            .bg(rgb(theme.surface)),
        StripLook::Inline => div().id(frame_id),
    };
    wrapper
        .when(!enabled, |wrapper| wrapper.opacity(0.5))
        // The press stops here, after the strip has taken the keyboard and
        // before the surface beneath the strip sees it.
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(frame)
}

/// The enabled option after `selected`, wrapping at the ends, or before it
/// going back; from no selection, the first enabled option going forward or
/// the last going back. None when there is no other option to pick.
fn neighbour(enabled: &[bool], selected: Option<usize>, back: bool) -> Option<usize> {
    let count = enabled.len();
    if count == 0 {
        return None;
    }
    let mut at = match selected {
        Some(index) => index,
        None if back => 0,
        None => count - 1,
    };
    for _ in 0..count {
        at = if back {
            (at + count - 1) % count
        } else {
            (at + 1) % count
        };
        if enabled[at] {
            return (Some(at) != selected).then_some(at);
        }
    }
    None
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
        })
        .when(chosen, |segment| segment.aria_active_descendant());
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
        })
        .when(chosen, |option| option.aria_active_descendant());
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
