// ABOUTME: Verifies Settings pages behaviour behavior.
// ABOUTME: Exercises UI state and persistence with isolated fixtures.
use super::*;
use crate::config::ClosePrompt;
use crate::config::preferences::Preference;
use crate::herdr_settings::TabBarPosition;
use crate::settings_window::inputs::NumberField;
use spaceport_settings::AgentIdleIcon;
use std::sync::{Arc, Mutex};

fn recording(view: &mut SettingsWindow) -> Arc<Mutex<Vec<Preference>>> {
    let edits = Arc::new(Mutex::new(Vec::new()));
    let captured = edits.clone();
    view.controls.preference_io = Some(controls::preferences::PreferenceIo::recording(
        move |edit| captured.lock().unwrap().push(edit),
    ));
    edits
}

fn draw(cx: &mut VisualTestContext) {
    cx.update(|window, cx| crate::sidebar::layout_tests::full_draw(window, cx).clear(cx));
}

fn show(view: &Entity<SettingsWindow>, section: Section, cx: &mut VisualTestContext) {
    view.update(cx, |view, cx| {
        view.section = section;
        cx.notify();
    });
    draw(cx);
}

/// Debug selectors are `&'static str`; the few this file builds may leak.
fn leak(name: String) -> &'static str {
    Box::leak(name.into_boxed_str())
}

fn idle_icon_option(index: usize) -> &'static str {
    leak(format!("sidebar-agent-idle-icon-control-option-{index}"))
}

/// The row sits within the box the list paints, give or take its border.
fn shows(list: Bounds<Pixels>, row: Bounds<Pixels>) -> bool {
    row.top() >= list.top() && row.bottom() <= list.bottom() + px(1.)
}

#[gpui::test]
fn behaviour_pages_route_every_row_to_its_preference(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(skill_fixture);
    let edits = view.update(cx, |view, _| recording(view));
    cx.simulate_resize(size(px(960.), px(2000.)));
    let delay = view.read_with(cx, |view, _| view.config.notifications.delay_seconds);
    for (section, selector, expected) in [
        (
            Section::StatusBar,
            "status-network-quality-toggle",
            Preference::ShowNetworkQuality(true),
        ),
        (
            Section::General,
            "general-ports-toggle",
            Preference::ShowListeningPorts(false),
        ),
        (
            Section::Tabs,
            "tabs-confirm-tab-control-2",
            Preference::ConfirmCloseTab(ClosePrompt::Never),
        ),
        (
            Section::Tabs,
            "tabs-confirm-pane-control-2",
            Preference::ConfirmClosePane(ClosePrompt::Never),
        ),
        (
            Section::Notifications,
            "notif-delay-control-plus",
            Preference::NotificationDelay(Some(delay + 1)),
        ),
    ] {
        show(&view, section, cx);
        let point = cx
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("{selector}"))
            .center();
        cx.simulate_click(point, Default::default());
        cx.run_until_parked();
        assert_eq!(edits.lock().unwrap().last(), Some(&expected), "{selector}");
    }
}

#[gpui::test]
fn override_dropdowns_offer_the_shared_value_first(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(skill_fixture);
    let edits = view.update(cx, |view, _| recording(view));
    cx.simulate_resize(size(px(960.), px(2000.)));
    show(&view, Section::Notifications, cx);
    let button = cx.debug_bounds("notif-position-control").unwrap().center();
    cx.simulate_click(button, Default::default());
    cx.run_until_parked();
    draw(cx);
    assert!(
        cx.debug_bounds("notif-position-control-option-0").is_some(),
        "dropdown open"
    );
    let option = cx
        .debug_bounds("notif-position-control-option-0")
        .unwrap()
        .center();
    cx.simulate_click(option, Default::default());
    cx.run_until_parked();
    assert_eq!(
        edits.lock().unwrap().last(),
        Some(&Preference::NotificationPosition(None)),
        "first option follows Herdr"
    );
    show(&view, Section::Notifications, cx);
    let button = cx.debug_bounds("notif-position-control").unwrap().center();
    cx.simulate_click(button, Default::default());
    cx.run_until_parked();
    draw(cx);
    let option = cx
        .debug_bounds("notif-position-control-option-2")
        .unwrap()
        .center();
    cx.simulate_click(option, Default::default());
    cx.run_until_parked();
    assert_eq!(
        edits.lock().unwrap().last(),
        Some(&Preference::NotificationPosition(Some(
            spaceport_client::protocol::ToastHerdrPosition::TopRight
        )))
    );
}

#[gpui::test]
fn a_failed_preference_write_reports_and_reloads(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(skill_fixture);
    view.update(cx, |view, _| {
        view.controls.preference_io = Some(controls::preferences::PreferenceIo::failing());
    });
    cx.simulate_resize(size(px(960.), px(2000.)));
    show(&view, Section::Tabs, cx);
    let toggle = cx
        .debug_bounds("tabs-confirm-tab-control-2")
        .unwrap()
        .center();
    cx.simulate_click(toggle, Default::default());
    cx.run_until_parked();
    view.read_with(cx, |view, _| {
        assert!(view.error.is_some());
        assert!(!view.busy());
    });
}

