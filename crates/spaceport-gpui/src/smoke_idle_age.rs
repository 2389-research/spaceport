// ABOUTME: Seeds a daemon-free single-agent scene at one sidebar width for capture.
// ABOUTME: Holds that window until the test that owns the display reports its capture.
//! Native idle-age capture: the scene the before-and-after frames are taken from.
//!
//! It seeds what a daemon would report, draws the real window at the width the
//! run asks for, and stays up until the `live_gui` test that owns the display
//! says it has captured the frame. Nothing here opens a socket, reads a daemon
//! or user configuration, or guesses whether an age should be shown: the scene
//! and the width are the whole input, so the same fixture run against two
//! revisions of this crate draws whatever each revision draws for them.
use crate::SpaceportWindow;
use crate::smoke::*;
use anyhow::{Context as _, Result, ensure};
use gpui::*;
use spaceport_client::protocol::{AgentStatus, ClientShellSnapshot};
use std::{
    path::{Path, PathBuf},
    sync::Arc,
    time::{Duration, Instant},
};

/// The room left for the terminal beside the sidebar. The capturing test
/// computes the same window width from the sidebar width it asks for.
const TERMINAL_ROOM: f32 = 480.;
const CONTENT_HEIGHT: f32 = 640.;
/// A resize the platform never applies fails the run instead of leaving it to
/// capture whatever size the window happened to take.
const VIEWPORT_TIMEOUT: Duration = Duration::from_secs(10);
/// The scene stays up this long for the capturing test, then fails rather than
/// hold a CI run open behind a capture that never came.
const CAPTURE_TIMEOUT: Duration = Duration::from_secs(60);
const POLL: Duration = Duration::from_millis(50);
/// The idle ages seeded, in milliseconds before this run: both inside one
/// label, clear of every boundary that would round them differently, and short
/// of the five-hour group.
const TWO_HOURS: u64 = 7_500_000;
const FIFTEEN_MINUTES: u64 = 910_000;
/// The working sighting that precedes each idle spell. Without it the tracker
/// has no witnessed transition, and the age would read as a lower bound.
const WARMUP: u64 = 60_000;

/// Entry: one width of the seeded scene, left up for the capturing test.
pub(crate) fn start(handle: WindowHandle<SpaceportWindow>, cx: &mut App) {
    cx.spawn(async move |cx| {
        let width = std::env::var("HERDR_TEST_IDLE_AGE_WIDTH").unwrap_or_default();
        conclude(
            "IDLE AGE native",
            &format!("the seeded sidebar at {width} px"),
            capture(handle, cx).await,
        );
    })
    .detach();
}

async fn capture(handle: WindowHandle<SpaceportWindow>, cx: &mut AsyncApp) -> Result<()> {
    let width: f32 = std::env::var("HERDR_TEST_IDLE_AGE_WIDTH")
        .context("set HERDR_TEST_IDLE_AGE_WIDTH to the sidebar's width in pixels")?
        .parse()
        .context("HERDR_TEST_IDLE_AGE_WIDTH must be a sidebar width in pixels")?;
    let root = std::env::var_os("HERDR_TEST_IDLE_AGE_DIR")
        .context("set HERDR_TEST_IDLE_AGE_DIR to the run's capture directory")?;
    let root = PathBuf::from(root);
    ensure!(root.is_absolute(), "the capture directory must be absolute");
    let stop = root.join(format!("{width:.0}.stop"));
    cx.background_spawn(async move { std::fs::create_dir_all(&root) })
        .await
        .context("creating the capture directory")?;

    let window_width = width + TERMINAL_ROOM;
    let viewport = fixture_size(window_width, CONTENT_HEIGHT);
    with_root(handle, cx, |view, window, cx| -> Result<()> {
        view.update(cx, |view, cx| -> Result<()> {
            seed(view)?;
            view.sidebar_width = Some(width);
            cx.notify();
            Ok(())
        })?;
        window.resize(viewport);
        Ok(())
    })?;
    // The width and the seeded state are both read while a frame is laid out,
    // so the frame is drawn once the platform has applied the size the capture
    // names, and only while the scene this fixture set is still the live one.
    await_viewport(handle, cx, window_width, f32::from(viewport.height)).await?;
    with_root(handle, cx, |view, window, cx| -> Result<()> {
        view.update(cx, |view, cx| -> Result<()> {
            ensure!(
                view.sidebar_width == Some(width)
                    && view.live.status == crate::state::ConnectionStatus::Connected
                    && view.live.snapshot.is_some(),
                "the window stopped showing the seeded scene before its capture"
            );
            cx.notify();
            Ok(())
        })?;
        draw(window, cx);
        Ok(())
    })?;
    eprintln!("idle-age {width:.0} ready");
    await_capture(cx, &stop).await
}

