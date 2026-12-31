// ABOUTME: Require an active Add Device request before saving a verified identity.
// ABOUTME: End the SSH connection when only auxiliary windows remain.
use super::*;
use crate::sidebar::layout_tests::fixture_window;
use std::prelude::v1::test;
mod abilities;
mod address;
mod disconnect_destination;
mod link;
mod manage;
#[cfg(any(target_os = "macos", target_os = "linux"))]
mod multi_window;
#[cfg(any(target_os = "macos", target_os = "linux"))]
mod presets;
#[cfg(any(target_os = "macos", target_os = "linux"))]
mod propose;
#[cfg(any(target_os = "macos", target_os = "linux"))]
mod readdress_confirm;
#[cfg(any(target_os = "macos", target_os = "linux"))]
mod readdress_layout;
#[cfg(any(target_os = "macos", target_os = "linux"))]
mod readdress_live;
#[cfg(any(target_os = "macos", target_os = "linux"))]
mod reconnect_focus;
#[cfg(any(target_os = "macos", target_os = "linux"))]
mod recovery_request;
#[cfg(any(target_os = "macos", target_os = "linux"))]
mod restart;
mod saved_record;
#[cfg(any(target_os = "macos", target_os = "linux"))]
mod startup;
mod version;

#[test]
fn preset_labels_show_the_connection_without_repeating_the_address() {
    let local = "local://";
    let url = "https://studio.example.ts.net";
    assert_eq!(
        device_lines(local, local),
        (fl!("devices-this-device"), "Local".into())
    );
    assert_eq!(
        device_lines(url, url),
        (
            "studio".into(),
            fl!("devices-tailscale", target = "studio.example.ts.net")
        )
    );
    assert_eq!(
        device_lines("lab", "Lab"),
        ("Lab".into(), fl!("devices-ssh", target = "lab"))
    );
    assert_eq!(
        device_lines("unix:///private/tmp/lab.sock", "Lab").1,
        fl!("devices-local", target = "/private/tmp/lab.sock")
    );
}

#[gpui::test]
fn dismissing_before_verification_invalidates_the_request(cx: &mut TestAppContext) {
    cx.update(|cx| {
        crate::rex_feature::install(true, cx);
        cx.set_global(Devices::default());
    });
    let (view, cx) = cx.add_window_view(fixture_window);
    view.update_in(cx, |view, window, cx| {
        view.endpoints[0].connection.target = spaceport_client::ConnectTarget::Local;
        view.open_device_setup(window, cx);
        assert!(!Devices::reserves_window(cx));
        let request = view.begin_rex(true, window, cx);
        assert!(request.upgrade().is_some());
        assert!(Devices::reserves_window(cx));
        view.dismiss_menu(window, cx);
        assert!(request.upgrade().is_none());
        assert!(!Devices::reserves_window(cx));
    });
}

#[gpui::test]
fn list_reports_devices_after_disconnect_without_opening_ssh(cx: &mut TestAppContext) {
    cx.update(|cx| {
        assert!(crate::rex::report(cx).is_none());
        crate::rex_feature::install(true, cx);
        cx.set_global(Devices::default());
        let report = crate::rex::report(cx);
        assert!(
            report.as_ref().is_some_and(
                |v| v["devices"] == serde_json::json!([]) && v["state"] == "disconnected"
            )
        );
        assert!(!Monitor::present(cx));
    });
}

#[gpui::test]
fn device_picker_disconnects_the_selected_workspace_and_keeps_the_record(cx: &mut TestAppContext) {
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
        let (title, origin, detail) = Devices::header("lab", cx);
        assert_eq!(title, "Lab");
        assert_eq!(origin, spaceport_sidebar::origin::Origin::Ssh);
        assert_eq!(detail, fl!("devices-ssh", target = "lab"));
        let mut monitor = Monitor::alongside_herdr();
        monitor.publish(crate::rex::tests::sample());
        monitor.device = Some("lab".into());
        monitor.register(cx);
    });
    let (view, cx) = cx.add_window_view(fixture_window);
    cx.simulate_resize(size(px(900.), px(760.)));
    view.update_in(cx, |view, window, cx| {
        view.endpoints[0].connection.target = spaceport_client::ConnectTarget::Local;
        assert!(view.select_rex_space("s", window, cx));
        view.command(crate::Command::Sessions, window, cx);
        assert_eq!(view.menu.page, Some(super::super::Page::Devices));
    });
    cx.run_until_parked();
    let Some(bounds) = cx.debug_bounds("rex-device-0") else {
        panic!("no saved device")
    };
    cx.simulate_click(bounds.center(), Modifiers::default());
    cx.update(|_, cx| {
        // The picker's device is gone, and the window waits for a choice
        // rather than handing the Herdr shell behind it the keyboard.
        assert!(Monitor::current(cx).choosing_a_destination());
        assert!(crate::rex::report(cx).is_some_and(|r| r["devices"][0]["target"] == "lab"));
    });
}

