// ABOUTME: Check that a loss preserves the last reported state but marks it stale.
// ABOUTME: Keep labels safe and distinguish silent terminals from other blocks.
#![allow(
    clippy::unwrap_used,
    reason = "2026-12-13: fixture setup and assertions must fail on unexpected errors"
)]
use super::*;
use spaceport_rex_client::Error;
#[cfg(any(target_os = "macos", target_os = "linux"))]
use spaceport_rex_runtime::{
    device::DeviceKey,
    epoch::Epoch,
    subscription::{Delivered, Feed, Publisher, open},
};
mod actions;
#[cfg(any(target_os = "macos", target_os = "linux"))]
mod capabilities;
#[cfg(any(target_os = "macos", target_os = "linux"))]
mod end;
mod mouse_gate;
#[cfg(any(target_os = "macos", target_os = "linux"))]
mod panes;
#[cfg(any(target_os = "macos", target_os = "linux"))]
mod recovery;
mod resume;
mod retry;
#[cfg(any(target_os = "macos", target_os = "linux"))]
mod selection;
pub(crate) mod spaces;
#[cfg(any(target_os = "macos", target_os = "linux"))]
mod surface;
#[cfg(any(target_os = "macos", target_os = "linux"))]
mod tear_off;
#[cfg(any(target_os = "macos", target_os = "linux"))]
mod transfer;
use serde_json::json;

#[gpui::test]
async fn rex_workspaces_use_the_normal_tab_strip(cx: &mut gpui::TestAppContext) {
    let (_, cx) = cx.add_window_view(|window, cx| {
        let mut monitor = Monitor::default();
        monitor.publish(sample());
        monitor.register(cx);
        crate::sidebar::layout_tests::fixture_window(window, cx)
    });
    cx.simulate_resize(gpui::size(gpui::px(1280.), gpui::px(780.)));
    assert!(cx.debug_bounds("rex-tab-0").is_some());
    assert!(cx.debug_bounds("rex-roster").is_none());
}

/// The window a monitor unit test draws its surface in. Window tests have a
/// real one; nothing draws in these.
pub(crate) fn surface() -> gpui::WindowId {
    gpui::WindowId::from(7)
}

pub(crate) fn sample() -> Observation {
    let bytes=serde_json::to_vec(&json!({
        "account":"guest","api_revision":31,"endpoint":"unix:///demo",
        "host_id":"host","instance_id":"i","rex_version":"1.0.1",
        "principal":{"uid":22,"gid":1,"kind":"peer","transport":"unix"},
        "sessions":[{"session_id":"s","label":"web\nsite","member_count":0,"revision":3,
            "blocks":[
                {"block_id":"a","label":"build\u{1b}","creator_name":"com.superlogical.terminal",
                "status":{"records":[{"effective_app":"Builder","state":"blocked","updated_at":"now"}]}},
                {"block_id":"b","label":"docs","creator_name":"com.superlogical.terminal","status":{"records":[]}},
                {"block_id":"c","label":"other","creator_name":"plugin"}
            ]}]
    })).unwrap();
    Observation::prepare(&spaceport_rex_client::Roster::decode(&bytes).unwrap()).unwrap()
}

#[gpui::test]
fn loss_keeps_the_observation_without_claiming_it_is_live(cx: &mut gpui::TestAppContext) {
    cx.update(|cx| {
        assert!(report(cx).is_none());
        let mut monitor = Monitor::default();
        monitor.fail(Failure::AuthorizationDenied);
        monitor.register(cx);
        assert_eq!(report(cx).unwrap()["state"], "denied");
        let mut monitor = Monitor::default();
        monitor.publish(sample());
        monitor.register(cx);
        let live = report(cx).unwrap();
        assert_eq!(live["state"], "live");
        Monitor::current_mut(cx).fail(Failure::Unreachable);
        let stale = report(cx).unwrap();
        assert_eq!(stale["state"], "stale");
        assert_eq!(live["roster"], stale["roster"]);
        assert_eq!(live["observed_at"], stale["observed_at"]);
    })
}

