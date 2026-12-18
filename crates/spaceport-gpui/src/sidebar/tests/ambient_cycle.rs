//! The `cycle_ambient_style` command: it steps `[sidebar] ambient` to the next
//! style in the gallery's order and keeps it through the same preference write
//! a pick in the gallery takes, so a key bound to it or `spaceport run
//! cycle_ambient_style` switches the scene without opening Settings.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use crate::SpaceportWindow;
use crate::config::{Config, preferences::Preference};
use crate::controls::Command;
use crate::menu::Page;
use crate::sidebar::layout_tests::fixture_window;
use gpui::{Entity, TestAppContext};
use spaceport_settings::Ambient;
use std::path::{Path, PathBuf};

/// The style the sidebar draws now.
fn ambient(view: &Entity<SpaceportWindow>, cx: &mut TestAppContext) -> Ambient {
    view.read_with(cx, |view, _| view.config.sidebar_style.ambient)
}

/// A file one cycle's write lands in. The overrides file a real pick writes is
/// the one this process resolves, and other tests seed it; a path this test
/// owns keeps the two from writing over each other.
fn unwritten(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("spaceport-{name}-{}.toml", std::process::id()));
    let _ = std::fs::remove_file(&path);
    path
}

/// Runs the cycle with its preference write landing in `path`, and answers the
/// style the window draws straight after it.
fn cycle(view: &Entity<SpaceportWindow>, path: &Path, cx: &mut TestAppContext) -> Ambient {
    let mut stepped = None;
    let path = path.to_path_buf();
    view.update(cx, |view, cx| {
        view.cycle_ambient_style_with(
            move |style| {
                Config::save_preference_path(Preference::SidebarAmbient(style), &path)
                    .map_err(crate::Error::from)
            },
            cx,
        );
        stepped = Some(view.config.sidebar_style.ambient);
    });
    stepped.expect("the cycle steps")
}

/// Two cycles from `off` draw the beacon and then the lock on the live sidebar:
/// each step is the next style in the gallery's order, and each one reaches the
/// preference writer as `[sidebar] ambient`, and nothing else.
#[gpui::test]
fn two_cycles_from_off_keep_the_next_two_styles(cx: &mut TestAppContext) {
    // The write lands in a path this test owns, but the reload behind it
    // reads the home the process resolves, so the home is isolated before
    // anything can touch the developer's own config.
    spaceport_client::isolate_config_home_for_tests();
    let (view, cx) = cx.add_window_view(fixture_window);
    view.update(cx, |view, _| {
        view.config.sidebar_style.ambient = Ambient::Off
    });
    let first = unwritten("cycle-ambient-first");
    let second = unwritten("cycle-ambient-second");
    // The saves are scheduled, not run: the second cycle steps from the style
    // the first drew, as a second press does before the reload lands.
    let beacon = cycle(&view, &first, cx);
    let lock = cycle(&view, &second, cx);
    assert_eq!(
        (beacon, lock),
        (Ambient::Beacon, Ambient::Lock),
        "two cycles from off step through the gallery's order"
    );
    cx.run_until_parked();
    for (path, style) in [(first, beacon), (second, lock)] {
        let written = std::fs::read_to_string(&path).unwrap_or_else(|error| {
            panic!("the cycle wrote nothing to {}: {error}", path.display())
        });
        let kept = Config::parse(&written).expect("the file the cycle wrote");
        assert_eq!(
            kept.sidebar_style.ambient,
            style,
            "the cycle kept {}: {written}",
            style.as_str()
        );
        assert_eq!(
            written.matches("ambient = ").count(),
            1,
            "the cycle rewrote one key and nothing else: {written}"
        );
    }
}

/// The command reaches that step from the catalog through the window's
/// dispatch, as the palette and a key bound under `[keybindings]
/// cycle_ambient_style` do, and two presses before the first write's reload
/// land step twice. The write it schedules is left unscheduled: this test is
/// about the wiring, and the overrides file it would land in is the one every
/// other test's pick shares.
#[gpui::test]
fn the_command_steps_the_style_through_the_window_dispatch(cx: &mut TestAppContext) {
    spaceport_client::isolate_config_home_for_tests();
    let (view, cx) = cx.add_window_view(fixture_window);
    view.update(cx, |view, _| {
        view.config.sidebar_style.ambient = Ambient::Off
    });
    for expected in [Ambient::Beacon, Ambient::Lock] {
        view.update_in(cx, |view, window, cx| {
            view.command(Command::CycleAmbientStyle, window, cx)
        });
        assert_eq!(ambient(&view, cx), expected);
    }
}

/// An open menu holds the window's commands — `run_command` swallows them
/// while a page is up — so a cycle key pressed while the gallery is open
/// steps nothing and commits nothing: no preview a hover or the keys left
/// is ever what a cycle keeps. The gallery stays exactly as it was.
#[gpui::test]
fn a_cycle_while_the_gallery_is_open_steps_nothing(cx: &mut TestAppContext) {
    spaceport_client::isolate_config_home_for_tests();
    let (view, cx) = cx.add_window_view(fixture_window);
    view.update(cx, |view, _| {
        view.config.sidebar_style.ambient = Ambient::Off
    });
    view.update_in(cx, |view, window, cx| view.open_ambient_picker(window, cx));
    view.read_with(cx, |view, _| {
        assert_eq!(view.menu.page, Some(Page::AmbientStyle))
    });
    // What a hover or the keys leave drawn: a preview nothing picked.
    view.update(cx, |view, _| {
        view.config.sidebar_style.ambient = Ambient::Hive
    });
    view.update_in(cx, |view, window, cx| {
        view.command(Command::CycleAmbientStyle, window, cx)
    });
    view.read_with(cx, |view, _| {
        assert_eq!(
            view.menu.page,
            Some(Page::AmbientStyle),
            "the open gallery keeps the window's commands"
        );
    });
    assert_eq!(
        ambient(&view, cx),
        Ambient::Hive,
        "the preview is untouched: nothing stepped, nothing committed"
    );
}
