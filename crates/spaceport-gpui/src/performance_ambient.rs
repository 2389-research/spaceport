// ABOUTME: Measures what one animation tick of each ambient style costs the real window.
// ABOUTME: Times the scene GPUI builds and the Metal render of it, without needing the display.
use super::surface;
use crate::{SpaceportWindow, sidebar, state::ConnectionStatus};
use anyhow::{Context as _, Result, anyhow};
use gpui::*;
use spaceport_client::protocol::AgentStatus;
use spaceport_settings::Ambient;
use std::{
    sync::Arc,
    time::{Duration, Instant},
};

/// Passes over every style. A pass takes a few seconds more than one loop, so
/// each meets a style at another part of its loop, and drift falls on all alike.
const ROUNDS: usize = 4;

/// Ticks measured for a style in each round, after `WARMUP` that only settle
/// its layout.
const FRAMES: usize = 8;
const WARMUP: usize = 3;

/// The wait between ticks, which lets the window's own work run.
const STEP: Duration = Duration::from_millis(12);

/// The agents the sidebar lists, in mixed states.
const AGENTS: usize = 12;
const STATUSES: [AgentStatus; 6] = [
    AgentStatus::Blocked,
    AgentStatus::Working,
    AgentStatus::Working,
    AgentStatus::Working,
    AgentStatus::Idle,
    AgentStatus::Done,
];

/// Lists the fixture's rows and terminal in the window.
fn seed(handle: WindowHandle<SpaceportWindow>, cx: &mut AsyncApp) -> Result<()> {
    handle.update(cx, |view, window, cx| {
        let mut snapshot = sidebar::layout_tests::snapshot(4);
        let agent = snapshot
            .agents
            .first()
            .cloned()
            .context("fixture has no agent")?;
        snapshot.agents = STATUSES
            .iter()
            .cycle()
            .take(AGENTS)
            .enumerate()
            .map(|(i, status)| {
                let mut agent = agent.clone();
                agent.pane_id = format!("perf-p{i}");
                agent.name = Some(format!("Review transcript {i}"));
                agent.agent_status = *status;
                agent
            })
            .collect();
        view.live.snapshot = Some(Arc::new(snapshot));
        // The scenes count only the agents of a connected host.
        view.live.status = ConnectionStatus::Connected;
        let listed = view.ambient_fleet().agents().len();
        anyhow::ensure!(
            listed == AGENTS,
            "the scenes see {listed} of {AGENTS} agents"
        );
        // This machine's own load would change what is measured from run to run.
        let busy = std::env::var_os("HERDR_PERF_AMBIENT_BUSY").is_some();
        view.config.show_host_load = busy;
        if busy {
            for host in view.watched_hosts() {
                let load = crate::host_load::Load {
                    cpu: Some(100.),
                    ..Default::default()
                };
                view.host_load.seed(host, load);
            }
            anyhow::ensure!(view.ambient_fleet().load() == 1., "the machine is not busy");
        }
        view.live.surface = Some(Arc::new(surface()));
        window.resize(size(px(1640.), px(1100.)));
        cx.notify();
        Ok(())
    })?
}

/// One tick, as the animation asks for it: only the scene's own view is
/// invalidated. Returns the milliseconds the draw and the render took. The
/// render waits for the GPU and copies the pixels back, so only its difference
/// from the same window with the style off says anything about a style.
fn tick(handle: WindowHandle<SpaceportWindow>, cx: &mut AsyncApp) -> Result<(f64, f64)> {
    AnyWindowHandle::from(handle).update(cx, |root, window, cx| {
        let view = root
            .downcast::<SpaceportWindow>()
            .map_err(|_| anyhow!("unexpected root"))?;
        let scene = view.read(cx).ambient_view.clone();
        scene.update(cx, |_, cx| cx.notify());
        let start = Instant::now();
        window.draw(cx).clear(cx);
        let drawn = start.elapsed();
        let start = Instant::now();
        window.render_to_image()?;
        Ok((
            drawn.as_secs_f64() * 1000.,
            start.elapsed().as_secs_f64() * 1000.,
        ))
    })?
}

fn percentile(samples: &mut [f64], p: usize) -> f64 {
    samples.sort_by(f64::total_cmp);
    samples
        .get((samples.len() * p).div_ceil(100).saturating_sub(1))
        .copied()
        .unwrap_or(f64::NAN)
}

async fn measure(handle: WindowHandle<SpaceportWindow>, cx: &mut AsyncApp) -> Result<()> {
    seed(handle, cx)?;
    let timer = cx.background_executor().clone();
    for _ in 0..20 {
        timer.timer(STEP).await;
        tick(handle, cx)?;
    }
    let (viewport, scale, load) = handle.update(cx, |view, window, _| {
        let load = view.ambient_fleet().load();
        (window.viewport_size(), window.scale_factor(), load)
    })?;
    eprintln!("PERF ambient viewport={viewport:?} scale={scale} agents={AGENTS} load={load}");
    let mut samples = vec![(vec![], vec![]); Ambient::ALL.len()];
    for _ in 0..ROUNDS {
        for (ambient, (draw, render)) in Ambient::ALL.iter().zip(&mut samples) {
            handle.update(cx, |view, _, cx| {
                view.config.sidebar_style.ambient = *ambient;
                cx.notify();
            })?;
            for frame in 0..WARMUP + FRAMES {
                timer.timer(STEP).await;
                let (drawn, rendered) = tick(handle, cx)?;
                if frame >= WARMUP {
                    draw.push(drawn);
                    render.push(rendered);
                }
            }
        }
    }
    for (ambient, (draw, render)) in Ambient::ALL.iter().zip(&mut samples) {
        eprintln!(
            "PERF ambient style={ambient:?} draw_p50={:.3} draw_p95={:.3} render_p50={:.3} render_p95={:.3}",
            percentile(draw, 50),
            percentile(draw, 95),
            percentile(render, 50),
            percentile(render, 95),
        );
    }
    capture(handle, cx).await
}

/// Saves the window as each style paints it, a file to a style, in the folder that
/// `HERDR_PERF_AMBIENT_CAPTURE` names. Nothing is saved when it names none.
async fn capture(handle: WindowHandle<SpaceportWindow>, cx: &mut AsyncApp) -> Result<()> {
    let Some(root) = std::env::var_os("HERDR_PERF_AMBIENT_CAPTURE") else {
        return Ok(());
    };
    let root = std::path::PathBuf::from(root);
    anyhow::ensure!(
        root.is_absolute(),
        "the ambient capture folder must be absolute"
    );
    let timer = cx.background_executor().clone();
    for ambient in Ambient::ALL {
        handle.update(cx, |view, _, cx| {
            view.config.sidebar_style.ambient = *ambient;
            cx.notify();
        })?;
        for _ in 0..WARMUP {
            timer.timer(STEP).await;
            tick(handle, cx)?;
        }
        let pixels = handle.update(cx, |_, window, _| window.render_to_image())??;
        let path = root.join(format!("{ambient:?}.png"));
        cx.background_spawn(async move { pixels.save(&path) })
            .await?;
    }
    Ok(())
}

/// Measures every style, prints a line for each and exits.
pub(super) fn start(handle: WindowHandle<SpaceportWindow>, cx: &mut App) {
    cx.spawn(async move |cx| match measure(handle, cx).await {
        Ok(()) => {
            eprintln!("PERF ambient done");
            std::process::exit(0);
        }
        Err(error) => {
            eprintln!("PERF FAIL ambient: {error:#}");
            std::process::exit(1);
        }
    })
    .detach();
}