/// Fills the window's live state with the scene, as a daemon's snapshot would.
///
/// The expanded sidebar is the only column these frames are about, and the
/// scene is only meaningful once the connection reports it as live.
fn seed(view: &mut SpaceportWindow) -> Result<()> {
    ensure!(
        view.sidebar_visible,
        "the capture needs the expanded sidebar this run started with"
    );
    let now = spaceport_client::agent_idle::now_ms();
    let mut listing = scene()?;
    // Every agent is seen working first, so each idle spell below is a
    // transition this process witnessed rather than an agent found idle.
    view.live
        .idle_tracker
        .observe(&listing, now - TWO_HOURS - WARMUP);
    for (index, age) in [(0, TWO_HOURS), (1, FIFTEEN_MINUTES)] {
        listing.revision += 1;
        let agent = listing
            .agents
            .get_mut(index)
            .context("the capture scene is one agent per tab")?;
        agent.agent_status = AgentStatus::Idle;
        agent.state_change_seq += 1;
        listing.tabs[index].agent_status = AgentStatus::Idle;
        listing.workspaces[index].agent_status = AgentStatus::Idle;
        view.live.idle_tracker.observe(&listing, now - age);
    }
    view.live.snapshot = Some(Arc::new(listing));
    view.live.status = crate::state::ConnectionStatus::Connected;
    *view.endpoints[0].live_mut() = view.live.clone();
    Ok(())
}

/// Three workspaces, one tab and one agent each, so a tab carries the whole of
/// its own agent's state: a working agent, and two that are idle once seeded.
fn scene() -> Result<ClientShellSnapshot> {
    Ok(serde_json::from_value(serde_json::json!({
        "boot_id": "idle-age-capture", "revision": 1,
        "update_install_command": "", "latest_release_notes_available": false,
        "integration_updates_available": false, "worktree_directory": "",
        "focused_workspace_id": "w0", "focused_tab_id": "t0", "focused_pane_id": "p0",
        "tab_bar_right": [], "tab_bar_right_separator": "", "agent_order": [],
        "workspaces": (0..3).map(|i| serde_json::json!({
            "workspace_id": format!("w{i}"), "active_tab_id": format!("t{i}"),
            "new_workspace_cwd": format!("/sandbox/work-{i}"), "number": i + 1,
            "label": (["herdr", "sidebar", "capture"][i]), "custom_label": false,
            "branch": (["main", "work/idle-age", "work/capture"][i]),
            "tokens": [], "focused": i == 0, "agent_status": "working"
        })).collect::<Vec<_>>(),
        "tabs": (0..3).map(|i| serde_json::json!({
            "tab_id": format!("t{i}"), "workspace_id": format!("w{i}"), "number": 1,
            "label": format!("agent {}", i + 1), "custom_label": false,
            "zoomed": false, "focused": i == 0, "agent_status": "working"
        })).collect::<Vec<_>>(),
        "panes": (0..3).map(|i| serde_json::json!({
            "pane_id": format!("p{i}"), "workspace_id": format!("w{i}"),
            "tab_id": format!("t{i}"), "label": null,
            "cwd": format!("/sandbox/work-{i}"), "foreground_cwd": null,
            "focused": i == 0, "right_click_passthrough": false
        })).collect::<Vec<_>>(),
        "agents": (0..3).map(|i| serde_json::json!({
            "pane_id": format!("p{i}"), "workspace_id": format!("w{i}"),
            "tab_id": format!("t{i}"), "name": (["review", "audit", "notes"][i]),
            "display_agent": "Claude Code", "agent": "claude",
            "terminal_title_stripped":
                (["Review idle ages", "Audit narrow sidebar", "Write capture notes"][i]),
            "agent_status": "working", "state_change_seq": 0,
            "state_labels": [], "tokens": [], "focused": false
        })).collect::<Vec<_>>(),
        "commands": []
    }))?)
}

/// Waits for the platform to apply the fixture's own resize.
async fn await_viewport(
    handle: WindowHandle<SpaceportWindow>,
    cx: &mut AsyncApp,
    width: f32,
    height: f32,
) -> Result<()> {
    let deadline = Instant::now() + VIEWPORT_TIMEOUT;
    loop {
        let (actual_width, actual_height) = handle.update(cx, |_, window, _| {
            let size = window.viewport_size();
            (f32::from(size.width), f32::from(size.height))
        })?;
        if (actual_width, actual_height) == (width, height) {
            return Ok(());
        }
        ensure!(
            Instant::now() < deadline,
            "the fixture viewport is {actual_width:.0}x{actual_height:.0}, not {width:.0}x{height:.0}"
        );
        cx.background_executor().timer(POLL).await;
    }
}

/// Waits for the capturing test, which writes `stop` after it reads the frame.
async fn await_capture(cx: &mut AsyncApp, stop: &Path) -> Result<()> {
    let deadline = Instant::now() + CAPTURE_TIMEOUT;
    loop {
        let path = stop.to_owned();
        if cx.background_spawn(async move { path.exists() }).await {
            return Ok(());
        }
        ensure!(
            Instant::now() < deadline,
            "nothing captured this scene: {} never appeared",
            stop.display()
        );
        cx.background_executor().timer(POLL).await;
    }
}
