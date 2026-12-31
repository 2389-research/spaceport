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
    if std::env::var_os("HERDR_PERF_AMBIENT_THROW").is_some() {
        return throw(handle, cx).await;
    }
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
    capture(handle, cx).await?;
    throw(handle, cx).await
}

/// The styles a hand can throw.
const THROWN: [Ambient; 3] = [Ambient::Flashover, Ambient::Xenotype, Ambient::Garden];

/// Sends the window one pointer event, as the platform would.
fn point_at(
    handle: WindowHandle<SpaceportWindow>,
    event: PlatformInput,
    cx: &mut AsyncApp,
) -> Result<()> {
    AnyWindowHandle::from(handle).update(cx, |_, window, cx| {
        window.dispatch_event(event, cx);
    })
}

/// Flicks the gap at `from` to the right through the window's own pointer events,
/// drawing a tick between each.
async fn flick(
    handle: WindowHandle<SpaceportWindow>,
    from: Point<Pixels>,
    cx: &mut AsyncApp,
) -> Result<()> {
    let timer = cx.background_executor().clone();
    let button = MouseButton::Left;
    let press = MouseDownEvent {
        button,
        position: from,
        click_count: 1,
        ..Default::default()
    };
    point_at(handle, PlatformInput::MouseDown(press), cx)?;
    let mut position = from;
    for _ in 0..8 {
        position.x += px(18.);
        let drag = MouseMoveEvent {
            position,
            pressed_button: Some(button),
            ..Default::default()
        };
        point_at(handle, PlatformInput::MouseMove(drag), cx)?;
        timer.timer(STEP).await;
        tick(handle, cx)?;
    }
    let release = MouseUpEvent {
        button,
        position,
        click_count: 1,
        ..Default::default()
    };
    point_at(handle, PlatformInput::MouseUp(release), cx)
}

/// Throws each style that can be thrown, prints what its ticks cost before and
/// after, and saves the window before, at speed and just after it was caught.
async fn throw(handle: WindowHandle<SpaceportWindow>, cx: &mut AsyncApp) -> Result<()> {
    const TICKS: usize = 60;
    let timer = cx.background_executor().clone();
    for ambient in THROWN {
        handle.update(cx, |view, _, cx| {
            view.config.sidebar_style.ambient = ambient;
            cx.notify();
        })?;
        for _ in 0..WARMUP {
            timer.timer(STEP).await;
            tick(handle, cx)?;
        }
        // The middle of the roomiest run the rows leave. The panel ends where the
        // window does.
        let from = handle.update(cx, |view, window, _| {
            let seen = view
                .ambient_occupancy
                .occupied()
                .context("no panel was measured")?;
            let mut top = 0.;
            let mut gap = (0., 0.);
            for (from, to) in seen
                .bands
                .iter()
                .copied()
                .chain([(seen.height, seen.height)])
            {
                if from - top > gap.1 - gap.0 {
                    gap = (top, from);
                }
                top = to;
            }
            let panel = f32::from(window.viewport_size().height) - seen.height;
            // Above the middle, so the axis tips too.
            Ok::<_, anyhow::Error>(point(px(90.), px(panel + 0.7 * gap.0 + 0.3 * gap.1)))
        })??;
        let mut costs = [vec![], vec![]];
        let spent = async |costs: &mut Vec<f64>, cx: &mut AsyncApp| -> Result<()> {
            for _ in 0..TICKS {
                timer.timer(STEP).await;
                costs.push(tick(handle, cx)?.0);
            }
            Ok(())
        };
        spent(&mut costs[0], cx).await?;
        save(handle, &format!("throw-{ambient:?}-before"), cx).await?;
        for _ in 0..3 {
            flick(handle, from, cx).await?;
        }
        let thrown = handle.update(cx, |view, _, cx| {
            let momentum = view.ambient_view.read(cx).thrown();
            momentum.is_some_and(|momentum| !momentum.at_rest())
        })?;
        anyhow::ensure!(thrown, "the pointer did not throw {ambient:?} at {from:?}");
        save(handle, &format!("throw-{ambient:?}-thrown"), cx).await?;
        spent(&mut costs[1], cx).await?;
        // It has coasted through the ticks above, and only a turning figure is caught.
        flick(handle, from, cx).await?;
        let speed = handle.update(cx, |view, _, cx| {
            let momentum = view.ambient_view.read(cx).thrown();
            momentum.map(|momentum| momentum.whirl().speed)
        })?;
        let catch = MouseDownEvent {
            button: MouseButton::Left,
            position: from,
            click_count: 1,
            ..Default::default()
        };
        point_at(handle, PlatformInput::MouseDown(catch), cx)?;
        for _ in 0..12 {
            timer.timer(STEP).await;
            tick(handle, cx)?;
        }
        save(handle, &format!("throw-{ambient:?}-caught"), cx).await?;
        let release = MouseUpEvent {
            button: MouseButton::Left,
            position: from,
            click_count: 1,
            ..Default::default()
        };
        point_at(handle, PlatformInput::MouseUp(release), cx)?;
        if ambient != Ambient::Garden {
            let page = handle.update(cx, |view, _, _| view.menu.page)?;
            anyhow::ensure!(
                page.is_none(),
                "catching {ambient:?} at {speed:?} rad/s opened {page:?}"
            );
        }
        handle.update(cx, |view, window, cx| view.dismiss_menu(window, cx))?;
        let [still, thrown] = &mut costs;
        eprintln!(
            "PERF ambient throw={ambient:?} caught_at={speed:?} still_p50={:.3} still_p95={:.3} thrown_p50={:.3} thrown_p95={:.3}",
            percentile(still, 50),
            percentile(still, 95),
            percentile(thrown, 50),
            percentile(thrown, 95),
        );
    }
    Ok(())
}

/// Saves the window as it stands to `name`.png in the folder that
/// `HERDR_PERF_AMBIENT_CAPTURE` names. Nothing is saved when it names none.
async fn save(handle: WindowHandle<SpaceportWindow>, name: &str, cx: &mut AsyncApp) -> Result<()> {
    let Some(root) = std::env::var_os("HERDR_PERF_AMBIENT_CAPTURE") else {
        return Ok(());
    };
    let root = std::path::PathBuf::from(root);
    anyhow::ensure!(
        root.is_absolute(),
        "the ambient capture folder must be absolute"
    );
    let pixels = handle.update(cx, |_, window, _| window.render_to_image())??;
    let path = root.join(format!("{name}.png"));
    cx.background_spawn(async move { pixels.save(&path) })
        .await?;
    Ok(())
}

/// Saves the window as each style paints it, a file to a style.
async fn capture(handle: WindowHandle<SpaceportWindow>, cx: &mut AsyncApp) -> Result<()> {
    if std::env::var_os("HERDR_PERF_AMBIENT_CAPTURE").is_none() {
        return Ok(());
    }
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
        save(handle, &format!("{ambient:?}"), cx).await?;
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
