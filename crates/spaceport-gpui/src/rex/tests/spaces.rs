// ABOUTME: Exercise session, window and pane selection against native Rex identities.
// ABOUTME: Keep the last selected tab in each workspace through roster reordering.
use super::*;

#[gpui::test]
fn choosing_a_distant_pane_reveals_its_tab(cx: &mut gpui::TestAppContext) {
    let (host, cx) = cx.add_window_view(|window, cx| {
        let mut json = sample().roster;
        let blocks = json["sessions"][0]["blocks"].as_array_mut().unwrap();
        let mut block = blocks[0].clone();
        *blocks = (0..16)
            .map(|index| {
                block["block_id"] = json!(format!("b{index}"));
                block["window_id"] = json!(format!("w{index}"));
                block["layer_id"] = json!(format!("l{index}"));
                block["label"] = json!(format!("Desktop terminal {index}"));
                block.clone()
            })
            .collect();
        let mut m = Monitor::default();
        m.publish(Observation::prepare(&serde_json::from_value(json).unwrap()).unwrap());
        cx.set_global(m);
        crate::sidebar::layout_tests::fixture_window(window, cx)
    });
    cx.simulate_resize(gpui::size(gpui::px(720.), gpui::px(600.)));
    cx.update(|window, cx| {
        host.update(cx, |view, cx| {
            assert!(view.select_rex_pane(&("s".into(), "b15".into()), window, cx))
        });
    });
    cx.run_until_parked();
    assert!(cx.debug_bounds("rex-tab-15").unwrap().right() <= gpui::px(720.));
}

#[test]
fn roster_changes_never_select_a_different_workspace() {
    let mut m = Monitor::default();
    m.publish(workspace_sample());
    let mut next = workspace_sample();
    next.spaces.reverse();
    m.publish(next);
    assert_eq!(m.space().unwrap().label, "FixtureAlpha");
    let mut next = workspace_sample();
    next.spaces.retain(|s| s.id.as_ref() != "s");
    m.publish(next);
    assert!(m.space().is_none());
    assert!(m.screen_target().is_none());
    assert!(m.select(&("t".into(), "d".into())));
}

#[gpui::test]
fn unsupported_panes_are_never_connecting(cx: &mut gpui::TestAppContext) {
    cx.update(|cx| {
        let mut m = Monitor::default();
        m.publish(workspace_sample());
        m.screens.health = Some(Health::Live);
        assert!(m.select(&("s".into(), "c".into())));
        cx.set_global(m);
        assert_eq!(report(cx).unwrap()["selected"]["state"], "error");
    })
}

#[gpui::test]
fn report_identifies_the_selected_pane_without_screen_contents(cx: &mut gpui::TestAppContext) {
    cx.update(|cx| {
        let mut m = Monitor::default();
        m.publish(workspace_sample());
        m.screens.health = Some(Health::Connecting);
        cx.set_global(m);
        let first = report(cx).unwrap();
        assert_eq!(first["selected"]["window_id"], "w0");
        assert_eq!(first["selected"]["state"], "connecting");
        assert!(cx.global_mut::<Monitor>().select(&("s".into(), "b".into())));
        let second = report(cx).unwrap();
        assert_eq!(second["selected"]["window_id"], "w1");
        assert_eq!(second["selected"]["block_id"], "b");
        assert!(second["selected"].get("cells").is_none());
    });
}

pub(in crate::rex) fn workspace_sample() -> Observation {
    let mut roster: spaceport_rex_client::Roster = serde_json::from_value(sample().roster).unwrap();
    let space = &mut roster.sessions[0];
    space.label = "FixtureAlpha".into();
    for (index, block) in space.blocks.iter_mut().enumerate() {
        block.window_id = Some(format!("w{}", index.min(1)));
        block.layer_id = Some(format!("l{}", index.min(1)));
        block.placement = Some(spaceport_rex_client::Placement {
            window_index: index.min(1),
            window_label: format!("Tab {index}"),
            focused: index != 2,
            active_window: index == 0,
            layer_index: 0,
            rect: match index {
                0 => [0., 0., 1., 1.],
                1 => [0., 0., 0.6, 1.],
                _ => [0.6, 0., 0.4, 1.],
            },
        });
    }
    let mut other: spaceport_rex_client::Session =
        serde_json::from_value(serde_json::to_value(&*space).unwrap()).unwrap();
    other.session_id = "t".into();
    other.label = "demo-branch".into();
    other.blocks.truncate(1);
    other.blocks[0].block_id = "d".into();
    roster.sessions.push(other);
    Observation::prepare(&roster).unwrap()
}

