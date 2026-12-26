// ABOUTME: Saves this fixture's host window as an opt-in native baseline frame.
// ABOUTME: Holds the frame to the fixture's synthetic hosts, agents and repositories.
use crate::{
    SpaceportWindow,
    smoke::{capture_root, draw, with_root},
};
use anyhow::{Context as _, Result, bail};
use gpui::*;

/// Show two idle rows first observed 36 minutes and two hours ago.
pub(super) async fn idle(handle: WindowHandle<SpaceportWindow>, cx: &mut AsyncApp) -> Result<()> {
    use crate::smoke::{fixture_size, wait};
    use spaceport_client::{agent_idle::now_ms, protocol::AgentStatus};

    if capture_root()?.is_none() {
        return Ok(());
    }
    handle.update(cx, |view, _, cx| {
        view.endpoints.truncate(2);
        view.endpoints[0].label = "orbit-01".into();
        view.endpoints[1].label = "relay".into();
        view.selected_endpoint = 0;
        view.sidebar_scroll[1].set_offset(Point::default());
        view.agent_section_folds.clear();
        let now = now_ms();
        let mut snapshot = crate::sidebar::layout_tests::snapshot(2);
        for agent in &mut snapshot.agents {
            agent.agent_status = AgentStatus::Idle;
        }
        snapshot.agents[0].terminal_title_stripped = Some("Review layout | spaceport".into());
        snapshot.agents[1].terminal_title_stripped = Some("Adjust the volume slider".into());
        for (agent, folder) in snapshot.agents.iter().zip(["spaceport", "studio"]) {
            snapshot.panes.push(spaceport_client::protocol::ClientShellPane {
                pane_id: agent.pane_id.clone(),
                workspace_id: agent.workspace_id.clone(),
                tab_id: agent.tab_id.clone(),
                cwd: Some(format!("/sandbox/{folder}")),
                foreground_cwd: None,
                focused: false,
                label: None,
                right_click_passthrough: false,
            });
        }
        let mut remote = snapshot.clone();
        remote.agents.truncate(1);
        remote.agents[0].agent_status = AgentStatus::Working;
        remote.agents[0].terminal_title_stripped = Some("Check the build | spaceport".into());
        remote.agents[0].agent = Some("codex".into());
        remote.agents[0].display_agent = Some("Codex".into());
        let live = view.endpoints[1].live_mut();
        live.status = crate::state::ConnectionStatus::Connected;
        live.snapshot = Some(std::sync::Arc::new(remote));
        let second = snapshot.agents.pop();
        view.live.idle_tracker = Default::default();
        view.live.idle_tracker.observe(&snapshot, now - 7_200_000);
        snapshot.agents.extend(second);
        snapshot.revision += 1;
        view.live.idle_tracker.observe(&snapshot, now - 2_207_978);
        view.live.snapshot = Some(std::sync::Arc::new(snapshot));
        cx.notify();
    })?;
    for width in [1280, 390] {
        let size = fixture_size(width as f32, 700.);
        handle.update(cx, |_, window, _| window.resize(size))?;
        wait(handle, cx, "idle sidebar size", |_, window, _| {
            Ok((window.viewport_size() == size).then_some(()))
        })
        .await?;
        save(handle, cx, &format!("sidebar-idle-{width}")).await?;
    }
    Ok(())
}

/// Saves this fixture's own window as `<name>.png` under the directory the run
/// named, or writes nothing when it named none.
///
/// Every row this fixture paints is synthetic, so a baseline frame holds no
/// personal terminal text, repository path or host name. The capture only
/// paints: it changes no view state, so it cannot disturb the checks after it.
pub(super) async fn save(
    handle: WindowHandle<SpaceportWindow>,
    cx: &mut AsyncApp,
    name: &str,
) -> Result<()> {
    let Some(root) = capture_root()? else {
        return Ok(());
    };
    let pixels = with_root(handle, cx, |_, window, cx| {
        draw(window, cx);
        window.render_to_image()
    })?;
    let (width, height) = (pixels.width(), pixels.height());
    if width == 0 || height == 0 {
        bail!("the fixture window painted nothing to save");
    }
    let path = root.join(format!("{name}.png"));
    let saved = path.display().to_string();
    cx.background_spawn(async move { pixels.save(&path) })
        .await
        .with_context(|| format!("saving native baseline {saved}"))?;
    eprintln!("SIDEBAR baseline saved: {saved} ({width}x{height})");
    Ok(())
}
