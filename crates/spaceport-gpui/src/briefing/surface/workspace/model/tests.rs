// ABOUTME: Check helper resolution after moving a desktop study to another Mac.
// ABOUTME: A missing companion in an app must never redirect reviewed chat to another program.
#![allow(clippy::unwrap_used)]
use super::*;
use std::prelude::v1::test;

#[::std::prelude::v1::test]
fn moved_bundle_resolves_only_its_own_model() -> std::io::Result<()> {
    let root = tempfile::tempdir()?;
    let app = root.path().join("Spaceport Briefing.app");
    let bin = app.join("Contents/MacOS");
    std::fs::create_dir_all(&bin)?;
    std::fs::write(bin.join("briefing-model"), "original")?;
    let moved = root.path().join("Downloaded.app");
    std::fs::rename(app, &moved)?;
    let exe = moved.join("Contents/MacOS/spaceport");
    assert_eq!(std::fs::read_to_string(helper_path(&exe))?, "original");
    std::fs::remove_file(moved.join("Contents/MacOS/briefing-model"))?;
    assert!(!helper_path(&exe).exists());
    assert!(helper_path(&root.path().join("target/debug/spaceport")).is_file());
    Ok(())
}

#[gpui::test]
fn releasing_cancel_cannot_approve_a_terminal_excerpt(cx: &mut TestAppContext) {
    use crate::briefing::tests::surface::{draw, surface_snapshot, window_with};
    use spaceport_client::protocol::AgentStatus::Working;
    let mut snap = surface_snapshot(&[
        ("one", "codex", Working, 3),
        ("two", "codex", Working, 1),
        ("three", "claude", Working, 2),
        ("four", "codex", Working, 7),
    ]);
    snap.focused_workspace_id = Some("w0".into());
    snap.tabs[0].number = 5;
    for agent in &mut snap.agents {
        agent.agent = agent.name.clone();
        agent.title = None;
    }
    let pane = terminal::Pane::from(&snap.agents[1]);
    let (view, cx) =
        cx.add_window_view(|window, cx| window_with(AgentEntry::Workspace, snap, window, cx));
    draw(cx);
    let point = cx.debug_bounds("workspace-briefing-tab").unwrap().center();
    cx.simulate_click(point, Modifiers::default());
    draw(cx);
    cx.simulate_keystrokes("tab");
    draw(cx);
    let token = view.update(cx, |view, cx| {
        let panel = view
            .briefing_surface
            .as_mut()
            .unwrap()
            .workspace
            .as_mut()
            .unwrap()
            .panel
            .as_mut()
            .unwrap();
        panel.state = State::Reading {
            _cancel: terminal::Cancel::default(),
            _task: Task::ready(()),
        };
        cx.notify();
        panel.token.clone()
    });
    draw(cx);
    assert!(cx.debug_bounds("briefing-summary-cancel").is_some());
    cx.update(|window, cx| {
        view.read_with(cx, |view, _| {
            assert!(selected(view).unwrap().focus.is_focused(window))
        })
    });
    cx.simulate_keystrokes("enter");
    view.update(cx, |view, cx| {
        let screens = terminal::Screens::from([(pane, "Fixed the tab order.".into())]);
        let input = Input::read(view, &screens).unwrap();
        assert_eq!(input.notes, ["Fixed the tab order."]);
        assert!(!input.titles_only);
        assert!(input.preview.contains("Tab 5 · two · codex"));
        assert!(input.preview.contains("Terminal · Fixed the tab order."));
        let panel = current(view, &token).unwrap();
        panel.screens = screens;
        panel.review(Some(input), false);
        cx.notify();
    });
    draw(cx);
    cx.update(|window, cx| {
        window.dispatch_event(
            PlatformInput::KeyUp(KeyUpEvent {
                keystroke: spaceport_keymap::parse_keystroke("enter").unwrap(),
            }),
            cx,
        )
    });
    draw(cx);
    assert!(cx.debug_bounds("briefing-summarize").is_some());
}

#[cfg(feature = "integration-test")]
#[::std::prelude::v1::test]
fn capture_checks_the_outcomes_in_the_brief() {
    assert!(reports_preview("Smoke checks passed. Updater not tested."));
    assert!(!reports_preview("Smoke checks failed. The updater passed."));
    assert!(!reports_preview("Smoke checks passed. The updater passed."));
}