#[gpui::test]
fn a_device_whose_intake_is_behind_reports_itself_overloaded(cx: &mut gpui::TestAppContext) {
    use spaceport_rex_runtime::{
        device::DeviceKey,
        session::SUPERSEDED_ROSTERS,
        subscription::{Delivered, open},
    };
    cx.update(|cx| {
        let mut monitor = Monitor::default();
        let (epoch, publish, feed) = open::<Observation, Error>(DeviceKey::new("local://"));
        monitor.session.connect(epoch);
        monitor.publish(sample());
        monitor.register(cx);
        assert_eq!(report(cx).unwrap()["overloaded"], false);
        // The newest roster still stands; what is behind is its intake, which
        // the runtime counts per device when a delivery is taken.
        for _ in 0..=SUPERSEDED_ROSTERS + 1 {
            publish.publish(Delivered::Roster(sample())).unwrap();
        }
        assert!(Monitor::current_mut(cx).session.accept(&feed));
        let behind = report(cx).unwrap();
        assert_eq!(behind["overloaded"], true);
        assert_eq!(behind["state"], "live");
    })
}

#[test]
fn safe_rows_preserve_silent_detached_and_unsupported_blocks() {
    let observation = sample();
    let rows = &observation.rows;
    assert_eq!(rows[0].title, "Builder · build · website");
    assert!(rows[0].detached);
    assert_eq!(rows[0].state, Some(State::Blocked));
    assert_eq!(rows[1].state, Some(State::Unknown));
    assert!(!rows[1].reported);
    assert_eq!(rows[2].state, None);
    assert!(rows[0].matches("builder"));
    assert!(!rows[1].matches("builder"));
}

#[test]
fn narrow_rows_identify_each_program_before_the_shared_session() {
    let mut roster: spaceport_rex_client::Roster = serde_json::from_value(sample().roster).unwrap();
    let session = &mut roster.sessions[0];
    session.label = "sample-workshop".into();
    for block in &mut session.blocks[..2] {
        block.label = "shell".into();
    }
    let record = &mut session.blocks[0].status.as_mut().unwrap().records[0];
    record.effective_app = Some("pi".into());
    record.state = State::Idle;
    let rows = Observation::prepare(&roster).unwrap().rows;
    assert_eq!(rows[0].title, "pi · shell · sample-workshop");
    assert_eq!(rows[1].title, "shell · sample-workshop");
    assert!(rows[0].matches("sample-workshop"));
}

#[test]
fn a_missing_report_differs_from_an_unknown_state() {
    let mut roster: spaceport_rex_client::Roster = serde_json::from_value(sample().roster).unwrap();
    let block = &mut roster.sessions[0].blocks[0];
    block.status.as_mut().unwrap().records[0].state = State::Unknown;
    let rows = Observation::prepare(&roster).unwrap().rows;
    assert_eq!(rows[0].state, rows[1].state);
    assert!(rows[0].reported);
    assert!(!rows[1].reported);
}

#[test]
fn session_keys_share_their_storage_across_blocks() {
    let mut roster: spaceport_rex_client::Roster = serde_json::from_value(sample().roster).unwrap();
    roster.sessions[0].session_id = "s".repeat(128 * 1024);
    let rows = Observation::prepare(&roster).unwrap().rows;
    assert!(
        rows.iter()
            .all(|row| std::ptr::eq(row.key.0.as_ptr(), rows[0].key.0.as_ptr()))
    );
}

