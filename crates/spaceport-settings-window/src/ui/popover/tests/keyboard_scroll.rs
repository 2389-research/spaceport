//! The list is shorter than the entries it holds, so the row the keyboard
//! highlights has to scroll into the box, while a pointer scroll stays where
//! the user left it.

use super::*;
use crate::look::{BASE_UI_SIZE, SettingsLook};

/// As many entries as the idle icon list offers, so the list cannot fit them.
const ROWS: usize = 17;

const BUTTON: &str = "notif-position-control";
const LIST: &str = "notif-position-control-list";

/// A dropdown over a list too long for its box, opened by its own button.
struct LongList {
    open: Option<Dropdown>,
    /// The entry the button shows, and the one the list opens on.
    selected: usize,
}

fn rows() -> Vec<SharedString> {
    (0..ROWS)
        .map(|index| SharedString::from(format!("Icon {index}")))
        .collect()
}

/// Debug selectors are `&'static str`; the few this file builds may leak.
fn leak(name: String) -> &'static str {
    Box::leak(name.into_boxed_str())
}

fn option(index: usize) -> &'static str {
    leak(format!("{BUTTON}-option-{index}"))
}

fn bounds(cx: &mut VisualTestContext, selector: &'static str) -> Bounds<Pixels> {
    cx.debug_bounds(selector)
        .unwrap_or_else(|| panic!("missing {selector}"))
}

fn draw(cx: &mut VisualTestContext) {
    cx.run_until_parked();
    cx.update(|window, cx| window.draw(cx).clear(cx));
}

fn highlighted(view: &LongList) -> usize {
    view.open.as_ref().map_or(usize::MAX, |open| open.selected)
}

/// The row sits within the box the list paints, give or take its border.
fn assert_shown(cx: &mut VisualTestContext, index: usize) {
    let list = bounds(cx, LIST);
    let row = bounds(cx, option(index));
    assert!(
        row.top() >= list.top() && row.bottom() <= list.bottom() + px(1.),
        "row {index} at {row:?} is outside {list:?}"
    );
}

fn open_list(
    cx: &mut TestAppContext,
    selected: usize,
) -> (Entity<LongList>, &mut VisualTestContext) {
    let (view, cx) = cx.add_window_view(|_, _| LongList {
        open: None,
        selected,
    });
    cx.simulate_resize(size(px(900.), px(900.)));
    draw(cx);
    let button = bounds(cx, BUTTON).center();
    cx.simulate_click(button, Default::default());
    draw(cx);
    (view, cx)
}

impl Render for LongList {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::default();
        let look = SettingsLook::new(&theme, BASE_UI_SIZE);
        let selected = self.selected;
        let routed = cx.entity().downgrade();
        let (opener, picker, dismisser) = (
            cx.entity().downgrade(),
            cx.entity().downgrade(),
            cx.entity().downgrade(),
        );
        div()
            .size_full()
            .relative()
            .p(px(40.))
            .on_key_down(move |event, _, cx| {
                let _ = routed.update(cx, |this, cx| {
                    if let Some(open) = this.open.as_mut() {
                        let _ = open.key(event);
                        cx.notify();
                    }
                });
            })
            .child(dropdown(
                look,
                BUTTON,
                format!("Icon {selected}"),
                false,
                true,
                self.open
                    .as_ref()
                    .filter(|open| open.field == DropdownField::ToastPosition),
                move |window, cx| {
                    let _ = opener.update(cx, |this, cx| {
                        this.open = Some(Dropdown::open(
                            DropdownField::ToastPosition,
                            rows(),
                            selected,
                            window,
                            cx,
                        ));
                        cx.notify();
                    });
                },
                move |_, _, cx| {
                    let _ = picker.update(cx, |this, cx| {
                        this.open = None;
                        cx.notify();
                    });
                },
                move |_, cx| {
                    let _ = dismisser.update(cx, |this, cx| {
                        this.open = None;
                        cx.notify();
                    });
                },
            ))
    }
}

/// Opening on a late entry shows that entry, not the top of the list.
#[gpui::test]
fn the_list_opens_on_the_highlighted_row(cx: &mut TestAppContext) {
    let (_view, cx) = open_list(cx, ROWS - 1);
    let list = bounds(cx, LIST);
    assert!(
        bounds(cx, option(0)).top() < list.top(),
        "the fixture must overflow the box"
    );
    assert_shown(cx, ROWS - 1);
}

/// Up from the first row wraps to the last, and down from the last wraps back
/// to the first; each wrap brings the newly highlighted row into the box.
#[gpui::test]
fn keys_keep_the_highlighted_row_in_view_through_the_wrap(cx: &mut TestAppContext) {
    let (view, cx) = open_list(cx, 0);
    assert_shown(cx, 0);

    cx.simulate_keystrokes("up");
    draw(cx);
    view.read_with(cx, |view, _| assert_eq!(highlighted(view), ROWS - 1));
    assert_shown(cx, ROWS - 1);

    cx.simulate_keystrokes("down");
    draw(cx);
    view.read_with(cx, |view, _| assert_eq!(highlighted(view), 0));
    assert_shown(cx, 0);
}

/// A pointer scroll is not undone by the next frame, and the highlight does
/// not drag the list back to itself.
#[gpui::test]
fn a_pointer_scroll_keeps_its_place(cx: &mut TestAppContext) {
    let (view, cx) = open_list(cx, 0);
    let list = bounds(cx, LIST);
    let first = bounds(cx, option(0));
    cx.simulate_event(ScrollEvent {
        position: list.center(),
        delta: ScrollDelta::Pixels(point(px(0.), px(-120.))),
        ..Default::default()
    });
    draw(cx);
    let scrolled = bounds(cx, option(0));
    assert!(scrolled.top() < first.top(), "the pointer scrolls the list");
    draw(cx);
    assert_eq!(
        bounds(cx, option(0)),
        scrolled,
        "a redraw leaves the list where the pointer put it"
    );
    view.read_with(cx, |view, _| assert_eq!(highlighted(view), 0));
    assert!(
        scrolled.bottom() < list.top(),
        "the highlighted row is scrolled out of the box"
    );
}
