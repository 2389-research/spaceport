//! The volume row: the level the box's music plays at, its pointer, its keys and
//! what a screen reader hears of it.

use super::*;
use crate::about::document::TRANSPORT;
use crate::about::session::{VOLUME_STEP, volume_at};
use crate::about::transport::VOLUME;
use spaceport_sound::MAX_VOLUME;
use spaceport_sound::music::START_VOLUME;

/// Puts the page's keyboard on the volume row, which Tab only reaches once a
/// song is playing.
fn hold_the_volume(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) {
    for _ in 0..Field::ALL.len() {
        if view.read_with(cx, |view, _| view.about.focused) == Field::Volume {
            return;
        }
        cx.simulate_keystrokes("tab");
    }
    panic!("Tab never reached the volume row");
}

/// The node the accessibility tree draws for `label`.
fn node_named<'a>(tree: &'a str, label: &str) -> &'a str {
    tree.split("\"accesskit_id\": \"")
        .skip(1)
        .find(|node| node.contains(format!("\"label\": \"{label}\"").as_str()))
        .unwrap_or_else(|| panic!("{label} is not announced"))
}

/// The level the row is set to drives the song: the first score plays at the 45
/// an open starts on, a step of the row moves the song already playing, and the
/// next score plays at the level the reader left it at.
#[gpui::test]
fn the_volume_row_sets_the_level_of_the_song(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    open_the_box(&view, cx);
    playing(&view, cx);
    view.read_with(cx, |view, _| {
        assert_eq!(view.about.volume, START_VOLUME);
        assert_eq!(view.about_music.asked()[0].volume, START_VOLUME);
    });

    hold_the_volume(&view, cx);
    for _ in 0..3 {
        cx.simulate_keystrokes("right");
    }
    view.read_with(cx, |view, _| {
        assert_eq!(view.about.volume, START_VOLUME + 3 * VOLUME_STEP);
        assert_eq!(
            view.about_music.levels(),
            vec![
                START_VOLUME + VOLUME_STEP,
                START_VOLUME + 2 * VOLUME_STEP,
                START_VOLUME + 3 * VOLUME_STEP
            ],
            "the song playing did not follow the row"
        );
    });

    // A score asked for after the row moved plays at the level it was left at.
    let next = view.read_with(cx, |view, _| view.about.scene.step(true));
    view.update(cx, |view, cx| {
        view.about.select(next);
        view.follow_about_music(cx);
        let pending = view.about_music.pending().expect("no decode was asked");
        view.finish_about_song(pending, Ok(score()), cx);
    });
    view.read_with(cx, |view, _| {
        let asked = view.about_music.asked();
        assert_eq!(asked.len(), 2);
        assert_eq!(
            asked[1].volume,
            START_VOLUME + 3 * VOLUME_STEP,
            "the new song plays at another level"
        );
    });
}

/// Until a song is playing there is no level to set: the row is drawn, attenuated
/// and out of the keyboard's walk, and the arrows are the scene's as they were.
#[gpui::test]
fn the_volume_row_is_attenuated_until_the_music_is_on(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    open_the_box(&view, cx);
    view.read_with(cx, |view, _| {
        assert!(view.about.music_off);
        assert!(!Control::Volume.enabled(&view.about), "it offers a level");
        assert!(!Field::Volume.available(&view.about), "Tab stops on it");
    });
    // It is still on the row, with its track drawn and its name said.
    assert!(cx.debug_bounds("about-volume").is_some());
    assert!(cx.debug_bounds("about-volume-track").is_some());
    let drawn = cx.debug_bounds("about-volume-track").unwrap();
    assert_eq!(drawn.size.width, px(VOLUME), "the track is not 74 px");

    // Holding it anyway — which Tab does not let the reader do — moves no level,
    // and asks the sound for nothing: the row is the scene's arrows' key again.
    let opened = view.read_with(cx, |view, _| view.about.scene);
    view.update(cx, |view, _| view.about.focused = Field::Volume);
    cx.simulate_keystrokes("left");
    view.read_with(cx, |view, _| {
        assert_eq!(view.about.volume, START_VOLUME, "a silent row stepped");
        assert!(view.about_music.levels().is_empty(), "a silent song moved");
        assert_eq!(view.about.scene, opened.step(false), "the arrows left");
    });
}

/// The row steps from the keyboard alone, one step a press, and stays inside its
/// range at both ends. A press with a platform modifier is not the box's.
#[gpui::test]
fn the_volume_row_steps_from_the_keyboard(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    open_the_box(&view, cx);
    playing(&view, cx);
    hold_the_volume(&view, cx);
    let opened = view.read_with(cx, |view, _| view.about.scene);

    cx.simulate_keystrokes("right");
    assert_eq!(
        view.read_with(cx, |view, _| view.about.volume),
        START_VOLUME + VOLUME_STEP
    );
    cx.simulate_keystrokes("left");
    assert_eq!(
        view.read_with(cx, |view, _| view.about.volume),
        START_VOLUME
    );
    cx.simulate_keystrokes("left");
    assert_eq!(
        view.read_with(cx, |view, _| view.about.volume),
        START_VOLUME - VOLUME_STEP
    );

    // Command, Control and Alt are the platform's: neither the level nor the
    // scene moves on one.
    for keystroke in ["cmd-right", "ctrl-left", "alt-right"] {
        cx.simulate_keystrokes(keystroke);
    }
    view.read_with(cx, |view, _| {
        assert_eq!(view.about.volume, START_VOLUME - VOLUME_STEP);
        assert_eq!(view.about.scene, opened);
    });

    // The ends hold: no press goes below zero nor above the loudest there is.
    for _ in 0..30 {
        cx.simulate_keystrokes("left");
    }
    assert_eq!(view.read_with(cx, |view, _| view.about.volume), 0);
    for _ in 0..30 {
        cx.simulate_keystrokes("right");
    }
    assert_eq!(view.read_with(cx, |view, _| view.about.volume), MAX_VOLUME);
    view.read_with(cx, |view, _| {
        assert_eq!(view.about.scene, opened, "the arrows moved the scene");
    });
}

