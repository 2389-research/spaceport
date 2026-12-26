// ABOUTME: Check one Rex workspace moving to a second window and back.
// ABOUTME: Prove the surface, the picked pane and the history offset travel, and the observation does not.

use super::*;
use crate::menu::devices::RexDevices;
use crate::rex::tab_menu::Action;
use crate::sidebar::layout_tests::{fixture_window, full_draw};
use crate::window::SpaceportWindow;
use gpui::{Context, Entity, TestAppContext, VisualTestContext};

/// The pane every test picks: the right half of the fixture's split, so a
/// window that forgot the pick would draw its neighbour.
fn picked() -> Key {
    ("s".into(), "c".into())
}

/// A live, pinned device whose two workspaces the fixture lists, with the
/// window it is first shown in.
fn rex_window(window: &mut gpui::Window, cx: &mut Context<SpaceportWindow>) -> SpaceportWindow {
    cx.set_global(RexDevices::default());
    let mut monitor = Monitor::alongside_herdr();
    monitor.device = Some("-fixture".into());
    let mut observation = spaces::workspace_sample();
    observation.spaces[1].revision += 1;
    // Both halves of the split take keystrokes, so the pane picked in it is
    // the pane the window that takes it types into.
    for pane in &mut observation.spaces[0].tabs[1].panes {
        pane.supported = true;
    }
    let Ok(pin) =
        spaceport_rex_client::control::Pin::decode(observation.roster.to_string().as_bytes())
    else {
        panic!("the fixture roster is not a verified pin")
    };
    monitor.accept_input(pin);
    let (epoch, _publish, _feed) = open::<(), ()>(DeviceKey::new("-fixture"));
    monitor.session.connect(epoch);
    monitor.publish(observation);
    monitor.register(cx);
    fixture_window(window, cx)
}

/// A context on the window at `index`, so each window is drawn and read on
/// its own: two windows hold two places in one roster.
fn window_cx(cx: &mut TestAppContext, index: usize) -> VisualTestContext {
    let window = VisualTestContext::from_window(cx.windows()[index], cx);
    window.simulate_resize(gpui::size(gpui::px(1280.), gpui::px(780.)));
    window.run_until_parked();
    window
}

/// The window a device is first shown in, drawn at a size its strip fits in.
fn rex_windows(cx: &mut TestAppContext) -> (Entity<SpaceportWindow>, VisualTestContext) {
    let (first, _) = cx.add_window_view(rex_window);
    (first.clone(), window_cx(cx, 0))
}

/// Picks `key` in `view` without attaching a stream, as a passive selection
/// does, and says whether the roster held it.
fn pick(view: &Entity<SpaceportWindow>, key: &Key, cx: &mut VisualTestContext) -> bool {
    view.update_in(cx, |view, window, cx| {
        view.preview_rex_pane(key, window, cx)
    })
}

/// A pane scrolled back from its live bottom, as a running attachment is. The
/// history offset it reports is what a handoff has to carry.
fn scroll_back(cx: &mut VisualTestContext, offset: u64) {
    cx.update(|_, cx| {
        let view = Monitor::current(cx)
            .input_view()
            .cloned()
            .unwrap_or_else(|| panic!("no attachment to scroll"));
        view.update(cx, |view, _| view.scroll_for_test(offset));
    });
}

fn draw(cx: &mut VisualTestContext) {
    cx.update(|window, cx| full_draw(window, cx).clear(cx));
}

/// Moves the workspace out of `first` and opens the window that takes it, as
/// the app does once the source has let go of the surface.
fn move_to_new_window(
    first: &Entity<SpaceportWindow>,
    first_cx: &mut VisualTestContext,
    cx: &mut TestAppContext,
) -> (Entity<SpaceportWindow>, VisualTestContext) {
    first.update_in(first_cx, |view, window, cx| {
        view.command(
            crate::controls::Command::MoveWorkspaceToNewWindow,
            window,
            cx,
        );
    });
    let (second, _) = cx.add_window_view(fixture_window);
    let mut second_cx = window_cx(cx, 1);
    assert!(
        second.update_in(&mut second_cx, |view, window, cx| view
            .arrive_moved_rex(window, cx)),
        "the new window took no workspace"
    );
    (second, second_cx)
}

