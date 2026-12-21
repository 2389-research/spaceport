//! The plain fallback route: the credits alone at one fixed margin, and the frame
//! budget the box's motion is measured against.

use super::*;
use crate::about::demos;
use crate::about::scene;
use crate::about::scene::margin;

/// The margin the plain credits leave above the mark is one fixed room — the
/// pool's smallest band, in whole pixels — whatever demo was picked at open and
/// whatever the window's text size. The legacy stage that sized it per demo is
/// gone (SIFT-A1-02).
#[test]
fn the_plain_margin_is_one_fixed_room_above_the_mark() {
    for text in [11.0f32, 13., 18.] {
        let expected = (text * 1.45).round() + 2.;
        for demo in demos::POOL {
            assert_eq!(margin(demo, text), expected, "{demo:?} at {text}");
        }
    }
}

/// The box asks for no fewer than thirty frames a second, the floor the motion
/// budget sets for a repeating scene: below that the motion reads as stepping.
#[test]
fn the_box_asks_for_the_window_floor_or_more() {
    const {
        assert!(
            scene::FPS >= 30.,
            "the box asks for fewer than thirty frames a second"
        );
    }
}

/// The plain route draws the credits alone: no stage behind them and no marquee
/// over them, and the mark stands at the one fixed margin.
#[gpui::test]
fn the_plain_route_draws_the_credits_without_a_stage(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    open_about_with(&view, Demo::Starfield, cx);
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let about = cx.debug_bounds("about").expect("the credits are drawn");
    let text = text_size(&view, cx);
    let mark = cx.debug_bounds("about-icon").expect("the mark is drawn");
    assert_eq!(mark.top(), about.top() + px(margin(Demo::Starfield, text)));
    assert_eq!(mark.center().x, about.center().x);
    assert!(
        cx.debug_bounds("about-scene").is_none(),
        "a stage was drawn"
    );
    assert!(
        cx.debug_bounds("about-marquee").is_none(),
        "a marquee was drawn"
    );
}
