// ABOUTME: Verifies Settings backdrop behavior.
// ABOUTME: Exercises UI state and persistence with isolated fixtures.
use super::*;
use crate::config::{Backdrop, backdrop::Edit};
use crate::settings_window::Kind;
use crate::settings_window::controls::backdrop::edits;
use spaceport_settings_window::pages::backdrop::{Mode, Report};

fn backdrop(opacity: f32, image: Option<&str>) -> Backdrop {
    Backdrop {
        opacity,
        blur: false,
        image: image.map(Into::into),
        ..Backdrop::default()
    }
}

#[test]
fn switching_modes_writes_only_what_differs() {
    let solid = backdrop(1., None);
    let translucent = backdrop(0.7, None);
    let picture = backdrop(0.7, Some("/pictures/sea.jpg"));

    assert_eq!(edits(Mode::Translucent, &solid), [Edit::Opacity(0.85)]);
    // Leaving a picture keeps the opacity it was shown at.
    assert_eq!(edits(Mode::Translucent, &picture), [Edit::Image(None)]);
    assert_eq!(edits(Mode::Solid, &translucent), [Edit::Opacity(1.)]);
    assert_eq!(
        edits(Mode::Solid, &picture),
        [Edit::Image(None), Edit::Opacity(1.)]
    );
    // Picture needs a file, which only the chooser gives.
    assert!(edits(Mode::Picture, &solid).is_empty());
}

/// A release while a write runs is dropped rather than written: the value goes,
/// and the saved one shows again.
#[gpui::test]
fn a_release_while_a_save_runs_writes_nothing(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(skill_fixture);
    cx.simulate_resize(size(px(960.), px(3200.)));
    view.update(cx, |view, cx| {
        view.section = Section::Theme;
        view.config.backdrop = backdrop(0.85, None);
        view.persistence.begin_save(Kind::Ordinary);
        cx.notify();
    });
    view.update(cx, |view, cx| {
        view.answer_backdrop(Report::Hold(0.1), cx);
        assert_eq!(view.controls.ruler_held(), Some(0.1));
        view.answer_backdrop(Report::Opacity(0.1), cx);
    });
    view.read_with(cx, |view, _| {
        assert_eq!(view.controls.ruler_held(), None);
        assert_eq!(view.config.backdrop.opacity, 0.85);
    });
}

/// A write's own value shows in the ruler only while the save runs, and the
/// saved one returns when it ends.
#[gpui::test]
fn a_write_shows_its_value_only_while_a_save_runs(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(skill_fixture);
    cx.simulate_resize(size(px(960.), px(3200.)));
    view.update(cx, |view, cx| {
        view.section = Section::Theme;
        view.config.backdrop = backdrop(0.85, None);
        view.controls.set_ruler_saving(0.1);
        // No save runs yet: the write's value stays hidden.
        assert_eq!(view.backdrop_values().showing, None);
        view.persistence.begin_save(Kind::Ordinary);
        cx.notify();
    });
    view.read_with(cx, |view, _| {
        assert_eq!(view.backdrop_values().showing, Some(0.1));
    });
    view.update(cx, |view, cx| {
        let _ = view.persistence.finish_save();
        cx.notify();
    });
    view.read_with(cx, |view, _| {
        assert_eq!(view.backdrop_values().showing, None);
    });
}
