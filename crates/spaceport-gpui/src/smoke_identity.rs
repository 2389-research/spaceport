// ABOUTME: Draws the session-identity badge in a real window for the native capture harness.
// ABOUTME: A synthetic snapshot and frame only; no daemon, agent or preference is read.
//! Opt-in native session-identity fixture, reached only through `--sidebar-test`.
//!
//! The fixture configures the real `SpaceportWindow` with a synthetic snapshot
//! and one focused agent pane, as `chat::preview` and `window::tests::identity`
//! do, then draws the requested treatment, density, colour mode, motion and
//! theme at a logical window size. Its messages are sample data, like a test's.
//!
//! The display, the scale factor and the grab belong to
//! `scripts/check-identity-native.py`: GPUI on Linux has no in-process render
//! to an image, so the harness captures the X11 window from outside.
//!
//! A precondition that does not hold — an unreadable variable, a window that
//! never reaches the asked size, or a ladder that folded the requested rung —
//! exits non-zero through [`conclude`] rather than saving a wrong frame.

use std::{
    sync::Arc,
    time::{Duration, Instant},
};

use anyhow::{Context as _, Result, bail};
use gpui::{
    AnyWindowHandle, App, AsyncApp, Bounds, Context, Pixels, Size, Window, WindowHandle, px, size,
};
use spaceport_client::protocol::{
    CellData, FrameData, PaneSurfaceFrame, PaneSurfacePane, SurfaceRect,
};
use spaceport_settings::{ColorMode, Motion, SessionIdentity, StartingSize, Tint, Treatment};

use crate::SpaceportWindow;
use crate::identity::display::{Density, Role, Style};
use crate::identity::measure;
use crate::smoke::{conclude, draw};

#[cfg(test)]
#[path = "smoke_identity/tests/options.rs"]
mod options_tests;

/// The focused pane both the snapshot and the frame name.
const PANE: &str = "p0";
/// How long the window has to reach the asked size and draw the badge.
const WAIT: Duration = Duration::from_secs(20);
const DEFAULT_WIDTH: f32 = 1_100.;
const DEFAULT_HEIGHT: f32 = 720.;
const DEFAULT_HOLD_MS: u64 = 3_000;
const MAX_HOLD_MS: u64 = 60_000;

/// What the harness asks this run to draw.
#[derive(Clone, Copy, Debug)]
struct Options {
    color: ColorMode,
    density: StartingSize,
    height: f32,
    hold: Duration,
    light: bool,
    motion: Motion,
    treatment: Treatment,
    width: f32,
}

impl Options {
    fn env() -> Result<Self> {
        let treatment = variable("HERDR_TEST_IDENTITY_TREATMENT");
        let density = variable("HERDR_TEST_IDENTITY_DENSITY");
        let color = variable("HERDR_TEST_IDENTITY_COLOR");
        let motion = variable("HERDR_TEST_IDENTITY_MOTION");
        let theme = variable("HERDR_TEST_IDENTITY_THEME");
        let hold = variable("HERDR_TEST_IDENTITY_HOLD_MS");
        let size = variable("HERDR_TEST_IDENTITY_SIZE");
        Self::parse(
            treatment.as_deref(),
            density.as_deref(),
            color.as_deref(),
            motion.as_deref(),
            theme.as_deref(),
            hold.as_deref(),
            size.as_deref(),
        )
    }

    /// The settings the given raw values name, refusing anything this fixture
    /// cannot draw.
    fn parse(
        treatment: Option<&str>,
        density: Option<&str>,
        color: Option<&str>,
        motion: Option<&str>,
        theme: Option<&str>,
        hold: Option<&str>,
        size: Option<&str>,
    ) -> Result<Self> {
        let treatment = match treatment {
            Some(value) => {
                let id: u8 = value.parse().with_context(|| {
                    format!("HERDR_TEST_IDENTITY_TREATMENT expects a number, not {value:?}")
                })?;
                Treatment::new(id).with_context(|| {
                    format!("HERDR_TEST_IDENTITY_TREATMENT expects 1..=75, not {id}")
                })?
            }
            None => Treatment::CALLSIGN,
        };
        let density = match density {
            None | Some("expanded") => StartingSize::Expanded,
            Some("tab") => StartingSize::Tab,
            Some(other) => {
                bail!("HERDR_TEST_IDENTITY_DENSITY expects expanded or tab, not {other:?}")
            }
        };
        let color = match color {
            None | Some("full") => ColorMode::Full,
            Some("mono") => ColorMode::Monochrome,
            Some("tinted") => ColorMode::Tinted,
            Some(other) => {
                bail!("HERDR_TEST_IDENTITY_COLOR expects full, mono or tinted, not {other:?}")
            }
        };
        let motion = match motion {
            None | Some("still") => Motion::Still,
            Some("system") => Motion::System,
            Some(other) => {
                bail!("HERDR_TEST_IDENTITY_MOTION expects still or system, not {other:?}")
            }
        };
        let light = match theme {
            None | Some("dark") => false,
            Some("light") => true,
            Some(other) => bail!("HERDR_TEST_IDENTITY_THEME expects dark or light, not {other:?}"),
        };
        let hold = match hold {
            Some(value) => Duration::from_millis(
                value
                    .parse::<u64>()
                    .with_context(|| {
                        format!("HERDR_TEST_IDENTITY_HOLD_MS expects milliseconds, not {value:?}")
                    })?
                    .min(MAX_HOLD_MS),
            ),
            None => Duration::from_millis(DEFAULT_HOLD_MS),
        };
        let (width, height) = match size {
            Some(value) => parse_size(value)?,
            None => (DEFAULT_WIDTH, DEFAULT_HEIGHT),
        };
        Ok(Self {
            color,
            density,
            height,
            hold,
            light,
            motion,
            treatment,
            width,
        })
    }

