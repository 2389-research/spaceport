//! The stage box: the frame is drawn for the box the stage is laid out in, at
//! every window size and with the document shown, so a picture is never
//! stretched or clipped by a box it was not drawn for.

use super::*;

/// The sizes the stage is measured at: the PRD's compact pair, its phone, the
/// reference's own box and a wide one.
const SIZES: [(f32, f32); 5] = [
    (320., 580.),
    (375., 800.),
    (505., 627.),
    (800., 600.),
    (1024., 768.),
];

/// The box a frame is drawn for is the box the stage is laid out in, at every
/// size and with the document on the panel or the stage holding the box.
#[gpui::test]
fn the_frame_is_drawn_for_the_box_the_stage_gets(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    for (width, height) in SIZES {
        cx.simulate_resize(size(px(width), px(height)));
        open_document(&view, cx);
        for expanded in [false, true] {
            view.update(cx, |view, cx| {
                if view.about.expanded != expanded {
                    view.about.toggle_expanded();
                }
                cx.notify();
            });
            cx.update(|window, cx| window.draw(cx).clear(cx));
            let stage = cx.debug_bounds("about-stage").expect("the stage is drawn");
            let frame = cx.debug_bounds("about-frame").expect("the frame is drawn");
            let viewport = cx.update(|window, _| window.viewport_size());
            let asked = view.read_with(cx, |view, _| view.about_stage_box(viewport));
            // The layout snaps a box to the device grid, so the frame and the
            // element agree to within the pixel the layout may add.
            assert!(
                (asked.width - stage.size.width).abs() <= px(1.)
                    && (asked.height - stage.size.height).abs() <= px(1.),
                "{width} × {height}, expanded {expanded}: the frame is drawn for \
                 {asked:?}, the stage is {:?}",
                stage.size
            );
            assert_eq!(
                frame.size, stage.size,
                "{width} × {height}: the picture does not fill the stage"
            );
        }
    }
}
