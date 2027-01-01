// ABOUTME: Holds one ambient style over a synthetic fleet for native capture.
// ABOUTME: Seeds the crowd, draws frames so the scene measures and animates, then holds it.
//! Opt-in native ambient-style frame, reached only through `--sidebar-test`.
//!
//! This is the running window with one ambient style behind the sidebar and a
//! synthetic fleet on one connected host: no daemon, observer, SSH or shell is
//! contacted, and every pane, name and status is invented. The harness that
//! asks for the frame runs it under its own X server and grabs the window, so
//! the fixture leaves the scene painted and says when: it prints a READY line,
//! keeps drawing through the hold, then prints PASS and exits 0.
//!
//! The capture is fail-closed. A style name the enum does not hold, an agent
//! count or width out of its band, a fleet the scene does not see, a panel
//! with no gap for the figure, or a window that never takes the resize fails
//! the run with a non-zero exit instead of holding an empty frame.
use crate::smoke::*;
use crate::{SpaceportWindow, performance, sidebar, state::ConnectionStatus};
use anyhow::{Context as _, Result, bail, ensure};
use gpui::*;
use spaceport_client::protocol::{AgentStatus, ClientShellSnapshot};
use spaceport_settings::Ambient;
use spaceport_sidebar::{ambient::stage::QUIET_ROOM, metrics::SIDEBAR_WIDTH};
use std::{
    sync::Arc,
    time::{Duration, Instant},
};

/// The agents a run asks for when it names no count.
const DEFAULT_AGENTS: usize = 12;
/// The most agents a run may ask for, so a mistyped count fails rather than
/// presenting an unbounded fleet.
const MAX_AGENTS: usize = 400;
/// The statuses a synthetic fleet cycles through, so every scene sees
/// attention, work, rest and finished rows.
const STATUSES: [AgentStatus; 6] = [
    AgentStatus::Blocked,
    AgentStatus::Working,
    AgentStatus::Working,
    AgentStatus::Working,
    AgentStatus::Idle,
    AgentStatus::Done,
];
/// The sidebar width's band, matching the clamp the sidebar applies.
const MIN_WIDTH: f32 = 160.;
const MAX_WIDTH: f32 = 480.;
/// The window the frame is painted in, as the ambient performance driver uses.
const WINDOW: (f32, f32) = (1640., 1100.);
/// The window size band, so a display too small for `WINDOW` can name one it
/// holds while a mistyped size still fails the run.
const MIN_WINDOW: (f32, f32) = (480., 400.);
const MAX_WINDOW: (f32, f32) = (4096., 4096.);
/// The hold a run gets when it names none, in milliseconds.
const DEFAULT_HOLD_MS: u64 = 3_000;
/// The bound on the hold, so a mistyped value cannot keep the child alive.
const MAX_HOLD_MS: u64 = 60_000;
/// Frames drawn before READY: the first measures the panel, the next draws the
/// figure in the gap, and the rest let the scene's own loop run.
const SETTLE_FRAMES: usize = 10;
/// The wait between the frames the fixture draws.
const FRAME_STEP: Duration = Duration::from_millis(50);
/// How long the fixture waits for the platform to take the window resize.
const RESIZE_WAIT: Duration = Duration::from_secs(10);
/// The clearance `stage::PROTECT` keeps between a figure and a row, mirrored
/// here so the fixture judges the same gap the stage draws in.
const CLEARANCE: f32 = 12.;

#[cfg(test)]
#[path = "smoke_ambient_trim/tests/options.rs"]
mod options_tests;

/// One run's settings, read once before the window is touched.
struct Options {
    style: Ambient,
    agents: usize,
    width: f32,
    window: (f32, f32),
    hold: Duration,
    churn: bool,
}

