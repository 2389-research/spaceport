// ABOUTME: Exercise Rex through the regular workspace and agent lists.
// ABOUTME: Verify grouping by session, row bounds and keyboard search.
use super::*;

fn sessions() -> crate::rex::Observation {
    let bytes = serde_json::to_vec(&serde_json::json!({
        "account":"guest","api_revision":31,"endpoint":"unix:///demo",
        "host_id":"host","instance_id":"i","rex_version":"1.0.1",
        "principal":{"uid":22,"gid":1,"kind":"peer","transport":"unix"},
        "sessions":[
            {"session_id":"s","label":"studio","member_count":1,"revision":3,"blocks":[
                {"block_id":"a","label":"shell","creator_name":"com.superlogical.terminal",
                    "window_id":"w","layer_id":"l",
                    "status":{"records":[{"effective_app":"pi","state":"idle","updated_at":"now"}]}},
                {"block_id":"b","label":"shell","creator_name":"com.superlogical.terminal",
                    "window_id":"x","layer_id":"m","status":{"records":[]}}
            ]},
            {"session_id":"r","label":"orchard","member_count":1,"revision":2,"blocks":[
                {"block_id":"c","label":"shell","creator_name":"com.superlogical.terminal",
                    "window_id":"y","layer_id":"n","status":{"records":[]}}
            ]}
        ]
    })).unwrap();
    crate::rex::Observation::prepare(&spaceport_rex_client::Roster::decode(&bytes).unwrap())
        .unwrap()
}

fn mixed_window(window: &mut Window, cx: &mut Context<SpaceportWindow>) -> SpaceportWindow {
    let mut monitor = crate::rex::Monitor::alongside_herdr();
    monitor.publish(sessions());
    cx.set_global(monitor);
    let mut view = fixture_window(window, cx);
    let mut local = snapshot(1);
    local.focused_workspace_id = Some("w0".into());
    local.focused_tab_id = Some("t0".into());
    local.agents[0].focused = true;
    local.agents[0].tokens = vec![("model".into(), "local".into())];
    view.live.snapshot = Some(Arc::new(local));
    view
}

#[gpui::test]
fn mixed_rex_switches_only_the_visible_workspace(cx: &mut gpui::TestAppContext) {
    let (view, cx) = cx.add_window_view(mixed_window);
    cx.simulate_resize(size(px(1280.), px(780.)));
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    assert!(
        cx.debug_bounds("name-herdr").is_some(),
        "keep Herdr workspaces visible alongside Rex"
    );
    assert!(cx.debug_bounds("rex-tab-0").is_none());
    assert!(cx.debug_bounds("tab-t0").is_some());
    assert!(cx.debug_bounds("agent-model").is_some());
    let click = |cx: &mut gpui::VisualTestContext, selector: &'static str| {
        let point = cx.debug_bounds(selector).unwrap().center();
        cx.simulate_click(point, Modifiers::default());
        cx.run_until_parked();
        cx.update(|window, cx| full_draw(window, cx).clear(cx));
    };
    click(cx, "rex-row-0");
    assert!(cx.debug_bounds("tab-t0").is_none());
    assert!(cx.debug_bounds("agent-model").is_none());
    click(cx, "rex-tab-1");
    view.read_with(cx, |v, cx| {
        assert_eq!(v.rex_pane_key(cx).unwrap().1.as_ref(), "b");
        assert!(v.pending_navigation.is_none());
    });
    click(cx, "name-herdr");
    assert!(cx.debug_bounds("agent-model").is_some());
    assert!(cx.debug_bounds("tab-t0").is_some());
    assert!(cx.debug_bounds("rex-tab-0").is_none());
    view.read_with(cx, |v, cx| assert!(v.rex_space_id(cx).is_none()));
    click(cx, "rex-row-0");
    view.read_with(cx, |v, cx| {
        assert_eq!(v.rex_pane_key(cx).unwrap().1.as_ref(), "b")
    });
}

