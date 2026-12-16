use super::*;
use crate::notification_mutes::{Daemon, Mutes, Scope};

/// Both reactions a bell asks for, so a ring is never a silent one.
const RING_BOTH: crate::config::BellConfig = crate::config::BellConfig {
    attention: true,
    sound: true,
};

/// Hands the window one bell, as the daemon's forwarded bell arrives, and
/// reports whether it rang at `now`.
fn ring(view: &mut SpaceportWindow, cx: &mut Context<SpaceportWindow>, now: Instant) -> bool {
    view.endpoints[0].connection.inbox.lock().unwrap().apply(
        ClientEvent::Message(ServerMessage::TerminalBell { count: 1 }),
        crate::state::describe,
        crate::state::localize,
    );
    view.poll_endpoints(cx);
    view.bell.take(RING_BOTH, false, now).is_some()
}

/// Mutes or unmutes `scope` `id` on the window's only host, as its menu would.
fn mute(
    view: &SpaceportWindow,
    cx: &mut Context<SpaceportWindow>,
    scope: Scope,
    id: &str,
    muted: bool,
) {
    let daemon = Daemon::of(&view.endpoints[0]);
    let snapshot = view.endpoints[0]
        .live()
        .latest_snapshot()
        .cloned()
        .expect("the fixture's host answered");
    assert!(
        Mutes::update(cx, |mutes| mutes.set(
            &daemon,
            &snapshot,
            scope,
            id,
            muted,
            std::time::SystemTime::now()
        )),
        "{scope:?} {id} did not change"
    );
}

/// A muted workspace or tab silences the terminal bells of the place it
/// covers, as a muted device already did. The fixture shows workspace w1 and
/// its only tab w1:t1, so a bell the daemon forwards belongs to both.
#[gpui::test]
fn a_workspace_or_tab_mute_silences_its_terminal_bells(cx: &mut gpui::TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    cx.update(|_, cx| cx.set_global(Mutes::default()));
    let (endpoint, _server) = connected_endpoint("local-bell-mute");
    view.update(cx, |view, cx| {
        view.endpoints = vec![endpoint];
        view.selected_endpoint = 0;
        view.reset_selected(cx);
    });
    // A bell inside the last ring's interval is dropped, so each rings later.
    let mut now = Instant::now();
    let mut ring_at = |view: &mut SpaceportWindow, cx: &mut Context<SpaceportWindow>| {
        now += crate::bell::MIN_INTERVAL;
        ring(view, cx, now)
    };
    view.update(cx, |view, cx| {
        assert!(ring_at(view, cx), "an unmuted bell must ring");
        mute(view, cx, Scope::Tab, "w1:t1", true);
        assert!(!ring_at(view, cx), "a muted tab's bell rang");
        mute(view, cx, Scope::Tab, "w1:t1", false);
        assert!(ring_at(view, cx), "an unmuted bell must ring again");
        mute(view, cx, Scope::Workspace, "w1", true);
        assert!(!ring_at(view, cx), "a muted workspace's bell rang");
        mute(view, cx, Scope::Workspace, "w1", false);
        assert!(ring_at(view, cx), "an unmuted bell must ring again");
    });
}
