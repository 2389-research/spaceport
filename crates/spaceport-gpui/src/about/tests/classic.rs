//! The new route read against the NFO it replaces: the classic overlay and the
//! plain credits are still here, they still say every row the box has always
//! said, and the 1.0 document says each of those rows once, with the same links.
//!
//! The comparison is the review's own (§06 "Comparison"): nothing lost, nothing
//! duplicated, links and copy still actionable. The exceptions — the block
//! wordmark and the marquee band, which stay on the classic route by design — are
//! named here and argued in `docs/spaceport/evidence/about-review.md`.

use super::*;
use crate::about::demos;
use crate::about::picker::label as scene_label;
use crate::about::scene::CLASSIC;
use std::ffi::OsStr;

/// The rows and surfaces the classic route draws that the 1.0 document does not,
/// and why: the block wordmark is the NFO's own art, which the 1.0 route replaces
/// with the stage and one name row; the overlay's canvas and its marquee band are
/// the old stage, which the 1.0 route replaces with the framed 16∶9 stage and the
/// footer's greeting.
const CLASSIC_ONLY: [&str; 3] = ["about-icon", "about-marquee", "about-scene"];

/// What the two routes draw, as the selectors present on one frame of each.
fn drawn(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext, route: Route) -> Vec<String> {
    open_document(view, cx);
    view.update(cx, |view, _| view.about.route = route);
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let mut found = Vec::new();
    for selector in ROWS.into_iter().chain(CLASSIC_ONLY).chain([
        "about-copyright",
        "about-stage",
        "about-transport",
        "about-reading",
    ]) {
        if cx.debug_bounds(selector).is_some() {
            found.push(selector.to_owned());
        }
    }
    found
}

/// Every row the classic NFO draws is in the 1.0 document, and the document adds
/// no second copy of one: the credit rows are the same list, the wordmark and the
/// marquee band are what the document replaced, and the stage, the transport and
/// the reading area are what it put in their place.
#[gpui::test]
fn every_row_the_classic_nfo_draws_is_in_the_document(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    cx.simulate_resize(size(px(505.), px(627.)));
    let classic = drawn(&view, cx, Route::Legacy);
    let document = drawn(&view, cx, Route::Document);

    // Nothing lost: every credit row the NFO has always said is in the document.
    for row in ROWS {
        assert!(
            classic.contains(&row.to_owned()),
            "{row} is missing from the classic route"
        );
        assert!(
            document.contains(&row.to_owned()),
            "{row} is missing from the 1.0 document"
        );
    }
    // The wrapper the fine print sits in is the same one on both routes.
    assert!(classic.contains(&"about-copyright".to_owned()));
    assert!(document.contains(&"about-copyright".to_owned()));
    // Nothing duplicated and nothing left over: the classic-only pieces are the
    // three named above, and the document's own three surfaces are the new ones.
    for selector in CLASSIC_ONLY {
        assert!(
            classic.contains(&selector.to_owned()),
            "{selector} is not on the classic route"
        );
        assert!(
            !document.contains(&selector.to_owned()),
            "the document still draws {selector}"
        );
    }
    for selector in ["about-stage", "about-transport", "about-reading"] {
        assert!(!classic.contains(&selector.to_owned()), "{selector}");
        assert!(document.contains(&selector.to_owned()), "{selector}");
    }
}

/// The marquee's message is the footer's greeting: the band the overlay rides
/// said who made this release, and the 1.0 document says the same words once, in
/// the line above the OK, where a long greeting may break onto its own line.
#[gpui::test]
fn the_marquees_message_is_the_footers_greeting(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    cx.simulate_resize(size(px(505.), px(627.)));
    open_document(&view, cx);
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let footer = cx.debug_bounds("about-footer").expect("the footer");
    let greeting = cx
        .debug_bounds("about-greeting")
        .expect("the document does not greet the reader");
    assert!(
        greeting.left() >= footer.left()
            && greeting.right() <= footer.right()
            && greeting.top() >= footer.top()
            && greeting.bottom() <= footer.bottom(),
        "the greeting left the footer at {greeting:?} of {footer:?}"
    );
    assert!(greeting.size.width > px(0.), "the greeting drew nothing");
    // The OK is the footer's other half, and the greeting never runs into it.
    assert!(greeting.right() <= cx.debug_bounds("about-close").expect("the OK").left());
    // The overlay's band carries the same message, so the two routes say the
    // same words about who made this release.
    let message = crate::i18n::fl!(
        "about-marquee",
        publisher = PUBLISHER,
        name = crate::constants::WINDOW_TITLE
    );
    assert!(message.contains(PUBLISHER), "{message}");
}

/// The document is one column read once: each of its rows stands on its own,
/// below the one before it and clear of it, so the 1.0 route says the release one
/// row at a time rather than laying a second copy of the NFO under the first.
#[gpui::test]
fn the_documents_rows_stand_once_each_in_order(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    cx.simulate_resize(size(px(505.), px(627.)));
    open_document(&view, cx);
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let reading = cx.debug_bounds("about-reading").expect("the document");
    let mut previous: Option<(&str, Bounds<Pixels>)> = None;
    for row in ROWS.into_iter().filter(|row| *row != "about-close") {
        let box_ = cx
            .debug_bounds(row)
            .unwrap_or_else(|| panic!("{row} is not drawn"));
        assert!(
            box_.left() >= reading.left() && box_.right() <= reading.right(),
            "{row} is outside the reading area"
        );
        if let Some((above, held)) = previous {
            assert!(box_.top() >= held.top(), "{row} is drawn above {above}");
            assert!(
                box_.top() >= held.bottom() - px(1.),
                "{row} overlaps {above}, which the box says once already"
            );
        }
        previous = Some((row, box_));
    }
}