#[gpui::test]
fn dropdown_keys_move_pick_and_escape(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(skill_fixture);
    let edits = view.update(cx, |view, _| recording(view));
    cx.simulate_resize(size(px(960.), px(2000.)));
    cx.update(|window, _| window.activate_window());
    show(&view, Section::Notifications, cx);
    for (keys, expected) in [
        ("escape", None),
        (
            "down enter",
            Some(Preference::NotificationPosition(Some(
                spaceport_client::protocol::ToastHerdrPosition::TopLeft,
            ))),
        ),
    ] {
        let button = cx.debug_bounds("notif-position-control").unwrap().center();
        cx.simulate_click(button, Default::default());
        cx.run_until_parked();
        draw(cx);
        cx.update(|window, cx| {
            let open = view.read(cx);
            assert!(open.dropdown.is_some());
            assert!(
                open.dropdown
                    .as_ref()
                    .is_some_and(|list| list.focus().is_focused(window)),
                "{keys}: the open list holds the keyboard"
            );
        });
        cx.simulate_keystrokes(keys);
        cx.run_until_parked();
        cx.update(|window, cx| {
            let closed = view.read(cx);
            assert!(closed.dropdown.is_none(), "{keys}");
            assert!(
                closed.focus.is_focused(window),
                "{keys}: the keyboard returns to the window"
            );
        });
        assert_eq!(edits.lock().unwrap().last(), expected.as_ref(), "{keys}");
        draw(cx);
    }
}

/// The idle icon list holds more icons than its box shows, so a key that moves
/// the highlight, wrap included, has to bring that icon into the box.
#[gpui::test]
fn keyboard_selection_stays_visible_in_the_idle_icon_list(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(skill_fixture);
    cx.simulate_resize(size(px(960.), px(2000.)));
    cx.update(|window, _| window.activate_window());
    show(&view, Section::Sidebar, cx);
    let button = cx
        .debug_bounds("sidebar-agent-idle-icon-control")
        .unwrap()
        .center();
    cx.simulate_click(button, Default::default());
    cx.run_until_parked();
    draw(cx);
    let list = cx
        .debug_bounds("sidebar-agent-idle-icon-control-list")
        .unwrap();
    let ends = [0, AgentIdleIcon::ALL.len() - 1];
    assert!(
        ends.iter().any(|index| {
            let row = cx.debug_bounds(idle_icon_option(*index)).unwrap();
            !shows(list, row)
        }),
        "the list must hide an end of the icons it holds"
    );
    for key in ["up", "down"] {
        cx.simulate_keystrokes(key);
        draw(cx);
        let index = view.read_with(cx, |view, _| view.dropdown.as_ref().unwrap().selected);
        let list = cx
            .debug_bounds("sidebar-agent-idle-icon-control-list")
            .unwrap();
        let row = cx.debug_bounds(idle_icon_option(index)).unwrap();
        assert!(
            shows(list, row),
            "{key}: row {index} at {row:?} is outside {list:?}"
        );
    }
}

#[gpui::test]
fn the_delay_field_commits_valid_numbers_and_holds_invalid_ones(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(skill_fixture);
    let edits = view.update(cx, |view, _| recording(view));
    cx.simulate_resize(size(px(960.), px(2000.)));
    cx.update(|window, _| window.activate_window());
    show(&view, Section::Notifications, cx);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.begin_number_edit(NumberField::ToastDelay, 1., window, cx)
        })
    });
    // One frame: the field's, not a second one around the typed text.
    view.read_with(cx, |view, cx| {
        assert!(!view.number_edit.as_ref().unwrap().input.read(cx).framed());
    });
    cx.simulate_input("4000");
    cx.simulate_keystrokes("enter");
    view.read_with(cx, |view, _| {
        assert!(view.number_edit.as_ref().unwrap().invalid);
    });
    assert!(edits.lock().unwrap().is_empty());
    cx.simulate_keystrokes("escape");
    view.read_with(cx, |view, _| assert!(view.number_edit.is_none()));
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.begin_number_edit(NumberField::ToastDelay, 1., window, cx)
        })
    });
    cx.simulate_input("30");
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert_eq!(
        edits.lock().unwrap().last(),
        Some(&Preference::NotificationDelay(Some(30)))
    );
}

