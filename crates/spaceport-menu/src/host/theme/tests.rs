#![allow(clippy::unwrap_used)]
//! What the theme page draws: its header with the Close button, the field the
//! app built, the rows the picker lists — and the word the row the device
//! already saves carries — and the footer that says what the keys do.

use super::render::{self, Action, Line, Words};
use crate::chrome::Text;
use gpui::prelude::*;
use gpui::{AnyElement, Font, TestAppContext, VisualTestContext, Window, div, px};
use spaceport_settings::Theme;
use std::cell::Cell;
use std::rc::Rc;

/// The labels the page lists, as the app words them.
const LABELS: [&str; 3] = ["Same as app", "Dracula", "Nord"];

fn text() -> Text {
    Text {
        font: Font::default(),
        line_height: 20.,
        size: 13.,
    }
}

fn words() -> Words {
    Words {
        close: "Close".into(),
        current: "Current".into(),
        status: "Hover to preview; Enter or click to save.".into(),
        title: "Terminal theme · m5max-ms".into(),
    }
}

/// The field the app builds, which a test finds by the selector it gives it.
fn search() -> AnyElement {
    div()
        .id("theme-search")
        .debug_selector(|| "theme-search".into())
        .child("mocha")
        .into_any_element()
}

/// The page, with the row `saved` the one the device already saves.
struct Page {
    pressed: Rc<Cell<Option<Action>>>,
    saved: Option<usize>,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::default();
        let text = text();
        let words = words();
        let pressed = self.pressed.clone();
        let saved = self.saved;
        let list: Vec<_> = LABELS
            .iter()
            .enumerate()
            .map(|(index, label)| {
                let line = Line {
                    current: (saved == Some(index)).then_some(words.current.as_str()),
                    label,
                    selected: index == 1,
                };
                render::row(&text, &theme, index, line)
            })
            .collect();
        div().size_full().child(render::frame(
            &text,
            &theme,
            &words,
            search(),
            div().flex().flex_col().children(list).into_any_element(),
            move |action, close| {
                let pressed = pressed.clone();
                close.on_click(move |_, _, _| pressed.set(Some(action)))
            },
        ))
    }
}

fn open(
    saved: Option<usize>,
    cx: &mut TestAppContext,
) -> (Rc<Cell<Option<Action>>>, &mut VisualTestContext) {
    let pressed = Rc::new(Cell::new(None));
    let (_, cx) = cx.add_window_view(|_, _| Page {
        pressed: pressed.clone(),
        saved,
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    (pressed, cx)
}

#[gpui::test]
fn the_page_draws_its_header_field_rows_and_footer(cx: &mut TestAppContext) {
    let (_, cx) = open(None, cx);
    let drawn = [
        "device-theme",
        "device-theme-close",
        "theme-search",
        "device-theme-status",
        "device-theme-row-0",
        "device-theme-row-1",
        "device-theme-row-2",
    ];
    for selector in drawn {
        assert!(cx.debug_bounds(selector).is_some(), "{selector} is drawn");
    }
}

/// Every row of the page takes the same room, whatever list draws them.
#[gpui::test]
fn every_row_takes_the_same_room_as_the_chrome_s_line(cx: &mut TestAppContext) {
    let (_, cx) = open(None, cx);
    let height = cx.debug_bounds("device-theme-row-0").unwrap().size.height;
    assert_eq!(height, px(text().line_height + 20.));
    for selector in ["device-theme-row-1", "device-theme-row-2"] {
        assert_eq!(
            cx.debug_bounds(selector).unwrap().size.height,
            height,
            "{selector} is as tall as the first row"
        );
    }
}

#[gpui::test]
fn only_the_row_the_device_saves_carries_the_current_word(cx: &mut TestAppContext) {
    let (_, cx) = open(Some(1), cx);
    assert!(
        cx.debug_bounds("device-theme-current-1").is_some(),
        "the saved theme's row says so"
    );
    for selector in ["device-theme-current-0", "device-theme-current-2"] {
        assert!(
            cx.debug_bounds(selector).is_none(),
            "{selector} saves nothing, so it carries no word"
        );
    }
}

#[gpui::test]
fn the_close_button_reports_the_press(cx: &mut TestAppContext) {
    let (pressed, cx) = open(None, cx);
    let close = cx.debug_bounds("device-theme-close").unwrap().center();
    cx.simulate_click(close, Default::default());
    cx.run_until_parked();
    assert_eq!(pressed.get(), Some(Action::Close));
}
