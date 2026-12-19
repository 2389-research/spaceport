//! The `en-XB` leg for the 1.0 route: a right-to-left run is drawn whole, a
//! name inside a message keeps its own order, and the longest address in the
//! document is not cut off across the reading area.
//!
//! There is no right-to-left translation in the repository yet — `locales/` has
//! `en-US` alone, and `en-XA` and `en-XB` are generated in the test. This reads
//! the pseudo-locale's runs, which is what a real translation would arrive as;
//! the gap is recorded in the pull request rather than covered by a second
//! hand-written locale.

use super::*;
use crate::i18n::leak_tests::{draw, under_pseudo};
use spaceport_i18n::Pseudo;

/// What a right-to-left run starts and ends with, as `spaceport_i18n` wraps it.
const RUN: (char, char) = ('\u{202E}', '\u{202C}');

/// The lines a surface drew, under `en-XB`.
fn lines_of(
    view: &Entity<SpaceportWindow>,
    cx: &mut VisualTestContext,
    recorder: &crate::i18n::leak_tests::Recorder,
) -> Vec<String> {
    cx.simulate_resize(size(px(505.), px(627.)));
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.open_about(window, cx);
            view.about.route = Route::Document;
            cx.notify();
        })
    });
    draw(cx);
    recorder.take_uncut()
}

#[test]
fn the_about_box_draws_whole_rows_right_to_left() {
    under_pseudo("about bidi", Pseudo::Bidi, |cx, recorder| {
        let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
        draw(cx);
        recorder.take();
        let lines = lines_of(&view, cx, recorder);
        assert!(!lines.is_empty(), "the box drew nothing");
        let names = [
            crate::constants::WINDOW_TITLE,
            AUTHOR,
            LICENSE,
            COPYRIGHT_YEAR,
            env!("HERDR_BUILD_BRANCH"),
            Scene::OuterTrack.name(),
        ]
        .map(str::to_owned);
        for line in lines.iter().map(|line| line.trim()) {
            if !line.chars().any(char::is_alphabetic) {
                continue;
            }
            // A name the app passes in is never reversed; the words around it
            // are, and arrive as one whole run each.
            if names.iter().any(|name| name == line) {
                continue;
            }
            assert!(
                line.contains(RUN.0) && line.contains(RUN.1),
                "a line arrived without its right-to-left run: {line:?}"
            );
        }
        // The longest address is laid out whole rather than cut off.
        let reading = cx.debug_bounds("about-reading").expect("the document");
        let notices = cx.debug_bounds("about-notices").expect("the notices row");
        assert!(notices.left() >= reading.left() && notices.right() <= reading.right());
        assert!(notices.size.height > px(0.));
    });
}