impl Options {
    /// This run's settings from the environment.
    fn env() -> Result<Self> {
        let style = std::env::var("HERDR_TEST_AMBIENT_TRIM_STYLE").ok();
        let agents = std::env::var("HERDR_TEST_AMBIENT_TRIM_AGENTS").ok();
        let width = std::env::var("HERDR_TEST_AMBIENT_TRIM_WIDTH").ok();
        let window = std::env::var("HERDR_TEST_AMBIENT_TRIM_WINDOW").ok();
        let hold = std::env::var("HERDR_TEST_AMBIENT_TRIM_HOLD_MS").ok();
        let churn = std::env::var_os("HERDR_TEST_AMBIENT_TRIM_CHURN").is_some();
        Self::parse(
            style.as_deref(),
            agents.as_deref(),
            width.as_deref(),
            window.as_deref(),
            hold.as_deref(),
            churn,
        )
    }

    /// The settings the given raw values name, refusing one this fixture
    /// cannot hold on screen.
    fn parse(
        style: Option<&str>,
        agents: Option<&str>,
        width: Option<&str>,
        window: Option<&str>,
        hold: Option<&str>,
        churn: bool,
    ) -> Result<Self> {
        let name = style.context("HERDR_TEST_AMBIENT_TRIM_STYLE must name an ambient style")?;
        let style = Ambient::ALL
            .iter()
            .copied()
            .find(|candidate| format!("{candidate:?}") == name)
            .with_context(|| {
                format!(
                    "HERDR_TEST_AMBIENT_TRIM_STYLE expects a variant name: {}",
                    Ambient::ALL
                        .iter()
                        .map(|candidate| format!("{candidate:?}"))
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            })?;
        if style == Ambient::Off {
            bail!("HERDR_TEST_AMBIENT_TRIM_STYLE expects a style that draws, not Off");
        }
        let agents = match agents {
            Some(value) => value
                .parse::<usize>()
                .with_context(|| format!("HERDR_TEST_AMBIENT_TRIM_AGENTS is not a count: {value}"))?,
            None => DEFAULT_AGENTS,
        };
        ensure!(
            (1..=MAX_AGENTS).contains(&agents),
            "HERDR_TEST_AMBIENT_TRIM_AGENTS expects 1..={MAX_AGENTS}, not {agents}"
        );
        let width = match width {
            Some(value) => value
                .parse::<f32>()
                .with_context(|| format!("HERDR_TEST_AMBIENT_TRIM_WIDTH is not a width: {value}"))?,
            None => SIDEBAR_WIDTH,
        };
        ensure!(
            width.is_finite() && (MIN_WIDTH..=MAX_WIDTH).contains(&width),
            "HERDR_TEST_AMBIENT_TRIM_WIDTH expects {MIN_WIDTH}..={MAX_WIDTH}, not {width}"
        );
        let window = match window {
            Some(value) => parse_window(value)
                .with_context(|| format!("HERDR_TEST_AMBIENT_TRIM_WINDOW is not <width>x<height>: {value}"))?,
            None => WINDOW,
        };
        ensure!(
            (MIN_WINDOW.0..=MAX_WINDOW.0).contains(&window.0)
                && (MIN_WINDOW.1..=MAX_WINDOW.1).contains(&window.1),
            "HERDR_TEST_AMBIENT_TRIM_WINDOW expects {}x{}..={}x{}, not {}x{}",
            MIN_WINDOW.0,
            MIN_WINDOW.1,
            MAX_WINDOW.0,
            MAX_WINDOW.1,
            window.0,
            window.1
        );
        let hold_ms = match hold {
            Some(value) => value
                .parse::<u64>()
                .with_context(|| format!("HERDR_TEST_AMBIENT_TRIM_HOLD_MS is not a duration: {value}"))?,
            None => DEFAULT_HOLD_MS,
        };
        Ok(Self {
            style,
            agents,
            width,
            window,
            hold: Duration::from_millis(hold_ms.min(MAX_HOLD_MS)),
            churn,
        })
    }
}

/// The window a run names, as `<width>x<height>` in pixels, or `None` when
/// the value names no size at all; the band is the caller's to refuse.
fn parse_window(raw: &str) -> Option<(f32, f32)> {
    let (width, height) = raw.split_once('x')?;
    let width = width.trim().parse::<f32>().ok()?;
    let height = height.trim().parse::<f32>().ok()?;
    (width.is_finite() && height.is_finite()).then_some((width, height))
}

/// Entry: seed the window, paint the scene and hold it on screen.
pub(crate) fn start(handle: WindowHandle<SpaceportWindow>, cx: &mut App) {
    cx.spawn(async move |cx| {
        let result = match Options::env() {
            Ok(options) => shoot(handle, &options, cx).await.map(|()| options),
            Err(error) => Err(error),
        };
        match result {
            Ok(options) => conclude(
                "AMBIENT native",
                &format!(
                    "style={:?} agents={} width={}",
                    options.style, options.agents, options.width
                ),
                Ok(()),
            ),
            Err(error) => conclude("AMBIENT native", "", Err(error)),
        }
    })
    .detach();
}

/// Installs the fleet and style, waits for the window size, draws the scene
/// and holds it until the run's hold has passed.
async fn shoot(
    handle: WindowHandle<SpaceportWindow>,
    options: &Options,
    cx: &mut AsyncApp,
) -> Result<()> {
    handle.update(cx, |view, window, cx| install(view, window, options, cx))??;
    let timer = cx.background_executor().clone();
    let target = size(px(options.window.0), px(options.window.1));
    let deadline = Instant::now() + RESIZE_WAIT;
    loop {
        let viewport = handle.update(cx, |_, window, _| window.viewport_size())?;
        if viewport == target {
            break;
        }
        if Instant::now() >= deadline {
            bail!("the window kept its {viewport:?} viewport, not {target:?}");
        }
        timer.timer(Duration::from_millis(20)).await;
    }
    for _ in 0..SETTLE_FRAMES {
        frame(handle, cx)?;
        timer.timer(FRAME_STEP).await;
    }
    verify(handle, cx, options)?;
    eprintln!(
        "AMBIENT native READY style={:?} agents={} width={}",
        options.style, options.agents, options.width
    ); // i18n: data
    let until = Instant::now() + options.hold;
    loop {
        frame(handle, cx)?;
        if Instant::now() >= until {
            break;
        }
        timer.timer(FRAME_STEP).await;
    }
    Ok(())
}

/// Seeds the synthetic fleet, sets the style and the window size.
fn install(
    view: &mut SpaceportWindow,
    window: &mut Window,
    options: &Options,
    cx: &mut Context<SpaceportWindow>,
) -> Result<()> {
    let mut snapshot = sidebar::layout_tests::snapshot(4);
    let agent = snapshot
        .agents
        .first()
        .cloned()
        .context("the fixture snapshot lists no agent to copy")?;
    snapshot.agents = STATUSES
        .iter()
        .cycle()
        .take(options.agents)
        .enumerate()
        .map(|(index, status)| {
            let mut agent = agent.clone();
            agent.pane_id = format!("ambient-p{index}");
            agent.name = Some(format!("Review transcript {index}")); // i18n: data
            agent.agent_status = *status;
            agent.state_change_seq = 0;
            agent
        })
        .collect();
    snapshot.revision = 1;
    if options.churn {
        let now = spaceport_client::agent_idle::now_ms();
        view.live
            .idle_tracker
            .observe(&snapshot, now.saturating_sub(5_000));
        churn(&mut snapshot);
        snapshot.revision += 1;
        view.live
            .idle_tracker
            .observe(&snapshot, now.saturating_sub(1_000));
        churn(&mut snapshot);
        snapshot.revision += 1;
        view.live.idle_tracker.observe(&snapshot, now);
    }
    let revision = snapshot.revision;
    view.live.snapshot = Some(Arc::new(snapshot));
    view.live.status = ConnectionStatus::Connected;
    let mut surface = performance::surface();
    surface.projection_revision = revision;
    surface.surface_revision = revision;
    view.live.surface = Some(Arc::new(surface));
    view.config.sidebar_style.ambient = options.style;
    view.config.show_agents = true;
    view.sidebar_visible = true;
    view.sidebar_width = Some(options.width);
    view.active = true;
    let listed = view.ambient_fleet().agents().len();
    ensure!(
        listed == options.agents,
        "the scene sees {listed} of {} agents",
        options.agents
    );
    ensure!(
        view.ambient_layer_shown(),
        "{:?} draws no ambient layer in the sidebar",
        options.style
    );
    if options.churn {
        let marked = (0..options.agents)
            .filter(|index| {
                view.live
                    .idle_tracker
                    .change(&format!("ambient-p{index}"))
                    .is_some_and(|change| {
                        change
                            .previous
                            .is_some_and(|previous| !previous.across_gap)
                    })
            })
            .count();
        ensure!(marked > 0, "churn left no witnessed state change");
    }
    window.resize(size(px(options.window.0), px(options.window.1)));
    cx.notify();
    Ok(())
}

/// Walks every fourth agent to its next state together, so the fleet has
/// several changes at once.
fn churn(snapshot: &mut ClientShellSnapshot) {
    for (index, agent) in snapshot.agents.iter_mut().enumerate() {
        if index % 4 == 0 {
            agent.agent_status = next_status(agent.agent_status);
            agent.state_change_seq = agent.state_change_seq.saturating_add(1);
        }
    }
}

/// The state a churned agent comes to next.
fn next_status(status: AgentStatus) -> AgentStatus {
    match status {
        AgentStatus::Blocked => AgentStatus::Working,
        AgentStatus::Working => AgentStatus::Done,
        AgentStatus::Done => AgentStatus::Idle,
        AgentStatus::Idle => AgentStatus::Blocked,
        AgentStatus::Unknown => AgentStatus::Working,
    }
}

/// Draws one frame: the scene's own view is notified so the loop advances,
/// and the window paints it.
fn frame(handle: WindowHandle<SpaceportWindow>, cx: &mut AsyncApp) -> Result<()> {
    handle.update(cx, |view, _, cx| {
        view.ambient_view.update(cx, |_, cx| cx.notify());
        cx.notify();
    })?;
    with_root(handle, cx, |_, window, cx| {
        draw(window, cx);
        Ok(())
    })
}

/// Holds the painted frame to the panel and gap it must have drawn in, so a
/// capture that would show the floor alone fails instead.
fn verify(
    handle: WindowHandle<SpaceportWindow>,
    cx: &mut AsyncApp,
    options: &Options,
) -> Result<()> {
    frame(handle, cx)?;
    handle.update(cx, |view, _, _| -> Result<()> {
        let occupied = view
            .ambient_occupancy
            .occupied()
            .context("the ambient layer painted no panel")?;
        ensure!(
            (occupied.width - options.width).abs() < 1.,
            "the ambient panel is {} wide, not {} wide",
            occupied.width,
            options.width
        );
        ensure!(
            !occupied.bands.is_empty(),
            "the sidebar rows reported no occupied bands"
        );
        let room = roomiest_gap(&occupied.bands, occupied.height);
        ensure!(
            room > QUIET_ROOM,
            "the roomiest gap is {room:.0}px, too short for a figure"
        );
        Ok(())
    })??;
    Ok(())
}

/// The roomiest run the reported `bands` leave in a panel `height` tall, each
/// side held clear of the rows as the stage holds it.
fn roomiest_gap(bands: &[(f32, f32)], height: f32) -> f32 {
    let mut last: f32 = 0.;
    let mut best: f32 = 0.;
    for (low, high) in bands.iter().copied().chain([(height, height)]) {
        let clear = if low < height { CLEARANCE } else { 0. };
        let end = (low - clear).clamp(0., height);
        if end >= last {
            best = best.max(end - last);
        }
        last = (high + CLEARANCE).clamp(0., height).max(last);
    }
    best
}
