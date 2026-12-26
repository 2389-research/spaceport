// ABOUTME: Show the Rex server version a saved device's row answered with.
// ABOUTME: Mark a version nobody checked without changing the row's action or order.
use super::*;
use crate::menu::Page;
use crate::sidebar::layout_tests::fixture_window;
use std::prelude::v1::test;

/// The identity every saved device in these tests holds. Nothing here dials
/// it: an SSH device's pin names its listener, and `Host::new` checks only
/// that form.
fn identity() -> Vec<u8> {
    serde_json::json!({
        "account":"alex","api_revision":31,"endpoint":"unix:///run/user/1000/rex/server.sock",
        "host_id":"machine","instance_id":"fixture","rex_version":"1.0.1",
        "principal":{"uid":1000,"gid":10,"kind":"peer","transport":"unix"}
    })
    .to_string()
    .into_bytes()
}

/// One device's verified roster, as the server reported it: `version` on
/// `revision`.
fn observation(version: &str, revision: u32) -> crate::rex::Observation {
    let mut observation = crate::rex::tests::sample();
    observation.facts.rex_version = version.into();
    observation.facts.api_revision = revision;
    observation
}

/// A window on the Devices picker with `devices` saved as `(target, label)`,
/// and a monitor for each `(target, version, revision)` holding the roster it
/// answered with.
fn picker<'a>(
    devices: &[(&str, &str)],
    reported: &[(&str, &str, u32)],
    cx: &'a mut TestAppContext,
) -> (Entity<SpaceportWindow>, &'a mut VisualTestContext) {
    cx.update(|cx| {
        crate::bind_keys(cx);
        crate::rex_feature::install(true, cx);
        cx.set_global(Devices::default());
        cx.set_global(crate::menu::devices::RexDevices::default());
        for (target, label) in devices {
            let Ok(host) = Host::new(target, label, &identity()) else {
                panic!("invalid fixture identity")
            };
            cx.global_mut::<Devices>().remember(host);
        }
        for (target, version, revision) in reported {
            let mut monitor = Monitor::alongside_herdr();
            monitor.device = Some((*target).into());
            monitor.publish(observation(version, *revision));
            monitor.register(cx);
        }
    });
    let (view, cx) = cx.add_window_view(fixture_window);
    cx.simulate_resize(size(px(900.), px(760.)));
    view.update_in(cx, |view, window, cx| {
        view.endpoints[0].connection.target = spaceport_client::ConnectTarget::Local;
        view.command(crate::Command::Sessions, window, cx);
        assert_eq!(view.menu.page, Some(Page::Devices));
    });
    cx.update(|window, cx| crate::sidebar::layout_tests::full_draw(window, cx).clear(cx));
    (view, cx)
}

/// The words a person reads, as the mockup draws them. Fluent isolates each
/// placeable it fills in; the test compares what is drawn under the marks.
#[test]
fn the_version_line_and_the_untested_mark_read_as_the_mockup_draws_them() {
    let unmarked = crate::i18n::leak_tests::unmarked;
    assert_eq!(
        unmarked(&fl!(
            "add-device-rex-version",
            version = "1.0.1",
            revision = 31
        )),
        "version 1.0.1 · api 31"
    );
    assert_eq!(fl!("add-device-rex-untested"), "untested");
    assert_eq!(
        unmarked(&fl!("add-device-rex-untested-note", revision = 31)),
        "Nobody has checked this Rex version yet. Spaceport connected on API revision 31."
    );
}

#[gpui::test]
fn every_tested_version_names_its_version_and_api_with_no_untested_mark(cx: &mut TestAppContext) {
    for version in spaceport_control_protocol::protocol::rex::TESTED_SERVER_VERSIONS {
        let (_, cx) = picker(&[("lab", "Lab")], &[("lab", version, 31)], cx);
        assert!(
            cx.debug_bounds("rex-device-version-0").is_some(),
            "{version} answered a roster and names no version"
        );
        assert!(
            cx.debug_bounds("rex-device-untested-0").is_none(),
            "{version} is a version somebody checked and is marked untested"
        );
    }
}

