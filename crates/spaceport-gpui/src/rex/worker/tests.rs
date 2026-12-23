// ABOUTME: Keep the last complete frame when a scan is abandoned for a moving layout.
// ABOUTME: Never let a refreshing scan stand in for the roster its streams belong to.
use super::*;
use crate::rex::Key;
use spaceport_rex_client::Roster;
use spaceport_rex_runtime::device::DeviceKey;

fn roster() -> Result<Roster> {
    Roster::decode(
        br#"{"account":"guest","api_revision":31,"endpoint":"unix:///demo","host_id":"host",
        "instance_id":"i","rex_version":"1.0.1",
        "principal":{"uid":22,"gid":1,"kind":"peer","transport":"unix"},
        "sessions":[{"session_id":"s","label":"web","member_count":0,"revision":3,
        "blocks":[{"block_id":"a","label":"build","creator_name":"plugin"}]}]}"#,
    )
}

/// One connection's handoff, stamped with the generation it delivers under.
fn opened() -> (Publisher<Observation, Error>, Feed<Observation, Error>) {
    let (_, publish, feed) = open(DeviceKey::new("local://"));
    (publish, feed)
}

/// A verified pin for one fixture roster, with a changed instance when asked.
#[cfg(any(target_os = "macos", target_os = "linux"))]
fn fixture_pin(roster: &serde_json::Value, instance: Option<&str>) -> control::Pin {
    let mut value = roster.clone();
    if let Some(instance) = instance {
        value["instance_id"] = serde_json::json!(instance);
    }
    let Ok(pin) = control::Pin::decode(value.to_string().as_bytes()) else {
        panic!("the fixture roster is not a verified pin")
    };
    pin
}

/// A reconnect keeps the device's place and its windows' surfaces only when
/// the verified pin is the same server and account; a different pin inherits
/// none of them.
#[cfg(any(target_os = "macos", target_os = "linux"))]
#[test]
fn a_reconnect_keeps_surfaces_and_place_only_for_the_same_verified_pin() {
    let observation = crate::rex::tests::sample();
    let pin = fixture_pin(&observation.roster, None);
    let other_pin = fixture_pin(&observation.roster, Some("another-instance"));
    let surface = crate::rex::tests::surface();
    let key: Key = ("s".into(), "b".into());
    let previous = |observation: Observation| {
        let mut monitor = Monitor::alongside_herdr();
        monitor.device = Some("lab".into());
        let pin = fixture_pin(&observation.roster, None);
        monitor.publish(observation);
        monitor.accept_input(pin);
        assert!(monitor.select(&key, surface));
        monitor
    };
    // The same pin carries the place, the window's surface and the roster.
    let mut old = previous(crate::rex::tests::sample());
    let mut fresh = Monitor::alongside_herdr();
    fresh.inherit(&mut old, &observation, &pin);
    assert!(fresh.holds(surface));
    assert!(old.surfaces.is_empty());
    assert_eq!(
        fresh.held(surface).map(|drawn| drawn.key.clone()),
        Some(key.clone())
    );
    assert!(fresh.observation.is_some() && old.observation.is_none());
    assert!(fresh.own.space().is_some_and(|space| space.as_ref() == "s"));
    // A different pin carries neither the place nor the surfaces nor the roster.
    let mut old = previous(crate::rex::tests::sample());
    let mut fresh = Monitor::alongside_herdr();
    fresh.inherit(&mut old, &observation, &other_pin);
    assert!(!fresh.holds(surface));
    assert!(old.holds(surface));
    assert!(fresh.observation.is_none() && old.observation.is_some());
    assert!(fresh.own.space().is_none());
}

#[test]
fn a_refreshing_scan_publishes_no_roster() -> Result<()> {
    let (publish, feed) = opened();
    assert!(send_observed(control::Observed::Refreshing, &publish)?);
    assert!(feed.latest().is_none());
    let roster = roster()?;
    assert!(send_observed(
        control::Observed::Settled(&roster),
        &publish
    )?);
    let Some(Delivered::Roster(observation)) = feed.latest() else {
        return Err(Error::Disconnected);
    };
    assert_eq!(observation.spaces.len(), 1);
    assert_eq!(observation.spaces[0].id.as_ref(), "s");
    Ok(())
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[gpui::test]
fn a_device_no_window_shows_is_reported_hidden_to_its_observer(cx: &mut gpui::TestAppContext) {
    use std::time::Duration;
    let (publish, feed) = opened();
    let (_, cx) = cx.add_window_view(|window, cx| {
        let mut monitor = Monitor::alongside_herdr();
        monitor.device = Some("lab".into());
        monitor.register(cx);
        receive_observations(feed, Some("lab".into()), cx);
        crate::sidebar::layout_tests::fixture_window(window, cx)
    });
    let tick = |cx: &mut gpui::VisualTestContext| {
        cx.executor().advance_clock(Duration::from_millis(100));
        cx.run_until_parked();
    };
    tick(cx);
    assert!(
        !publish.shown(),
        "a device in a window showing something else is hidden"
    );
    cx.update(|_, cx| {
        let Some(monitor) = Monitor::find_mut(Some("lab"), cx) else {
            panic!("the device left the fleet");
        };
        monitor.view = crate::rex::View::Rex;
        monitor.take_surface(crate::rex::tests::surface());
    });
    tick(cx);
    assert!(
        publish.shown(),
        "the window that shows the surface is foreground"
    );
}
