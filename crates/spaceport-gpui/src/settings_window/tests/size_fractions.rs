// ABOUTME: Checks a fractional font size is drawn as the size it stores.
// ABOUTME: Draws the Fonts page through a text system that records its lines.
use super::*;
use crate::i18n::leak_tests::{draw, under_en_xa};
use gpui::{px, size};

/// A stored 13.5 size is drawn as `13.5`, the text a typed entry opens on, so
/// resting on the field never reports a whole size it does not hold.
#[test]
fn a_font_size_holding_a_fraction_draws_it() {
    under_en_xa("Settings font size fraction", |cx, recorder| {
        let main = cx.add_window(crate::sidebar::layout_tests::fixture_window);
        let weak = cx.update(|cx| main.update(cx, |_, _, cx| cx.weak_entity()).unwrap());
        let (view, cx) = cx.add_window_view(|_, cx| {
            let mut view = SettingsWindow::new(weak, cx);
            view.section = Section::Fonts;
            view.config.terminal.size = 13.5;
            view
        });
        cx.simulate_resize(size(px(1200.), px(1400.)));
        draw(cx);
        let shown = recorder.take();
        // The value at rest is a line of its own; the specimen below the rows
        // draws the same size with its unit and brackets around it.
        assert!(
            shown.iter().any(|line| line == "13.5"),
            "the field shows the size it holds: {shown:?}"
        );
        let stored = view.read_with(cx, |view, _| view.config.terminal.size);
        assert_eq!(stored, 13.5, "the fixture holds the drawn size");
    });
}
