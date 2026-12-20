// ABOUTME: Prove a saved Rex device's own panel lists what this client can do with it now.
// ABOUTME: Say why nothing is offered until a roster stands, and offer typing only after one.
use super::*;
use crate::sidebar::layout_tests::fixture_window;

/// A saved Rex device in the device catalog, under this app run's globals:
/// the pin is a fixture identity this computer would never hold.
fn save_device(cx: &mut TestAppContext, monitor: Option<Monitor>) {
    cx.update(|cx| {
        crate::rex_feature::install(true, cx);
        let pin = serde_json::json!({
            "account":"alex","api_revision":31,"endpoint":"unix:///run/user/1000/rex/server.sock",
            "host_id":"machine","instance_id":"fixture","rex_version":"1.0.1",
            "principal":{"uid":1000,"gid":10,"kind":"peer","transport":"unix"}
        });
        let Ok(host) = Host::new("lab", "Lab", pin.to_string().as_bytes()) else {
            panic!("invalid fixture")
        };
        let mut devices = Devices::default();
        devices.remember(host);
        cx.set_global(devices);
        if let Some(monitor) = monitor {
            monitor.register(cx);
        }
    });
}

/// Opens the saved device's own panel from the Devices picker and parks the
/// window, so the panel and its abilities are painted.
fn open_device_panel(view: &Entity<SpaceportWindow>, cx: &mut VisualTestContext) {
    cx.simulate_resize(size(px(900.), px(760.)));
    view.update_in(cx, |view, window, cx| {
        view.endpoints[0].connection.target = spaceport_client::ConnectTarget::Local;
        view.command(crate::Command::Sessions, window, cx);
        assert_eq!(view.menu.page, Some(crate::menu::Page::Devices));
    });
    cx.run_until_parked();
    let Some(row) = cx.debug_bounds("rex-manage-0") else {
        panic!("a saved device offers no panel")
    };
    cx.simulate_click(row.center(), Modifiers::default());
    view.read_with(cx, |view, _| {
        assert!(view.menu.rex_device.is_some(), "the panel never opened")
    });
}

#[gpui::test]
fn a_device_nothing_was_read_from_says_why_and_offers_nothing(cx: &mut TestAppContext) {
    save_device(cx, None);
    let (view, cx) = cx.add_window_view(fixture_window);
    open_device_panel(&view, cx);
    // A saved device this app run never opened has no channels, so the panel
    // says why instead of naming actions it could not take anyway.
    assert!(cx.debug_bounds("rex-abilities").is_some());
    assert!(cx.debug_bounds("rex-abilities-can").is_none());
    assert!(cx.debug_bounds("rex-abilities-refused-0").is_some());
    assert!(cx.debug_bounds("rex-abilities-refused-1").is_none());
}

#[gpui::test]
fn a_device_with_a_standing_roster_lists_what_it_offers_now(cx: &mut TestAppContext) {
    // A verified roster carries observation and creation and says nothing
    // about a key reaching a shell, so the panel offers both and refuses the
    // rest, each refusal naming the proof it lacks.
    let mut monitor = Monitor::alongside_herdr();
    monitor.publish(crate::rex::tests::sample());
    monitor.device = Some("lab".into());
    save_device(cx, Some(monitor));
    let (view, cx) = cx.add_window_view(fixture_window);
    open_device_panel(&view, cx);
    assert!(cx.debug_bounds("rex-abilities-can").is_some());
    assert!(cx.debug_bounds("rex-abilities-refused-0").is_some());
    assert!(cx.debug_bounds("rex-abilities-refused-1").is_some());
}

#[gpui::test]
fn the_device_list_reports_each_saved_devices_abilities_and_refusal(cx: &mut TestAppContext) {
    let mut monitor = Monitor::alongside_herdr();
    monitor.publish(crate::rex::tests::sample());
    monitor.device = Some("lab".into());
    save_device(cx, Some(monitor));
    cx.update(|cx| {
        let Some(report) = crate::rex::report(cx) else {
            panic!("no Rex report")
        };
        let Some(abilities) = report["devices"][0]["abilities"].as_array() else {
            panic!("a device lists no abilities: {report}")
        };
        let entry = |action: &str| {
            abilities
                .iter()
                .find(|ability| ability["action"] == action)
                .cloned()
        };
        // A verified roster carries observation and creation and never typing.
        assert_eq!(
            entry("observe"),
            Some(serde_json::json!({"action": "observe"}))
        );
        assert_eq!(
            entry("input"),
            Some(serde_json::json!({"action": "input", "refusal": "no_attachment"}))
        );
        assert_eq!(
            entry("screens"),
            Some(serde_json::json!({"action": "screens", "refusal": "no_sample"}))
        );
        assert_eq!(
            entry("create"),
            Some(serde_json::json!({"action": "create"}))
        );
        assert_eq!(
            abilities.len(),
            6,
            "every action is listed once: {abilities:?}"
        );
    });
}

#[gpui::test]
fn a_saved_device_never_opened_reports_every_action_refused(cx: &mut TestAppContext) {
    save_device(cx, None);
    cx.update(|cx| {
        let Some(report) = crate::rex::report(cx) else {
            panic!("no Rex report")
        };
        let Some(abilities) = report["devices"][0]["abilities"].as_array() else {
            panic!("a device lists no abilities: {report}")
        };
        assert!(!abilities.is_empty(), "{report}");
        for ability in abilities {
            assert_eq!(
                ability["refusal"], "no_roster",
                "a device this run never opened names no session: {ability}"
            );
        }
    });
}
