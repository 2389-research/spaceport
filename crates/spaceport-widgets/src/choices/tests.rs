#![allow(clippy::unwrap_used)]
//! A strip draws one radio option per choice, reports only a pick on an
//! enabled unchosen option, and paints each look the way its host already did.

use super::*;
use core::prelude::v1::test;
use spaceport_settings::Theme;
use spaceport_settings::contrast::{Contrast, ink, ratio};
use std::{cell::Cell, rc::Rc};

/// What a strip's callback reported, the number of picks it took, and the
/// presses a surrounding card body saw.
#[derive(Default)]
struct Clicks {
    picked: Rc<Cell<Option<usize>>>,
    picks: Rc<Cell<u8>>,
    off_picked: Rc<Cell<Option<usize>>>,
    body_presses: Rc<Cell<u8>>,
}

impl Render for Clicks {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::default();
        let choices = [
            Choice {
                label: "One".into(),
                enabled: true,
            },
            Choice {
                label: "Two".into(),
                enabled: true,
            },
            Choice {
                label: "Three".into(),
                enabled: false,
            },
        ];
        let off_choices = [
            Choice {
                label: "Red".into(),
                enabled: true,
            },
            Choice {
                label: "Blue".into(),
                enabled: true,
            },
        ];
        let picked = self.picked.clone();
        let picks = self.picks.clone();
        let off_picked = self.off_picked.clone();
        let body_presses = self.body_presses.clone();
        div()
            .size_full()
            .on_mouse_down(MouseButton::Left, move |_, _, _| {
                body_presses.set(body_presses.get() + 1);
            })
            .child(strip(
                &theme,
                "pick",
                Some("Mode".into()),
                StripLook::Framed,
                true,
                &choices,
                Some(0),
                move |index, _, _| {
                    picked.set(Some(index));
                    picks.set(picks.get() + 1);
                },
            ))
            .child(strip(
                &theme,
                "pick-off",
                None,
                StripLook::Framed,
                false,
                &off_choices,
                None,
                move |index, _, _| off_picked.set(Some(index)),
            ))
            .child(div().debug_selector(|| "card-body".into()).size(px(8.)))
    }
}

fn draw(cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
    });
}

fn bounds(cx: &mut VisualTestContext, selector: &'static str) -> Bounds<Pixels> {
    cx.debug_bounds(selector)
        .unwrap_or_else(|| panic!("missing choice: {selector}"))
}

fn click(cx: &mut VisualTestContext, selector: &'static str) {
    let bounds = bounds(cx, selector);
    cx.simulate_click(bounds.center(), Default::default());
    cx.run_until_parked();
}

/// The last frame's accessibility tree, drawn with accessibility on.
fn drawn_tree(cx: &mut VisualTestContext) -> String {
    draw(cx);
    cx.update(|window, _| window.debug_a11y_tree_json())
        .unwrap_or_else(|| panic!("accessibility was not activated"))
}

/// The one node of `tree` a screen reader hears as `label`.
fn node_named<'a>(tree: &'a str, label: &str) -> &'a str {
    let wanted = format!("\"label\": \"{label}\"");
    let found = tree
        .split("\"accesskit_id\": \"")
        .skip(1)
        .filter(|node| node.contains(wanted.as_str()))
        .collect::<Vec<_>>();
    assert_eq!(found.len(), 1, "{label} is announced {} times", found.len());
    found[0]
}

/// The painted background of an element's style, as packed RGB.
fn background(style: &StyleRefinement) -> u32 {
    let fill = style
        .background
        .as_ref()
        .unwrap_or_else(|| panic!("the option paints a fill"))
        .color()
        .and_then(|background| background.as_solid())
        .unwrap_or_else(|| panic!("the option paints a solid fill"));
    packed(fill)
}

/// The painted text color of an element's style, as packed RGB.
fn text_color(style: &StyleRefinement) -> u32 {
    let color = style
        .text
        .color
        .unwrap_or_else(|| panic!("the option paints its text"));
    packed(color)
}

fn packed(color: Hsla) -> u32 {
    let color = color.to_rgb();
    [color.r, color.g, color.b]
        .into_iter()
        .fold(0, |packed, channel| {
            (packed << 8) | (channel * 255.).round() as u32
        })
}

fn choice(label: &'static str, enabled: bool) -> Choice {
    Choice {
        label: label.into(),
        enabled,
    }
}

#[gpui::test]
fn options_draw_the_selector_of_their_strip(cx: &mut TestAppContext) {
    struct Strips;

    impl Render for Strips {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let theme = Theme::default();
            let framed = [choice("One", true), choice("Two", true)];
            let inline = [choice("Alpha", true), choice("Beta", true)];
            div()
                .size_full()
                .child(strip(
                    &theme,
                    "framed",
                    None,
                    StripLook::Framed,
                    true,
                    &framed,
                    Some(0),
                    |_, _, _| {},
                ))
                .child(strip(
                    &theme,
                    "inline",
                    None,
                    StripLook::Inline,
                    true,
                    &inline,
                    None,
                    |_, _, _| {},
                ))
        }
    }

    let (_, cx) = cx.add_window_view(|_, _| Strips);
    draw(cx);
    draw(cx);
    for selector in ["framed-0", "framed-1", "inline-0", "inline-1"] {
        assert!(cx.debug_bounds(selector).is_some(), "missing {selector}");
    }
    assert!(cx.debug_bounds("framed-2").is_none());
    assert!(cx.debug_bounds("inline-2").is_none());
}

