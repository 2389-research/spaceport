// ABOUTME: Exercises the typed numeric field's start, commit and revert paths.
// ABOUTME: Leaves the persisted setting as the only record of a committed number.
use super::*;

fn begin_terminal_size(view: &Entity<SettingsWindow>, cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.begin_number_edit(NumberField::FontSize(FontFace::Terminal), 13., window, cx);
        })
    });
}

/// Replaces the text the field was seeded with in one piece, the way a paste
/// arrives, so a test need not spell out every keystroke.
fn paste(view: &Entity<SettingsWindow>, cx: &mut VisualTestContext, text: &str) {
    cx.update(|_, cx| {
        let input = view.read(cx).number_edit.as_ref().unwrap().input.clone();
        input.update(cx, |input, cx| input.set_text_selected(text, cx));
    });
}

/// Moves focus off the field, which is how a person leaves it.
fn leave(view: &Entity<SettingsWindow>, cx: &mut VisualTestContext) {
    cx.update(|window, cx| window.focus(&view.read(cx).focus.clone(), cx));
    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.run_until_parked();
}

#[gpui::test]
fn a_pasted_number_commits_once_and_pasted_words_write_nothing(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(numeric_fixture);
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    begin_terminal_size(&view, cx);
    paste(&view, cx, " 24 ");
    cx.simulate_keystrokes("enter");
    view.update(cx, |view, _| {
        assert!(view.number_edit.is_none());
        // One accepted intent, not one per character that arrived.
        assert_eq!(
            view.take_pending_control_sizes(),
            vec![(FontFace::Terminal, 24.)]
        );
    });
    // Whatever a paste carries, the field keeps one number in the band or
    // none: a unit suffix, a second line and a bigger number all stay open.
    for text in ["24px", "24\n48", " 148 ", ""] {
        begin_terminal_size(&view, cx);
        paste(&view, cx, text);
        cx.simulate_keystrokes("enter");
        view.read_with(cx, |view, _| {
            assert!(
                view.number_edit.as_ref().is_some_and(|edit| edit.invalid),
                "{text:?}"
            );
            assert!(view.controls.pending_sizes.is_empty(), "{text:?}");
        });
        cx.simulate_keystrokes("escape");
    }
}

#[gpui::test]
fn escape_shows_the_saved_number_again_and_writes_nothing(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(numeric_fixture);
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    let saved = view.read_with(cx, |view, _| {
        view.controls.size(FontFace::Terminal, &view.config)
    });
    begin_terminal_size(&view, cx);
    paste(&view, cx, "41");
    cx.simulate_keystrokes("escape");
    view.read_with(cx, |view, _| {
        assert!(view.number_edit.is_none());
        assert!(view.number_preview.is_none());
        assert!(view.controls.pending_sizes.is_empty());
        assert_eq!(view.controls.size(FontFace::Terminal, &view.config), saved);
    });
}

#[gpui::test]
fn leaving_an_invalid_or_empty_field_writes_nothing(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(numeric_fixture);
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    for text in ["99", ""] {
        begin_terminal_size(&view, cx);
        paste(&view, cx, text);
        leave(&view, cx);
        view.read_with(cx, |view, _| {
            assert!(view.number_edit.is_none(), "{text:?}");
            assert!(view.controls.pending_sizes.is_empty(), "{text:?}");
        });
    }
}
