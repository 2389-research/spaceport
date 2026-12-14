// ABOUTME: Drag a horizontal scrollbar in a laid-out strip.
// ABOUTME: Check the grab point, half-way position and both ends.
use super::*;
use crate::GroupIds;
use gpui::{Context, IntoElement, Render, TestAppContext, Window, div, prelude::*};

struct StripView(ScrollHandle);

impl Render for StripView {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().pl(px(31.)).child(
            div()
                .id("strip")
                .w(px(200.))
                .h(px(30.))
                .overflow_x_scroll()
                .track_scroll(&self.0)
                .child(div().w(px(800.)).h(px(20.))),
        )
    }
}

#[gpui::test]
fn drag_from_inside_the_thumb_to_both_ends(cx: &mut TestAppContext) {
    let group = GroupIds::default().next();
    let mut scroll = TabScroll::default();
    let handle = scroll.handle(group);
    let (_view, cx) = cx.add_window_view(|_, _| StripView(handle.clone()));
    cx.update(|window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
    });
    let left = handle.bounds().left();
    assert!(left > px(0.));
    assert_eq!(handle.max_offset().x, px(600.));
    let thumb = scroll.thumb(group).unwrap();
    let grab = left + px(thumb.width - 2.);
    scroll.grab(group, grab);
    assert!(!scroll.drag(group, grab));
    assert!(scroll.drag(group, grab + px((200. - thumb.width) / 2.)));
    assert!((handle.offset().x + px(300.)).abs() < px(0.5));
    assert!(scroll.drag(group, left + px(400.)));
    assert_eq!(handle.offset().x, px(-600.));
    assert!(scroll.drag(group, left - px(50.)));
    assert_eq!(handle.offset().x, px(0.));
}
