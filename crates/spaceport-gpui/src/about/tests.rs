#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::*;
use crate::about::session::Route;
use core::prelude::v1::test;
use gpui::{VisualTestContext, px, size};

mod attribution;
mod bidi;
mod catalog;
mod copy;
mod document;
mod en_xa;
mod fallback;
pub(super) mod golden;
mod layout;
mod links;
mod model;
mod music;
mod options;
mod palette;
mod pick;
mod picker;
mod receivers;
mod replay;
mod scene;
mod selection;
mod session;
mod stage;
mod still;
mod transport;
mod volume;
mod wordmark;

/// Opens the box on the plain fallback route with `demo` pinned: the credits
/// alone, in a fixed ink, at the margin the mark stands at.
fn open_about_with(view: &Entity<SpaceportWindow>, demo: Demo, cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.open_about(window, cx);
            view.about.demo = demo;
            view.about.route = Route::Plain;
        })
    });
}

/// Opens the box on the ordinary 1.0 route, with no demo pinned: what someone
/// who opens Help → About sees.
fn open_document(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.open_about(window, cx);
            view.about.route = Route::Document;
        })
    });
}

/// The release fit limit excludes the branch and PR rows of the test runner's worktree.
fn draw_release(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) {
    cx.simulate_resize(size(px(505.), px(627.)));
    open_document(view, cx);
    view.update(cx, |view, cx| {
        view.config.ui.size = 12.;
        view.about.worktree = false;
        cx.notify();
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert!(cx.debug_bounds("about-build").is_none());
}

/// A score for a test to answer a decode with: a tenth of a second of one level,
/// so the box has a loop to play without decoding a module.
fn score() -> spaceport_sound::tracker::Loop {
    let frames = spaceport_sound::tracker::RATE as usize / 10;
    spaceport_sound::tracker::Loop {
        left: vec![0.5; frames],
        right: vec![0.5; frames],
    }
}

/// A box the reader has asked for sound, whose score has arrived: the press, the
/// decode's answer, the frame that starts the song.
fn playing(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) {
    view.update(cx, |view, cx| {
        view.toggle_about_music(cx);
        view.follow_about_music(cx);
        let pending = view.about_music.pending().expect("nothing was decoded");
        view.finish_about_song(pending, Ok(score()), cx);
    });
}

/// One frame of the box's clocks, as the window's own frame runs them: the sound
/// in line with the box, then the clocks the sound drives.
fn frame(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext, seconds: f64) {
    view.update(cx, |view, cx| {
        view.follow_about_music(cx);
        let open = view.about.token();
        view.about
            .tick(open, seconds, view.about_music.heard(), false);
    });
}

/// The box, opened on the ordinary route at the reference's size and drawn once.
fn open_the_box(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) {
    cx.simulate_resize(size(px(505.), px(627.)));
    open_document(view, cx);
    cx.update(|window, cx| window.draw(cx).clear(cx));
}

/// One display frame of the window's About loop, as `poll_on_frame` runs it:
/// `advance_about` at an instant a whole second after the last one it saw, so
/// the box's 30 fps throttle lets it through without the test waiting.
fn display_frame(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) {
    view.update(cx, |view, _| {
        view.about_since = Some(std::time::Instant::now() - std::time::Duration::from_secs(1));
    });
    cx.update(|window, cx| {
        view.update(cx, |view, cx| view.advance_about(window, cx));
    });
}

/// Runs the background executor and draws, so a frame the display loop asked
/// for has landed on the stage.
fn settle(cx: &mut VisualTestContext) {
    cx.run_until_parked();
    cx.update(|window, cx| window.draw(cx).clear(cx));
}

/// The picture the stage shows: its scene, treatment and instant.
fn showing(
    view: &Entity<SpaceportWindow>,
    cx: &mut VisualTestContext,
) -> Option<(Scene, Style, f64)> {
    cx.update(|_, cx| view.read(cx).about_frame.read(cx).showing())
}

/// The window text size this window sets its document at.
fn text_size(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) -> f32 {
    view.read_with(cx, |view, _| view.config.ui.size)
}

/// Every row the document says, in the order the box says them: the reading
/// area's rows and the OK that closes them. Declared once, so the suites that
/// hold the box still read one list rather than two copies of it.
const ROWS: [&str; 15] = [
    "about-name",
    "about-version",
    "about-publisher",
    "about-repository",
    "about-summary",
    "about-upstream-credits",
    "about-unaffiliated",
    "about-website",
    "about-upstream-repository",
    "about-modifications",
    "about-original-copyright",
    "about-license",
    "about-notices",
    "about-greets",
    "about-close",
];

/// The height the wordmark's rows stack to at a window text size of `text`:
/// its cell size, a whole number of pixels, times the rows
/// [`crate::about::mark::MARK`] spells.
fn wordmark_height(text: f32) -> f32 {
    mark::MARK.len() as f32 * nfo::mark_size(text)
}

/// The visible copyright must not drift from the repository's NOTICE.
#[test]
fn copyright_tracks_the_repository_notice() {
    let notice = include_str!("../../../../NOTICE");
    for holder in [PUBLISHER, AUTHOR] {
        let copyright = format!(
            "Copyright {} {holder}",
            COPYRIGHT_YEAR.trim_start_matches("© ")
        );
        assert!(
            notice.lines().any(|line| line == copyright),
            "missing {copyright}"
        );
    }
    assert!(notice.contains("Apache License, Version 2.0"));
    assert!(LICENSE.contains("Apache-2.0"));
}

/// About and update checks lead the application menu as one group.
#[test]
fn about_leads_the_application_menu() {
    let menus = crate::menus(&crate::config::Config::default());
    let application = menus.first().unwrap();
    assert_eq!(application.name.as_ref(), "Spaceport");
    let MenuItem::Action { name, action, .. } = application.items.first().unwrap() else {
        panic!("the application menu must start with an action");
    };
    assert_eq!(name.as_ref(), "About Spaceport");
    assert!(action.partial_eq(&crate::MenuCommand {
        command: crate::controls::Command::About,
    }));
    // The update check joins About in the menu's first group only where a
    // menu bar can run one; elsewhere About leads alone.
    #[cfg(target_os = "macos")]
    {
        assert!(matches!(
            &application.items[1],
            MenuItem::Action { action, .. } if action.partial_eq(&crate::MenuCommand {
                command: crate::controls::Command::CheckForUpdates,
            })
        ));
        assert!(matches!(application.items[2], MenuItem::Separator));
    }
    #[cfg(not(target_os = "macos"))]
    assert!(matches!(application.items[1], MenuItem::Separator));
    assert!(matches!(
        application.items.last().unwrap(),
        MenuItem::Action { name, .. } if name.as_ref() == "Quit Spaceport"
    ));
}

#[gpui::test]
fn about_box_shows_build_identity_and_opens_links(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    for width in [800., 360.] {
        cx.simulate_resize(size(px(width), px(600.)));
        open_about_with(&view, Demo::Starfield, cx);
        cx.update(|window, cx| window.draw(cx).clear(cx));
        let text = text_size(&view, cx);
        let about = cx.debug_bounds("about").unwrap();
        let margin = super::scene::margin(Demo::Starfield, text);
        let mark = cx.debug_bounds("about-icon").unwrap();
        let name = cx.debug_bounds("about-name").unwrap();
        let version = cx.debug_bounds("about-version").unwrap();
        let disclaimer = cx.debug_bounds("about-unaffiliated").unwrap();
        let credits = cx.debug_bounds("about-upstream-credits").unwrap();
        let copyright = cx.debug_bounds("about-copyright").unwrap();
        // The greetz row says the most, so it is the one that has to fit.
        let greets = cx.debug_bounds("about-greets").unwrap();
        let close = cx.debug_bounds("about-close").unwrap();
        // The mark is the block wordmark itself, as tall as its rows.
        assert_eq!(mark.size.height, px(wordmark_height(text)));
        for row in [
            mark, name, version, credits, disclaimer, copyright, greets, close,
        ] {
            assert!(row.top() >= about.top() && row.bottom() <= about.bottom());
            assert!(row.left() >= about.left() && row.right() <= about.right());
        }
        assert_eq!(mark.top() - about.top(), px(margin));
        assert!(mark.bottom() <= name.top());
        assert!(name.bottom() <= version.top());
        assert!(version.bottom() <= disclaimer.top());
        assert!(disclaimer.bottom() <= copyright.top());
        assert!(copyright.bottom() <= greets.top());
        assert!(greets.bottom() <= close.top());
        assert!(about.right() <= px(width));
        assert!(about.bottom() <= px(600.), "{width}: {about:?}");
        assert_eq!(
            cx.debug_bounds("about-build").is_some(),
            env!("HERDR_BUILD_WORKTREE") == "1"
        );

        for (selector, url) in [
            ("about-website", WEBSITE.to_owned()),
            ("about-repository", REPOSITORY.to_owned()),
            ("about-upstream-repository", UPSTREAM_REPOSITORY.to_owned()),
            ("about-license", LICENSE_URL.to_owned()),
            ("about-notices", NOTICE.to_owned()),
        ] {
            let link = cx.debug_bounds(selector).unwrap();
            cx.simulate_click(link.center(), Modifiers::default());
            assert_eq!(cx.opened_url(), Some(url));
            view.read_with(cx, |view, _| {
                assert_eq!(view.menu.page, Some(Page::About));
            });
        }

        // Both the OK button and Escape close the box without other effects.
        cx.simulate_click(close.center(), Modifiers::default());
        view.read_with(cx, |view, _| assert!(view.menu.page.is_none()));
        open_about_with(&view, Demo::Starfield, cx);
        cx.update(|window, cx| window.draw(cx).clear(cx));
        cx.simulate_keystrokes("escape");
        view.read_with(cx, |view, _| assert!(view.menu.page.is_none()));
    }
}

#[gpui::test]
fn the_in_app_menu_opens_the_about_box(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    cx.simulate_resize(size(px(800.), px(600.)));
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            // Anchor the popup to the status bar so the row is on screen.
            view.menu.anchor = point(px(60.), px(560.));
            view.open_menu(window, cx);
        })
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let row = cx.debug_bounds("menu-about").unwrap();
    cx.simulate_click(row.center(), Modifiers::default());
    view.read_with(cx, |view, _| assert_eq!(view.menu.page, Some(Page::About)));
}
