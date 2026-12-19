//! The `en-XA` leak test for the About box: everything but names, the
//! version, and the license draws a message.
use super::*;
use crate::about::transport;
use crate::i18n::leak_tests::{assert_translated, draw, under_en_xa};

#[test]
fn the_about_box_draws_only_messages() {
    under_en_xa("about en-XA leak", |cx, recorder| {
        let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
        draw(cx);
        recorder.take();
        cx.update(|window, cx| view.update(cx, |view, cx| view.open_about(window, cx)));
        cx.update(|window, _| window.refresh());
        draw(cx);
        let lines = recorder.take_uncut();
        assert!(
            lines
                .iter()
                .any(|line| line == crate::constants::WINDOW_TITLE)
        );
        assert!(
            lines
                .iter()
                .any(|line| line.contains("Herdr") && line.contains("Sheprd")),
            "About must credit both upstream teams"
        );
        // The scene titles are demo data, like a track listing, and the count
        // is two digits of it.
        let mut names: Vec<String> = [
            crate::constants::WINDOW_TITLE,
            AUTHOR,
            LICENSE,
            COPYRIGHT_YEAR,
            env!("HERDR_BUILD_BRANCH"),
        ]
        .map(str::to_owned)
        .to_vec();
        names.extend(transport::SCENES.map(str::to_owned));
        names.push(transport::count(0));
        assert_translated("About", &lines, &names);
    });
}
