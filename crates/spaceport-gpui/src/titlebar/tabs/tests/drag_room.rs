// ABOUTME: Checks the room a strip records for its tabs against the room it drew.
// ABOUTME: A strip standing in for the header leaves its drag room out of it.
use super::*;
use crate::{config::ChatLauncher, titlebar::tests::header_window};

/// The room the strip's tabs may grow into, as the strip last laid it out:
/// what a tab's label is measured against.
fn recorded_room(view: &SpaceportWindow) -> f32 {
    view.browser.tab_scroll.room(view.group_slots()[0].id)
}

/// The width the tab list last laid out at, which the strip adds to its room.
fn listed_width(view: &mut SpaceportWindow) -> f32 {
    let group = view.group_slots()[0].id;
    f32::from(view.browser.tab_scroll.handle(group).bounds().size.width)
}

/// A strip that stands in for the header keeps the drag room that moves the
/// window at the end of its row, and no tab grows into that padding: the
/// room a tab's label is measured in is what the row left beside it.
/// Counted whole, the padding handed a label room its tab was then squeezed
/// out of.
#[gpui::test]
fn a_merged_strip_leaves_its_drag_room_out_of_the_room_for_its_tabs(cx: &mut TestAppContext) {
    let (view, cx) = window(cx);
    // Wide, narrow, and wide again: whichever the row gives the drag room,
    // the room recorded is the room drawn beside it.
    for (width, at_least) in [(1200., DRAG_ROOM + 1.), (500., 0.), (1200., DRAG_ROOM + 1.)] {
        cx.simulate_resize(size(px(width), px(600.)));
        draw(cx);
        draw(cx);
        let room = cx.debug_bounds("strip-titlebar-room").unwrap();
        assert!(f32::from(room.size.width) >= at_least, "{width}: {room:?}");
        let spare = f32::from(room.size.width) - DRAG_ROOM;
        let listed = view.update(cx, |view, _| listed_width(view));
        let recorded = view.read_with(cx, |view, _| recorded_room(view));
        assert!(
            (recorded - (listed + spare)).abs() <= 0.5,
            "{width}: {recorded} recorded, {listed} listed beside {spare} spare"
        );
    }
}

/// A strip that keeps the header pads no drag room, so the whole of its room
/// is the tabs' to grow into.
#[gpui::test]
fn a_strip_that_keeps_the_header_records_its_whole_room(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|window, cx| {
        let mut view = header_window(window, cx);
        // With no launcher, the room is the whole gap between the "+" before
        // it and the buttons after it.
        view.config.chat.launcher = ChatLauncher::Off;
        view
    });
    cx.simulate_resize(size(px(1200.), px(600.)));
    cx.run_until_parked();
    draw(cx);
    draw(cx);
    assert!(cx.debug_bounds("strip-titlebar-room").is_none());
    let new_tab = cx.debug_bounds("new-tab").unwrap();
    let split = cx.debug_bounds("split-editor").unwrap();
    let room = f32::from(split.left() - new_tab.right());
    assert!(room > DRAG_ROOM, "the row leaves the room {room} wide");
    let listed = view.update(cx, |view, _| listed_width(view));
    let recorded = view.read_with(cx, |view, _| recorded_room(view));
    assert!(
        (recorded - (listed + room)).abs() <= 0.5,
        "{recorded} recorded, {listed} listed beside {room} of room"
    );
}
