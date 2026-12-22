use super::*;
use crate::settings_window::remote_history::HostState;

/// A connected SSH host gets a row showing what its own file says, and no
/// switch: Settings changes that host's file nowhere.
#[gpui::test]
fn connected_ssh_hosts_show_their_read_state_without_a_switch(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(skill_fixture);
    view.update(cx, |view, _| view.section = Section::Tabs);
    cx.simulate_resize(size(px(680.), px(2200.)));
    let long = "a-very-long-ssh-host-label.with.many.domain.parts.example.internal";
    view.update(cx, |view, cx| {
        let jobs = view.remote_history.sync(
            [
                (long.to_owned(), "ready".to_owned()),
                ("loading".to_owned(), "loading".to_owned()),
            ],
            false,
        );
        let ready = &jobs[0];
        let history = crate::herdr_settings::RemotePaneHistory::parse_text(Some(
            "[experimental]\npane_history = true\n".into(),
        ))
        .unwrap();
        assert!(
            view.remote_history
                .finish(&ready.target, ready.generation, Ok(history))
        );
        cx.notify();
    });
    cx.update(|window, cx| crate::sidebar::layout_tests::full_draw(window, cx).clear(cx));
    let body = cx.debug_bounds("tabs-pane-history").unwrap();
    for (id, note, toggle) in [
        (
            "tabs-pane-history-host-0",
            "tabs-pane-history-host-0-description",
            "tabs-pane-history-host-0-toggle",
        ),
        (
            "tabs-pane-history-host-1",
            "tabs-pane-history-host-1-description",
            "tabs-pane-history-host-1-toggle",
        ),
    ] {
        let row = cx.debug_bounds(id).unwrap();
        assert!(
            row.left() >= body.left() && row.right() <= body.right(),
            "{id}"
        );
        assert!(row.top() >= body.bottom(), "{id}");
        assert!(cx.debug_bounds(note).is_some(), "{id} says its state");
        // Neither row offers a switch: the setting belongs to the host.
        assert!(cx.debug_bounds(toggle).is_none(), "{id}");
    }
    assert!(
        cx.debug_bounds("tabs-pane-history-host-0-value").is_some(),
        "the host whose file says on shows that"
    );
    assert!(
        cx.debug_bounds("tabs-pane-history-host-1-value").is_none(),
        "a host still being read has no value to show"
    );
    view.read_with(cx, |view, _| {
        let hosts = view.remote_history.hosts();
        assert!(matches!(hosts[1].state, HostState::Loading));
        assert!(matches!(&hosts[0].state, HostState::Ready(history) if history.enabled));
    });
    // Nothing in the row asks Settings to save: the host's row is a reading.
    let value = cx.debug_bounds("tabs-pane-history-host-0-value").unwrap();
    cx.simulate_click(value.center(), Default::default());
    cx.run_until_parked();
    view.read_with(cx, |view, _| {
        assert!(view.save_completion.is_none());
        assert!(matches!(
            &view.remote_history.hosts()[0].state,
            HostState::Ready(history) if history.enabled
        ));
    });
}