#[cfg(target_os = "macos")]
#[test]
fn invalid_identity_closes_the_stream_even_with_a_retained_descriptor() {
    use std::{io::Read, os::unix::net::UnixStream, time::Duration};
    let (socket, mut peer) = UnixStream::pair().unwrap();
    let _retained = socket.try_clone().unwrap();
    let (send, _, _) = observer("local://");
    let dir = tempfile::tempdir().unwrap();
    assert!(worker::observe(&dir.path().join("missing"), socket, &send).is_err());
    peer.set_read_timeout(Some(Duration::from_millis(250)))
        .unwrap();
    assert_eq!(peer.read(&mut [0]).unwrap(), 0);
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[gpui::test]
fn a_delivery_from_a_replaced_connection_changes_nothing(cx: &mut gpui::TestAppContext) {
    use std::time::Duration;
    // The observer of the connection this device has left, whose task is still
    // running after the device was opened again.
    let (stale, stale_feed, _) = observer("lab");
    let (_, cx) = cx.add_window_view(|window, cx| {
        cx.set_global(crate::menu::devices::RexDevices::default());
        let mut monitor = Monitor::alongside_herdr();
        monitor.device = Some("lab".into());
        let (epoch, _, _) = open::<Observation, Error>(DeviceKey::new("lab"));
        monitor.session.connect(epoch);
        monitor.publish(sample());
        monitor.screens.health = Some(Health::Live);
        monitor.register(cx);
        worker::receive_observations(stale_feed, Some("lab".into()), cx);
        crate::sidebar::layout_tests::fixture_window(window, cx)
    });
    let tick = |cx: &mut gpui::VisualTestContext| {
        cx.executor().advance_clock(Duration::from_millis(100));
        cx.run_until_parked();
    };
    let mut replaced = sample();
    replaced.spaces[0].label = "replaced".into();
    stale.publish(Delivered::Roster(replaced)).unwrap();
    tick(cx);
    cx.update(|_, cx| {
        let lab = Monitor::find(Some("lab"), cx).unwrap();
        assert_ne!(
            lab.observation.as_ref().unwrap().spaces[0].label,
            "replaced"
        );
        assert_eq!(lab.session.health(), Health::Live);
    });
    // The old connection's end is not the new one's loss: the device keeps the
    // roster it verified, and nothing is armed as though it had failed.
    stale
        .publish(Delivered::Ended(Error::Disconnected))
        .unwrap();
    tick(cx);
    cx.update(|_, cx| {
        let lab = Monitor::find(Some("lab"), cx).unwrap();
        assert_eq!(lab.session.health(), Health::Live);
        assert_eq!(lab.session.failure(), None);
        assert!(!lab.session.schedule().waiting());
    });
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[gpui::test]
fn a_delivery_for_a_forgotten_device_never_comes_back(cx: &mut gpui::TestAppContext) {
    use spaceport_rex_runtime::subscription::Delivered;
    use std::time::Duration;
    let (publish, feed, epoch) = observer("lab");
    let (_, cx) = cx.add_window_view(|window, cx| {
        let mut monitor = Monitor::alongside_herdr();
        monitor.device = Some("lab".into());
        monitor.session.connect(epoch);
        monitor.publish(sample());
        monitor.register(cx);
        worker::receive_observations(feed, Some("lab".into()), cx);
        crate::sidebar::layout_tests::fixture_window(window, cx)
    });
    // The user disconnected the device, so its record left the fleet.
    cx.update(|_, cx| {
        Monitor::forget(Some("lab"), cx);
    });
    // A delivery the old connection published late is dropped: the device the
    // fleet no longer holds is never put back as a record of its own.
    publish.publish(Delivered::Roster(sample())).unwrap();
    cx.executor().advance_clock(Duration::from_millis(100));
    cx.run_until_parked();
    cx.update(|_, cx| {
        assert!(Monitor::find(Some("lab"), cx).is_none());
        assert!(Monitor::all(cx).is_empty());
    });
}

/// One connection to `target`: its publishing half, the window's half, and the
/// generation both are stamped with, which the monitor of that device holds.
#[cfg(any(target_os = "macos", target_os = "linux"))]
fn observer(
    target: &str,
) -> (
    Publisher<Observation, Error>,
    Feed<Observation, Error>,
    Epoch,
) {
    let (epoch, publish, feed) = open(DeviceKey::new(target));
    (publish, feed, epoch)
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[test]
fn delayed_ui_takes_latest_complete_roster_and_still_sees_disconnect() {
    let (send, receive, _) = observer("local://");
    for n in 0..20 {
        let mut observation = sample();
        observation.spaces[0].label = n.to_string();
        send.publish(Delivered::Roster(observation)).unwrap();
    }
    let Some(Delivered::Roster(latest)) = receive.latest() else {
        panic!("the newest roster is taken");
    };
    assert_eq!(latest.spaces[0].label, "19");
    assert!(receive.latest().is_none());
    send.publish(Delivered::Roster(sample())).unwrap();
    send.publish(Delivered::Ended(Error::Disconnected)).unwrap();
    assert!(matches!(
        receive.latest(),
        Some(Delivered::Ended(Error::Disconnected))
    ));
    assert!(!receive.closed(), "the observer is still publishing");
    // The observer reported its one failure and dropped its half.
    drop(send);
    assert!(receive.closed(), "nothing more is coming on this handoff");
    drop(receive);
}
