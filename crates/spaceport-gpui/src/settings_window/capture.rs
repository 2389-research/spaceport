// ABOUTME: Draws the real Settings window on the Session Identity page for the native capture harness.
// ABOUTME: The page, the picker and the preview are the app's; only the launch state is a fixture.
//! Opt-in native Settings fixture, reached only through `--sidebar-test`.
//!
//! Installs a synthetic focused pane in the main window so the Settings window
//! has a source to read, opens Settings on the Session Identity page and holds
//! it while `scripts/check-session-identity-native.py` captures the window. The
//! treatment and theme are the sandbox's own `config.toml`, read through the
//! same load the page uses: the fixture writes no file and dials nothing.
//!
//! A precondition that does not hold — an unreadable variable, a treatment
//! this build does not draw, a page that never shows the asked treatment and
//! theme, a load error in its footer, or a window that does not reach the
//! Settings size — exits non-zero through [`conclude`] rather than leaving a
//! wrong frame to be captured. READY waits for [`SETTLE_TICKS`] ready ticks
//! because the app rewrites its config once at startup and the page's watch
//! reloads with it; the hold fails the run if the page leaves that state.

use std::time::{Duration, Instant};

use anyhow::{Context as _, Result, bail};
use gpui::{AnyWindowHandle, App, AsyncApp, WindowHandle};
use spaceport_settings::{SessionIdentity, Treatment};

use super::{Section, SettingsWindow, open_settings};
use crate::SpaceportWindow;
use crate::identity::display::Style;
use crate::smoke::{conclude, draw, install_identity, refit};

#[cfg(test)]
#[path = "capture/tests/options.rs"]
mod options_tests;

/// How long the Settings window has to show the asked page and treatment.
const WAIT: Duration = Duration::from_secs(20);
/// Ticks the window must stay ready before READY prints. The app rewrites its
/// config once on startup, and the page's watch reloads with it, so the page
/// has to be seen settled for longer than one load may take.
const SETTLE_TICKS: u32 = 20;
const DEFAULT_HOLD_MS: u64 = 3_000;
const MAX_HOLD_MS: u64 = 60_000;
/// The main window's logical size; unlike the Settings window's so the two
/// never answer for one another when an X11 window is looked up by its size.
const MAIN_WIDTH: f32 = 1_100.;
const MAIN_HEIGHT: f32 = 720.;
/// The Settings window's own logical size, the bounds it is opened at.
const WIDTH: f32 = 960.;
const HEIGHT: f32 = 780.;

/// What the harness asks this run to show.
#[derive(Clone, Debug)]
struct Options {
    hold: Duration,
    light: bool,
    theme: String,
    treatment: Treatment,
}

impl Options {
    fn env() -> Result<Self> {
        Self::parse(
            variable("HERDR_TEST_SETTINGS_IDENTITY_TREATMENT").as_deref(),
            variable("HERDR_TEST_SETTINGS_IDENTITY_THEME").as_deref(),
            variable("HERDR_TEST_SETTINGS_IDENTITY_THEME_NAME").as_deref(),
            variable("HERDR_TEST_SETTINGS_IDENTITY_HOLD_MS").as_deref(),
        )
    }

    /// Parses the four variables from explicit values, so a test names exactly
    /// what a run asked for.
    fn parse(
        treatment: Option<&str>,
        theme: Option<&str>,
        theme_name: Option<&str>,
        hold: Option<&str>,
    ) -> Result<Self> {
        let treatment =
            treatment.with_context(|| "HERDR_TEST_SETTINGS_IDENTITY_TREATMENT is not set")?;
        let id: u8 = treatment
            .parse()
            .ok()
            .filter(|id| (Treatment::MIN..=Treatment::MAX).contains(id))
            .with_context(|| {
                format!(
                    "HERDR_TEST_SETTINGS_IDENTITY_TREATMENT expects {}..={}, not {treatment:?}",
                    Treatment::MIN,
                    Treatment::MAX
                )
            })?;
        let treatment = Treatment::new(id)
            .filter(|treatment| draws(*treatment))
            .with_context(|| format!("treatment {id} is not one this build draws"))?;
        let theme = theme.with_context(|| "HERDR_TEST_SETTINGS_IDENTITY_THEME is not set")?;
        let light = match theme {
            "dark" | "light" => theme == "light",
            other => {
                bail!("HERDR_TEST_SETTINGS_IDENTITY_THEME expects dark or light, not {other:?}")
            }
        };
        let theme = theme_name
            .filter(|name| !name.is_empty())
            .with_context(|| "HERDR_TEST_SETTINGS_IDENTITY_THEME_NAME is not set")?
            .to_owned();
        let hold = match hold {
            None => Duration::from_millis(DEFAULT_HOLD_MS),
            Some(value) => Duration::from_millis(
                value
                    .parse::<u64>()
                    .ok()
                    .filter(|millis| *millis <= MAX_HOLD_MS)
                    .with_context(|| {
                        format!(
                            "HERDR_TEST_SETTINGS_IDENTITY_HOLD_MS expects 0..={MAX_HOLD_MS}, not {value:?}"
                        )
                    })?,
            ),
        };
        Ok(Self {
            hold,
            light,
            theme,
            treatment,
        })
    }

    /// The identity the sandbox's config names: the badge on for the treatment
    /// asked for, every other value the shipped default.
    fn identity(&self) -> SessionIdentity {
        SessionIdentity {
            enabled: true,
            treatment: self.treatment,
            ..SessionIdentity::default()
        }
    }

