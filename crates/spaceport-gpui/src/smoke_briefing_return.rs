// ABOUTME: Captures the real Spaceport window back in Briefing after a terminal trip.
// ABOUTME: Opens a row, leaves for its terminal and saves the returned surface.
//! Opt-in native Briefing return frame, reached only through `--sidebar-test`.
//!
//! This is the wired window after #764: the real [`SpaceportWindow`] opens
//! Briefing on the second of two same-named sessions, scrolls its roster, leaves
//! for that session's existing terminal through the window's own Terminal open,
//! and returns to Briefing through the first of the two same-named sessions'
//! row. The frame it saves is what the return shows: the visit that was left
//! back by its stable key (the second Mira chosen), its detail, and the reading
//! position the roster was scrolled to. Nothing here connects to a daemon,
//! starts an observer, SSH or shell, or opens a real terminal: every host, pane,
//! title and time is invented and installed into the endpoint as a polled
//! synthetic snapshot, and the one navigation the window takes is its existing
//! pending one. The harness that asks for the frame runs it in a disposable
//! sandbox, so this window reads only that sandbox.
//!
//! The capture is fail-closed like the Briefing surface frame's: the run must
//! name an absolute directory, and a relative value saves nothing and fails.
use crate::{SpaceportWindow, smoke::*, state::ConnectionStatus};
use anyhow::{Context as _, Result, bail};
use gpui::*;
use spaceport_client::protocol::{
    AgentStatus, ClientShellAgent, ClientShellPane, ClientShellSnapshot,
};
use spaceport_settings::AgentEntry;
use std::sync::Arc;

/// The frame's file name, which the harness that asked for it asserts.
const FRAME: &str = "briefing-return.png";

/// How many agents the frame's reading lists: enough that the roster is taller
/// than the body, so the reading position can scroll away from the top.
const ROWS: usize = 20;

/// The pane the visit is left on: the second of the two same-named sessions.
const LEFT_PANE: &str = "p12";

/// The sidebar row the person returns through: the first of the two same-named
/// sessions, so the returned frame shows the visit restored by its stable key
/// rather than the clicked row.
const RETURN_PANE: &str = "p11";

/// The whole pixels the roster is scrolled down before the terminal opens, so
/// the restored reading position is visible in the returned frame.
const SCROLLED_PIXELS: f32 = 150.;

/// Entry: draw the real window returned to Briefing after a terminal trip and
/// save its frame.
pub(crate) fn start(handle: WindowHandle<SpaceportWindow>, cx: &mut App) {
    cx.spawn(async move |cx| {
        conclude(
            "BRIEFING RETURN native",
            "the real window back in Briefing after its terminal: the same-named visit, its detail and the reading position",
            shoot(handle, cx).await,
        );
    })
    .detach();
}

/// Opens Briefing on the left row, scrolls it, leaves for that row's terminal,
/// returns to Briefing through the other row and saves the returned frame.
async fn shoot(handle: WindowHandle<SpaceportWindow>, cx: &mut AsyncApp) -> Result<()> {
    let root = capture_root()?;
    let snapshot = synthetic_snapshot();
    let pixels = with_root(handle, cx, |view, window, cx| {
        let endpoint = view.update(cx, |view, cx| -> Result<String> {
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
            view.open_briefing_for_capture(&endpoint, LEFT_PANE, cx);
            Ok(endpoint)
        })?;
        // Lay the surface out, then scroll its roster so the reading position
        // the leave records is away from the top of the list.
        draw(window, cx);
        window.dispatch_event(
            PlatformInput::Scroll(ScrollEvent {
                position: point(px(700.), px(500.)),
                delta: ScrollDelta::Pixels(point(px(0.), px(-SCROLLED_PIXELS))),
                modifiers: Modifiers::default(),
                touch_phase: TouchPhase::Moved,
                source: ScrollSource::Pointer,
            }),
            cx,
        );
        // Move the pointer off the rows, so no row carries the scroll's hover
        // fill in the saved frame.
        window.dispatch_event(
            PlatformInput::MouseMove(MouseMoveEvent {
                position: point(px(300.), px(20.)),
                pressed_button: None,
                modifiers: Modifiers::default(),
            }),
            cx,
        );
        draw(window, cx);
        // Leave for the chosen row's existing terminal through the window's
        // own Terminal open.
        view.update(cx, |view, cx| -> Result<()> {
            view.open_briefing_terminal(window, cx);
            if view.briefing_surface.is_some() {
                bail!("the Terminal open left Briefing open");
            }
            Ok(())
        })?;
        // Draw the terminal the leave opens, before the return to Briefing.
        draw(window, cx);
        view.update(cx, |view, cx| -> Result<()> {
            // Return to Briefing through the first Mira's sidebar row.
            view.open_briefing_for_capture(&endpoint, RETURN_PANE, cx);
            if view.briefing_surface.is_none() {
                bail!("the return opened no Briefing surface");
            }
            Ok(())
        })?;
        // The first frame lays the returned surface out and the next settles
        // the reading position the return came back with.
        for _ in 0..3 {
            draw(window, cx);
        }
        window.render_to_image()
    })?;
    let (width, height) = (pixels.width(), pixels.height());
    if width == 0 || height == 0 {
        bail!("the returned Briefing surface window painted nothing");
    }
    let Some(root) = root else {
        return Ok(());
    };
    let path = root.join(FRAME);
    let saved = path.display().to_string();
    cx.background_spawn(async move { pixels.save(&path) })
        .await
        .with_context(|| format!("saving native returned Briefing frame {saved}"))?;
    eprintln!("BRIEFING RETURN baseline saved: {saved} ({width}x{height})");
    Ok(())
}

/// The frame's one synthetic reading: no connection, no daemon and no
/// terminal, in the daemon's own order. The two same-named sessions sit past
/// the top of the list, so a scrolled roster keeps both of them and the chosen
/// row's detail in view.
fn synthetic_snapshot() -> ClientShellSnapshot {
    let mut snapshot = crate::sidebar::layout_tests::snapshot(1);
    snapshot.boot_id = "briefing-return-boot".into();
    snapshot.revision = 7;
    let mut agents = Vec::with_capacity(ROWS);
    let mut panes = Vec::with_capacity(ROWS);
    for index in 1..=ROWS {
        let pane = format!("p{index}");
        let name = match index {
            11 | 12 => "Mira".to_owned(),
            13 => "Ellis".to_owned(),
            other => format!("Agent {other}"),
        };
        let status = match index {
            11 => AgentStatus::Working,
            12 => AgentStatus::Blocked,
            _ => AgentStatus::Idle,
        };
        agents.push(ClientShellAgent {
            pane_id: pane.clone(),
            workspace_id: "w0".into(),
            tab_id: "t0".into(),
            name: Some(name),
            display_agent: None,
            agent: Some("claude".into()),
            title: None,
            terminal_title: None,
            terminal_title_stripped: None,
            agent_status: status,
            state_change_seq: index as u64 + 2,
            state_labels: Vec::new(),
            tokens: Vec::new(),
            focused: false,
        });
        panes.push(ClientShellPane {
            pane_id: pane,
            workspace_id: "w0".into(),
            tab_id: "t0".into(),
            label: None,
            cwd: None,
            foreground_cwd: None,
            focused: false,
            right_click_passthrough: false,
        });
    }
    snapshot.agents = agents;
    snapshot.panes = panes;
    snapshot
}
