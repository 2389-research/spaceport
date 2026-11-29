//! The Status bar page inside the window it was opened from: each control
//! saves the preference its crate-drawn row reports.
#![allow(clippy::unwrap_used)]

use crate::{
    config::preferences::Preference,
    config::status_bar::{Button, Edit},
    settings_window::{Section, controls::preferences::PreferenceIo, tests::skill_fixture},
};
use gpui::{TestAppContext, VisualTestContext, px, size};
use std::sync::{Arc, Mutex};

#[gpui::test]
fn status_bar_controls_save_typed_edits(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(skill_fixture);
    let edits = Arc::new(Mutex::new(Vec::new()));
    let captured = edits.clone();
    view.update(cx, |view, _| {
        view.section = Section::StatusBar;
        view.controls.preference_io = Some(PreferenceIo::recording(move |edit| {
            captured.lock().unwrap().push(edit)
        }));
    });
    cx.simulate_resize(size(px(960.), px(2200.)));
    let click = |cx: &mut VisualTestContext, selector: &'static str| {
        cx.update(|window, cx| crate::sidebar::layout_tests::full_draw(window, cx).clear(cx));
        let point = cx.debug_bounds(selector).unwrap().center();
        cx.simulate_click(point, Default::default());
        cx.run_until_parked();
        edits.lock().unwrap().pop()
    };
    for (selector, edit) in [
        ("status-keep-awake-toggle", Edit::KeepAwake(false)),
        ("status-theme-toggle", Edit::Theme(Button::Hidden)),
        ("status-theme-style-1", Edit::Theme(Button::Icon)),
        ("status-shortcuts-style-1", Edit::Shortcuts(Button::Icon)),
        (
            "status-report-issue-toggle",
            Edit::ReportIssue(Button::Hidden),
        ),
    ] {
        assert_eq!(
            click(cx, selector),
            Some(Preference::StatusBar(edit)),
            "{selector}"
        );
    }
    // The choices of a hidden item save nothing.
    view.update(cx, |view, cx| {
        view.config.status_bar.theme = Button::Hidden;
        cx.notify();
    });
    assert_eq!(click(cx, "status-theme-style-1"), None);
    assert_eq!(
        click(cx, "status-theme-toggle"),
        Some(Preference::StatusBar(Edit::Theme(Button::Label)))
    );
}