/// The row announces itself as a slider with the level it stands at, and says the
/// level again in its own name for the readers that hear only that.
#[gpui::test]
fn the_volume_row_announces_its_value(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    cx.simulate_accessibility_activation();
    open_the_box(&view, cx);
    playing(&view, cx);
    hold_the_volume(&view, cx);
    cx.simulate_keystrokes("right");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let tree = cx
        .update(|window, _| window.debug_a11y_tree_json())
        .unwrap_or_else(|| panic!("accessibility was not activated"));
    let label = view.read_with(cx, |view, _| Control::Volume.label(&view.about));
    let level = view.read_with(cx, |view, _| view.about.volume);
    assert!(label.contains(&level.to_string()), "{label} lost the level");
    let node = node_named(&tree, &label);
    assert!(node.contains("\"role\": \"Slider\""), "{node}");
    assert!(
        node.contains(&format!("\"numeric_value\": {level:.1}")),
        "{node}"
    );
    assert!(node.contains("\"min_numeric_value\": 0.0"), "{node}");
    assert!(
        node.contains(&format!("\"max_numeric_value\": {MAX_VOLUME:.1}")),
        "{node}"
    );
    assert!(
        node.contains(&format!("\"numeric_value_step\": {VOLUME_STEP:.1}")),
        "{node}"
    );
}

/// The pointer's arithmetic is the keyboard's: the whole track is the whole
/// range, snapped to the step, and a pointer off either end of it holds there.
#[test]
fn the_track_reads_the_range_the_keys_do() {
    assert_eq!(volume_at(0.), 0);
    assert_eq!(volume_at(1.), MAX_VOLUME);
    assert_eq!(volume_at(0.47), 45);
    assert_eq!(volume_at(0.52), 50, "the pointer snaps to the step");
    assert_eq!(volume_at(-1.), 0);
    assert_eq!(volume_at(2.), MAX_VOLUME);
    assert_eq!(MAX_VOLUME % VOLUME_STEP, 0, "the ends are on the step");
}

/// The volume row costs the picker's name and no line of controls at the
/// reference size: the transport stays one row tall, with every control inside
/// it. A window narrower than the row's nine controls wraps them onto a second
/// line rather than shrinking one, which is the growth the reference asks for.
#[gpui::test]
fn the_volume_row_keeps_the_transport_one_line(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    for (width, height) in [(505., 627.), (800., 600.)] {
        cx.simulate_resize(size(px(width), px(height)));
        open_document(&view, cx);
        cx.update(|window, cx| window.draw(cx).clear(cx));
        let row = cx.debug_bounds("about-transport").unwrap();
        assert_eq!(row.size.height, px(TRANSPORT), "{width}: the row wrapped");
        assert_inside_the_row(cx, row, &format!("{width}"));
    }

    cx.simulate_resize(size(px(320.), px(580.)));
    open_document(&view, cx);
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let row = cx.debug_bounds("about-transport").unwrap();
    assert!(
        row.size.height > px(TRANSPORT),
        "the compact row shrank a control instead of wrapping"
    );
    assert_inside_the_row(cx, row, "320");
}

/// Every control of the transport drawn inside the row it belongs to.
fn assert_inside_the_row(cx: &mut VisualTestContext, row: Bounds<Pixels>, where_: &str) {
    for control in Control::ALL {
        let shell = cx
            .debug_bounds(control.id())
            .unwrap_or_else(|| panic!("{where_}: {control:?} is not drawn"));
        assert!(
            shell.left() >= row.left() && shell.right() <= row.right(),
            "{where_}: {control:?} left the row"
        );
        assert!(
            shell.bottom() <= row.bottom(),
            "{where_}: {control:?} is clipped"
        );
    }
}

/// A drag along the track sets the level where the pointer is, snapped to the
/// step the keys move by.
#[gpui::test]
fn a_drag_along_the_track_sets_the_level(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    open_the_box(&view, cx);
    playing(&view, cx);
    let track = cx.debug_bounds("about-volume-track").unwrap();
    let at = |along: f32| {
        point(
            track.origin.x + track.size.width * along,
            track.origin.y + track.size.height * 0.5,
        )
    };
    cx.simulate_mouse_down(at(0.1), MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_move(at(0.6), MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_move(at(0.8), MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_up(at(0.8), MouseButton::Left, Modifiers::default());
    view.read_with(cx, |view, _| {
        assert_eq!(view.about.volume, 80, "the drag did not move the level");
        assert_eq!(view.about_music.levels().last(), Some(&80));
    });
}