#[gpui::test]
fn mixed_rex_search_routes_identical_labels_by_backend(cx: &mut gpui::TestAppContext) {
    let (view, cx) = cx.add_window_view(|window, cx| {
        crate::bind_keys(cx);
        let mut view = mixed_window(window, cx);
        let local = Arc::make_mut(view.live.snapshot.as_mut().unwrap());
        local.workspaces[0].label = "orchard".into();
        view
    });
    cx.simulate_resize(size(px(1000.), px(720.)));
    for (keys, expected) in [("down enter", Some("r")), ("enter", None)] {
        cx.update(|window, cx| {
            let focus = view.read(cx).sidebar_search.input.read(cx).focus.clone();
            window.focus(&focus, cx);
            full_draw(window, cx).clear(cx);
        });
        cx.simulate_input("orchard");
        cx.run_until_parked();
        cx.update(|window, cx| full_draw(window, cx).clear(cx));
        assert!(cx.debug_bounds("sidebar-search-hit-1").is_some());
        cx.simulate_keystrokes(keys);
        cx.run_until_parked();
        view.read_with(cx, |host, cx| {
            assert_eq!(host.rex_space_id(cx), expected);
            assert!(host.sidebar_search.query().is_none());
            assert_eq!(host.pending_navigation.is_some(), expected.is_none());
        });
    }
}

#[gpui::test]
fn mixed_rex_fills_the_window_without_retargeting_herdr_groups(cx: &mut gpui::TestAppContext) {
    let (view, cx) = cx.add_window_view(mixed_window);
    cx.simulate_resize(size(px(1280.), px(780.)));
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    let width = cx.debug_bounds("group").unwrap().size.width;
    let group = cx.update(|window, cx| {
        view.update(cx, |host, cx| {
            host.command(crate::controls::Command::SplitEditor, window, cx);
            assert!(host.is_split());
            assert!(host.select_rex_space("s", window, cx));
            host.active_group()
        })
    });
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    assert_eq!(cx.debug_bounds("group").unwrap().size.width, width);
    let point = cx.debug_bounds("rex-pane-0").unwrap().center();
    cx.simulate_click(point, Modifiers::default());
    view.read_with(cx, |host, cx| {
        assert_eq!(host.active_group(), group);
        assert!(host.control_hosts(cx).iter().all(|h| !h.selected));
    });
}

#[gpui::test]
fn mixed_rex_keeps_remote_herdr_rows_even_when_rex_is_denied(cx: &mut gpui::TestAppContext) {
    let (view, cx) = cx.add_window_view(|window, cx| {
        let mut view = mixed_window(window, cx);
        let mut remote = layout_host("ssh:test", "Remote", ssh("unused"));
        remote.live_mut().snapshot = Some(Arc::new(snapshot(1)));
        view.endpoints.push(remote);
        view
    });
    cx.simulate_resize(size(px(1280.), px(820.)));
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    for selector in ["workspace-local-w0", "workspace-ssh:test-w0", "rex-row-0"] {
        assert!(cx.debug_bounds(selector).is_some(), "{selector}");
    }
    cx.update(|window, cx| {
        let monitor = cx.global_mut::<crate::rex::Monitor>();
        monitor.observation = None;
        monitor.health = crate::rex::Health::Denied;
        view.update(cx, |_, cx| cx.notify());
        full_draw(window, cx).clear(cx);
    });
    assert!(cx.debug_bounds("workspace-ssh:test-w0").is_some());
    assert!(cx.debug_bounds("rex-availability").is_some());
}

#[gpui::test]
fn mixed_rex_steps_across_backends_and_keeps_stale_selection_safe(cx: &mut gpui::TestAppContext) {
    use crate::controls::Command;
    let (view, cx) = cx.add_window_view(mixed_window);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.command(Command::NextWorkspace, window, cx);
            assert_eq!(view.rex_space_id(cx), Some("s"));
            view.command(Command::NextWorkspace, window, cx);
            assert_eq!(view.rex_space_id(cx), Some("r"));
            view.command(Command::NextWorkspace, window, cx);
            assert_eq!(view.rex_space_id(cx), None);
            view.command(Command::PreviousWorkspace, window, cx);
            assert_eq!(view.rex_space_id(cx), Some("r"));
            let monitor = cx.global_mut::<crate::rex::Monitor>();
            monitor.health = crate::rex::Health::Stale;
            monitor.observation = None;
            assert!(view.step_tab(Command::NextTab, window, cx));
            assert!(view.pending_navigation.is_none());
            view.command(Command::ClosePane, window, cx);
            assert!(view.menu.page.is_none());
            assert!(SpaceportWindow::rex_visible(cx));
        });
    });
}