#[gpui::test]
fn shared_rows_say_why_they_are_disabled(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(skill_fixture);
    cx.simulate_resize(size(px(960.), px(3000.)));
    for (section, ids) in [
        (Section::General, &["general-copy-on-select-reason"][..]),
        (
            Section::Tabs,
            &[
                "tabs-position-reason",
                "tabs-hide-single-reason",
                "tabs-pane-history-reason",
            ],
        ),
        (
            Section::Notifications,
            &["notif-delivery-reason", "notif-sound-reason"],
        ),
    ] {
        show(&view, section, cx);
        for id in ids {
            assert!(cx.debug_bounds(id).is_some(), "{id}");
        }
    }
    view.update(cx, |view, _| {
        view.shared = Some(herdr_settings::Settings::parse_text("").unwrap());
    });
    show(&view, Section::Tabs, cx);
    let gate = view.read_with(cx, |view, _| view.shared_gate());
    if cfg!(unix) {
        // Loaded shared settings make the rows editable again.
        assert_eq!(gate, None);
        assert!(cx.debug_bounds("tabs-position-reason").is_none());
        assert!(cx.debug_bounds("tabs-pane-history-reason").is_none());
        assert!(cx.debug_bounds("tabs-pane-history-description").is_some());
    } else {
        // Elsewhere Herdr's file cannot be written, so loading it changes
        // nothing: the rows keep the platform's reason over their description.
        assert_eq!(gate, Some(crate::i18n::fl!("settings-shared-read-only")));
        assert!(cx.debug_bounds("tabs-position-reason").is_some());
        assert!(cx.debug_bounds("tabs-pane-history-reason").is_some());
        assert!(cx.debug_bounds("tabs-pane-history-description").is_none());
    }
}

#[gpui::test]
fn a_failed_save_dims_the_shared_rows_without_a_reason(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(skill_fixture);
    cx.simulate_resize(size(px(960.), px(3000.)));
    view.update(cx, |view, cx| {
        view.shared = Some(herdr_settings::Settings::parse_text("").unwrap());
        view.error = Some(crate::i18n::fl!("settings-save-queue-full"));
        view.section = Section::General;
        cx.notify();
    });
    draw(cx);
    // The switch is still dimmed, because the window is holding a failed
    // save. Where Herdr's file is writable it was read, so its rows keep
    // their own descriptions; elsewhere the platform's read-only reason
    // stays over them.
    if cfg!(unix) {
        assert!(
            cx.debug_bounds("general-copy-on-select-description")
                .is_some()
        );
        assert!(cx.debug_bounds("general-copy-on-select-reason").is_none());
        view.read_with(cx, |view, _| {
            assert_eq!(view.shared_gate(), None);
            assert!(!view.controls_shared_ready());
        });
    } else {
        assert!(cx.debug_bounds("general-copy-on-select-reason").is_some());
        assert!(
            cx.debug_bounds("general-copy-on-select-description")
                .is_none()
        );
        view.read_with(cx, |view, _| {
            assert!(view.shared_gate().is_some());
            assert!(!view.controls_shared_ready());
        });
    }
}

#[gpui::test]
fn configuration_lists_files_and_reload(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(skill_fixture);
    cx.simulate_resize(size(px(960.), px(1400.)));
    show(&view, Section::Configuration, cx);
    for id in ["config-local", "config-shared", "config-reload"] {
        assert!(cx.debug_bounds(id).is_some(), "{id}");
    }
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    for id in ["config-local-reveal", "config-local-open"] {
        assert!(cx.debug_bounds(id).is_some(), "{id}");
    }
    assert!(cx.debug_bounds("config-reload-button").is_some());
}

#[gpui::test]
fn shared_controls_hold_while_a_save_is_in_flight(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(skill_fixture);
    cx.simulate_resize(size(px(960.), px(2200.)));
    view.update(cx, |view, cx| {
        view.section = Section::Tabs;
        view.shared = Some(
            herdr_settings::Settings::parse_text(
                "[ui]\ncopy_on_select = false\ntab_bar_position = 'bottom'",
            )
            .unwrap(),
        );
        view.persistence.begin_save(Kind::Ordinary);
        cx.notify();
    });
    draw(cx);
    // The unselected segment is the Top one; the rows show the loaded values.
    for id in [
        "tabs-position-control-0",
        "tabs-hide-single-toggle",
        "tabs-pane-history-toggle",
    ] {
        let control = cx.debug_bounds(id).unwrap();
        cx.simulate_click(control.center(), Default::default());
        view.read_with(cx, |view, _| {
            assert!(view.save_completion.is_none(), "{id}");
            let shared = view.shared.as_ref().unwrap();
            assert!(!shared.copy_on_select);
            assert_eq!(shared.tab_bar_position, TabBarPosition::Bottom);
            assert!(!shared.hide_tab_bar_when_single_tab);
            assert!(!shared.pane_history);
        });
    }
    show(&view, Section::General, cx);
    let control = cx.debug_bounds("general-copy-on-select-toggle").unwrap();
    cx.simulate_click(control.center(), Default::default());
    view.read_with(cx, |view, _| {
        assert!(view.save_completion.is_none());
        assert!(!view.shared.as_ref().unwrap().copy_on_select);
    });
}
