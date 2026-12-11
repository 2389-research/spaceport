//! A dropdown's list can outlive the gate that let its row save: the window
//! stops saving while the list, hidden, still holds the keyboard. A pick then
//! saves nothing, and closes the list either way.

use super::*;
use crate::config::preferences::Preference;
use std::sync::{Arc, Mutex};

fn recording(view: &mut SettingsWindow) -> Arc<Mutex<Vec<Preference>>> {
    let edits = Arc::new(Mutex::new(Vec::new()));
    let captured = edits.clone();
    view.controls.preference_io = Some(controls::preferences::PreferenceIo::recording(
        move |edit| captured.lock().unwrap().push(edit),
    ));
    edits
}

fn show(view: &Entity<SettingsWindow>, cx: &mut VisualTestContext) {
    view.update(cx, |view, cx| {
        view.section = Section::Notifications;
        cx.notify();
    });
    cx.update(|window, cx| crate::sidebar::layout_tests::full_draw(window, cx).clear(cx));
}

#[gpui::test]
fn a_pick_saves_while_the_window_still_saves(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(skill_fixture);
    let edits = view.update(cx, |view, _| recording(view));
    cx.simulate_resize(size(px(960.), px(2000.)));
    cx.update(|window, _| window.activate_window());
    show(&view, cx);
    let button = cx.debug_bounds("notif-position-control").unwrap().center();
    cx.simulate_click(button, Default::default());
    cx.run_until_parked();
    show(&view, cx);
    assert!(view.read_with(cx, |view, _| view.dropdown.is_some()));
    cx.simulate_keystrokes("down enter");
    cx.run_until_parked();
    view.read_with(cx, |view, _| assert!(view.dropdown.is_none()));
    assert_eq!(
        edits.lock().unwrap().last(),
        Some(&Preference::NotificationPosition(Some(
            spaceport_client::protocol::ToastHerdrPosition::TopLeft
        ))),
        "the pick saved while the window was still saving"
    );
}

#[gpui::test]
fn a_pick_after_the_window_stops_saving_saves_nothing(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(skill_fixture);
    let edits = view.update(cx, |view, _| recording(view));
    cx.simulate_resize(size(px(960.), px(2000.)));
    cx.update(|window, _| window.activate_window());
    show(&view, cx);
    let button = cx.debug_bounds("notif-position-control").unwrap().center();
    cx.simulate_click(button, Default::default());
    cx.run_until_parked();
    show(&view, cx);
    assert!(view.read_with(cx, |view, _| view.dropdown.is_some()));
    // The row's gate closes under the open list: the window is quitting, so no
    // pick may write any more. The list is hidden but keeps the keyboard.
    view.update(cx, |view, _| view.persistence.quit());
    cx.simulate_keystrokes("down enter");
    cx.run_until_parked();
    view.read_with(cx, |view, _| {
        assert!(view.dropdown.is_none(), "closed either way")
    });
    assert!(
        edits.lock().unwrap().is_empty(),
        "a pick after the gate closed saved nothing"
    );
}
