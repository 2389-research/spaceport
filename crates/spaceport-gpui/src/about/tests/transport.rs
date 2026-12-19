//! The transport: PRD #1318 §8's keys against the still, the picker's own keys,
//! the two latches, and the focus the box hands back when it closes.
//!
//! A key here changes what the box *names* — the count, the title and the
//! picker — and never the picture: the screen is one captured still until the
//! renderer's slice gives it a clock.

use super::*;
use crate::about::transport::{self, SCENES};

/// The arrows step one scene each way and wrap past either end; the digits
/// jump, with `0` the tenth; and `H` hides the scroller band.
#[gpui::test]
fn the_arrows_and_digits_move_the_labels(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    cx.simulate_resize(size(px(1200.), px(1000.)));
    open_about_with(&view, Demo::Starfield, cx);
    cx.update(|window, cx| window.draw(cx).clear(cx));

    let count = transport::count;
    assert_eq!(
        view.read_with(cx, |view, _| view.about_controls.count()),
        count(0),
        "the box opens on the scene its still was taken from"
    );

    cx.simulate_keystrokes("right");
    view.read_with(cx, |view, _| {
        assert_eq!(view.about_controls.count(), count(1));
        assert_eq!(view.about_controls.name(), SCENES[1]);
    });
    cx.simulate_keystrokes("left left");
    view.read_with(cx, |view, _| {
        assert_eq!(
            view.about_controls.count(),
            count(SCENES.len() - 1),
            "stepping back past the first wraps to the last"
        );
        assert_eq!(view.about_controls.name(), SCENES[SCENES.len() - 1]);
    });
    cx.simulate_keystrokes("right");
    view.read_with(cx, |view, _| {
        assert_eq!(
            view.about_controls.count(),
            count(0),
            "stepping past the tenth wraps to the first"
        );
    });

    for (key, scene) in [("5", 4), ("0", 9), ("1", 0)] {
        cx.simulate_keystrokes(key);
        view.read_with(cx, |view, _| {
            assert_eq!(view.about_controls.count(), count(scene), "{key}");
            assert_eq!(view.about_controls.name(), SCENES[scene], "{key}");
        });
    }

    assert!(!view.read_with(cx, |view, _| view.about_controls.cleaned()));
    cx.simulate_keystrokes("h");
    assert!(view.read_with(cx, |view, _| view.about_controls.cleaned()));
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        cx.debug_bounds("about-disk-strip").is_none(),
        "the eye takes the scroller band with it"
    );
    cx.simulate_keystrokes("h");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("about-disk-strip").is_some());

    // A modified key is none of the box's.
    let before = view.read_with(cx, |view, _| view.about_controls.count());
    cx.simulate_keystrokes("cmd-right");
    assert_eq!(
        view.read_with(cx, |view, _| view.about_controls.count()),
        before,
        "a key held with a modifier is ignored"
    );
}

/// Space pauses nothing yet, and never takes a focused button's own action:
/// the pause latch is the button's, and the scene clock arrives with the
/// renderer's slice.
#[gpui::test]
fn space_changes_nothing_and_the_picker_keeps_its_keys(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    cx.simulate_resize(size(px(1200.), px(1000.)));
    open_about_with(&view, Demo::Starfield, cx);
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let pause = cx.debug_bounds("about-disk-pause").unwrap();
    cx.simulate_click(pause.center(), Modifiers::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(
        view.read_with(cx, |view, _| view.about_controls.paused),
        "the button latches its own state"
    );
    let latched = view.read_with(cx, |view, _| view.about_controls.count());
    cx.simulate_keystrokes("space");
    assert_eq!(
        view.read_with(cx, |view, _| (
            view.about_controls.paused,
            view.about_controls.count()
        )),
        (true, latched),
        "Space is not bound, so the scene stays held"
    );

    // The picker's own arrows step it, and only once: the page's handler does
    // not see the key it took.
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.about_controls.keys.picker.focus(window, cx);
        })
    });
    cx.simulate_keystrokes("right");
    assert_eq!(
        view.read_with(cx, |view, _| view.about_controls.count()),
        transport::count(1),
        "the picker keeps its own keys"
    );
    // A digit while the picker holds the keyboard is the picker's own, not the
    // page's: PRD §8's global handler ignores a select's keys.
    cx.simulate_keystrokes("5");
    assert_eq!(
        view.read_with(cx, |view, _| view.about_controls.count()),
        transport::count(1)
    );
    // `H` is the page's whatever holds the keyboard.
    cx.simulate_keystrokes("h");
    assert!(view.read_with(cx, |view, _| view.about_controls.cleaned()));
}

