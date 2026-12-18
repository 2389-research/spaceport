// ABOUTME: Check that a loss preserves the last reported state but marks it stale.
// ABOUTME: Keep labels safe and distinguish silent terminals from other blocks.
#![allow(
    clippy::unwrap_used,
    reason = "2026-12-13: fixture setup and assertions must fail on unexpected errors"
)]
use super::*;
mod actions;
#[cfg(any(target_os = "macos", target_os = "linux"))]
mod capabilities;
mod mouse_gate;
#[cfg(any(target_os = "macos", target_os = "linux"))]
mod panes;
#[cfg(any(target_os = "macos", target_os = "linux"))]
mod recovery;
mod retry;
pub(crate) mod spaces;
#[cfg(any(target_os = "macos", target_os = "linux"))]
mod surface;
use serde_json::json;

#[gpui::test]
async fn rex_workspaces_use_the_normal_tab_strip(cx: &mut gpui::TestAppContext) {
    let (_, cx) = cx.add_window_view(|window, cx| {
        let mut monitor = Monitor::default();
        monitor.publish(sample());
        cx.set_global(monitor);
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
        cx.set_global(monitor);
        assert_eq!(report(cx).unwrap()["state"], "denied");
        let mut monitor = Monitor::default();
        monitor.publish(sample());
        cx.set_global(monitor);
        let live = report(cx).unwrap();
        assert_eq!(live["state"], "live");
        cx.global_mut::<Monitor>().fail(Failure::Unreachable);
        let stale = report(cx).unwrap();
        assert_eq!(stale["state"], "stale");
        assert_eq!(live["roster"], stale["roster"]);
        assert_eq!(live["observed_at"], stale["observed_at"]);
    })
}

#[gpui::test]
fn a_device_whose_intake_is_behind_reports_itself_overloaded(cx: &mut gpui::TestAppContext) {
    cx.update(|cx| {
        let mut monitor = Monitor::default();
        monitor.publish(sample());
        cx.set_global(monitor);
        assert_eq!(report(cx).unwrap()["overloaded"], false);
        // The newest roster still stands; what is behind is its intake.
        cx.global_mut::<Monitor>().coalesced = budget::SUPERSEDED_ROSTERS + 1;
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
    let (send, _receive) = worker::feed();
    let dir = tempfile::tempdir().unwrap();
    assert!(worker::observe(&dir.path().join("missing"), socket, &send).is_err());
    peer.set_read_timeout(Some(Duration::from_millis(250)))
        .unwrap();
    assert_eq!(peer.read(&mut [0]).unwrap(), 0);
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[test]
fn delayed_ui_takes_latest_complete_roster_and_still_sees_disconnect() {
    let (send, receive) = worker::feed();
    for n in 0..20 {
        let mut observation = sample();
        observation.spaces[0].label = n.to_string();
        send.publish(Ok(observation)).unwrap();
    }
    assert_eq!(receive.latest().unwrap().unwrap().spaces[0].label, "19");
    assert!(receive.latest().is_none());
    send.publish(Ok(sample())).unwrap();
    send.publish(Err(spaceport_rex_client::Error::Disconnected))
        .unwrap();
    assert!(matches!(
        receive.latest(),
        Some(Err(spaceport_rex_client::Error::Disconnected))
    ));
    drop(receive);
    assert!(send.publish(Ok(sample())).is_err());
}
