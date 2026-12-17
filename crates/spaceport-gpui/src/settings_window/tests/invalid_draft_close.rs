// ABOUTME: Verifies Settings closes over drafts that do not parse.
// ABOUTME: Exercises the number and colour fields' text and what survives it.
//! Closing the Settings window while a number or colour field holds text that
//! does not parse drops the draft, keeps the saved value, and closes.
use super::*;
use crate::config::preferences::Preference;
use crate::settings_window::inputs::NumberField;

type Edits = Arc<Mutex<Vec<Preference>>>;

/// A Settings window whose writes are recorded rather than written.
fn settings_with_source(
    cx: &mut TestAppContext,
) -> (Entity<SettingsWindow>, &mut VisualTestContext, Edits) {
    let source = cx.add_window(crate::sidebar::layout_tests::fixture_window);
    let edits = Arc::new(Mutex::new(Vec::new()));
    let captured = edits.clone();
    let weak = cx.update(|cx| source.update(cx, |_, _, cx| cx.weak_entity()).unwrap());
    let (view, cx) = cx.add_window_view(move |_, cx| {
        let mut view = SettingsWindow::new(weak, cx);
        view.controls.preference_io = Some(controls::preferences::PreferenceIo::recording(
            move |edit| captured.lock().unwrap().push(edit),
        ));
        view.initialize_controls(cx);
        view
    });
    (view, cx, edits)
}

/// A typed size that is not in the band holds the field open while the window
/// stays, and closing drops it rather than refusing.
#[gpui::test]
fn closing_with_an_invalid_number_draft_drops_it_and_closes(cx: &mut TestAppContext) {
    let (view, cx, edits) = settings_with_source(cx);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.begin_number_edit(NumberField::FontSize(FontFace::Terminal), 13., window, cx);
        })
    });
    // Out of the band: the field cannot commit it.
    let input = view.read_with(cx, |view, _| {
        view.number_edit.as_ref().unwrap().input.clone()
    });
    cx.update(|_, cx| input.update(cx, |input, cx| input.set_text_selected("99", cx)));
    let closed = cx.update(|window, cx| view.update(cx, |view, cx| view.should_close(window, cx)));
    assert!(closed, "an unparsed draft does not hold the window open");
    view.update(cx, |view, _| {
        assert!(view.number_edit.is_none(), "the draft is dropped");
        assert!(
            view.take_pending_control_sizes().is_empty(),
            "the saved size is kept"
        );
    });
    assert!(edits.lock().unwrap().is_empty(), "nothing was written");
}

/// The same for a colour: the saved hex keeps the host, and the text is gone.
#[gpui::test]
fn closing_with_an_invalid_colour_draft_drops_it_and_closes(cx: &mut TestAppContext) {
    let (view, cx, edits) = settings_with_source(cx);
    view.update(cx, |view, _| {
        view.config
            .sidebar_style
            .hosts
            .insert("Archive".into(), 0x112233);
        view.loaded_config.sidebar_style.hosts = view.config.sidebar_style.hosts.clone();
    });
    cx.update(|window, cx| view.update(cx, |view, cx| view.begin_hex_edit("Archive", window, cx)));
    // Not a colour: the field cannot commit it.
    let input = view.read_with(cx, |view, _| view.hex_edit.as_ref().unwrap().input.clone());
    cx.update(|_, cx| input.update(cx, |input, cx| input.set_text_selected("nope", cx)));
    let closed = cx.update(|window, cx| view.update(cx, |view, cx| view.should_close(window, cx)));
    assert!(closed, "an unparsed colour does not hold the window open");
    view.read_with(cx, |view, _| {
        assert!(view.hex_edit.is_none(), "the draft is dropped");
        assert_eq!(
            view.config.sidebar_style.hosts.get("Archive"),
            Some(&0x112233)
        );
        assert!(!view.sidebar_dirty(), "the saved colour is kept");
    });
    assert!(edits.lock().unwrap().is_empty(), "nothing was written");
}