#[::std::prelude::v1::test]
fn an_option_announces_its_label_role_and_toggled_state() {
    use gpui::{
        Element, IntoElement,
        accesskit::{Node, Toggled},
    };
    let theme = Theme::default();
    for (chosen, toggled) in [(true, Toggled::True), (false, Toggled::False)] {
        for look in [StripLook::Framed, StripLook::Inline] {
            let item = choice("Details", true);
            let option = match look {
                StripLook::Framed => framed_option(&theme, "pick", 1, &item, chosen, true),
                StripLook::Inline => inline_option(&theme, "pick", 1, &item, chosen, true),
            };
            let element = option.into_element();
            let role = element
                .a11y_role()
                .unwrap_or_else(|| panic!("the option has a role"));
            assert_eq!(role, Role::RadioButton);
            let mut node = Node::new(role);
            element.write_a11y_info(&mut node);
            assert_eq!(node.role(), Role::RadioButton);
            assert_eq!(node.label(), Some("Details"));
            assert_eq!(node.toggled(), Some(toggled));
        }
    }
}

#[::std::prelude::v1::test]
fn a_named_strip_publishes_a_named_group_and_an_unnamed_or_empty_one_does_not() {
    use gpui::{Element, IntoElement, accesskit::Node};
    let theme = Theme::default();
    let choices = [choice("One", true)];

    let grouped = strip(
        &theme,
        "pick",
        Some("Mode".into()),
        StripLook::Framed,
        true,
        &choices,
        None,
        |_, _, _| {},
    )
    .into_element();
    let role = grouped
        .a11y_role()
        .unwrap_or_else(|| panic!("the named strip has a role"));
    let mut node = Node::new(role);
    grouped.write_a11y_info(&mut node);
    assert_eq!(node.role(), Role::Group);
    assert_eq!(node.label(), Some("Mode"));

    let plain = strip(
        &theme,
        "pick",
        None,
        StripLook::Framed,
        true,
        &choices,
        None,
        |_, _, _| {},
    )
    .into_element();
    assert_eq!(
        plain.a11y_role(),
        None,
        "an unnamed strip publishes no group"
    );

    let empty = strip(
        &theme,
        "pick",
        Some("Mode".into()),
        StripLook::Framed,
        true,
        &[],
        None,
        |_, _, _| panic!("an empty strip never picks"),
    )
    .into_element();
    assert_eq!(
        empty.a11y_role(),
        None,
        "an empty strip publishes no group even when named"
    );
    let mut node = Node::new(Role::GenericContainer);
    empty.write_a11y_info(&mut node);
    assert_eq!(node.label(), None);
}

#[gpui::test]
fn an_empty_strip_draws_no_option_and_no_group(cx: &mut TestAppContext) {
    struct Empty;

    impl Render for Empty {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let theme = Theme::default();
            div().size_full().child(strip(
                &theme,
                "empty",
                Some("Mode".into()),
                StripLook::Inline,
                true,
                &[],
                Some(0),
                |_, _, _| panic!("an empty strip never picks"),
            ))
        }
    }

    let (_, cx) = cx.add_window_view(|_, _| Empty);
    cx.simulate_accessibility_activation();
    draw(cx);
    draw(cx);
    assert!(cx.debug_bounds("empty-0").is_none());
    let tree = drawn_tree(cx);
    assert!(!tree.contains("\"label\": \"Mode\""), "{tree}");
}

#[gpui::test]
fn only_an_enabled_unchosen_option_reports_a_pick_and_stops_the_press(cx: &mut TestAppContext) {
    let clicks = Clicks::default();
    let (_, cx) = cx.add_window_view(|_, _| Clicks {
        picked: clicks.picked.clone(),
        picks: clicks.picks.clone(),
        off_picked: clicks.off_picked.clone(),
        body_presses: clicks.body_presses.clone(),
    });
    cx.simulate_accessibility_activation();
    draw(cx);
    draw(cx);

    // The card body sees a press that reaches it.
    click(cx, "card-body");
    assert_eq!(clicks.body_presses.get(), 1);

    // The chosen option and the disabled option answer nothing.
    click(cx, "pick-0");
    click(cx, "pick-2");
    assert_eq!(clicks.picked.get(), None);
    assert_eq!(clicks.picks.get(), 0);
    // The disabled strip answers nothing either, though its options are enabled.
    click(cx, "pick-off-0");
    assert_eq!(clicks.off_picked.get(), None);
    // The enabled unchosen option reports its index once.
    click(cx, "pick-1");
    assert_eq!(clicks.picked.get(), Some(1));
    assert_eq!(clicks.picks.get(), 1);
    // Every press on a strip stops there, so the card body never sees it.
    assert_eq!(clicks.body_presses.get(), 1);

    let tree = drawn_tree(cx);
    for (label, clickable) in [("One", false), ("Two", true), ("Three", false)] {
        let node = node_named(&tree, label);
        assert!(
            node.contains("\"role\": \"RadioButton\""),
            "{label}: {node}"
        );
        assert_eq!(
            node.contains("\"Click\""),
            clickable,
            "{label} offers a click only while it can be picked: {node}"
        );
    }
}