    /// The mode the READY line names; the theme's name is checked against the
    /// loaded config instead, because a name carries a space.
    fn mode(&self) -> &'static str {
        if self.light { "light" } else { "dark" }
    }

    fn summary(&self) -> String {
        format!(
            "treatment={} theme={} size={}x{}",
            self.treatment.id(),
            self.mode(),
            WIDTH,
            HEIGHT
        )
    }
}

fn variable(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|value| !value.is_empty())
}

/// Whether this build draws `treatment` itself, rather than Callsign for a
/// treatment it can name but does not have (PRD EN-03): only a drawn
/// treatment can be captured.
fn draws(treatment: Treatment) -> bool {
    treatment == Treatment::CALLSIGN || Style::of(treatment) != Style::Callsign
}

/// What the last tick of the Settings window showed, which the ready check
/// reads: the page, the loaded treatment and theme, the size it drew at,
/// whether its load had settled and whether its footer was clean, so the frame
/// shows what is saved and no load error.
#[derive(Clone, Copy, Debug)]
struct Shot {
    clean: bool,
    height: f32,
    idle: bool,
    preview: bool,
    section: bool,
    theme: bool,
    treatment: bool,
    width: f32,
}

impl Shot {
    fn ready(self) -> bool {
        let sized = (self.width - WIDTH).abs() <= 1. && (self.height - HEIGHT).abs() <= 1.;
        sized
            && self.section
            && self.theme
            && self.treatment
            && self.preview
            && self.idle
            && self.clean
    }
}

/// Entry: open the Settings window on the Session Identity page, print its
/// ready line, hold it, then the verdict.
pub(crate) fn start(handle: WindowHandle<SpaceportWindow>, cx: &mut App) {
    cx.spawn(async move |cx| {
        let result = match Options::env() {
            Ok(options) => shoot(handle, &options, cx)
                .await
                .map(|()| options.summary()),
            Err(error) => Err(error),
        };
        match result {
            Ok(summary) => conclude("SETTINGS IDENTITY native", &summary, Ok(())),
            Err(error) => conclude("SETTINGS IDENTITY native", "", Err(error)),
        }
    })
    .detach();
}

/// Puts the Session Identity page in front once the window holds the model.
fn show_identity(
    view: &mut SettingsWindow,
    window: &mut gpui::Window,
    cx: &mut gpui::Context<SettingsWindow>,
) {
    view.select_section(Section::SessionIdentity, window, cx);
}

async fn shoot(
    handle: WindowHandle<SpaceportWindow>,
    options: &Options,
    cx: &mut AsyncApp,
) -> Result<()> {
    handle.update(cx, |view, window, cx| {
        install_identity(
            view,
            window,
            cx,
            options.identity(),
            options.light,
            (MAIN_WIDTH, MAIN_HEIGHT),
        )
    })??;
    let weak = handle.update(cx, |_, _, cx| cx.entity().downgrade())?;
    cx.update(|cx| open_settings(weak, Some(show_identity), cx));
    let timer = cx.background_executor().clone();
    let deadline = Instant::now() + WAIT;
    let mut settled = 0;
    loop {
        timer.timer(Duration::from_millis(100)).await;
        redraw_source(handle, cx)?;
        let shot = settings_shot(cx, options)?;
        match shot {
            Some(shot) if shot.ready() => {
                settled += 1;
                if settled >= SETTLE_TICKS {
                    eprintln!("SETTINGS IDENTITY native READY {}", options.summary());
                    break;
                }
            }
            _ => settled = 0,
        }
        if Instant::now() >= deadline {
            bail!(
                "the Session Identity page did not settle at {}: {shot:?}",
                options.summary()
            );
        }
    }
    let hold_until = Instant::now() + options.hold;
    while Instant::now() < hold_until {
        timer.timer(Duration::from_millis(50)).await;
        redraw_source(handle, cx)?;
        // The window is captured during this hold, so a tick that no longer
        // shows the ready page fails the run instead of passing for a frame.
        if let Some(shot) = settings_shot(cx, options)?
            && !shot.ready()
        {
            bail!("the Session Identity page left its ready state: {shot:?}");
        }
    }
    Ok(())
}

/// Keeps the source window's synthetic frame in step with its cells and marks
/// it for a repaint, so the preview a Settings page reads never goes stale.
fn redraw_source(handle: WindowHandle<SpaceportWindow>, cx: &mut AsyncApp) -> Result<()> {
    handle.update(cx, |view, _, cx| {
        refit(view)?;
        cx.notify();
        Ok::<_, anyhow::Error>(())
    })??;
    Ok(())
}

/// Draws the Settings window once it exists and reports what it shows.
fn settings_shot(cx: &mut AsyncApp, options: &Options) -> Result<Option<Shot>> {
    let Some(settings) = cx.update(|cx| {
        cx.windows()
            .into_iter()
            .find_map(|window| window.downcast::<SettingsWindow>())
    }) else {
        return Ok(None);
    };
    AnyWindowHandle::from(settings).update(cx, |_, window, cx| draw(window, cx))?;
    let shot = settings.update(cx, |view, window, _| {
        // The page draws the draft, which starts from the loaded file; the
        // preview falls back to its sample when the plate does not fit the
        // focused pane, so both are what the frame has to show.
        let shown = view.session_identity.shown();
        Shot {
            clean: view.error.is_none(),
            height: f32::from(window.viewport_size().height),
            idle: !view.busy(),
            preview: view.preview_draws(window, &shown),
            section: view.section == Section::SessionIdentity,
            theme: view.config.theme == options.theme,
            treatment: shown.treatment == options.treatment,
            width: f32::from(window.viewport_size().width),
        }
    })?;
    Ok(Some(shot))
}