struct Auxiliary;
impl Render for Auxiliary {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

#[gpui::test]
fn closing_main_window_disconnects_while_settings_stays_open(cx: &mut TestAppContext) {
    let main = cx.add_window(fixture_window);
    let _aux = cx.add_window(|_, _| Auxiliary);
    cx.update(|cx| {
        cx.set_global(Devices::default());
        Devices::observe_windows(cx);
        let mut monitor = Monitor::alongside_herdr();
        monitor.device = Some("lab".into());
        monitor.register(cx);
        assert!(
            main.update(cx, |_, window, _| window.remove_window())
                .is_ok()
        );
    });
    cx.run_until_parked();
    cx.update(|cx| {
        assert_eq!(cx.windows().len(), 1);
        assert!(!Monitor::present(cx));
    });
}

#[gpui::test]
fn add_request_survives_local_retry_and_expires_on_detach(cx: &mut TestAppContext) {
    cx.update(|cx| {
        crate::rex_feature::install(true, cx);
        cx.set_global(Devices::default());
    });
    let (view, cx) = cx.add_window_view(fixture_window);
    view.update_in(cx, |view, window, cx| {
        let socket = std::mem::replace(
            &mut view.endpoints[0].connection.target,
            spaceport_client::ConnectTarget::Local,
        );
        view.open_device_setup(window, cx);
        let request = view.begin_rex(true, window, cx);
        view.endpoints[0].connection.target = socket;
        view.reconnect(cx);
        assert!(request.upgrade().is_some());
        view.detach_endpoint(cx);
        assert!(request.upgrade().is_none());
    });
}

#[gpui::test]
fn a_second_window_lets_the_asking_window_begin_adding_a_target(cx: &mut TestAppContext) {
    cx.update(|cx| {
        crate::rex_feature::install(true, cx);
        cx.set_global(Devices::default());
    });
    // The window already open is not the one asking for a device.
    let _other = cx.add_window(fixture_window);
    let (view, cx) = cx.add_window_view(fixture_window);
    view.update_in(cx, |view, window, cx| {
        view.endpoints[0].connection.target = spaceport_client::ConnectTarget::Local;
        let mut monitor = Monitor::alongside_herdr();
        monitor.device = Some("lab".into());
        monitor.publish(crate::rex::tests::sample());
        monitor.register(cx);
        view.open_device_setup(window, cx);
        // A target already connected here is still refused as a duplicate.
        assert!(!view.join_rex("lab".into(), String::new(), None, Keys::Person, window, cx));
        assert_eq!(
            view.menu
                .device_setup
                .as_ref()
                .and_then(|form| form.error.as_ref()),
            Some(&fl!("add-device-rex-duplicate"))
        );
        // A new target starts in the asking window with the second window open.
        assert!(view.join_rex(
            "office".into(),
            "Office".into(),
            None,
            Keys::Person,
            window,
            cx
        ));
        let Some(form) = view.menu.device_setup.as_ref() else {
            panic!("the device form closed")
        };
        assert_eq!(form.error, None);
        assert!(matches!(form.step, Step::RexConnecting(_)));
        assert!(cx.global::<Devices>().pending.is_some());
    });
}

#[gpui::test]
fn disconnect_and_recovery_apply_only_to_the_requested_target(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(fixture_window);
    view.update_in(cx, |view, window, cx| {
        cx.set_global(Devices::default());
        for target in ["lab", "office", "studio"] {
            let mut monitor = Monitor::alongside_herdr();
            monitor.device = Some(target.into());
            monitor.publish(crate::rex::tests::sample());
            monitor.register(cx);
        }
        assert!(view.select_rex_device_space(Some("office"), "s", window, cx));
        view.disconnect_rex("lab", cx);
        assert!(Monitor::find(Some("lab"), cx).is_none());
        assert_eq!(view.rex_space_id(cx), Some("s"));
        assert_eq!(Monitor::current(cx).device.as_deref(), Some("office"));
        view.disconnect_rex("office", cx);
        // The device that had the keys is gone, and the window takes none for
        // the Herdr shell until the user chooses one.
        assert!(view.rex_visible(cx));
        assert!(Monitor::current(cx).choosing_a_destination());
        assert!(view.select_rex_device_space(Some("studio"), "s", window, cx));
        assert_eq!(Monitor::current(cx).device.as_deref(), Some("studio"));
        Devices::shutdown(cx);
        assert!(Monitor::all(cx).is_empty());
    });
}

#[test]
fn device_review_distinguishes_custom_sockets() {
    for name in ["office.sock", "bench.sock"] {
        let target = format!("unix:///private/tmp/shared/very-long-prefix/{name}");
        let (title, detail) = device_lines(&target, &target);
        assert_eq!(title, name);
        assert!(detail.contains(name));
        assert_eq!(device_lines(&target, "My Shell").0, "My Shell");
    }
}

#[gpui::test]
fn device_review_sidebar_identifies_direct_hosts(cx: &mut TestAppContext) {
    use spaceport_sidebar::origin::Origin;
    cx.update(|cx| {
        assert_eq!(Devices::header("local://", cx).1, Origin::Local);
        let (title, origin, detail) = Devices::header("unix:///tmp/lab.sock", cx);
        assert_eq!(title, "lab.sock");
        assert_eq!(origin, Origin::Local);
        assert!(detail.contains("/tmp/lab.sock"));
        let (title, origin, detail) = Devices::header("https://studio.example.ts.net", cx);
        assert_eq!(title, "studio");
        assert_eq!(origin, Origin::Tailscale);
        assert!(detail.contains("HTTPS") && !detail.contains("SSH"));
    });
}

#[gpui::test]
fn device_review_stale_actions_follow_the_host(cx: &mut TestAppContext) {
    cx.update(|cx| {
        crate::rex_feature::install(true, cx);
        let pin = serde_json::json!({
            "account":"alex","api_revision":31,"endpoint":"unix:///run/user/1000/rex/server.sock",
            "host_id":"machine","instance_id":"fixture","rex_version":"1.0.1",
            "principal":{"uid":1000,"gid":10,"kind":"peer","transport":"unix"}
        });
        cx.set_global(Devices::default());
        for target in ["lab", "office"] {
            let Ok(host) = Host::new(target, target, pin.to_string().as_bytes()) else {
                panic!("invalid saved device fixture")
            };
            cx.global_mut::<Devices>().remember(host);
            let mut monitor = Monitor::alongside_herdr();
            monitor.publish(crate::rex::tests::sample());
            monitor.device = Some(target.into());
            if target == "office" {
                monitor.session.set_health(crate::rex::Health::Stale);
            }
            monitor.register(cx);
        }
    });
    let (view, cx) = cx.add_window_view(fixture_window);
    cx.simulate_resize(size(px(390.), px(720.)));
    view.update_in(cx, |view, window, cx| {
        view.endpoints[0].connection.target = spaceport_client::ConnectTarget::Local;
        assert!(view.open_menu(window, cx));
        view.menu.page = Some(super::super::Page::Devices);
        view.menu.anchor = point(px(8.), px(660.));
        view.menu.selected = Some(0);
    });
    cx.run_until_parked();
    assert!(cx.debug_bounds("rex-disconnect-1").is_some());
    // Stepping back from All Devices reaches the last saved device's own
    // rows: its panel, then its disconnect, then its reconnect.
    cx.simulate_keystrokes("up up up up enter");
    cx.update(|_, cx| {
        // The reconnect row starts a request for the stale device.
        assert!(cx.global::<Devices>().pending.is_some());
        assert!(cx.global::<Devices>().error.is_none());
        assert_eq!(Monitor::current(cx).device.as_deref(), Some("lab"));
    });
    // With that request settled, the row below it disconnects the device.
    cx.update(|_, cx| cx.global_mut::<Devices>().pending = None);
    cx.update(|window, cx| crate::sidebar::layout_tests::full_draw(window, cx).clear(cx));
    cx.simulate_keystrokes("down enter");
    cx.update(|_, cx| {
        assert!(Monitor::find(Some("office"), cx).is_none());
        assert_eq!(Monitor::current(cx).device.as_deref(), Some("lab"));
    });
}