#[gpui::test]
fn an_out_of_range_selection_marks_nothing_and_keeps_enabled_options_clickable(
    cx: &mut TestAppContext,
) {
    struct OutOfRange(Rc<Cell<Option<usize>>>);

    impl Render for OutOfRange {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let theme = Theme::default();
            let choices = [choice("Alpha", true), choice("Beta", true)];
            let picked = self.0.clone();
            div().size_full().child(strip(
                &theme,
                "pick",
                Some("Mode".into()),
                StripLook::Inline,
                true,
                &choices,
                Some(9),
                move |index, _, _| picked.set(Some(index)),
            ))
        }
    }

    let picked = Rc::new(Cell::new(None));
    let (_, cx) = cx.add_window_view(|_, _| OutOfRange(picked.clone()));
    cx.simulate_accessibility_activation();
    draw(cx);
    draw(cx);
    let tree = drawn_tree(cx);
    assert!(
        !tree.contains("\"toggled\": \"True\""),
        "no option is marked chosen: {tree}"
    );
    click(cx, "pick-0");
    assert_eq!(picked.get(), Some(0));
    click(cx, "pick-1");
    assert_eq!(picked.get(), Some(1));
}

#[::std::prelude::v1::test]
fn inline_options_keep_the_card_button_fill_and_ink_in_every_theme() {
    for &name in Theme::BUILTIN_NAMES {
        for contrast in [Contrast::Standard, Contrast::High] {
            let theme = Theme::builtin(name).unwrap().with_contrast(contrast);
            for chosen in [false, true] {
                let item = choice("Details", true);
                let mut option = inline_option(&theme, "card", 0, &item, chosen, true);
                let style = option.style().clone();
                let fill = if chosen {
                    theme.primary()
                } else {
                    theme.surface
                };
                let text = if chosen {
                    ink(theme.text_on(fill), &[fill], 4.5)
                } else {
                    theme.foreground
                };
                assert_eq!(
                    background(&style),
                    fill,
                    "{name} {contrast:?} chosen={chosen}: fill"
                );
                assert_eq!(
                    text_color(&style),
                    text,
                    "{name} {contrast:?} chosen={chosen}: text"
                );
                assert!(
                    ratio(text, fill) >= 4.5,
                    "{name} {contrast:?} chosen={chosen}: {text:06x} on {fill:06x}"
                );
            }
        }
    }
}

#[::std::prelude::v1::test]
fn framed_options_keep_the_settings_strip_fill_and_ink_in_every_theme() {
    for &name in Theme::BUILTIN_NAMES {
        let theme = Theme::builtin(name).unwrap();
        for chosen in [false, true] {
            let item = choice("One", true);
            let mut option = framed_option(&theme, "seg", 0, &item, chosen, true);
            let style = option.style().clone();
            assert_eq!(
                text_color(&style),
                if chosen {
                    theme.foreground
                } else {
                    theme.subtext()
                },
                "{name} chosen={chosen}: text"
            );
            if chosen {
                assert_eq!(
                    background(&style),
                    theme.active,
                    "{name}: the chosen segment fills with active"
                );
            } else {
                assert!(
                    style.background.is_none(),
                    "{name}: an unchosen segment paints no fill"
                );
            }
        }
    }
}

#[::std::prelude::v1::test]
fn a_disabled_option_dims_once_and_takes_no_pointer() {
    let theme = Theme::default();
    let item = choice("Off", false);

    let mut option = framed_option(&theme, "pick", 0, &item, false, true);
    let style = option.style().clone();
    assert_eq!(style.opacity, Some(0.5), "a disabled option dims itself");
    assert!(
        style.mouse_cursor.is_none(),
        "a disabled option takes no pointer cursor"
    );

    let mut option = framed_option(&theme, "pick", 0, &item, false, false);
    let style = option.style().clone();
    assert_eq!(
        style.opacity, None,
        "a disabled strip dims the frame only, never the option twice"
    );

    let mut strip = strip(
        &theme,
        "pick",
        None,
        StripLook::Framed,
        false,
        &[choice("One", true)],
        None,
        |_, _, _| {},
    );
    assert_eq!(
        strip.style().opacity,
        Some(0.5),
        "a disabled strip dims its frame"
    );

    let mut option = framed_option(&theme, "pick", 0, &choice("One", true), false, true);
    assert!(
        option.style().mouse_cursor.is_some(),
        "a response option takes the pointer cursor"
    );
}