#[gpui::test]
fn an_untested_version_is_marked_and_the_row_stands_where_it_did(cx: &mut TestAppContext) {
    let (view, cx) = picker(
        &[("lab", "Lab"), ("office", "Office")],
        &[("lab", "1.0.1", 31), ("office", "1.2.0", 31)],
        cx,
    );
    // Both rows name the server they answered, and only the version nobody
    // checked carries the mark.
    assert!(
        cx.debug_bounds("rex-device-version-0").is_some(),
        "the tested device names no version"
    );
    assert!(
        cx.debug_bounds("rex-device-untested-0").is_none(),
        "a tested version is marked untested"
    );
    let Some(line) = cx.debug_bounds("rex-device-version-1") else {
        panic!("the untested device names no version")
    };
    let Some(mark) = cx.debug_bounds("rex-device-untested-1") else {
        panic!("an untested version is not marked")
    };
    // The mark is appended to that line rather than taking one of its own, so
    // the row is the height one version line makes it.
    assert!(
        mark.top() >= line.top() && mark.bottom() <= line.bottom() && mark.left() > line.left(),
        "the untested mark left the version line it belongs to"
    );
    view.read_with(cx, |_, cx| {
        // The mark takes no place of its own: the devices keep the order they
        // were saved in and the same action each, so Connect and Disconnect
        // stand where they did.
        let devices = cx.global::<Devices>();
        let targets: Vec<&str> = devices
            .hosts
            .iter()
            .map(|host| host.target.as_str())
            .collect();
        assert_eq!(targets, ["lab", "office"]);
        assert!(
            Action::primary("lab", cx) == Action::Disconnect
                && Action::primary("office", cx) == Action::Disconnect,
            "the untested mark changed a device's action"
        );
    });
}

#[gpui::test]
fn a_version_of_nothing_but_controls_draws_no_line(cx: &mut TestAppContext) {
    // The peer sends this text: a version with nothing to name left after the
    // control characters go is no version, and takes no api revision with it.
    let (_, cx) = picker(&[("lab", "Lab")], &[("lab", "\u{7}\u{1b}", 31)], cx);
    assert!(
        cx.debug_bounds("rex-device-version-0").is_none(),
        "a version of control characters alone named a version"
    );
    assert!(
        cx.debug_bounds("rex-device-untested-0").is_none(),
        "a version of control characters alone is marked untested"
    );
}

#[gpui::test]
fn a_device_with_no_roster_draws_no_version_line(cx: &mut TestAppContext) {
    let (_, cx) = picker(&[("lab", "Lab")], &[], cx);
    assert!(
        cx.debug_bounds("rex-device-version-0").is_none(),
        "a device no roster was read from names a version"
    );
    // Opened, with nothing read back: still neither a version nor an api
    // revision to name.
    cx.update(|_, cx| {
        let mut monitor = Monitor::alongside_herdr();
        monitor.device = Some("lab".into());
        monitor.register(cx);
    });
    cx.update(|window, cx| crate::sidebar::layout_tests::full_draw(window, cx).clear(cx));
    assert!(
        cx.debug_bounds("rex-device-version-0").is_none(),
        "a device whose roster never settled names a version"
    );
    assert!(
        cx.debug_bounds("rex-device-untested-0").is_none(),
        "a device that named no version is marked untested"
    );
}

/// The version is the peer's own text: an overlong one is cut to the row's
/// length rather than dropped.
#[gpui::test]
fn an_overlong_version_is_cut_to_a_line_rather_than_dropped(cx: &mut TestAppContext) {
    let long = "9".repeat(64);
    let (_, cx) = picker(&[("lab", "Lab")], &[("lab", long.as_str(), 31)], cx);
    assert!(
        cx.debug_bounds("rex-device-version-0").is_some(),
        "an overlong version is cut, not dropped"
    );
}