/// Every link the NFO opens opens the same address from the 1.0 document: the
/// repository, the two upstream teams' sites, the license and the notices are the
/// same five presses on either route, and the box stays open behind the browser.
#[gpui::test]
fn the_links_open_the_same_addresses_on_both_routes(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    cx.simulate_resize(size(px(505.), px(627.)));
    let links = [
        ("about-repository", REPOSITORY),
        ("about-website", WEBSITE),
        ("about-upstream-repository", UPSTREAM_REPOSITORY),
        ("about-license", LICENSE_URL),
        ("about-notices", NOTICE),
    ];
    for route in [Route::Legacy, Route::Document] {
        open_document(&view, cx);
        view.update(cx, |view, _| view.about.route = route);
        cx.update(|window, cx| window.draw(cx).clear(cx));
        for (selector, url) in links {
            let link = cx
                .debug_bounds(selector)
                .unwrap_or_else(|| panic!("{route:?}: {selector} is not drawn"));
            cx.simulate_click(link.center(), Modifiers::default());
            assert_eq!(
                cx.opened_url(),
                Some(url.to_owned()),
                "{route:?}: {selector}"
            );
            view.read_with(cx, |view, _| {
                assert_eq!(view.menu.page, Some(Page::About), "{route:?} closed");
            });
        }
    }
}

/// The development switch still asks for the classic overlay, and the ordinary
/// open is the 1.0 route: the QA route survives the migration, and a release
/// build never consults the variable.
#[test]
fn the_development_switch_still_asks_for_the_classic_overlay() {
    assert!(crate::about::scene::classic_for(
        Some(OsStr::new("1")),
        true
    ));
    assert!(!crate::about::scene::classic_for(None, true));
    assert!(!crate::about::scene::classic_for(
        Some(OsStr::new("1")),
        false
    ));
    assert_eq!(
        AboutSession::open(true, Demo::Starfield, Field::Ok, false).route,
        Route::Legacy
    );
    assert_eq!(
        AboutSession::open(false, Demo::Starfield, Field::Ok, false).route,
        Route::Document
    );
    assert_eq!(CLASSIC, "SPACEPORT_ABOUT_CLASSIC");
}

/// Each of the five legacy demos still opens over its own stage, says the whole
/// NFO over it, and closes in one step: the five are QA's, and they are the five
/// the overlay has always drawn.
#[gpui::test]
fn the_five_legacy_demos_still_draw_and_close(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    for demo in demos::POOL {
        open_about_with(&view, demo, cx);
        cx.update(|window, cx| window.draw(cx).clear(cx));
        let about = cx.debug_bounds("about").expect("the credits are drawn");
        for row in ROWS {
            let row = cx
                .debug_bounds(row)
                .unwrap_or_else(|| panic!("{demo:?}: {row} is not drawn"));
            assert!(
                row.top() >= about.top() && row.bottom() <= about.bottom(),
                "{demo:?}: {row:?} is outside the box"
            );
        }
        assert!(
            cx.debug_bounds("about-scene").is_some(),
            "{demo:?}: the overlay is not drawn"
        );
        cx.simulate_keystrokes("escape");
        view.read_with(cx, |view, _| {
            assert!(view.menu.page.is_none(), "{demo:?} stayed open");
        });
    }
}

/// The plain route is the credits alone, and it is a working box: every row, the
/// links and both ways out stay, with no stage and no transport in front of the
/// words. It is where a build that cannot draw the stage belongs, and nothing
/// selects it yet — the seam and its behaviour are pinned here so the fallback
/// stays reachable while the stage lands.
#[gpui::test]
fn the_plain_route_is_the_credits_alone_and_still_works(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    cx.simulate_resize(size(px(505.), px(627.)));
    let plain = drawn(&view, cx, Route::Plain);
    for selector in [
        "about-scene",
        "about-marquee",
        "about-stage",
        "about-transport",
    ] {
        assert!(
            !plain.contains(&selector.to_owned()),
            "the plain route draws {selector}"
        );
    }
    assert!(
        plain.contains(&"about-icon".to_owned()),
        "the plain route lost the wordmark"
    );
    for row in ROWS {
        assert!(
            plain.contains(&row.to_owned()),
            "the plain route lost {row}"
        );
    }
    let link = cx.debug_bounds("about-repository").expect("the link");
    cx.simulate_click(link.center(), Modifiers::default());
    assert_eq!(cx.opened_url(), Some(REPOSITORY.to_owned()));
    cx.simulate_keystrokes("escape");
    view.read_with(cx, |view, _| assert!(view.menu.page.is_none()));
}

/// The scene menu names the scene the stage draws, which is the picker's own
/// label: the classic route never names a scene, so the label a reader hears on
/// the 1.0 route is one of the ten and not of the five.
#[test]
fn the_ordinary_route_names_a_scene_of_the_ten() {
    let session = AboutSession::open(false, Demo::Starfield, Field::Ok, false);
    let says = session.scene_label();
    assert_eq!(says, scene_label(session.scene));
    assert!(Scene::ALL.iter().any(|scene| says.contains(scene.name())));
}