#[test]
fn a_late_screen_cannot_replace_the_selected_tab() {
    let mut m = Monitor::default();
    m.publish(workspace_sample());
    let first = m.screen_target().unwrap();
    m.select(&("s".into(), "b".into()));
    assert_ne!(m.screen_target().unwrap(), first);
    m.select(&("s".into(), "a".into()));
    assert_eq!(m.screen_target().unwrap(), first);
    let mut newer = workspace_sample();
    newer.spaces[0].revision += 1;
    m.publish(newer);
    assert_ne!(m.screen_target().unwrap(), first);
    m.fail(false);
    assert!(m.screen_target().is_none());
}

#[test]
fn windows_are_tabs_and_splits_stay_inside_their_window() {
    let mut monitor = Monitor::default();
    monitor.publish(workspace_sample());
    let space = monitor.space().unwrap();
    assert_eq!(space.label, "FixtureAlpha");
    assert_eq!(space.tabs.len(), 2);
    assert_eq!(space.tabs[1].panes.len(), 2);
    assert_eq!(space.tabs[1].panes[1].rect, [0.6, 0., 0.4, 1.]);
    let key: Key = ("s".into(), "b".into());
    assert!(!monitor.select(&("t".into(), "b".into())));
    assert!(monitor.select(&key));
    assert!(monitor.select(&("t".into(), "d".into())));
    let mut next = workspace_sample();
    next.spaces.reverse();
    monitor.publish(next);
    assert_eq!(monitor.space().unwrap().label, "demo-branch");
    let previous = monitor
        .observation
        .as_ref()
        .unwrap()
        .spaces
        .iter()
        .find(|s| s.label == "FixtureAlpha")
        .unwrap();
    assert_eq!(previous.key(), Some(&key));
}

#[gpui::test]
fn selecting_a_space_replaces_the_local_connection_card(cx: &mut gpui::TestAppContext) {
    let (_, cx) = cx.add_window_view(|window, cx| {
        let mut m = Monitor::default();
        m.publish(workspace_sample());
        cx.set_global(m);
        crate::sidebar::layout_tests::fixture_window(window, cx)
    });
    cx.simulate_resize(gpui::size(gpui::px(1280.), gpui::px(780.)));
    assert!(cx.debug_bounds("reconnect-now").is_none());
    let tab = cx.debug_bounds("rex-tab-1").unwrap();
    cx.simulate_click(tab.center(), gpui::Modifiers::default());
    assert!(cx.debug_bounds("rex-pane-1").is_some());
    cx.update(|_, cx| {
        assert_eq!(
            cx.global::<Monitor>()
                .space()
                .unwrap()
                .key()
                .unwrap()
                .1
                .as_ref(),
            "b"
        )
    });
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[gpui::test]
fn reconnect_never_falls_through_to_another_terminal(cx: &mut gpui::TestAppContext) {
    let (host, cx) = cx.add_window_view(|window, cx| {
        let mut m = Monitor::alongside_herdr();
        m.publish(workspace_sample());
        cx.set_global(m);
        crate::sidebar::layout_tests::fixture_window(window, cx)
    });
    cx.update(|window, cx| {
        host.update(cx, |view, cx| {
            view.restore_rex_pane(None, false, window, cx);
            assert!(cx.global::<Monitor>().visible());
            assert!(cx.global::<Monitor>().space().is_none());
            Monitor::show_herdr(cx);
            view.restore_rex_pane(Some(&("s".into(), "gone".into())), true, window, cx);
            cx.global_mut::<Monitor>().publish(workspace_sample());
            let monitor = cx.global::<Monitor>();
            assert!(monitor.visible());
            assert!(monitor.space().is_none());
            assert!(monitor.input_view().is_none());
        });
    });
}