#[gpui::test]
fn rex_workspace_labels_fit_the_standard_row_at_narrow_widths(cx: &mut gpui::TestAppContext) {
    let (_, cx) = cx.add_window_view(|window, cx| {
        let mut monitor = crate::rex::Monitor::default();
        let mut sample = sessions();
        sample.spaces[1].label = "long title ".repeat(20);
        monitor.publish(sample);
        cx.set_global(monitor);
        let mut view = fixture_window(window, cx);
        view.sidebar_width = Some(232.);
        view
    });
    cx.simulate_resize(size(px(800.), px(600.)));
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    for (row, name) in [
        ("rex-row-0", "name-rex-space-s"),
        ("rex-row-1", "name-rex-space-r"),
    ] {
        let row = cx.debug_bounds(row).unwrap();
        let name = cx.debug_bounds(name).unwrap();
        assert!(name.left() > row.left());
        assert!(name.right() <= row.right());
    }
}

#[gpui::test]
fn rex_sessions_use_one_workspace_each_and_reported_apps_use_agents(cx: &mut gpui::TestAppContext) {
    let (view, cx) = cx.add_window_view(fixture_window);
    cx.simulate_resize(size(px(1280.), px(600.)));
    assert!(cx.debug_bounds("rex-roster").is_none());
    cx.update(|window, cx| {
        let mut monitor = crate::rex::Monitor::default();
        monitor.publish(sessions());
        cx.set_global(monitor);
        view.update(cx, |_, cx| cx.notify());
        window.refresh();
        full_draw(window, cx).clear(cx);
    });
    assert!(
        cx.debug_bounds("rex-roster").is_none(),
        "Rex sessions belong to the workspace list"
    );
    let spaces = cx.debug_bounds("spaces-scroll").unwrap();
    let workspace = cx.debug_bounds("rex-row-0").unwrap();
    assert!(spaces.contains(&workspace.center()));
    assert!(
        cx.debug_bounds("rex-row-2").is_none(),
        "One session must not render a row for every block"
    );
    assert!(cx.debug_bounds("core-workspaces").is_none());
    let agent = cx.debug_bounds("rex-agent-0").unwrap();
    assert!(
        cx.debug_bounds("agents-scroll")
            .unwrap()
            .contains(&agent.center())
    );
    assert!(cx.debug_bounds("rex-agent-1").is_none());
    for selector in ["agents-section", "spaces-section"] {
        assert!(cx.debug_bounds(selector).is_some(), "{selector}");
    }
    let bounds = cx.debug_bounds("rex-row-1").unwrap();
    cx.simulate_click(bounds.center(), Modifiers::default());
    view.read_with(cx, |v, cx| assert_eq!(v.rex_space_id(cx), Some("r")));
    cx.simulate_click(agent.center(), Modifiers::default());
    view.read_with(cx, |v, cx| {
        assert_eq!(v.rex_pane_key(cx).unwrap().1.as_ref(), "a")
    });
}