#[gpui::test]
fn moving_the_workspace_leaves_the_source_naming_it_and_draws_it_next_door(
    cx: &mut TestAppContext,
) {
    let (first, mut first_cx) = rex_windows(cx);
    assert!(pick(&first, &picked(), &mut first_cx));
    draw(&mut first_cx);
    assert!(first_cx.debug_bounds("rex-tab-0").is_some());
    let (second, mut second_cx) = move_to_new_window(&first, &mut first_cx, cx);
    let first_window = first.read_with(&first_cx, |view, _| view.window_id);
    let second_window = second.read_with(&second_cx, |view, _| view.window_id);
    // The window that gave the workspace away draws the state naming it, and
    // no tab of the device.
    first.read_with(&first_cx, |view, cx| {
        assert!(!view.rex_visible(cx), "the source still draws the surface");
        assert_eq!(
            view.rex_moved(cx).map(|moved| moved.label.as_str()),
            Some("FixtureAlpha")
        );
    });
    draw(&mut first_cx);
    assert!(first_cx.debug_bounds("rex-moved-back").is_some());
    assert!(
        first_cx.debug_bounds("rex-tab-0").is_none(),
        "the source still lists the device's tabs"
    );
    // The window that took it draws the workspace, on the pane the source
    // picked there, and holds the keys.
    second.read_with(&second_cx, |view, cx| {
        assert!(view.rex_visible(cx));
        assert_eq!(view.rex_space_id(cx), Some("s"));
        assert_eq!(view.rex_pane_key(cx), Some(picked()));
        assert!(
            view.rex_moved_here(cx),
            "the torn window does not know it holds a moved workspace"
        );
    });
    draw(&mut second_cx);
    assert!(second_cx.debug_bounds("rex-pane-0").is_some());
    cx.update(|cx| {
        let monitor = Monitor::current(cx);
        assert_eq!(monitor.surface_holder(), Some(second_window));
        assert!(!monitor.shows(first_window), "the source kept a surface");
        assert!(monitor.shows(second_window));
    });
}

/// The observation is one per device: moving the workspace between windows
/// neither restarts it nor reconnects it, and no pane is drawn twice.
#[gpui::test]
fn the_moved_workspace_keeps_one_observation_and_one_view(cx: &mut TestAppContext) {
    let (first, mut first_cx) = rex_windows(cx);
    assert!(pick(&first, &picked(), &mut first_cx));
    let before = cx.update(|cx| {
        let monitor = Monitor::current(cx);
        (
            monitor.observation.as_ref().map(|o| o.roster.clone()),
            monitor.session.epoch().cloned(),
        )
    });
    let (second, second_cx) = move_to_new_window(&first, &mut first_cx, cx);
    let second_window = second.read_with(&second_cx, |view, _| view.window_id);
    cx.update(|cx| {
        let monitor = Monitor::current(cx);
        assert_eq!(
            monitor.observation.as_ref().map(|o| o.roster.clone()),
            before.0,
            "the observation was restarted"
        );
        assert_eq!(
            monitor.session.epoch().cloned(),
            before.1,
            "the session was reconnected"
        );
        assert_eq!(monitor.session.health(), Health::Live);
        // One view of the pane: the window that took it, and no other.
        assert_eq!(monitor.drawn_windows().count(), 1);
        assert_eq!(
            monitor.drawn(second_window).map(|drawn| drawn.key.clone()),
            Some(picked())
        );
    });
}

/// The pane's history offset lives in the stream a surface handoff releases,
/// so it is carried to the window that takes the workspace.
#[gpui::test]
fn the_history_offset_travels_with_the_workspace(cx: &mut TestAppContext) {
    let (first, mut first_cx) = rex_windows(cx);
    assert!(pick(&first, &picked(), &mut first_cx));
    first.update_in(&mut first_cx, |view, _window, cx| {
        Monitor::attach_live_for(cx, view, &picked())
    });
    scroll_back(&mut first_cx, 132);
    cx.update(|cx| {
        assert_eq!(
            Monitor::current(cx).recovery_scroll(cx),
            Some((picked(), 132))
        );
    });
    let (second, second_cx) = move_to_new_window(&first, &mut first_cx, cx);
    let second_window = second.read_with(&second_cx, |view, _| view.window_id);
    // The offset survived the release with nothing holding it but the handoff.
    cx.update(|cx| {
        let monitor = Monitor::current(cx);
        assert_eq!(
            monitor.restore_scroll,
            Some((picked(), 132)),
            "the handoff dropped the history offset"
        );
        assert_eq!(
            monitor.surface_holder(),
            Some(second_window),
            "the window that took the workspace types nowhere"
        );
    });
}