    fn density_name(self) -> &'static str {
        density_name(requested_density(self.density))
    }

    fn color_name(self) -> &'static str {
        match self.color {
            ColorMode::Full => "full",
            ColorMode::Monochrome => "mono",
            ColorMode::Tinted => "tinted",
        }
    }

    fn motion_name(self) -> &'static str {
        match self.motion {
            Motion::Still => "still",
            Motion::System => "system",
        }
    }

    fn theme_name(self) -> &'static str {
        if self.light { "light" } else { "dark" }
    }
}

/// One environment variable's value, with an empty value read as unset.
fn variable(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|value| !value.is_empty())
}

/// A logical window size `WIDTHxHEIGHT`, bounded so a typo fails the run
/// instead of opening a window the private display cannot hold.
fn parse_size(value: &str) -> Result<(f32, f32)> {
    let (width, height) = value
        .split_once('x')
        .with_context(|| format!("HERDR_TEST_IDENTITY_SIZE expects WIDTHxHEIGHT, not {value:?}"))?;
    let parse = |part: &str, axis: &str| -> Result<f32> {
        let pixels: f32 = part.parse().with_context(|| {
            format!("HERDR_TEST_IDENTITY_SIZE {axis} is not a number: {part:?}")
        })?;
        if !pixels.is_finite() || !(320.0..=4096.0).contains(&pixels) {
            bail!("HERDR_TEST_IDENTITY_SIZE {axis} must be 320..=4096 logical pixels, not {pixels}");
        }
        Ok(pixels)
    };
    Ok((parse(width, "width")?, parse(height, "height")?))
}

fn requested_density(starting: StartingSize) -> Density {
    match starting {
        StartingSize::Expanded => Density::Expanded,
        StartingSize::Tab => Density::Tab,
    }
}

fn density_name(density: Density) -> &'static str {
    match density {
        Density::Expanded => "expanded",
        Density::Tab => "tab",
    }
}

/// What the last drawn frame settled at, which the ready check reads.
struct FrameState {
    cells: Bounds<Pixels>,
    drawn: Option<Density>,
    preview: bool,
    ready: bool,
    scale: f32,
    viewport: Size<Pixels>,
}

/// Entry: draw the requested frame, print its ready line, hold it, then the
/// verdict.
pub(crate) fn start(handle: WindowHandle<SpaceportWindow>, cx: &mut App) {
    cx.spawn(async move |cx| {
        let result = match Options::env() {
            Ok(options) => run(handle, options, cx).await,
            Err(error) => Err(error),
        };
        match result {
            Ok(summary) => conclude("IDENTITY native", &summary, Ok(())),
            Err(error) => conclude("IDENTITY native", "", Err(error)),
        }
    })
    .detach();
}

