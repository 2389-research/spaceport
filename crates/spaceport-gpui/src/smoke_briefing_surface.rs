// ABOUTME: Captures the real Spaceport window with the Briefing roster open.
// ABOUTME: Uses one synthetic reading and saves the frame a run asks for.
//! Opt-in native Briefing surface frame, reached only through `--sidebar-test`.
//!
//! This is the wired window after #752 and #758: the real [`SpaceportWindow`]
//! draws one layout's Briefing surface across the body, with the sidebar still
//! the agent list, two agents whose names collide, their observation ages, the
//! row the person selected by its stable key and that row's prepared detail.
//! Nothing here connects to a daemon, starts an observer, SSH or shell, or opens
//! a terminal: every host, pane, title and time is invented and installed into
//! the endpoint as a polled synthetic snapshot. The harness that asks for the
//! frame runs it in a disposable sandbox, so this window reads only that
//! sandbox.
//!
//! The capture is fail-closed like the isolated roster frame: the run must name
//! an absolute directory, and a relative value saves nothing and fails.
use crate::{SpaceportWindow, smoke::*, state::ConnectionStatus};
use anyhow::{Context as _, Result, bail};
use gpui::*;
use spaceport_client::protocol::{
    AgentStatus, ClientShellAgent, ClientShellPane, ClientShellSnapshot,
};
use spaceport_settings::AgentEntry;
use std::sync::Arc;

/// The frame's file name, which the harness that asked for it asserts.
const FRAME: &str = "briefing-surface.png";

/// The panes the frame draws: two sessions the caller names the same, and a
/// third the person can tell apart.
const ROWS: [(&str, &str, AgentStatus, u64); 3] = [
    ("p1", "Mira", AgentStatus::Working, 4),
    ("p2", "Mira", AgentStatus::Blocked, 11),
    ("p3", "Ellis", AgentStatus::Idle, 2),
];

/// The pane the frame selects by its stable key: the second of the two
/// same-named sessions.
const SELECTED_PANE: &str = "p2";

/// Entry: draw the real window with Briefing open and save its frame.
pub(crate) fn start(handle: WindowHandle<SpaceportWindow>, cx: &mut App) {
    cx.spawn(async move |cx| {
        conclude(
            "BRIEFING SURFACE native",
            "the real window with Briefing open: duplicate names, observation ages, a chosen row and its detail",
            shoot(handle, cx).await,
        );
    })
    .detach();
}

/// Prepares the window's Briefing surface, draws it once and saves it where the
/// run asked.
async fn shoot(handle: WindowHandle<SpaceportWindow>, cx: &mut AsyncApp) -> Result<()> {
    let root = capture_root()?;
    let snapshot = synthetic_snapshot();
    let pixels = with_root(handle, cx, |view, window, cx| {
        view.update(cx, |view, cx| -> Result<()> {
            if view.endpoints.is_empty() {
                bail!("the fixture window has no endpoint to read");
            }
            let endpoint = view.endpoints[0].id.clone();
            if view.endpoints[0]
                .install_snapshot_for_capture(snapshot.clone())
                .is_none()
            {
                bail!("the endpoint's Briefing roster read no snapshot");
            }
            view.live.snapshot = Some(Arc::new(snapshot));
            view.live.status = ConnectionStatus::Connected;
            view.config.agent_entry = AgentEntry::Briefing;
            view.open_briefing_for_capture(&endpoint, SELECTED_PANE, cx);
            Ok(())
        })?;
        draw(window, cx);
        window.render_to_image()
    })?;
    let (width, height) = (pixels.width(), pixels.height());
    if width == 0 || height == 0 {
        bail!("the Briefing surface window painted nothing");
    }
    let Some(root) = root else {
        return Ok(());
    };
    let path = root.join(FRAME);
    let saved = path.display().to_string();
    cx.background_spawn(async move { pixels.save(&path) })
        .await
        .with_context(|| format!("saving native Briefing surface frame {saved}"))?;
    eprintln!("BRIEFING SURFACE baseline saved: {saved} ({width}x{height})");
    Ok(())
}

/// The frame's one synthetic reading: no connection, no daemon and no
/// terminal, in the daemon's own order.
fn synthetic_snapshot() -> ClientShellSnapshot {
    let mut snapshot = crate::sidebar::layout_tests::snapshot(1);
    snapshot.boot_id = "briefing-surface-boot".into();
    snapshot.revision = 7;
    snapshot.agents = ROWS
        .into_iter()
        .map(|(pane, name, status, sequence)| ClientShellAgent {
            pane_id: pane.into(),
            workspace_id: "w0".into(),
            tab_id: "t0".into(),
            name: Some(name.into()),
            display_agent: None,
            agent: Some("claude".into()),
            title: None,
            terminal_title: None,
            terminal_title_stripped: None,
            agent_status: status,
            state_change_seq: sequence,
            state_labels: Vec::new(),
            tokens: Vec::new(),
            focused: false,
        })
        .collect();
    snapshot.panes = ROWS
        .iter()
        .map(|(pane, ..)| ClientShellPane {
            pane_id: (*pane).into(),
            workspace_id: "w0".into(),
            tab_id: "t0".into(),
            label: None,
            cwd: None,
            foreground_cwd: None,
            focused: false,
            right_click_passthrough: false,
        })
        .collect();
    snapshot
}