/// Escape, the close button, and Enter close the box, and the keyboard lands
/// back where it was rather than staying inside a box that is gone.
#[gpui::test]
fn escape_and_close_hand_the_keyboard_back(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    cx.simulate_resize(size(px(1200.), px(1000.)));
    for keystroke in ["escape", "enter"] {
        open_about_with(&view, Demo::Starfield, cx);
        cx.update(|window, cx| window.draw(cx).clear(cx));
        cx.simulate_keystrokes(keystroke);
        cx.update(|window, cx| {
            view.read_with(cx, |view, _| {
                assert!(view.menu.page.is_none(), "{keystroke}")
            });
            assert!(
                view.read(cx).focus.is_focused(window),
                "{keystroke} returns the keyboard to the window"
            );
        });
    }

    open_about_with(&view, Demo::Starfield, cx);
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let close = cx.debug_bounds("about-disk-close").unwrap();
    cx.simulate_click(close.center(), Modifiers::default());
    cx.update(|window, cx| {
        view.read_with(cx, |view, _| assert!(view.menu.page.is_none()));
        assert!(view.read(cx).focus.is_focused(window));
    });
}

/// Every open starts where the disk does: the first scene, the band showing
/// and nothing held, however the last visit left it.
#[gpui::test]
fn every_open_starts_at_the_first_scene(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    cx.simulate_resize(size(px(1200.), px(1000.)));
    open_about_with(&view, Demo::Starfield, cx);
    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.simulate_keystrokes("5 h");
    cx.simulate_keystrokes("escape");
    open_about_with(&view, Demo::Starfield, cx);
    view.read_with(cx, |view, _| {
        assert_eq!(view.about_controls.count(), transport::count(0));
        assert!(!view.about_controls.cleaned());
        assert!(!view.about_controls.paused);
    });
}

/// The count reads two digits over the disk's own length, and the digits name
/// the scenes the reference numbers.
#[test]
fn the_count_and_the_digits_read_the_disk() {
    assert_eq!(transport::count(0), "01/10");
    assert_eq!(transport::count(9), "10/10");
    for scene in 0..SCENES.len() {
        let key = match scene {
            9 => "0".to_owned(),
            scene => (scene + 1).to_string(),
        };
        assert_eq!(transport::digit(&key), Some(scene), "{key}");
    }
    assert_eq!(transport::digit("x"), None);
}

/// The icon paths are the reference's, verbatim, at the size the shell draws
/// them: a test reads the assets themselves, so a redrawn glyph fails here.
#[test]
fn the_icons_are_the_reference_paths() {
    for (asset, path) in [
        (
            include_str!("../../../../../assets/icons/about-disk-previous.svg"),
            "M2 3h3v14H2zM17 3v14L6 10z",
        ),
        (
            include_str!("../../../../../assets/icons/about-disk-next.svg"),
            "M15 3h3v14h-3zM3 3v14l11-7z",
        ),
        (
            include_str!("../../../../../assets/icons/about-disk-pause.svg"),
            "M4 3h4v14H4zm8 0h4v14h-4z",
        ),
        (
            include_str!("../../../../../assets/icons/about-disk-play.svg"),
            "M4 2v16l13-8z",
        ),
        (
            include_str!("../../../../../assets/icons/about-disk-eye.svg"),
            "M0 10Q10 -4 20 10Q10 24 0 10M5 10a5 5 0 1 0 10 0 5 5 0 1 0-10 0M8 10a2 2 0 1 0 4 0 2 2 0 1 0-4 0",
        ),
        (
            include_str!("../../../../../assets/icons/about-disk-eye-slash.svg"),
            "M1 3l2-2 16 16-2 2z",
        ),
        (
            include_str!("../../../../../assets/icons/about-disk-close.svg"),
            "M3 5l2-2 5 5 5-5 2 2-5 5 5 5-2 2-5-5-5 5-2-2 5-5z",
        ),
    ] {
        assert!(asset.contains(path), "missing {path}");
        assert!(
            asset.contains(r#"viewBox="0 0 20 20""#),
            "every glyph is drawn in the shell's 20 px box"
        );
    }
    let caret = include_str!("../../../../../assets/icons/about-disk-caret.svg");
    assert!(caret.contains("M0 0h10L5 6z"));
    assert!(caret.contains(r#"viewBox="0 0 10 6""#));
    let disk = include_str!("../../../../../assets/icons/about-disk-title.svg");
    for path in [
        ("#fb75b1", "M1 1h15l3 3v15H1z"),
        ("#21154d", "M4 1h11v7H4zM3 10h14v9H3z"),
        ("#ffeeed", "M5 11h10v7H5zM11 2h2v5h-2z"),
        ("#7955b7", "M6 12h8v1H6zm0 2h7v1H6z"),
    ] {
        assert!(disk.contains(path.0) && disk.contains(path.1), "{path:?}");
    }
    // Every one of them is embedded, so `svg()` can draw it.
    use gpui::AssetSource as _;
    for path in [
        "icons/about-disk-caret.svg",
        "icons/about-disk-close.svg",
        "icons/about-disk-eye-slash.svg",
        "icons/about-disk-eye.svg",
        "icons/about-disk-next.svg",
        "icons/about-disk-pause.svg",
        "icons/about-disk-play.svg",
        "icons/about-disk-previous.svg",
        "icons/about-disk-title.svg",
    ] {
        assert!(
            spaceport_icons::Icons.load(path).unwrap().is_some(),
            "{path} is not embedded"
        );
    }
}