async fn run(
    handle: WindowHandle<SpaceportWindow>,
    options: Options,
    cx: &mut AsyncApp,
) -> Result<String> {
    handle.update(cx, |view, window, cx| install(view, window, cx, &options))??;
    let timer = cx.background_executor().clone();
    let deadline = Instant::now() + WAIT;
    let requested = requested_density(options.density);
    let mut settled = 0;
    let summary = loop {
        timer.timer(Duration::from_millis(100)).await;
        handle.update(cx, |view, window, cx| request_frame(view, window, cx, &options))??;
        AnyWindowHandle::from(handle).update(cx, |_, window, cx| draw(window, cx))?;
        let state = handle.update(cx, |view, window, _| -> Result<FrameState> {
            let viewport = window.viewport_size();
            let sized = (f32::from(viewport.width) - options.width).abs() <= 1.
                && (f32::from(viewport.height) - options.height).abs() <= 1.;
            let cells = view.bounds;
            let preview = view.identity_preview().is_some();
            let fits = preview && rung_fits(view, window, &options)?;
            Ok(FrameState {
                ready: sized && cells.size.width > px(0.) && cells.size.height > px(0.) && fits,
                cells,
                drawn: fits.then_some(requested),
                preview,
                scale: window.scale_factor(),
                viewport,
            })
        })??;
        if state.ready {
            settled += 1;
            if settled >= 3 {
                let summary = config_summary(&options);
                eprintln!("IDENTITY native READY {summary} {}", frame_details(&state, &options));
                break summary;
            }
        } else {
            settled = 0;
        }
        if Instant::now() >= deadline {
            bail!(
                "identity badge did not settle at {}: viewport={}x{} cells={}x{} preview={} drawn={:?} expected={}",
                config_summary(&options),
                f32::from(state.viewport.width),
                f32::from(state.viewport.height),
                f32::from(state.cells.size.width),
                f32::from(state.cells.size.height),
                state.preview,
                state.drawn.map(density_name),
                density_name(requested),
            );
        }
    };
    let hold_until = Instant::now() + options.hold;
    while Instant::now() < hold_until {
        timer.timer(Duration::from_millis(50)).await;
        handle.update(cx, |view, window, cx| request_frame(view, window, cx, &options))??;
        AnyWindowHandle::from(handle).update(cx, |_, window, cx| draw(window, cx))?;
    }
    Ok(summary)
}

fn config_summary(options: &Options) -> String {
    format!(
        "treatment={} density={} color={} motion={} theme={}",
        options.treatment.id(),
        options.density_name(),
        options.color_name(),
        options.motion_name(),
        options.theme_name(),
    )
}

fn frame_details(state: &FrameState, options: &Options) -> String {
    format!(
        "scale={} size={}x{} viewport={}x{} cells={}x{} drawn={} hold_ms={}",
        state.scale,
        options.width,
        options.height,
        f32::from(state.viewport.width),
        f32::from(state.viewport.height),
        f32::from(state.cells.size.width),
        f32::from(state.cells.size.height),
        state.drawn.map(density_name).unwrap_or("none"),
        options.hold.as_millis(),
    )
}

/// Whether the requested rung fits the pane the way the window's own ladder
/// decides, with the same shaped text, usable room and corner obstacles, so a
/// frame the ladder would fold to the tab fails instead of being captured.
fn rung_fits(view: &SpaceportWindow, window: &Window, options: &Options) -> Result<bool> {
    let Some(preview) = view.identity_preview() else {
        return Ok(false);
    };
    let style = Style::of(options.treatment);
    let mut plate = style.metrics(Density::Expanded);
    plate.height = measure::expanded_height(style, view.config.ui.size);
    let band = measure::corner_band(preview.usable.right, preview.usable.top, plate);
    let obstacles: Vec<measure::Rect> = preview
        .reserved
        .iter()
        .copied()
        .filter(|rect| {
            rect.left < band.right
                && band.left < rect.right
                && rect.top < band.bottom
                && band.top < rect.bottom
        })
        .collect();
    let advance = |role: Role, text: &str, at: f32| {
        crate::window::identity::shaped(window, &view.config, role, text, at)
    };
    let request = requested_density(options.density);
    let placement = measure::fit(
        &preview.commit,
        &measure::Inputs {
            advance: &advance,
            obstacles: &obstacles,
            rtl: crate::direction::is_rtl(),
            start: request,
            text_size: view.config.ui.size,
            usable: preview.usable,
        },
        request,
    );
    Ok(placement.is_some())
}

/// Asks the window for the harness's logical size and rebuilds the synthetic
/// frame to the cells the terminal area now holds, as a daemon resize would.
fn request_frame(
    view: &mut SpaceportWindow,
    window: &mut Window,
    cx: &mut Context<SpaceportWindow>,
    options: &Options,
) -> Result<()> {
    let viewport = window.viewport_size();
    if (f32::from(viewport.width) - options.width).abs() > 1.
        || (f32::from(viewport.height) - options.height).abs() > 1.
    {
        window.resize(size(px(options.width), px(options.height)));
    }
    fit_surface(view)?;
    cx.notify();
    Ok(())
}

