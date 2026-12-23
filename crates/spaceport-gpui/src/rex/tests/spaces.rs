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
        m.register(cx);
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
    assert_eq!(m.space(surface()).unwrap().label, "FixtureAlpha");
    let mut next = workspace_sample();
    next.spaces.retain(|s| s.id.as_ref() != "s");
    m.publish(next);
    assert!(m.space(surface()).is_none());
    assert!(m.screen_target().is_none());
    assert!(m.select(&("t".into(), "d".into()), surface()));
}

#[gpui::test]
fn unsupported_panes_are_never_connecting(cx: &mut gpui::TestAppContext) {
    cx.update(|cx| {
        let mut m = Monitor::default();
        m.publish(workspace_sample());
        m.screens.health = Some(Health::Live);
        assert!(m.select(&("s".into(), "c".into()), surface()));
        m.register(cx);
        assert_eq!(report(cx).unwrap()["selected"]["state"], "error");
    })
}

#[gpui::test]
fn report_identifies_the_selected_pane_without_screen_contents(cx: &mut gpui::TestAppContext) {
    cx.update(|cx| {
        let mut m = Monitor::default();
        m.publish(workspace_sample());
        m.screens.health = Some(Health::Connecting);
        m.register(cx);
        let first = report(cx).unwrap();
        assert_eq!(first["selected"]["window_id"], "w0");
        assert_eq!(first["selected"]["state"], "connecting");
        assert!(Monitor::current_mut(cx).select(&("s".into(), "b".into()), surface()));
        let second = report(cx).unwrap();
        assert_eq!(second["selected"]["window_id"], "w1");
        assert_eq!(second["selected"]["block_id"], "b");
        assert!(second["selected"].get("cells").is_none());
    });
}

/// The verified pin the fixture device answers as, for a device a test holds
/// without opening a connection.
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub(crate) fn workspace_pin() -> Arc<spaceport_rex_client::control::Pin> {
    let Ok(pin) = spaceport_rex_client::control::Pin::decode(
        workspace_sample().roster.to_string().as_bytes(),
    ) else {
        panic!("invalid workspace fixture")
    };
    Arc::new(pin)
}

/// A live Rex device pinned to [`workspace_sample`], as a window that may ask
/// Rex for a workspace has it. The transport rejects the option-like host
/// before starting SSH, so a creation these tests let run fails fast.
#[cfg(any(target_os = "macos", target_os = "linux"))]
pub(crate) fn rex_device() -> Monitor {
    let mut monitor = Monitor::alongside_herdr();
    monitor.view = View::Rex;
    monitor.device = Some("-fixture".into());
    let mut sample = workspace_sample();
    monitor.session.hold_pin(workspace_pin());
    sample.spaces.clear();
    sample.rows.clear();
    monitor.publish(sample);
    monitor
}

pub(in crate::rex) fn workspace_roster() -> spaceport_rex_client::Roster {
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
    roster
}

pub(in crate::rex) fn workspace_sample() -> Observation {
    Observation::prepare(&workspace_roster()).unwrap()
}

#[test]
fn a_late_screen_cannot_replace_the_selected_tab() {
    let mut m = Monitor::default();
    m.claim_unheld(surface());
    m.publish(workspace_sample());
    let first = m.screen_target().unwrap();
    m.select(&("s".into(), "b".into()), surface());
    assert_ne!(m.screen_target().unwrap(), first);
    m.select(&("s".into(), "a".into()), surface());
    assert_eq!(m.screen_target().unwrap(), first);
    let mut newer = workspace_sample();
    newer.spaces[0].revision += 1;
    m.publish(newer);
    assert_ne!(m.screen_target().unwrap(), first);
    m.fail(Failure::Unreachable);
    assert!(m.screen_target().is_none());
}

#[test]
fn windows_are_tabs_and_splits_stay_inside_their_window() {
    let mut monitor = Monitor::default();
    monitor.publish(workspace_sample());
    let space = monitor.space(surface()).unwrap();
    assert_eq!(space.label, "FixtureAlpha");
    assert_eq!(space.tabs.len(), 2);
    assert_eq!(space.tabs[1].panes.len(), 2);
    assert_eq!(space.tabs[1].panes[1].rect, [0.6, 0., 0.4, 1.]);
    let key: Key = ("s".into(), "b".into());
    assert!(!monitor.select(&("t".into(), "b".into()), surface()));
    assert!(monitor.select(&key, surface()));
    assert!(monitor.select(&("t".into(), "d".into()), surface()));
    let mut next = workspace_sample();
    next.spaces.reverse();
    monitor.publish(next);
    assert_eq!(monitor.space(surface()).unwrap().label, "demo-branch");
    let previous = monitor
        .observation
        .as_ref()
        .unwrap()
        .spaces
        .iter()
        .find(|s| s.label == "FixtureAlpha")
        .unwrap();
    // The split picked in that workspace is the window's own, and it stands
    // there while the window shows another workspace.
    assert_eq!(monitor.pane_in_space(surface(), previous), Some(key));
}

