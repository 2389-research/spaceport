// ABOUTME: Checks what a View menu layout choice says when it cannot be saved.
// ABOUTME: Keeps the chosen layout on screen and flashes that it will not stick.
use super::*;
use crate::config::{ChatLayoutMode, Density, LayoutMode, Style, TabLayoutMode};
use crate::i18n::fl;
use crate::window::Flash;

/// A save that fails, as a config file the app cannot write does.
fn failing<T>(_: T) -> crate::Result<()> {
    Err(crate::Error::MissingHome)
}

/// The layout is applied before it is saved, so a failed save leaves the new
/// layout on screen; the flash says the file will not bring it back.
#[gpui::test]
fn a_layout_that_cannot_be_saved_stays_on_screen_and_flashes(cx: &mut gpui::TestAppContext) {
    let (view, cx) = cx.add_window_view(fixture_window);
    let flash =
        |layout: &str| Flash::warning(fl!("window-notices-layout-not-saved", layout = layout));

    let sidebar = LayoutMode::new(Density::Compact, Style::Rounded);
    cx.update(|_, cx| view.update(cx, |view, cx| view.set_layout_with(sidebar, failing, cx)));
    cx.run_until_parked();
    view.read_with(cx, |view, _| {
        assert_eq!(view.config.layout.mode, sidebar);
        assert_eq!(
            view.flash.clone().map(|(flash, _)| flash),
            Some(flash(&fl!("menus-layout")))
        );
    });

    let tabs = TabLayoutMode::ALL
        .iter()
        .copied()
        .find(|mode| *mode != TabLayoutMode::default())
        .unwrap();
    cx.update(|_, cx| view.update(cx, |view, cx| view.set_tab_layout_with(tabs, failing, cx)));
    cx.run_until_parked();
    view.read_with(cx, |view, _| {
        assert_eq!(view.config.tab_layout, tabs);
        assert_eq!(
            view.flash.clone().map(|(flash, _)| flash),
            Some(flash(&fl!("menus-tab-layout")))
        );
    });

    let chat = ChatLayoutMode::ALL
        .iter()
        .copied()
        .find(|mode| *mode != ChatLayoutMode::default())
        .unwrap();
    cx.update(|_, cx| view.update(cx, |view, cx| view.set_chat_layout_with(chat, failing, cx)));
    cx.run_until_parked();
    view.read_with(cx, |view, _| {
        assert_eq!(view.config.chat.layout, chat);
        assert_eq!(
            view.flash.clone().map(|(flash, _)| flash),
            Some(flash(&fl!("menus-chat-layout")))
        );
    });
}