fn install(
    view: &mut SpaceportWindow,
    window: &mut Window,
    cx: &mut Context<SpaceportWindow>,
    options: &Options,
) -> Result<()> {
    install_identity(
        view,
        window,
        cx,
        SessionIdentity {
            color_mode: options.color,
            enabled: true,
            motion: options.motion,
            starting_size: options.density,
            tint: Tint::Theme,
            treatment: options.treatment,
        },
        options.light,
        (options.width, options.height),
    )
}

/// Installs the fixture's one state: a connected local daemon, one focused
/// agent pane with its synthetic surface, the identity badge on for the
/// treatment asked for and the theme asked for, at the size asked for. The
/// badge capture and the Settings capture both start from it.
pub(crate) fn install_identity(
    view: &mut SpaceportWindow,
    window: &mut Window,
    cx: &mut Context<SpaceportWindow>,
    identity: SessionIdentity,
    light: bool,
    (width, height): (f32, f32),
) -> Result<()> {
    view.config.session_identity = identity;
    view.theme = if light {
        view.config.theme_named("Catppuccin Latte", true)? // i18n: data
    } else {
        crate::config::Theme::default()
    };
    view.theme_light = light;
    view.config.sidebar_style.activity_bar = false;
    view.sidebar_width = Some(220.);
    let mut snapshot = crate::sidebar::layout_tests::snapshot(1);
    snapshot.focused_workspace_id = Some("w0".into());
    snapshot.focused_tab_id = Some("t0".into());
    snapshot.focused_pane_id = Some(PANE.into());
    view.live.snapshot = Some(Arc::new(snapshot));
    view.live.status = crate::state::ConnectionStatus::Connected;
    view.live.local_daemon_peer = true;
    view.live
        .activation
        .transition(crate::state::activation::Transition::Reset(None));
    view.live.supports_surface = true;
    *view.endpoints[0].live_mut() = view.live.clone();
    view.active = true;
    window.resize(size(px(width), px(height)));
    fit_surface(view)?;
    cx.notify();
    Ok(())
}

/// Rebuilds the synthetic frame to the terminal cells the window holds now,
/// so the focused pane's identity a Settings preview reads stays in step.
pub(crate) fn refit(view: &mut SpaceportWindow) -> Result<()> {
    fit_surface(view)
}

/// Rebuilds the synthetic frame to fill the terminal area's cells at the
/// window's current size, keeping the snapshot's boot and revision so the
/// presented frame proves the focused pane's owner.
fn fit_surface(view: &mut SpaceportWindow) -> Result<()> {
    let snapshot = view
        .live
        .snapshot
        .as_ref()
        .context("the identity fixture has no snapshot")?;
    let (boot_id, revision) = (snapshot.boot_id.clone(), snapshot.revision);
    let columns =
        (f32::from(view.bounds.size.width) / view.cell_width.max(1.)).clamp(1., 400.) as u16;
    let rows = (f32::from(view.bounds.size.height) / view.config.terminal.line_height().max(1.))
        .clamp(1., 200.) as u16;
    let current = view.live.surface.as_deref();
    if current.is_some_and(|surface| {
        surface.boot_id == boot_id
            && surface.projection_revision == revision
            && surface.frame.width == columns
            && surface.frame.height == rows
    }) {
        return Ok(());
    }
    view.live.surface = Some(Arc::new(surface(&boot_id, revision, columns, rows)));
    Ok(())
}

/// One focused pane filling a `columns` × `rows` frame.
fn surface(boot_id: &str, revision: u64, columns: u16, rows: u16) -> PaneSurfaceFrame {
    let rect = SurfaceRect {
        x: 0,
        y: 0,
        width: columns,
        height: rows,
    };
    let cell = CellData {
        symbol: " ".into(),
        fg: 0,
        bg: 0,
        modifier: 0,
        skip: false,
        hyperlink: None,
    };
    PaneSurfaceFrame {
        boot_id: boot_id.to_owned(),
        projection_revision: revision,
        surface_revision: 1,
        frame: FrameData {
            width: columns,
            height: rows,
            cells: vec![cell; usize::from(columns) * usize::from(rows)],
            cursor: None,
            hyperlinks: vec![],
            graphics: vec![],
        },
        panes: vec![PaneSurfacePane {
            pane_id: PANE.into(),
            content_revision: 1,
            rect,
            inner_rect: rect,
            scrollbar_rect: None,
            scroll: None,
            focused: true,
            mouse_reporting: false,
            sgr_pixel_mouse: false,
            alternate_screen_active: false,
            pixel_width: 0,
            pixel_height: 0,
        }],
        splits: vec![],
        popup: None,
        graphics: Default::default(),
    }
}
