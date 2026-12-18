//! The `cycle_ambient_style` command: each run steps the sidebar to the next
//! style in `Ambient::ALL`, wrapping from the last back to off, and keeps it in
//! `[sidebar] ambient` through the same write a pick in the gallery takes.
//! A gallery left open is dismissed first, so a cycle steps from the style in
//! force rather than from a preview it never kept.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use crate::SpaceportWindow;
use crate::config::{Config, preferences::Preference};
use crate::controls::Command;
use crate::sidebar::layout_tests::{fixture_window, full_draw};
use gpui::{Entity, TestAppContext, VisualTestContext};
use spaceport_settings::Ambient;
use std::sync::{Arc, Mutex};

/// A window whose sidebar draws `ambient`.
fn cycle_window(
    ambient: Ambient,
    cx: &mut TestAppContext,
) -> (Entity<SpaceportWindow>, &mut VisualTestContext) {
    let (view, cx) = cx.add_window_view(move |window, cx| {
        let mut view = fixture_window(window, cx);
        view.config.sidebar_style.ambient = ambient;
        view
    });
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    (view, cx)
}

/// The style the sidebar draws, previewed or kept.
fn ambient(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) -> Ambient {
    view.read_with(cx, |view, _| view.config.sidebar_style.ambient)
}

/// The styles the writes were handed, once the window comes back to rest.
type Saves = Arc<Mutex<Vec<Ambient>>>;

/// A save that records the style and leaves the real config alone.
fn record(saves: &Saves) -> impl Fn(Ambient) -> crate::Result<()> + Send + 'static {
    let saves = saves.clone();
    move |style| {
        saves.lock().expect("the recorded saves").push(style);
        Ok(())
    }
}

/// Each run steps one place through `Ambient::ALL` — so two runs from off land
/// on its third entry — and the last wraps back to off. Every step hands that
/// style to the write a pick takes.
#[gpui::test]
fn the_command_steps_every_style_and_wraps_the_last_back_to_off(cx: &mut TestAppContext) {
    let (view, cx) = cycle_window(Ambient::Off, cx);
    let saves: Saves = Default::default();
    let mut stepped = Vec::new();
    let mut expected = Ambient::Off;
    for _ in Ambient::ALL {
        expected = expected.next();
        stepped.push(expected);
        let save = record(&saves);
        view.update_in(cx, |view, window, cx| {
            view.cycle_ambient_style_with(save, window, cx)
        });
        assert_eq!(
            ambient(&view, cx),
            expected,
            "a cycle steps one place through the list"
        );
        if stepped.len() == 2 {
            assert_eq!(
                expected,
                Ambient::ALL[2],
                "two runs from off land on the third style"
            );
        }
    }
    // One step per style, so the list ends where it began.
    assert_eq!(stepped.last().copied(), Some(Ambient::ALL[0]));
    assert_eq!(
        stepped,
        Ambient::ALL[1..]
            .iter()
            .copied()
            .chain(std::iter::once(Ambient::ALL[0]))
            .collect::<Vec<_>>()
    );
    // The writes ran once the window came back to rest, each with a style the
    // cycle stepped to. Their order is the executor's to choose.
    cx.run_until_parked();
    let mut saved = saves.lock().expect("the recorded saves").clone();
    saved.sort_by_key(|style| Ambient::ALL.iter().position(|other| other == style));
    let mut wanted = stepped.clone();
    wanted.sort_by_key(|style| Ambient::ALL.iter().position(|other| other == style));
    assert_eq!(saved, wanted);
}

/// A cycle keeps the style it stepped to in `[sidebar] ambient` and rewrites
/// nothing else in the file, as a pick in the gallery does.
#[gpui::test]
fn a_cycle_writes_only_the_ambient_key(cx: &mut TestAppContext) {
    let directory = tempfile::tempdir().expect("a scratch directory");
    let path = directory.path().join("config.local.toml");
    let opened = "[sidebar]\nambient = \"off\"\nactivity_bar = true\n";
    std::fs::write(&path, opened).expect("the seeded overrides");
    let (view, cx) = cycle_window(Ambient::Off, cx);
    let target = path.clone();
    view.update_in(cx, |view, window, cx| {
        view.cycle_ambient_style_with(
            move |style| {
                Config::save_preference_path(Preference::SidebarAmbient(style), &target)
                    .map_err(crate::Error::from)
            },
            window,
            cx,
        );
    });
    cx.run_until_parked();
    let saved = std::fs::read_to_string(&path).expect("the overrides");
    assert_eq!(
        saved,
        format!(
            "[sidebar]\nambient = \"{}\"\nactivity_bar = true\n",
            Ambient::ALL[1].as_str()
        ),
        "a cycle rewrote the ambient key and nothing else"
    );
}

/// A gallery left open is dismissed before the step, so the cycle lands on the
/// style after the one in force rather than after a preview that was never
/// kept.
#[gpui::test]
fn a_cycle_dismisses_an_open_gallery_first(cx: &mut TestAppContext) {
    let (view, cx) = cycle_window(Ambient::Off, cx);
    view.update_in(cx, |view, window, cx| {
        view.command(Command::AmbientStyle, window, cx)
    });
    cx.run_until_parked();
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    // The keys preview a style the gallery has not kept.
    cx.simulate_keystrokes("right");
    cx.run_until_parked();
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    assert_ne!(
        ambient(&view, cx),
        Ambient::Off,
        "the gallery previewed a style"
    );
    let saves: Saves = Default::default();
    let save = record(&saves);
    view.update_in(cx, |view, window, cx| {
        view.cycle_ambient_style_with(save, window, cx)
    });
    view.read_with(cx, |view, _| {
        assert!(view.menu.ambient.is_none(), "the gallery was dismissed")
    });
    assert_eq!(
        ambient(&view, cx),
        Ambient::ALL[1],
        "the cycle stepped from the style in force, not from the preview"
    );
    cx.run_until_parked();
    assert_eq!(
        saves.lock().expect("the recorded saves").as_slice(),
        [Ambient::ALL[1]]
    );
}