#[gpui::test]
fn search_opens_rex_workspace_without_navigating_herdr(cx: &mut gpui::TestAppContext) {
    let (view, cx) = cx.add_window_view(|window, cx| {
        crate::bind_keys(cx);
        let mut monitor = crate::rex::Monitor::default();
        monitor.publish(sessions());
        cx.set_global(monitor);
        fixture_window(window, cx)
    });
    cx.simulate_resize(size(px(800.), px(600.)));
    cx.update(|window, cx| {
        let focus = view.read(cx).sidebar_search.input.read(cx).focus.clone();
        window.focus(&focus, cx);
        full_draw(window, cx).clear(cx);
    });
    cx.simulate_input("OrChArD");
    cx.run_until_parked();
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    assert!(cx.debug_bounds("sidebar-search-hit-0").is_some());
    assert!(cx.debug_bounds("sidebar-search-hit-1").is_none());
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    view.read_with(cx, |v, cx| {
        assert_eq!(v.rex_space_id(cx), Some("r"));
        assert!(v.sidebar_search.query().is_none());
        assert!(v.pending_navigation.is_none());
    });
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[gpui::test]
fn saved_rex_host_groups_sessions_above_core_and_keeps_stale_rows_selectable(
    cx: &mut gpui::TestAppContext,
) {
    let (view, cx) = cx.add_window_view(|window, cx| {
        let view = fixture_core_window(window, cx);
        // The Core groups section follows the Rex rows, so the fixture needs a
        // Core document to draw it.
        fixture_core_groups(cx, serde_json::json!([]));
        let mut monitor = crate::rex::Monitor::alongside_herdr();
        monitor.device = Some("fixture.example".into());
        monitor.publish(sessions());
        cx.set_global(monitor);
        cx.set_global(crate::menu::devices::RexDevices::default());
        view
    });
    cx.simulate_resize(size(px(1280.), px(900.)));
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    let scroll_to_device = |cx: &mut gpui::VisualTestContext| {
        view.read_with(cx, |host, _| {
            host.sidebar_scroll[0].set_offset(point(px(0.), px(-1_000_000.)))
        });
        cx.update(|window, cx| full_draw(window, cx).clear(cx));
    };
    scroll_to_device(cx);
    let host = cx
        .debug_bounds("rex-device-header-fixture.example")
        .unwrap();
    let second = cx.debug_bounds("rex-row-1").unwrap();
    let viewport = cx.debug_bounds("spaces-scroll").unwrap();
    assert!(
        viewport.contains(&host.center()),
        "host {host:?} outside {viewport:?}, second {second:?}"
    );
    assert!(host.bottom() <= second.top());
    assert!(second.bottom() <= cx.debug_bounds("core-workspaces").unwrap().top());
    cx.simulate_click(host.center(), Modifiers::default());
    cx.run_until_parked();
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    cx.update(|_, cx| {
        assert!(
            cx.global::<crate::rex::Monitor>().collapsed,
            "click missed {host:?} in {viewport:?}"
        )
    });
    assert!(cx.debug_bounds("rex-row-1").is_none());
    let folded = cx
        .debug_bounds("rex-device-header-fixture.example")
        .unwrap();
    cx.simulate_click(folded.center(), Modifiers::default());
    cx.update(|window, cx| {
        cx.global_mut::<crate::rex::Monitor>().health = crate::rex::Health::Stale;
        view.update(cx, |_, cx| cx.notify());
        full_draw(window, cx).clear(cx);
    });
    scroll_to_device(cx);
    let point = cx.debug_bounds("rex-row-1").unwrap().center();
    cx.simulate_click(point, Modifiers::default());
    cx.run_until_parked();
    view.read_with(cx, |host, cx| assert_eq!(host.rex_space_id(cx), Some("r")));
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    assert!(cx.debug_bounds("rex-reconnect").is_some());
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[gpui::test]
fn identical_rex_ids_follow_their_host_across_clicks_search_and_shortcuts(
    cx: &mut gpui::TestAppContext,
) {
    use crate::rex::Monitor;
    let (view, cx) = cx.add_window_view(|window, cx| {
        crate::bind_keys(cx);
        cx.set_global(crate::menu::devices::RexDevices::default());
        for target in ["a@lab", "b@lab"] {
            let mut monitor = Monitor::alongside_herdr();
            monitor.device = Some(target.into());
            monitor.publish(sessions());
            monitor.register(cx);
        }
        let mut view = fixture_window(window, cx);
        view.live.snapshot = Some(Arc::new(snapshot(1)));
        view
    });
    cx.simulate_resize(size(px(1280.), px(960.)));
    let click = |cx: &mut gpui::VisualTestContext, selector: &'static str| {
        cx.update(|window, cx| full_draw(window, cx).clear(cx));
        let point = cx.debug_bounds(selector).unwrap().center();
        cx.simulate_click(point, Modifiers::default());
        cx.run_until_parked();
    };
    click(cx, "rex-row-0");
    click(cx, "rex-tab-1");
    click(cx, "rex-agent-1");
    view.update_in(cx, |host, window, cx| {
        assert_eq!(cx.global::<Monitor>().device.as_deref(), Some("b@lab"));
        assert_eq!(host.rex_pane_key(cx).unwrap().1.as_ref(), "a");
        assert!(!host.select_rex_device_space(Some("missing"), "s", window, cx));
        assert!(!host.select_rex_device_space(Some("a@lab"), "missing", window, cx));
        assert_eq!(cx.global::<Monitor>().device.as_deref(), Some("b@lab"));
        host.command(crate::Command::PreviousWorkspace, window, cx);
        assert_eq!(cx.global::<Monitor>().device.as_deref(), Some("a@lab"));
        assert_eq!(host.rex_space_id(cx), Some("r"));
        host.command(crate::Command::WorkspaceNumber(1), window, cx);
        assert_eq!(host.rex_pane_key(cx).unwrap().1.as_ref(), "b");
        window.focus(&host.sidebar_search.input.read(cx).focus.clone(), cx);
    });
    cx.simulate_input("orchard");
    cx.run_until_parked();
    cx.simulate_keystrokes("down enter");
    cx.run_until_parked();
    view.read_with(cx, |host, cx| {
        assert_eq!(cx.global::<Monitor>().device.as_deref(), Some("b@lab"));
        assert_eq!(host.rex_space_id(cx), Some("r"));
        assert!(host.pending_navigation.is_none());
    });
    click(cx, "rex-device-header-a@lab");
    cx.update(|_, cx| {
        assert!(Monitor::find(Some("a@lab"), cx).unwrap().collapsed);
        assert!(!cx.global::<Monitor>().collapsed);
    });
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[gpui::test]
fn empty_rex_host_can_own_new_workspace_without_an_open_terminal(cx: &mut gpui::TestAppContext) {
    use crate::rex::Monitor;
    let (view, cx) = cx.add_window_view(|window, cx| {
        cx.set_global(crate::menu::devices::RexDevices::default());
        for target in ["lab", "office"] {
            let mut monitor = Monitor::alongside_herdr();
            monitor.device = Some(target.into());
            let mut data = sessions();
            if target == "office" {
                data.rows.clear();
                data.spaces.clear();
            }
            monitor.publish(data);
            monitor.register(cx);
        }
        let mut view = fixture_window(window, cx);
        view.live.snapshot = Some(Arc::new(snapshot(1)));
        view
    });
    cx.simulate_resize(size(px(1280.), px(960.)));
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
    let point = cx.debug_bounds("rex-empty").unwrap().center();
    cx.simulate_click(point, Modifiers::default());
    view.read_with(cx, |host, cx| {
        assert_eq!(cx.global::<Monitor>().device.as_deref(), Some("office"));
        assert!(SpaceportWindow::rex_visible(cx));
        assert!(host.rex_pane_key(cx).is_none());
    });
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[gpui::test]
fn device_review_empty_rex_host_adds_a_keyboard_stop(cx: &mut gpui::TestAppContext) {
    use crate::rex::Monitor;
    let (view, cx) = cx.add_window_view(|window, cx| {
        crate::bind_keys(cx);
        cx.set_global(crate::menu::devices::RexDevices::default());
        for target in ["lab", "office"] {
            let mut monitor = Monitor::alongside_herdr();
            monitor.device = Some(target.into());
            let mut data = sessions();
            if target == "office" {
                data.rows.clear();
                data.spaces.clear();
                monitor.collapsed = true;
            }
            monitor.publish(data);
            monitor.register(cx);
        }
        let mut view = fixture_window(window, cx);
        view.live.snapshot = Some(Arc::new(snapshot(1)));
        view.chrome_region = Some(crate::window::chrome_focus::Region::Sidebar);
        view
    });
    let stops = |window: &mut Window, cx: &mut App| {
        full_draw(window, cx).clear(cx);
        window.blur(cx);
        let mut handles = Vec::new();
        loop {
            window.focus_next(cx);
            let focus = window.focused(cx).unwrap();
            if handles.contains(&focus) {
                break handles;
            }
            handles.push(focus);
        }
    };
    cx.simulate_resize(size(px(1280.), px(960.)));
    cx.update(|window, cx| {
        let before = stops(window, cx);
        Monitor::find_mut(Some("office"), cx).unwrap().collapsed = false;
        view.update(cx, |_, cx| cx.notify());
        let after = stops(window, cx);
        let empty = after.iter().find(|stop| !before.contains(stop)).unwrap();
        window.focus(empty, cx);
        full_draw(window, cx).clear(cx);
    });
    let keystroke = spaceport_keymap::parse_keystroke("enter").unwrap();
    cx.simulate_event(gpui::KeyDownEvent {
        keystroke: keystroke.clone(),
        is_held: false,
        prefer_character_input: false,
    });
    cx.simulate_event(gpui::KeyUpEvent { keystroke });
    view.read_with(cx, |host, cx| {
        assert_eq!(cx.global::<Monitor>().device.as_deref(), Some("office"));
        assert!(SpaceportWindow::rex_visible(cx));
        assert!(host.rex_pane_key(cx).is_none());
    });
}
