//! The look's own arithmetic: the sizes a window's UI size asks of the kit's
//! fixed pixels, and the theme a look reads as.
use super::*;
use crate::look::{BASE_UI_SIZE, SettingsLook};
use core::prelude::v1::test;
use spaceport_settings::Config;

#[test]
fn the_kit_is_sized_for_the_default_ui_font() {
    assert_eq!(BASE_UI_SIZE, Config::default().ui.size);
}

#[test]
fn a_default_ui_size_draws_every_size_as_written() {
    let theme = Theme::default();
    let look = SettingsLook::new(&theme, BASE_UI_SIZE);
    for size in [9., 9.5, 11., 12., 15.] {
        assert_eq!(look.text(size), px(size), "{size} px");
    }
}

#[test]
fn a_larger_ui_size_scales_every_size_proportionally() {
    let theme = Theme::default();
    let look = SettingsLook::new(&theme, 20.);
    assert_eq!(look.text(12.), px(20.));
    assert_eq!(look.text(9.), px(15.));
    assert_eq!(look.text(11.), px(11. * (20. / BASE_UI_SIZE)));
}

#[test]
fn a_smaller_ui_size_stops_at_the_smallest_size_the_kit_draws() {
    let theme = Theme::default();
    let look = SettingsLook::new(&theme, 8.);
    assert_eq!(look.text(9.), px(MIN_TEXT));
    assert_eq!(look.text(12.), px(MIN_TEXT));
    assert_eq!(look.text(18.), px(12.));
}

#[test]
fn a_size_that_is_no_size_draws_the_sizes_as_written() {
    let theme = Theme::default();
    for ui_size in [0., -3., f32::NAN, f32::INFINITY] {
        let look = SettingsLook::new(&theme, ui_size);
        assert_eq!(look.text(12.), px(12.), "a {ui_size} px UI size");
    }
}

#[test]
fn a_look_reads_as_the_theme_it_paints_with() {
    let theme = Theme::default();
    let look = SettingsLook::new(&theme, 20.);
    assert_eq!(look.foreground, theme.foreground);
    assert_eq!(look.primary(), theme.primary());
}
