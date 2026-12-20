// ABOUTME: Keep the last complete frame when a scan is abandoned for a moving layout.
// ABOUTME: Never let a refreshing scan stand in for the roster its streams belong to.
use super::*;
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