#[gpui::test]
fn bringing_the_workspace_back_keeps_its_pane_and_offset(cx: &mut TestAppContext) {
    let (first, mut first_cx) = rex_windows(cx);
    assert!(pick(&first, &picked(), &mut first_cx));
    first.update_in(&mut first_cx, |view, _window, cx| {
        Monitor::attach_live_for(cx, view, &picked())
    });
    scroll_back(&mut first_cx, 132);
    let (second, second_cx) = move_to_new_window(&first, &mut first_cx, cx);
    let first_window = first.read_with(&first_cx, |view, _| view.window_id);
    let second_window = second.read_with(&second_cx, |view, _| view.window_id);
    draw(&mut first_cx);
    assert!(first_cx.debug_bounds("rex-moved-back").is_some());
    first.update_in(&mut first_cx, |view, window, cx| {
        view.bring_rex_workspace_back(window, cx)
    });
    first_cx.run_until_parked();
    first.read_with(&first_cx, |view, cx| {
        assert!(view.rex_visible(cx), "the source draws no surface again");
        assert_eq!(view.rex_pane_key(cx), Some(picked()));
        assert!(view.rex_moved(cx).is_none(), "the moved state outlived it");
    });
    cx.update(|cx| {
        let monitor = Monitor::current(cx);
        assert!(monitor.moved.is_empty(), "the handoff outlived it");
        assert_eq!(monitor.surface_holder(), Some(first_window));
        assert!(!monitor.shows(second_window), "the torn window kept a view");
        assert_eq!(
            monitor.restore_scroll,
            Some((picked(), 132)),
            "coming back dropped the history offset"
        );
    });
    // The window the workspace left is gone, as the menu row leaves it.
    assert_eq!(
        cx.update(|cx| cx.windows().len()),
        1,
        "the torn window stayed open"
    );
}

#[gpui::test]
fn closing_the_torn_window_hands_the_workspace_back(cx: &mut TestAppContext) {
    let (first, mut first_cx) = rex_windows(cx);
    assert!(pick(&first, &picked(), &mut first_cx));
    let before = cx.update(|cx| {
        Monitor::current(cx)
            .observation
            .as_ref()
            .map(|o| o.roster.clone())
    });
    let (second, mut second_cx) = move_to_new_window(&first, &mut first_cx, cx);
    let second_window = second.read_with(&second_cx, |view, _| view.window_id);
    second.update_in(&mut second_cx, |_, window, _| window.remove_window());
    first_cx.run_until_parked();
    first.read_with(&first_cx, |view, cx| {
        assert!(view.rex_visible(cx), "the workspace did not come back");
        assert_eq!(view.rex_pane_key(cx), Some(picked()));
        assert!(view.rex_moved(cx).is_none());
    });
    cx.update(|cx| {
        let monitor = Monitor::current(cx);
        assert!(monitor.moved.is_empty());
        assert!(!monitor.shows(second_window));
        assert_eq!(
            monitor.observation.as_ref().map(|o| o.roster.clone()),
            before,
            "the observation restarted with the window"
        );
    });
}