#[gpui::test]
fn a_suggested_check_opens_the_exact_terminal_even_for_duplicate_names(cx: &mut TestAppContext) {
    use crate::briefing::tests::surface::{draw, surface_snapshot, window_with};
    use spaceport_client::protocol::AgentStatus::Working;
    let mut snap = surface_snapshot(&[
        ("first", "codex", Working, 3),
        ("second", "codex", Working, 1),
        ("third", "claude", Working, 2),
        ("fourth", "codex", Working, 7),
    ]);
    snap.focused_workspace_id = Some("w0".into());
    for agent in &mut snap.agents {
        agent.agent = agent.name.clone();
        agent.title = None;
    }
    let screens = terminal::Screens::from([
        (
            terminal::Pane::from(&snap.agents[0]),
            "All 18 tests passed.".into(),
        ),
        (
            terminal::Pane::from(&snap.agents[1]),
            "Signing failed. The build is blocked until someone renews the profile.".into(),
        ),
        (
            terminal::Pane::from(&snap.agents[2]),
            "Should I test the updater before release?".into(),
        ),
        (
            terminal::Pane::from(&snap.agents[3]),
            "No failures. No blockers.".into(),
        ),
    ]);
    let (view, cx) =
        cx.add_window_view(|window, cx| window_with(AgentEntry::Workspace, snap, window, cx));
    draw(cx);
    let click = |cx: &mut VisualTestContext, id: &'static str| {
        let point = cx
            .debug_bounds(id)
            .unwrap_or_else(|| panic!("missing {id}"))
            .center();
        cx.simulate_click(point, Modifiers::default());
        cx.run_until_parked();
        draw(cx);
    };
    click(cx, "workspace-briefing-tab");
    view.update(cx, |view, cx| {
        let input = Input::read(view, &screens).unwrap();
        let token = selected(view).unwrap().token.clone();
        let panel = current(view, &token).unwrap();
        panel.screens = screens;
        panel.review(Some(input), false);
        panel.state = State::Done(Ok(
            "Check first. This text must never choose a target.".into()
        ));
        cx.notify();
    });
    draw(cx);
    assert!(cx.debug_bounds("briefing-followup-first").is_none());
    assert!(cx.debug_bounds("briefing-followup-fourth").is_none());
    assert!(cx.debug_bounds("briefing-followup-third").is_some());
    assert!(cx.debug_bounds("briefing-requests").is_none());
    assert!(cx.debug_bounds("briefing-suggestions").is_some());
    assert!(cx.debug_bounds("briefing-quiet").is_some());
    click(cx, "briefing-followup-second");
    view.read_with(cx, |view, _| {
        assert_eq!(
            view.pending_navigation,
            Some(NavigationTarget::Pane("second".into()))
        )
    });
}

#[gpui::test]
fn reported_requests_expire_with_their_session(cx: &mut TestAppContext) {
    use crate::briefing::tests::surface::{draw, surface_snapshot, window_with};
    use spaceport_client::protocol::AgentStatus::{Blocked, Working};
    let mut snap = surface_snapshot(&[
        ("waiting", "codex", Blocked, 3),
        ("other", "codex", Working, 1),
    ]);
    snap.focused_workspace_id = Some("w0".into());
    snap.agents[0].title = Some("Approve the release".into());
    let (view, cx) = cx
        .add_window_view(|window, cx| window_with(AgentEntry::Workspace, snap.clone(), window, cx));
    draw(cx);
    let point = cx.debug_bounds("workspace-briefing-tab").unwrap().center();
    cx.simulate_click(point, Modifiers::default());
    draw(cx);
    view.update(cx, |view, cx| {
        let token = selected(view).unwrap().token.clone();
        let input = Input::read(view, &terminal::Screens::new()).unwrap();
        let panel = current(view, &token).unwrap();
        panel.review(Some(input), false);
        panel.state = State::Done(Ok("Review the release".into()));
        cx.notify();
    });
    draw(cx);
    assert!(cx.debug_bounds("briefing-requests").is_some());
    assert!(cx.debug_bounds("briefing-suggestions").is_none());
    let point = cx
        .debug_bounds("briefing-followup-waiting")
        .unwrap()
        .center();
    snap.agents[0].state_change_seq += 1;
    snap.revision += 1;
    view.update(cx, |view, _| {
        view.endpoints[0]
            .read_snapshot_for_test(snap.clone())
            .unwrap();
        view.live.snapshot = Some(Arc::new(snap));
    });
    cx.simulate_click(point, Modifiers::default());
    draw(cx);
    view.read_with(cx, |view, _| assert_eq!(view.pending_navigation, None));
    assert!(cx.debug_bounds("briefing-followup-waiting").is_none());
}

#[gpui::test]
fn focused_request_shortcut_beats_another_selected_row(cx: &mut TestAppContext) {
    use crate::briefing::tests::surface::{draw, surface_snapshot, window_with};
    use spaceport_client::protocol::AgentStatus::{Blocked, Working};
    let mut snap = surface_snapshot(&[
        ("waiting", "codex", Blocked, 3),
        ("other", "codex", Working, 1),
    ]);
    snap.focused_workspace_id = Some("w0".into());
    snap.agents[0].title = Some("Approve the release".into());
    let (view, cx) =
        cx.add_window_view(|window, cx| window_with(AgentEntry::Workspace, snap, window, cx));
    draw(cx);
    for id in ["workspace-briefing-tab", "workspace-briefing-row-1"] {
        let point = cx.debug_bounds(id).unwrap().center();
        cx.simulate_click(point, Modifiers::default());
        draw(cx);
    }
    cx.update(|window,cx|view.update(cx,|view,cx|{
        let token=selected(view).unwrap().token.clone();
        let input=Input::read(view,&terminal::Screens::new()).unwrap();
        let panel=current(view,&token).unwrap();
        panel.review(Some(input),false);
        panel.state=State::Done(Ok("Release".into()));
        let surface=view.briefing_surface.as_ref().unwrap();
        assert!(matches!(surface.visit.selection().unwrap().key().location().place(), Some(Place::Herdr { pane, .. }) if pane=="other"));
        window.focus(&surface.focus,cx);
        cx.notify();
    }));
    draw(cx);
    cx.simulate_keystrokes("tab");
    draw(cx);
    cx.simulate_keystrokes(keys::OPEN_TERMINAL);
    draw(cx);
    view.read_with(cx, |view, _| {
        assert_eq!(
            view.pending_navigation,
            Some(NavigationTarget::Pane("waiting".into()))
        )
    });
}
