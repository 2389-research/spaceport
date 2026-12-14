// ABOUTME: Require an active Add Device request before saving a verified identity.
// ABOUTME: End the SSH connection when only auxiliary windows remain.
use super::*;
use crate::sidebar::layout_tests::fixture_window;
use std::prelude::v1::test;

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
        assert!(!cx.has_global::<Monitor>());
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
        let mut monitor = Monitor::alongside_herdr();
        monitor.publish(crate::rex::tests::sample());
        monitor.device = Some("lab".into());
        cx.set_global(monitor);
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
        assert!(!cx.has_global::<Monitor>());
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
        cx.set_global(monitor);
        assert!(
            main.update(cx, |_, window, _| window.remove_window())
                .is_ok()
        );
    });
    cx.run_until_parked();
    cx.update(|cx| {
        assert_eq!(cx.windows().len(), 1);
        assert!(!cx.has_global::<Monitor>());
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