/// The torn window's tab menu offers the way back, and the source window's
/// offers the way out: the workspace row follows the tab's own move, and
/// Return runs the row the keys are on.
#[gpui::test]
fn the_tab_menu_names_the_move_each_window_can_make(cx: &mut TestAppContext) {
    let (first, mut first_cx) = rex_windows(cx);
    assert!(pick(&first, &picked(), &mut first_cx));
    first.update_in(&mut first_cx, |view, window, cx| {
        view.open_rex_tab_menu(
            &picked(),
            gpui::point(gpui::px(40.), gpui::px(40.)),
            window,
            cx,
        );
        assert_eq!(view.menu.page, Some(crate::menu::Page::RexTab));
        assert_eq!(view.rex_tab_action(cx), Action::WorkspaceToNewWindow);
        assert_eq!(
            view.rex_tab_actions(cx),
            [
                Action::TabToWorkspace,
                Action::WorkspaceToNewWindow,
                Action::PaneDetails,
            ]
        );
    });
    draw(&mut first_cx);
    // The tab's move is first, and the workspace's own move follows it.
    assert!(first_cx.debug_bounds("rex-tab-menu-0").is_some());
    assert!(first_cx.debug_bounds("rex-tab-menu-1").is_some());
    // Escape closes it and leaves the workspace where it is.
    first.update_in(&mut first_cx, |view, window, cx| {
        view.rex_tab_menu_key(&key("escape"), window, cx);
        assert!(view.menu.page.is_none());
    });
    let (second, mut second_cx) = move_to_new_window(&first, &mut first_cx, cx);
    second.update_in(&mut second_cx, |view, window, cx| {
        view.open_rex_tab_menu(
            &picked(),
            gpui::point(gpui::px(40.), gpui::px(40.)),
            window,
            cx,
        );
        assert_eq!(view.menu.page, Some(crate::menu::Page::RexTab));
        assert_eq!(view.rex_tab_action(cx), Action::WorkspaceToOriginalWindow);
    });
    draw(&mut second_cx);
    assert!(second_cx.debug_bounds("rex-tab-menu-label-1").is_some());
    // Its second row gives the workspace back, and the window holding it
    // closes.
    second.update_in(&mut second_cx, |view, window, cx| {
        // The first Down names the tab's own move and the second the
        // workspace's, which Return then runs.
        view.rex_tab_menu_key(&key("down"), window, cx);
        view.rex_tab_menu_key(&key("down"), window, cx);
        view.rex_tab_menu_key(&key("enter"), window, cx);
    });
    first_cx.run_until_parked();
    first.read_with(&first_cx, |view, cx| {
        assert!(view.rex_visible(cx), "the workspace did not come back");
        assert_eq!(view.rex_pane_key(cx), Some(picked()));
        assert!(view.rex_moved(cx).is_none());
    });
    cx.update(|cx| {
        let monitor = Monitor::current(cx);
        assert!(monitor.moved.is_empty(), "the handoff outlived the move");
    });
    assert_eq!(
        cx.update(|cx| cx.windows().len()),
        1,
        "the torn window stayed"
    );
}

/// A window that draws no Rex workspace has nothing to move: the command the
/// Window menu lists leaves every device where it is.
#[gpui::test]
fn a_window_without_a_rex_workspace_moves_nothing(cx: &mut TestAppContext) {
    let (first, mut first_cx) = rex_windows(cx);
    assert!(pick(&first, &picked(), &mut first_cx));
    // The device no longer draws here, as choosing Herdr in this window leaves
    // it.
    first.update_in(&mut first_cx, |_, _, cx| Monitor::show_herdr(cx));
    first.update_in(&mut first_cx, |view, window, cx| {
        view.command(
            crate::controls::Command::MoveWorkspaceToNewWindow,
            window,
            cx,
        );
    });
    cx.update(|cx| {
        let monitor = Monitor::current(cx);
        assert!(monitor.moved.is_empty(), "a Herdr window moved a workspace");
        assert!(
            monitor.input_view().is_none(),
            "a Herdr window asked for keys"
        );
    });
}

/// The key the window's own handler reads, as the platform delivers it.
fn key(typed: &'static str) -> gpui::KeyDownEvent {
    gpui::KeyDownEvent {
        keystroke: gpui::Keystroke::parse(typed).unwrap(),
        is_held: false,
        prefer_character_input: false,
    }
}

#[gpui::test]
fn tab_cards_ignore_hidden_herdr_panes_after_a_move(cx: &mut TestAppContext) {
    let (first, mut first_cx) = rex_windows(cx);
    first.update_in(&mut first_cx, |view, _, _| {
        view.live.snapshot = Some(Arc::new(
            serde_json::from_str(include_str!(
                "../../../../spaceport-protocol/tests/fixtures/endpoint-snapshot-v1.json"
            ))
            .unwrap(),
        ));
    });
    assert!(pick(&first, &picked(), &mut first_cx));
    let (second, mut second_cx) = move_to_new_window(&first, &mut first_cx, cx);
    first.update_in(&mut first_cx, |view, window, cx| {
        assert!(view.rex_moved(cx).is_some());
        view.command(crate::controls::Command::ShowTabPanes, window, cx);
        assert!(view.menu.page.is_none(), "the source opened hidden panes");
    });
    second.update_in(&mut second_cx, |view, window, cx| {
        view.command(crate::controls::Command::ShowTabPanes, window, cx);
        assert_eq!(view.menu.page, Some(crate::menu::Page::TabPanes));
    });
}
