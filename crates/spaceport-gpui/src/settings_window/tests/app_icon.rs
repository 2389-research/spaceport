//! The General page's app icon picker: a card saves the icon it draws, the
//! card already in use saves nothing, and the arrow keys step the choice.
use super::*;
use crate::config::preferences::Preference;
use spaceport_settings::AppIcon;
use std::sync::{Arc, Mutex};

/// The picker's saves, with each one read back as the file would hold it, so
/// the next key or click steps from the choice this one made.
fn recording_icons(
    view: &Entity<SettingsWindow>,
    cx: &mut VisualTestContext,
) -> Arc<Mutex<Vec<Preference>>> {
    let edits: Arc<Mutex<Vec<Preference>>> = Arc::default();
    let chosen = Arc::new(Mutex::new(AppIcon::default()));
    let (written, stored) = (edits.clone(), chosen.clone());
    view.update(cx, |view, cx| {
        view.controls.preference_io = Some(controls::preferences::PreferenceIo::with_load(
            move |edit| {
                if let Preference::AppIcon(icon) = edit {
                    *stored.lock().unwrap() = icon;
                }
                written.lock().unwrap().push(edit);
            },
            move || {
                let mut loaded = skill_load()?;
                loaded.config.app_icon = *chosen.lock().unwrap();
                Ok(loaded)
            },
        ));
        view.section = Section::General;
        cx.notify();
    });
    cx.simulate_resize(size(px(960.), px(2200.)));
    edits
}

fn click_named(cx: &mut VisualTestContext, selector: String) {
    let selector = Box::leak(selector.into_boxed_str()) as &'static str;
    let point = cx
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("missing {selector}"))
        .center();
    cx.simulate_click(point, Default::default());
    cx.run_until_parked();
}

#[gpui::test]
fn a_card_saves_the_icon_it_draws(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(skill_fixture);
    let edits = recording_icons(&view, cx);
    for &icon in AppIcon::ALL {
        cx.update(|window, cx| crate::sidebar::layout_tests::full_draw(window, cx).clear(cx));
        click_named(cx, format!("app-icon-{}", icon.name()));
        // The card already on saves nothing.
        let expected = (icon != AppIcon::default()).then_some(Preference::AppIcon(icon));
        assert_eq!(
            edits.lock().unwrap().last(),
            expected.as_ref(),
            "{}",
            icon.name()
        );
    }
}

#[gpui::test]
fn the_arrow_keys_step_the_choice_and_save_each_one(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(skill_fixture);
    let edits = recording_icons(&view, cx);
    let focus = view.read_with(cx, |view, _| view.controls.app_icon_focus.clone());
    cx.update(|window, cx| window.focus(&focus, cx));
    for key in ["right", "right", "left"] {
        cx.simulate_keystrokes(key);
        cx.run_until_parked();
    }
    assert_eq!(
        *edits.lock().unwrap(),
        [
            Preference::AppIcon(AppIcon::GreenAlien),
            Preference::AppIcon(AppIcon::UfoSaucer),
            Preference::AppIcon(AppIcon::GreenAlien),
        ]
    );
}
