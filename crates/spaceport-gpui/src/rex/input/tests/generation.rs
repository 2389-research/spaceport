// ABOUTME: Check a Rex input request opens only under the generation the device holds.
// ABOUTME: Spawn no worker for a session that holds no generation.
use super::*;
use crate::rex::tests::surface;
use spaceport_rex_runtime::epoch::Epoch;

/// A window with one live, pinned device whose supported pane `b` is selected,
/// carrying `epoch` when one is given. Its target is refused before any
/// transport starts, so a worker this test lets run fails fast.
fn ready(
    window: &mut Window,
    cx: &mut Context<SpaceportWindow>,
    epoch: Option<Epoch>,
) -> (SpaceportWindow, Key) {
    cx.set_global(crate::menu::devices::RexDevices::default());
    let host = crate::sidebar::layout_tests::fixture_window(window, cx);
    let key: Key = ("s".into(), "b".into());
    let mut sample = crate::rex::tests::spaces::workspace_sample();
    for pane in sample
        .spaces
        .iter_mut()
        .flat_map(|space| &mut space.tabs)
        .flat_map(|tab| &mut tab.panes)
    {
        pane.supported = true;
    }
    let Ok(pin) = spaceport_rex_client::control::Pin::decode(sample.roster.to_string().as_bytes())
    else {
        panic!("invalid fixture")
    };
    let mut monitor = Monitor {
        device: Some("-fixture".into()),
        ..Monitor::default()
    };
    monitor.accept_input(pin);
    if let Some(epoch) = epoch {
        monitor.session.connect(epoch);
    }
    monitor.publish(sample);
    assert!(monitor.select(&key, surface()));
    monitor.register(cx);
    (host, key)
}

fn generation() -> Epoch {
    spaceport_rex_runtime::subscription::open::<(), ()>(
        spaceport_rex_runtime::device::DeviceKey::new("-fixture"),
    )
    .0
}

#[gpui::test]
fn a_session_without_a_generation_spawns_no_worker(cx: &mut gpui::TestAppContext) {
    cx.add_window_view(|window, cx| {
        let (host, key) = ready(window, cx, None);
        host.request_rex_input(&key, window, cx);
        assert!(Monitor::current(cx).input_view().is_none());
        assert!(
            matches!(Monitor::current(cx).input, Input::Off),
            "a session with no generation opened a stream"
        );
        host
    });
}

#[gpui::test]
fn a_request_opens_under_the_generation_the_device_holds(cx: &mut gpui::TestAppContext) {
    cx.add_window_view(|window, cx| {
        let (host, key) = ready(window, cx, Some(generation()));
        host.request_rex_input(&key, window, cx);
        assert!(
            matches!(Monitor::current(cx).input, Input::Attached(_)),
            "a live generation opened no attachment"
        );
        host
    });
}
