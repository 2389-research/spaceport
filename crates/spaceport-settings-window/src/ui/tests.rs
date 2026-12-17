#![allow(clippy::unwrap_used)]
use super::*;
use crate::look::{BASE_UI_SIZE, SettingsLook};
use core::prelude::v1::test;
use spaceport_settings::Theme;
use std::{cell::Cell, rc::Rc};

struct Harness {
    picked: Rc<Cell<Option<u8>>>,
    element_picked: Rc<Cell<Option<u8>>>,
    off_picked: Rc<Cell<Option<u8>>>,
    checked: bool,
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::default();
        let look = SettingsLook::new(&theme, BASE_UI_SIZE);
        let picked = self.picked.clone();
        let element_picked = self.element_picked.clone();
        let off_picked = self.off_picked.clone();
        div()
            .size_full()
            .child(section(look, "Layout", Some(Source::Herdr)))
            .child(
                data_row(look, "row-a", "Indent")
                    .description("Pixels per level")
                    .tag(Source::Spaceport)
                    .control(toggle(&theme, "toggle-a", self.checked, true)),
            )
            .child(
                data_row(look, "row-b", "Off")
                    .description("Original")
                    .disabled("Read-only here")
                    .control(toggle(&theme, "toggle-b", false, false)),
            )
            .child(segmented(
                look,
                "seg",
                &[(1u8, "One"), (2u8, "Two"), (3u8, "Three")],
                Some(2),
                true,
                move |value, _, _| picked.set(Some(value)),
            ))
            .child(segmented(
                look,
                "seg-off",
                &[(1u8, "One"), (2u8, "Two")],
                Some(1),
                false,
                move |value, _, _| off_picked.set(Some(value)),
            ))
            .child(segmented_elements(
                look,
                "seg-el",
                vec![
                    (1u8, div().child("A").into_any_element()),
                    (2u8, div().child("B").into_any_element()),
                ],
                Some(1),
                true,
                |_| true,
                move |value, _, _| element_picked.set(Some(value)),
            ))
    }
}

#[gpui::test]
fn rows_render_their_parts_and_segments_report_picks(cx: &mut TestAppContext) {
    let picked = Rc::new(Cell::new(None));
    let element_picked = Rc::new(Cell::new(None));
    let off_picked = Rc::new(Cell::new(None));
    let (_, cx) = cx.add_window_view(|_, _| Harness {
        off_picked: off_picked.clone(),
        picked: picked.clone(),
        element_picked: element_picked.clone(),
        checked: true,
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let row = cx.debug_bounds("row-a").unwrap();
    assert!(row.size.height >= px(ROW_HEIGHT), "{row:?}");
    assert!(cx.debug_bounds("row-a-title").is_some());
    assert!(cx.debug_bounds("row-a-description").is_some());
    assert!(cx.debug_bounds("row-a-tag").is_some());
    assert!(cx.debug_bounds("toggle-a").is_some());
    assert!(
        cx.debug_bounds("row-b-reason").is_some(),
        "disabled reason is shown"
    );
    assert!(
        cx.debug_bounds("row-b-description").is_none(),
        "disabled reason replaces description"
    );
    let track = cx.debug_bounds("toggle-a").unwrap();
    // The shared switch at 20 px high: about 1.64 times as wide.
    assert_eq!((track.size.width, track.size.height), (px(33.), px(20.)));
    // Already-selected and disabled segments never report picks.
    let selected = cx.debug_bounds("seg-1").unwrap().center();
    cx.simulate_click(selected, Default::default());
    let off = cx.debug_bounds("seg-off-1").unwrap().center();
    cx.simulate_click(off, Default::default());
    cx.run_until_parked();
    assert_eq!(picked.get(), None);
    assert_eq!(off_picked.get(), None);
    let third = cx.debug_bounds("seg-2").unwrap().center();
    cx.simulate_click(third, Default::default());
    cx.run_until_parked();
    assert_eq!(picked.get(), Some(3));
    let second = cx.debug_bounds("seg-el-1").unwrap().center();
    cx.simulate_click(second, Default::default());
    cx.run_until_parked();
    assert_eq!(element_picked.get(), Some(2));
}

/// A tag is drawn from the crate's word for the app that holds the setting.
#[gpui::test]
fn a_tagged_row_draws_the_tag_of_its_source(cx: &mut TestAppContext) {
    struct Tagged;
    impl Render for Tagged {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let theme = Theme::default();
            let look = SettingsLook::new(&theme, BASE_UI_SIZE);
            div()
                .size_full()
                .child(data_row(look, "row-c", "Indent").tag(Source::Herdr))
        }
    }
    let (_, cx) = cx.add_window_view(|_, _| Tagged);
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("row-c-tag").is_some());
}

/// The window's UI size sets every fixed size a row draws: a config larger
/// than the default draws the title, its description and its tag larger, and
/// each keeps its share of the others.
#[gpui::test]
fn a_larger_ui_size_draws_a_row_s_text_larger(cx: &mut TestAppContext) {
    struct Sized {
        ui_size: f32,
    }
    impl Render for Sized {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let theme = Theme::default();
            let look = SettingsLook::new(&theme, self.ui_size);
            div().size_full().child(
                data_row(look, "sized", "Indent")
                    .description("Pixels per level")
                    .tag(Source::Herdr),
            )
        }
    }
    let height = |cx: &mut VisualTestContext, selector: &'static str| {
        f32::from(cx.debug_bounds(selector).unwrap().size.height)
    };
    let (view, cx) = cx.add_window_view(|_, _| Sized {
        ui_size: BASE_UI_SIZE,
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let title = height(cx, "sized-title");
    let description = height(cx, "sized-description");
    let tag = height(cx, "sized-tag");

    view.update(cx, |sized, cx| {
        sized.ui_size = 20.;
        cx.notify();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    // Every part draws at 20/12 of its default size, and the ratio holds
    // between the parts: the caption grows with the body text.
    for (selector, before) in [
        ("sized-title", title),
        ("sized-description", description),
        ("sized-tag", tag),
    ] {
        let after = height(cx, selector);
        assert!(
            after > before * 1.5,
            "{selector} draws at {after} px, from {before} px"
        );
    }
}

/// The toggle draws the app's shared switch, so its colours keep the
/// shared contrast rules.
#[test]
fn switch_colors_follow_primary_and_contrast_in_every_theme() {
    use spaceport_settings::contrast::{Contrast, luminance, ratio};
    use spaceport_widgets::toggles::colors as switch_colors;

    for &name in Theme::BUILTIN_NAMES {
        for contrast in [Contrast::Standard, Contrast::High] {
            let mut theme = Theme::builtin(name).unwrap().with_contrast(contrast);
            for checked in [false, true] {
                let (track, thumb) = switch_colors(&theme, checked);
                assert_eq!(
                    track,
                    if checked {
                        theme.primary()
                    } else {
                        theme.active
                    }
                );
                assert!(
                    ratio(thumb, track) >= contrast.mark_ratio(),
                    "{name} {contrast:?} checked={checked}: {thumb:06x} on {track:06x}"
                );
            }
            // Shared/custom themes can use a dark purple accent even on light chrome.
            theme.palette[5] = 0x8839ef;
            let (track, thumb) = switch_colors(&theme, true);
            assert_eq!(track, 0x8839ef);
            assert!(luminance(thumb) > luminance(track), "{name} {contrast:?}");
            assert!(ratio(thumb, track) >= contrast.mark_ratio());
        }
    }
}