#[gpui::test]
fn selecting_a_space_replaces_the_local_connection_card(cx: &mut gpui::TestAppContext) {
    let (host, cx) = cx.add_window_view(|window, cx| {
        let mut m = Monitor::default();
        m.publish(workspace_sample());
        m.register(cx);
        crate::sidebar::layout_tests::fixture_window(window, cx)
    });
    cx.simulate_resize(gpui::size(gpui::px(1280.), gpui::px(780.)));
    assert!(cx.debug_bounds("reconnect-now").is_none());
    let tab = cx.debug_bounds("rex-tab-1").unwrap();
    cx.simulate_click(tab.center(), gpui::Modifiers::default());
    assert!(cx.debug_bounds("rex-pane-1").is_some());
    host.read_with(cx, |host, cx| {
        assert_eq!(host.rex_pane_key(cx).unwrap().1.as_ref(), "b")
    });
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[gpui::test]
fn reconnect_never_falls_through_to_another_terminal(cx: &mut gpui::TestAppContext) {
    let (host, cx) = cx.add_window_view(|window, cx| {
        let mut m = Monitor::alongside_herdr();
        m.publish(workspace_sample());
        m.register(cx);
        crate::sidebar::layout_tests::fixture_window(window, cx)
    });
    cx.update(|window, cx| {
        host.update(cx, |view, cx| {
            view.restore_rex_pane(None, None, false, window, cx);
            assert!(Monitor::current(cx).visible());
            assert!(Monitor::current(cx).space(view.window_id).is_none());
            Monitor::show_herdr(cx);
            view.restore_rex_pane(None, Some(&("s".into(), "gone".into())), true, window, cx);
            Monitor::current_mut(cx).publish(workspace_sample());
            let monitor = Monitor::current(cx);
            assert!(monitor.visible());
            assert!(monitor.space(view.window_id).is_none());
            assert!(monitor.input_view().is_none());
        });
    });
}

#[gpui::test]
fn split_frames_leave_a_gutter_and_align_with_the_terminal_grid(cx: &mut gpui::TestAppContext) {
    use gpui::{px, size};
    let (_, cx) = cx.add_window_view(|window, cx| {
        let mut monitor = Monitor::default();
        monitor.publish(workspace_sample());
        let surface = window.window_handle().window_id();
        assert!(monitor.select(&("s".into(), "b".into()), surface));
        monitor.register(cx);
        crate::sidebar::layout_tests::fixture_window(window, cx)
    });
    for width in [1280., 390.] {
        cx.simulate_resize(size(px(width), px(800.)));
        let left = cx.debug_bounds("rex-pane-0").unwrap();
        let right = cx.debug_bounds("rex-pane-1").unwrap();
        assert!(right.left() - left.right() >= px(4.), "{left:?} {right:?}");
        assert_eq!(left.top(), right.top());
        assert_eq!(left.bottom(), right.bottom());
        assert!(right.right() <= px(width));
    }
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[gpui::test]
fn external_tabs_and_splits_follow_their_device_without_taking_focus(
    cx: &mut gpui::TestAppContext,
) {
    let (front, shown, shown_epoch) = observer("lab");
    let (back, hidden, hidden_epoch) = observer("office");
    let (_, cx) = cx.add_window_view(|window, cx| {
        cx.set_global(crate::menu::devices::RexDevices::default());
        for (target, receive, epoch) in [
            ("lab", shown, shown_epoch),
            ("office", hidden, hidden_epoch),
        ] {
            let mut roster: spaceport_rex_client::Roster =
                serde_json::from_value(workspace_sample().roster).unwrap();
            roster.sessions.truncate(1);
            roster.sessions[0].blocks.retain(|b| b.block_id == "b");
            roster.sessions[0].revision -= 1;
            let mut monitor = Monitor::alongside_herdr();
            monitor.device = Some(target.into());
            monitor.session.connect(epoch);
            monitor.publish(Observation::prepare(&roster).unwrap());
            monitor.register(cx);
            worker::receive_observations(receive, Some(target.into()), cx);
        }
        let surface = window.window_handle().window_id();
        assert!(Monitor::current_mut(cx).select(&("s".into(), "b".into()), surface));
        cx.observe_global::<Fleet>(|_, cx| cx.notify()).detach();
        crate::sidebar::layout_tests::fixture_window(window, cx)
    });
    cx.simulate_resize(gpui::size(gpui::px(1280.), gpui::px(780.)));
    cx.run_until_parked();
    let tick = |cx: &mut gpui::VisualTestContext| {
        cx.executor()
            .advance_clock(std::time::Duration::from_millis(100));
        cx.run_until_parked();
    };
    back.publish(Delivered::Roster(workspace_sample())).unwrap();
    tick(cx);
    cx.update(|_, cx| {
        let office = Monitor::find(Some("office"), cx).unwrap();
        assert_eq!(office.observation.as_ref().unwrap().spaces.len(), 2);
        assert_eq!(Monitor::current(cx).device.as_deref(), Some("lab"));
    });
    assert!(cx.debug_bounds("rex-tab-1").is_none());
    assert!(cx.debug_bounds("rex-pane-1").is_none());
    front
        .publish(Delivered::Roster(workspace_sample()))
        .unwrap();
    tick(cx);
    assert!(cx.debug_bounds("rex-tab-1").is_some());
    assert!(cx.debug_bounds("rex-pane-1").is_some());
    cx.update(|window, cx| {
        let drawn = Monitor::current(cx).drawn(window.window_handle().window_id());
        assert_eq!(
            drawn.map(|drawn| drawn.key.clone()),
            Some(("s".into(), "b".into()))
        );
    });
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[gpui::test]
fn passive_focus_refuses_ambiguous_native_ids_and_tracks_the_sole_host(
    cx: &mut gpui::TestAppContext,
) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    view.update_in(cx, |view, window, cx| {
        cx.set_global(crate::menu::devices::RexDevices::default());
        for target in ["lab", "office"] {
            let mut monitor = Monitor::alongside_herdr();
            monitor.device = Some(target.into());
            monitor.publish(sample());
            monitor.screens.health = Some(Health::Live);
            monitor.register(cx);
        }
        let key = ("s".into(), "a".into());
        assert!(!view.preview_unique_rex_pane(&key, window, cx));
        assert!(!Monitor::current(cx).visible());
        Monitor::current_mut(cx).fail(Failure::Unreachable);
        assert!(!view.preview_unique_rex_pane(&key, window, cx));
        Monitor::current_mut(cx).observation = None;
        assert!(view.preview_unique_rex_pane(&key, window, cx));
        assert_eq!(Monitor::current(cx).device.as_deref(), Some("office"));
        assert!(Monitor::current(cx).input_view().is_none());
        assert_eq!(report(cx).unwrap()["selected"]["read_only"], true);
    });
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[gpui::test]
fn a_named_device_selects_its_own_copy_of_a_shared_id(cx: &mut gpui::TestAppContext) {
    let (view, cx) = cx.add_window_view(crate::sidebar::layout_tests::fixture_window);
    view.update_in(cx, |view, window, cx| {
        cx.set_global(crate::menu::devices::RexDevices::default());
        for target in ["lab", "office"] {
            let mut monitor = Monitor::alongside_herdr();
            monitor.device = Some(target.into());
            monitor.publish(sample());
            monitor.screens.health = Some(Health::Live);
            monitor.register(cx);
        }
        let key = ("s".into(), "a".into());
        // Two hosts name the same block, so only a named device can pick one.
        assert!(!view.preview_unique_rex_pane(&key, window, cx));
        assert!(view.preview_rex_device_pane("lab", &key, window, cx));
        assert_eq!(Monitor::current(cx).device.as_deref(), Some("lab"));
        assert_eq!(view.rex_pane_key(cx).as_ref(), Some(&key));
        // A device that is not connected, or holds no such block, picks nothing.
        assert!(!view.preview_rex_device_pane("studio", &key, window, cx));
        let missing = ("s".into(), "z".into());
        assert!(!view.preview_rex_device_pane("office", &missing, window, cx));
        assert_eq!(Monitor::current(cx).device.as_deref(), Some("lab"));
        assert!(Monitor::current(cx).input_view().is_none());
    });
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[gpui::test]
fn observers_follow_the_connection_when_the_foreground_changes(cx: &mut gpui::TestAppContext) {
    let (lab, lab_feed, lab_epoch) = observer("lab");
    let (office, office_feed, office_epoch) = observer("office");
    cx.update(|cx| {
        cx.set_global(crate::menu::devices::RexDevices::default());
        for (target, feed, epoch) in [
            ("lab", lab_feed, lab_epoch),
            ("office", office_feed, office_epoch),
        ] {
            let mut monitor = Monitor::alongside_herdr();
            monitor.device = Some(target.into());
            monitor.session.connect(epoch);
            monitor.publish(sample());
            monitor.register(cx);
            worker::receive_observations(feed, Some(target.into()), cx);
        }
        assert!(Monitor::foreground(Some("office"), cx));
    });
    cx.run_until_parked();
    let mut update = sample();
    update.spaces[0].label = "updated lab".into();
    lab.publish(Delivered::Roster(update)).unwrap();
    office
        .publish(Delivered::Ended(Error::Disconnected))
        .unwrap();
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(80));
    cx.run_until_parked();
    cx.update(|cx| {
        assert_eq!(Monitor::current(cx).stale_device(), Some("office"));
        let lab = Monitor::find(Some("lab"), cx).unwrap();
        assert!(lab.session.health() == Health::Live);
        assert_eq!(
            lab.observation.as_ref().unwrap().spaces[0].label,
            "updated lab"
        );
    });
}

#[test]
fn a_refresh_keeps_every_tab_on_the_split_it_was_left_on() {
    let mut monitor = Monitor::default();
    monitor.publish(workspace_sample());
    // Pick the split the server does not focus, then step back to the first tab.
    assert!(monitor.select(&("s".into(), "c".into()), surface()));
    assert!(monitor.select(&("s".into(), "a".into()), surface()));
    let mut roster = workspace_roster();
    let session = &mut roster.sessions[0];
    // A remote client focuses a third split and puts the other window first.
    let mut extra: spaceport_rex_client::Block =
        serde_json::from_value(serde_json::to_value(&session.blocks[2]).unwrap()).unwrap();
    extra.block_id = "e".into();
    session.blocks.push(extra);
    for block in &mut session.blocks {
        let Some(placement) = &mut block.placement else {
            continue;
        };
        placement.focused = block.block_id == "e";
        placement.window_index = usize::from(block.window_id.as_deref() == Some("w0"));
    }
    monitor.publish(Observation::prepare(&roster).unwrap());
    let space = monitor.space(surface()).unwrap();
    assert_eq!(space.tabs.len(), 2);
    assert_eq!(space.tabs[0].id.as_deref(), Some("w1"));
    // Both tabs come back on the split they were left on, and the window the
    // user was looking at stays in front.
    assert_eq!(
        monitor.pane_in_space(surface(), space),
        Some(("s".into(), "a".into()))
    );
    let place = monitor.place(surface()).unwrap();
    assert_eq!(place.key(&space.tabs[0]), &("s".into(), "c".into()));
    assert_eq!(place.key(&space.tabs[1]), &("s".into(), "a".into()));
    // Stepping to the reordered tab lands on the picked split, not the focused one.
    assert!(monitor.select(&("s".into(), "c".into()), surface()));
    assert_eq!(
        monitor.drawn(surface()).map(|drawn| drawn.key),
        Some(&("s".into(), "c".into()))
    );
}

#[test]
fn a_removed_block_leaves_its_window_to_the_server_focus() {
    let mut monitor = Monitor::default();
    monitor.publish(workspace_sample());
    assert!(monitor.select(&("s".into(), "c".into()), surface()));
    assert!(monitor.select(&("s".into(), "a".into()), surface()));
    let mut roster = workspace_roster();
    roster.sessions[0]
        .blocks
        .retain(|block| block.block_id != "c");
    monitor.publish(Observation::prepare(&roster).unwrap());
    let space = monitor.space(surface()).unwrap();
    // The tab that lost its split shows the server's focus, and the tab the
    // user was looking at still holds its own.
    let place = monitor.place(surface()).unwrap();
    assert_eq!(place.key(&space.tabs[0]), &("s".into(), "a".into()));
    assert_eq!(place.key(&space.tabs[1]), &("s".into(), "b".into()));
    assert_eq!(
        monitor.pane_in_space(surface(), space),
        Some(("s".into(), "a".into()))
    );
}

#[test]
fn a_moved_block_is_not_picked_up_by_its_new_window() {
    let mut monitor = Monitor::default();
    monitor.publish(workspace_sample());
    assert!(monitor.select(&("s".into(), "c".into()), surface()));
    assert!(monitor.select(&("s".into(), "a".into()), surface()));
    let mut roster = workspace_roster();
    let session = &mut roster.sessions[0];
    let moved = session
        .blocks
        .iter_mut()
        .find(|block| block.block_id == "c")
        .unwrap();
    moved.window_id = Some("w0".into());
    if let Some(placement) = &mut moved.placement {
        placement.focused = false;
        placement.window_index = 0;
        placement.window_label = "Tab 0".into();
    }
    monitor.publish(Observation::prepare(&roster).unwrap());
    let space = monitor.space(surface()).unwrap();
    // The window that lost the split keeps the server's focus, and the window
    // it arrived in does not claim the user picked it there.
    assert_eq!(space.tabs[0].panes.len(), 2);
    assert_eq!(space.tabs[0].key(), &("s".into(), "a".into()));
    assert_eq!(space.tabs[1].key(), &("s".into(), "b".into()));
    assert_eq!(
        monitor.drawn(surface()).map(|drawn| drawn.key),
        Some(&("s".into(), "a".into()))
    );
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[gpui::test]
fn colliding_native_ids_keep_each_device_split(cx: &mut gpui::TestAppContext) {
    cx.update(|cx| {
        cx.set_global(crate::menu::devices::RexDevices::default());
        for target in ["lab", "office"] {
            let mut monitor = Monitor::alongside_herdr();
            monitor.device = Some(target.into());
            monitor.publish(workspace_sample());
            monitor.register(cx);
        }
        let select = |cx: &mut App, target: &str, blocks: [&str; 2]| {
            let Some(monitor) = Monitor::find_mut(Some(target), cx) else {
                panic!("missing device {target}")
            };
            for block in blocks {
                assert!(monitor.select(&("s".into(), block.into()), surface()));
            }
        };
        // The same session, window and block IDs on both hosts.
        select(cx, "lab", ["c", "a"]);
        select(cx, "office", ["b", "b"]);
        for target in ["lab", "office"] {
            let Some(monitor) = Monitor::find_mut(Some(target), cx) else {
                panic!("missing device {target}")
            };
            monitor.publish(workspace_sample());
        }
        // What the picking window would draw if it stepped to `tab`.
        let split = |cx: &App, target: &str, tab: usize| -> Option<Key> {
            let monitor = Monitor::find(Some(target), cx)?;
            let space = monitor.observation.as_ref()?.spaces.first()?;
            Some(monitor.place(surface())?.key(space.tabs.get(tab)?).clone())
        };
        // Both hosts name the same split "c", and only the lab picked it.
        assert_eq!(split(cx, "lab", 0), Some(("s".into(), "a".into())));
        assert_eq!(split(cx, "lab", 1), Some(("s".into(), "c".into())));
        assert_eq!(split(cx, "office", 1), Some(("s".into(), "b".into())));
    });
}

#[gpui::test]
fn mouse_and_keyboard_return_to_a_tabs_split_after_a_refresh(cx: &mut gpui::TestAppContext) {
    let (host, cx) = cx.add_window_view(|window, cx| {
        let mut monitor = Monitor::default();
        monitor.publish(workspace_sample());
        let surface = window.window_handle().window_id();
        assert!(monitor.select(&("s".into(), "c".into()), surface));
        assert!(monitor.select(&("s".into(), "a".into()), surface));
        monitor.register(cx);
        crate::sidebar::layout_tests::fixture_window(window, cx)
    });
    cx.simulate_resize(gpui::size(gpui::px(1280.), gpui::px(780.)));
    cx.update(|_, cx| Monitor::current_mut(cx).publish(workspace_sample()));
    let tab = cx.debug_bounds("rex-tab-1").unwrap();
    cx.simulate_click(tab.center(), gpui::Modifiers::default());
    host.read_with(cx, |host, cx| {
        assert_eq!(host.rex_pane_key(cx), Some(("s".into(), "c".into())))
    });
    cx.update(|window, cx| {
        host.update(cx, |view, cx| {
            assert!(view.step_tab(crate::controls::Command::NextTab, window, cx));
            assert_eq!(view.rex_pane_key(cx), Some(("s".into(), "a".into())));
            assert!(view.step_tab(crate::controls::Command::NextTab, window, cx));
            assert_eq!(view.rex_pane_key(cx), Some(("s".into(), "c".into())));
        })
    });
}
