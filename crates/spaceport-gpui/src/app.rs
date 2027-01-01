// ABOUTME: Starts Spaceport and opens windows for exact runtime targets.
// ABOUTME: Freezes the Core gate before installing shared app state.
//! Process bootstrap and window opening. CLI parsing and helper modes
//! run before GPUI starts, so an invalid option or `--build-info` exits without
//! ever creating a window.
// i18n: migrated

use crate::i18n::{Localize, fl};
use crate::{
    APP_VERSION, Hide, HideOthers, Quit, ShowAll, ShowLogs, SpaceportWindow, WINDOW_TITLE,
    app_icon, bind_keys, browser::CoreGroupKey, cli, config::Config, core_terminals::Start,
    diagnostics, log_window, menus, titlebar,
};
#[cfg(feature = "integration-test")]
use crate::{performance, smoke};
use anyhow::Result;
use gpui::{prelude::*, *};
use spaceport_client::ConnectTarget;
use spaceport_keymap::Keymap;
use spaceport_settings::{Appearance, ThemeSides};

/// How a window was opened: on a legacy host, or on the Core group it shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum WindowLaunch {
    Legacy(ConnectTarget),
    /// Opened for a Core group now, such as by another window or an agent.
    Core(CoreGroupKey),
    /// Opened for the Core group a launch restored, which opens a window on
    /// `fallback` — the launch target — once a document shows the group is
    /// gone, as a launch with no saved group would have.
    RestoredCore {
        key: CoreGroupKey,
        fallback: ConnectTarget,
    },
}

impl WindowLaunch {
    /// The Core group the window must end up showing, for a launch that opens
    /// one.
    fn core_group(&self) -> Option<&CoreGroupKey> {
        match self {
            Self::Legacy(_) => None,
            Self::Core(key) | Self::RestoredCore { key, .. } => Some(key),
        }
    }
}

impl From<ConnectTarget> for WindowLaunch {
    fn from(target: ConnectTarget) -> Self {
        Self::Legacy(target)
    }
}

/// The first frame must not use default density while disk settings load.
/// Load before the UI event loop; later windows reuse the last validated pair.
#[derive(Clone, Default)]
pub(crate) struct InitialAppearance {
    /// What went wrong reading the user's settings; the defaults are drawn
    /// instead, and the sentence says so.
    pub error: Option<String>,
    /// The keymap `shown.config` was resolved into when it loaded, so a
    /// window's keys and its settings never disagree.
    pub keymap: Keymap,
    /// Whether `shown` is the user's own settings. False when a failed read
    /// drew the defaults instead, which name no other theme side to resolve.
    pub loaded: bool,
    /// The config and theme every window draws with.
    pub shown: Appearance,
}

impl Global for InitialAppearance {}

/// The settings a launch reads, and what went wrong resolving their keymap.
pub(crate) struct LoadedSettings {
    config: Config,
    /// `Some` when only the keymap could not be used: the settings are the
    /// user's, the keys are the defaults, and the sentence says so.
    keymap_error: Option<String>,
    keymap: Keymap,
}

/// First-frame settings and the keymap they resolve into.
fn load_startup_settings() -> crate::Result<LoadedSettings> {
    let mut config = Config::load_startup()?;
    let (keymap, keymap_error) = resolve_startup_keymap(&mut config);
    Ok(LoadedSettings {
        config,
        keymap_error,
        keymap,
    })
}

/// The keymap `config` resolves into. A `[keybindings]` table the keymap
/// refuses costs only the overrides: the theme and every other setting still
/// load, the catalog and Herdr's own keys apply, and the sentence says so.
fn resolve_startup_keymap(config: &mut Config) -> (Keymap, Option<String>) {
    let error = match crate::config::keymap(config) {
        Ok(keymap) => return (keymap, None),
        Err(error) => error,
    };
    config.keybinding_overrides.clear();
    (
        crate::config::keymap(config).unwrap_or_default(),
        Some(fl!("app-load-config-failed", error = error.to_string())),
    )
}

impl InitialAppearance {
    /// The defaults, with the sentence a failed read or theme shows instead.
    fn unloaded(error: impl Localize) -> Self {
        Self {
            error: Some(fl!("app-load-config-failed", error = error.localize())),
            ..Self::default()
        }
    }

    fn load(load: impl FnOnce() -> crate::Result<LoadedSettings>, light: bool) -> Self {
        let loaded = match load() {
            Ok(loaded) => loaded,
            Err(error) => return Self::unloaded(error),
        };
        let shown = match Appearance::of(loaded.config, light) {
            Ok(shown) => shown,
            Err(error) => return Self::unloaded(error),
        };
        Self {
            error: loaded.keymap_error,
            keymap: loaded.keymap,
            loaded: true,
            shown,
        }
    }
}

/// Whether the system appearance is light, which picks the side of a
/// `light:…,dark:…` theme and Herdr's light palette.
pub(crate) fn light_appearance(cx: &App) -> bool {
    matches!(
        cx.window_appearance(),
        WindowAppearance::Light | WindowAppearance::VibrantLight
    )
}

/// Startup reads settings before the event loop, when the system appearance
/// is not yet known, so a theme that follows it has both sides resolved and
/// the first frame picks one without any disk work on the UI thread.
#[derive(Default)]
struct StartupAppearance {
    /// The sentence a failed read shows in place of the user's settings.
    error: Option<String>,
    /// The keymap the config resolved into, carried to the first window.
    keymap: Keymap,
    /// Whether these are the user's settings rather than the defaults a failed
    /// read drew, which name no other theme side to resolve.
    loaded: bool,
    /// Both sides of the theme the settings named.
    sides: ThemeSides,
}

impl StartupAppearance {
    fn load(load: impl FnOnce() -> crate::Result<LoadedSettings>) -> Self {
        let InitialAppearance {
            error,
            keymap,
            loaded,
            shown,
        } = InitialAppearance::load(load, false);
        let sides = if loaded {
            let (sides, light_error) = ThemeSides::of(shown);
            if let Some(error) = light_error {
                tracing::warn!(%error, "Could not load the light theme");
            }
            sides
        } else {
            // The defaults are drawn instead, and they name no other side to
            // resolve: nothing the user saved failed to load twice.
            ThemeSides::default()
        };
        Self {
            error,
            keymap,
            loaded,
            sides,
        }
    }

    fn select(self, light: bool) -> InitialAppearance {
        InitialAppearance {
            error: self.error,
            keymap: self.keymap,
            loaded: self.loaded,
            shown: self.sides.select(light),
        }
    }
}

/// Opens one main window onto `target`. Every window is an independent client
/// of that daemon: its own connection, surface lease, and workspace focus.
///
/// GPUI builds the window on the next foreground turn, so the handle arrives
/// through the task rather than from the call.
pub(crate) fn open_window(
    target: ConnectTarget,
    cx: &mut App,
    #[cfg(feature = "integration-test")] fixture: bool,
) -> Task<Result<WindowHandle<SpaceportWindow>>> {
    open_window_placed(
        WindowLaunch::Legacy(target),
        None,
        cx,
        #[cfg(feature = "integration-test")]
        fixture,
    )
}

/// Where a window opens and the display its bounds refer to.
pub(crate) type Placement = (Bounds<Pixels>, Option<DisplayId>);

/// Opens a main window at `placement`, or where the next one goes.
fn open_window_placed(
    launch: WindowLaunch,
    placement: Option<Placement>,
    cx: &mut App,
    #[cfg(feature = "integration-test")] fixture: bool,
) -> Task<Result<WindowHandle<SpaceportWindow>>> {
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    if crate::menu::devices::RexDevices::reserves_window(cx)
        && cx
            .windows()
            .iter()
            .any(|w| w.downcast::<SpaceportWindow>().is_some())
    {
        return Task::ready(Err(anyhow::anyhow!("Rex preview already open")));
    }
    let core_group = launch.core_group().cloned();
    // Only a handoff into a group now closes its window when the group turned
    // out gone while the window opened; a restored window keeps it, and falls
    // back to its launch target from its own tick.
    let handoff = matches!(launch, WindowLaunch::Core(_))
        .then(|| core_group.clone())
        .flatten();
    if core_group.is_some() && !crate::core_feature::enabled(cx) {
        return Task::ready(Err(anyhow::anyhow!(
            "{}",
            crate::core_feature::disabled_message()
        )));
    }
    if let Some(key) = core_group.as_ref()
        && crate::core_terminals::core_group_gone(key, cx)
    {
        return Task::ready(Err(anyhow::anyhow!(
            "Selected Core group is no longer available"
        )));
    }
    let (bounds, display_id) = placement.unwrap_or_else(|| {
        // Cascade rather than stack windows exactly, so a new one is visible at once.
        let existing = cx
            .windows()
            .iter()
            .filter(|handle| handle.downcast::<SpaceportWindow>().is_some())
            .count();
        let step = px(28. * existing.min(6) as f32);
        let mut bounds = Bounds::centered(None, size(px(1200.), px(780.)), cx);
        bounds.origin += point(step, step);
        crate::window_state::WindowState::placement(bounds, cx)
    });
    let opening = cx.open_window(
        main_window_options(
            bounds,
            display_id,
            #[cfg(feature = "integration-test")]
            fixture,
        ),
        move |window, cx| {
            crate::taskbar::mark(window, cx);
            cx.new(|cx| {
                let view = SpaceportWindow::new(
                    launch,
                    window,
                    cx,
                    #[cfg(feature = "integration-test")]
                    fixture,
                );
                crate::window_state::WindowState::observe(
                    window,
                    view.window_target(),
                    SpaceportWindow::window_target,
                    cx,
                );
                view
            })
        },
    );
    cx.spawn(async move |cx| {
        let handle = opening.await?;
        // A handoff into a group that is gone closes its own window rather
        // than leaving an empty one behind.
        if let Some(key) = handoff
            && !handle.read_with(&*cx, |view, _| view.selected_core_group() == Some(&key))?
        {
            let _ = handle.update(cx, |_, window, _| window.remove_window());
            anyhow::bail!("Selected Core group is no longer available");
        }
        Ok(handle)
    })
}

fn main_window_options(
    bounds: Bounds<Pixels>,
    display_id: Option<DisplayId>,
    #[cfg(feature = "integration-test")] fixture: bool,
) -> WindowOptions {
    let window_min_size = Some(size(px(640.), px(400.)));
    // Isolated fixtures exercise narrow layouts below the ordinary app minimum.
    #[cfg(feature = "integration-test")]
    let window_min_size = if fixture { None } else { window_min_size };
    WindowOptions {
        app_id: Some(crate::constants::LINUX_APP_ID.into()),
        app_owns_titlebar_drag: cfg!(target_os = "macos"),
        display_id,
        titlebar: Some(titlebar::options(WINDOW_TITLE)),
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        window_min_size,
        ..Default::default()
    }
}

/// The app's one sound worker. Each window holds its own connection and the
/// daemon sends every notification to each of them, so a worker per window
/// played one notification once per open window.
struct SharedSound(std::rc::Rc<spaceport_sound::Service>);

impl Global for SharedSound {}

fn shared_sound(cx: &mut App) -> std::rc::Rc<spaceport_sound::Service> {
    if let Some(shared) = cx.try_global::<SharedSound>() {
        return shared.0.clone();
    }
    // Resolved once: a window must not change what the worker reads later.
    let sound = std::rc::Rc::new(spaceport_sound::Service::new(
        crate::config::view_settings_path(spaceport_client::local_var),
        crate::config::SoundConfig::default().volume,
    ));
    cx.set_global(SharedSound(sound.clone()));
    sound
}

/// Opens another window from inside the focused window's own update.
pub(crate) fn open_additional_window(target: ConnectTarget, cx: &mut App) {
    open_additional_window_then(target, None, |_, _, _| {}, |_| {}, cx);
}

/// Opens another window at `placement` from inside a window's own update,
/// then runs `then` on it before it is shown in front, or `failed` when it
/// cannot be opened.
pub(crate) fn open_additional_window_then(
    target: ConnectTarget,
    placement: Option<Placement>,
    then: impl FnOnce(&mut SpaceportWindow, &mut Window, &mut Context<SpaceportWindow>) + 'static,
    failed: impl FnOnce(&mut App) + 'static,
    cx: &mut App,
) {
    cx.defer(move |cx| {
        let opened = open_window_placed(
            WindowLaunch::Legacy(target),
            placement,
            cx,
            #[cfg(feature = "integration-test")]
            false,
        );
        let sound = shared_sound(cx);
        cx.spawn(async move |cx| {
            let outcome = opened.await;
            cx.update(move |cx| match outcome {
                Ok(handle) => {
                    let _ = handle.update(cx, |view, window, cx| {
                        view.use_sound(sound);
                        then(view, window, cx);
                        window.activate_window();
                    });
                }
                Err(_) => {
                    tracing::error!("Unable to open an additional Spaceport window");
                    failed(cx);
                }
            });
        })
        .detach();
    });
}

pub(crate) fn open_additional_core_window(key: CoreGroupKey, cx: &mut App) {
    open_additional_core_window_then(
        WindowLaunch::Core(key),
        None,
        |_, _, _| true,
        |_| {},
        cx,
        #[cfg(feature = "integration-test")]
        false,
    );
}

/// Opens the window a launch restores for `key`, on the group it showed, and on
/// `fallback` — the launch target — once a document shows the group is gone, or
/// straight away when the group is already gone as the window opens.
pub(crate) fn open_restored_core_window(key: CoreGroupKey, fallback: ConnectTarget, cx: &mut App) {
    open_additional_core_window_then(
        WindowLaunch::RestoredCore {
            key,
            fallback: fallback.clone(),
        },
        None,
        |_, _, _| true,
        move |cx| open_additional_window(fallback, cx),
        cx,
        #[cfg(feature = "integration-test")]
        false,
    );
}

/// An arrival callback rejects a stale handoff by closing its window and
/// returning false, so no Core join or window activation follows it.
pub(crate) fn open_additional_core_window_then(
    launch: WindowLaunch,
    placement: Option<Placement>,
    then: impl FnOnce(&mut SpaceportWindow, &mut Window, &mut Context<SpaceportWindow>) -> bool
    + 'static,
    failed: impl FnOnce(&mut App) + 'static,
    cx: &mut App,
    #[cfg(feature = "integration-test")] fixture: bool,
) {
    cx.defer(move |cx| {
        let opened = open_window_placed(
            launch,
            placement,
            cx,
            #[cfg(feature = "integration-test")]
            fixture,
        );
        let sound = shared_sound(cx);
        cx.spawn(async move |cx| {
            let outcome = opened.await;
            cx.update(move |cx| match outcome {
                Ok(handle) => {
                    let _ = handle.update(cx, |view, window, cx| {
                        view.use_sound(sound);
                        if !then(view, window, cx) {
                            return;
                        }
                        view.core_terminals.hub.connect(Start::Join);
                        window.activate_window();
                    });
                }
                Err(error) => {
                    tracing::error!(%error, "Unable to open a Core group window");
                    failed(cx);
                }
            });
        })
        .detach();
    });
}

#[allow(clippy::too_many_lines, reason = "2026-11-27 baseline: 271 lines")]
#[allow(
    clippy::cognitive_complexity,
    reason = "2026-12-22 tracing baseline: noq-udp's default tracing-log feature (via iroh) enables tracing/log workspace-wide on every target, complexity 41"
)]
pub(crate) fn run() -> std::process::ExitCode {
    use cli::{LaunchMode, LaunchOptions};
    // Protect the preconnected preview stream before launching any helpers.
    #[cfg(target_os = "macos")]
    if std::env::var_os("SPACEPORT_REX_PREVIEW").is_some()
        && rustix::io::fcntl_setfd(std::io::stdin(), rustix::io::FdFlags::CLOEXEC).is_err()
    {
        return std::process::ExitCode::FAILURE;
    }
    let mut args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.first().is_some_and(|arg| arg == "osc7501") {
        return crate::osc7501::run(&args[1..]);
    }
    #[cfg(target_os = "macos")]
    if let Some(exit) = crate::window::run_clipboard_helper(&args) {
        return exit;
    }
    // Restart Manager restarts this executable itself; see `restart_manager`.
    if let Some(exit) = crate::restart_manager::hand_off(&mut args) {
        return exit;
    }
    // A control command asked for JSON gets its usage errors as JSON too.
    let json_errors = cli::control::wants_json(&args);
    let LaunchOptions { target, mut mode } = match LaunchOptions::parse(&args) {
        Ok(options) => options,
        Err(error) if json_errors => {
            println!(
                "{}",
                serde_json::json!({ "error": { "code": "usage", "message": error.to_string() } })
            );
            return std::process::ExitCode::from(2);
        }
        Err(error) => {
            eprintln!(
                // i18n: data
                "{error}\nUsage: spaceport [--socket CLIENT_SOCKET]\n       spaceport COMMAND ... (see spaceport --help)"
            );
            return std::process::ExitCode::from(2);
        }
    };
    if let LaunchMode::Control(invocation) = mode {
        return crate::control::run(invocation);
    }
    // A link goes to the app already running, or starts the app with it.
    let mut pending_link = None;
    if let LaunchMode::Link(link) = mode {
        match crate::control::send_link(&link) {
            Ok(_) => return std::process::ExitCode::SUCCESS,
            Err(crate::Error::Control(crate::control::Error::Unavailable { .. })) => {
                pending_link = Some(link);
                mode = LaunchMode::Normal;
            }
            Err(error) => {
                tracing::warn!(%error, "The running app refused a link");
                eprintln!("{error}");
                return std::process::ExitCode::from(crate::control::exit_status(&error));
            }
        }
    }
    // A plain second launch, from a shell, the Start menu or the launcher,
    // brings the running app forward rather than starting another beside it
    // that could not take the control socket. Only one app instance runs, on
    // every desktop platform. A link it could not hand over starts the app
    // with that link instead.
    if pending_link.is_none()
        && let Some(exit) = focus_running(&mode, &target, crate::control::send_focus)
    {
        return exit;
    }
    if mode == LaunchMode::BuildInfo {
        print!("{}", cli::build_info());
        return std::process::ExitCode::SUCCESS;
    }
    if mode == LaunchMode::Help {
        print!("{}", cli::help_text());
        return std::process::ExitCode::SUCCESS;
    }
    #[cfg(feature = "integration-test")]
    let integration_test = mode == LaunchMode::Integration;
    #[cfg(feature = "integration-test")]
    let sidebar_test = mode == LaunchMode::Sidebar;
    #[cfg(feature = "integration-test")]
    let performance_test = mode == LaunchMode::Performance;
    #[cfg(feature = "integration-test")]
    if mode != LaunchMode::Normal {
        smoke::EXIT_CODE.store(1, std::sync::atomic::Ordering::SeqCst);
    }
    #[cfg(not(all(target_os = "macos", feature = "rex-terminal-preview")))]
    if std::env::var_os("SPACEPORT_REX_TERMINAL").is_some()
        || std::env::var_os("SPACEPORT_REX_SCREENS").is_some()
    {
        // i18n: data
        eprintln!("Rex terminal launch requires rex-terminal-preview on macOS");
        return std::process::ExitCode::FAILURE;
    }
    #[cfg(all(target_os = "macos", feature = "rex-terminal-preview"))]
    let rex_fixture = match crate::rex::desktop::Fixture::from_launch(&target, &mode) {
        Ok(fixture) => fixture,
        Err(error) => {
            // i18n: data
            eprintln!("Rex terminal launch refused: {error}");
            return std::process::ExitCode::FAILURE;
        }
    };
    let startup_failed = std::rc::Rc::new(std::cell::Cell::new(false));
    if let Err(error) = diagnostics::init(crate::log_targets::LOG_TARGETS) {
        // i18n: data
        eprintln!("Unable to initialize diagnostics: {error}");
        return std::process::ExitCode::FAILURE;
    }
    // After the log, which a panic's record goes to.
    crate::crash::install(APP_VERSION);
    // SSH children use the login shell's `ssh` and agent, as the daemon does:
    // launchd's would miss keys such as a security key held by another agent.
    spaceport_client::set_command_environment(crate::login_env::apply);
    tracing::info!(
        version = APP_VERSION,
        os = std::env::consts::OS,
        arch = std::env::consts::ARCH,
        "GPUI client starting"
    );
    if mode == LaunchMode::Normal {
        crate::restart_manager::register();
    }
    // Only read first-frame settings here. Migration, defaults refresh, and font
    // discovery run after opening; CLI and fixtures skip personal settings.
    let appearance = if mode == LaunchMode::Normal {
        // Before anything resolves a config path or the daemon's socket.
        crate::login_env::adopt_config_home();
        let started = std::time::Instant::now();
        let appearance = StartupAppearance::load(load_startup_settings);
        tracing::debug!(
            elapsed_us = started.elapsed().as_micros() as u64,
            "Startup appearance loaded"
        );
        appearance
    } else {
        StartupAppearance::default()
    };
    #[cfg(all(target_os = "macos", feature = "integration-test"))]
    let appearance = if sidebar_test && std::env::var_os("SPACEPORT_REX_TEST_HOST").is_some() {
        StartupAppearance::load(load_startup_settings)
    } else {
        appearance
    };
    let failed = startup_failed.clone();
    let window_state = (mode == LaunchMode::Normal).then(crate::window_state::WindowState::load);
    // Fixtures never ask about, or touch, agent configuration.
    let agent_skill = if mode == LaunchMode::Normal {
        crate::agent_skill::AgentSkill::load()
    } else {
        crate::agent_skill::AgentSkill::default()
    };
    // Fixtures start with no tabs and never write the file.
    let browser_tabs = if mode == LaunchMode::Normal {
        crate::browser::Store::load(crate::browser::tabs_path())
    } else {
        crate::browser::Store::default()
    };
    // Nor with saved editor groups, which they would overwrite.
    let group_layouts = if mode == LaunchMode::Normal {
        crate::browser::Layouts::load(crate::browser::layouts_path())
    } else {
        crate::browser::Layouts::default()
    };
    // Nor with the user's worktree notes, which they would overwrite.
    let worktree_notes = if mode == LaunchMode::Normal {
        crate::worktree_notes::Notes::load()
    } else {
        crate::worktree_notes::Notes::default()
    };
    // Nor with the drafts and unanswered prompts their chats have not settled.
    let chat_drafts = if mode == LaunchMode::Normal {
        crate::chat::draft_store::Store::load()
    } else {
        crate::chat::draft_store::Store::default()
    };
    // The final write outlives the event loop's bounded quit hook: the join
    // that blocks for it runs after `run` returns, never on the UI thread.
    let draft_drain = chat_drafts.drain();
    // Nor with what the user snoozed, settled, or pinned in the Overview.
    let overview_marks = if mode == LaunchMode::Normal {
        crate::overview::Marks::load()
    } else {
        crate::overview::Marks::default()
    };
    // Only normal launches share idle evidence between connections.
    let idle_history = (mode == LaunchMode::Normal)
        .then(|| crate::connection::idle::History::load(&target))
        .flatten();
    // Nor with which workspaces and tabs the user muted.
    let notification_mutes = if mode == LaunchMode::Normal {
        crate::notification_mutes::Mutes::load()
    } else {
        crate::notification_mutes::Mutes::default()
    };
    // Nor with which agents finished, failed or asked for a decision.
    #[cfg(any(target_os = "macos", target_os = "linux", test))]
    let rex_attention = if mode == LaunchMode::Normal {
        crate::rex::attention::Attention::load()
    } else {
        crate::rex::attention::Attention::default()
    };
    // Windows jump list tasks are published only on a normal launch.
    #[cfg(windows)]
    let jump_list = (mode == LaunchMode::Normal).then(crate::jump_list::JumpList::default);
    // Nor with which palette rows the user chooses.
    let palette_frecency = if mode == LaunchMode::Normal {
        crate::palette::Frecency::load()
    } else {
        crate::palette::Frecency::default()
    };
    // Whether the launcher is installed is read once here, never while a window opens.
    let taskbar = crate::taskbar::Taskbar::load();
    gpui_platform::application()
        .with_assets(spaceport_icons::Icons)
        .run(move |cx| {
            crate::core_feature::install(appearance.sides.dark().config.herdr_core_enabled, cx);
            crate::rex_feature::install(appearance.sides.dark().config.rex_enabled, cx);
            if let Some(state) = window_state {
                state.install(cx);
            }
            browser_tabs.install(cx);
            crate::core_terminals::install_observation(cx);
            group_layouts.install(cx);
            worktree_notes.install(cx);
            chat_drafts.install(cx);
            overview_marks.install(cx);
            if let Some(history) = idle_history {
                history.install(cx);
            }
            notification_mutes.install(cx);
            palette_frecency.install(cx);
            agent_skill.install_global(cx);
            taskbar.install(cx);
            #[cfg(windows)]
            if let Some(jump_list) = jump_list {
                jump_list.install(cx);
            }
            if let Some(link) = pending_link {
                crate::link::follow::defer(link, cx);
            }
            // Only the user's own app answers agents; native test modes stay private.
            #[cfg(all(target_os = "macos", feature = "integration-test"))]
            if integration_test
                || (sidebar_test && std::env::var_os("HERDR_TEST_LOCAL_CONTROLS_ONLY").is_some())
            {
                crate::rex::install(&target, cx);
            }
            #[cfg(all(target_os = "macos", feature = "rex-terminal-preview"))]
            if let Some(fixture) = rex_fixture {
                cx.set_global(fixture);
                if mode != LaunchMode::Normal {
                    crate::rex::install(&target, cx);
                }
            }
            #[cfg(all(target_os = "macos", feature = "integration-test"))]
            if sidebar_test && std::env::var_os("SPACEPORT_REX_TEST_HOST").is_some() {
                crate::menu::devices::RexDevices::install(cx);
            }
            if mode == LaunchMode::Normal {
                crate::control::install(cx);
                #[cfg(any(target_os = "macos", target_os = "linux"))]
                crate::menu::devices::RexDevices::install(cx);
                #[cfg(target_os = "macos")]
                crate::rex::install(&target, cx);
                crate::window::system_notifications::install(cx);
                crate::device_tags::DeviceTags::install(cx);
                #[cfg(any(target_os = "macos", target_os = "linux", test))]
                rex_attention.install(cx);
            }
            cx.set_global(appearance.select(light_appearance(cx)));
            // Only the user's own app follows their saved SSH host choices.
            if mode == LaunchMode::Normal {
                let ssh = cx.global::<InitialAppearance>().shown.config.ssh.clone();
                crate::config::ssh_hosts::install(&ssh, cx);
            }
            let language = cx
                .global::<InitialAppearance>()
                .shown
                .config
                .language
                .clone();
            crate::i18n::install(&language, cx);
            if mode == LaunchMode::Normal {
                crate::updates::install(cx);
                let share_enabled = cx.global::<InitialAppearance>().shown.config.share_enabled;
                let share_peers = cx
                    .global::<InitialAppearance>()
                    .shown
                    .config
                    .share_peers
                    .clone();
                crate::presence::install(share_enabled, share_peers, cx);
            }
            app_icon::install(cx.global::<InitialAppearance>().shown.config.app_icon);
            // The system's Reduce Motion preference, read once and followed as it changes.
            crate::motion::follow_system(cx);
            crate::caffeine::install(cx);
            crate::endpoint::watch_network();
            #[cfg(any(target_os = "macos", windows))]
            crate::app_badge::install(cx);
            cx.on_action(|_: &Quit, cx| crate::chat::draft_store::Store::request_quit(cx));
            cx.on_action(|_: &Hide, cx| cx.hide());
            cx.on_action(|_: &HideOthers, cx| cx.hide_other_apps());
            cx.on_action(|_: &ShowAll, cx| cx.unhide_other_apps());
            cx.on_action(|_: &ShowLogs, cx| log_window::open(cx));
            cx.on_action(|action: &crate::actions::TogglePseudoLocale, cx| {
                crate::i18n::toggle_pseudo(action.pseudo, cx);
            });
            cx.on_action(|_: &crate::actions::ToggleSlowAnimations, cx| {
                crate::motion::set_slow(!crate::motion::is_slow());
                // The menu shows the switch checked while it is on.
                menus::install(cx);
                cx.refresh_windows();
            });
            bind_keys(cx);
            menus::install(cx);
            cx.on_window_closed(move |cx, _| {
                if no_main_window_left(cx) {
                    #[cfg(feature = "integration-test")]
                    if performance_test {
                        std::process::exit(1);
                    }
                    // Settings goes too, so what it was holding is committed
                    // rather than lost with the window.
                    crate::settings_window::commit_edits_before_quit(cx);
                    crate::chat::draft_store::Store::request_quit(cx);
                }
            })
            .detach();
            let opened = open_window(
                target.clone(),
                cx,
                #[cfg(feature = "integration-test")]
                {
                    sidebar_test || performance_test
                },
            );
            cx.spawn(async move |cx| {
                let outcome = opened.await;
                cx.update(move |cx| match outcome {
                    Ok(window) => {
                        #[cfg(all(target_os = "macos", feature = "rex-terminal-preview"))]
                        if cx.has_global::<crate::rex::desktop::Fixture>() {
                            crate::rex::desktop::start(window, mode, failed.clone(), cx);
                            return;
                        }
                        if mode == LaunchMode::Normal {
                            let sound = shared_sound(cx);
                            let _ = window.update(cx, |view, _, _| {
                                view.use_sound(sound);
                            });
                            let launch = WindowLaunch::Legacy(target.clone());
                            // Every additional window places itself in a
                            // deferred update, so the queue still holds all of
                            // their entries here and reading one target per
                            // window would repeat the first.
                            let restored = crate::window_state::WindowState::pending_targets(cx);
                            for saved in restored {
                                match restored_launch(saved, &launch, |key| {
                                    crate::core_terminals::core_group_gone(key, cx)
                                }) {
                                    WindowLaunch::Legacy(target) => {
                                        open_additional_window(target, cx);
                                    }
                                    WindowLaunch::Core(key) => open_additional_core_window(key, cx),
                                    WindowLaunch::RestoredCore { key, fallback } => {
                                        open_restored_core_window(key, fallback, cx);
                                    }
                                }
                            }
                            // A device the user opted into opens once a window
                            // can ask for it, through the same verified path a
                            // person's request uses.
                            #[cfg(any(target_os = "macos", target_os = "linux"))]
                            crate::menu::devices::RexDevices::start_next(cx);
                        }
                        #[cfg(feature = "integration-test")]
                        if performance_test {
                            performance::start(window, cx);
                        }
                        #[cfg(feature = "integration-test")]
                        if integration_test {
                            smoke::start_live(window, cx);
                        }
                        #[cfg(feature = "integration-test")]
                        if sidebar_test {
                            smoke::start_sidebar(window, cx);
                        }
                    }
                    Err(error) => {
                        tracing::error!("Unable to open main window");
                        // i18n: data
                        eprintln!("Unable to open Spaceport window: {error}");
                        failed.set(true);
                        #[cfg(feature = "integration-test")]
                        if performance_test {
                            std::process::exit(1);
                        }
                        crate::chat::draft_store::Store::request_quit(cx);
                    }
                });
                cx.update(|cx| cx.activate(true));
            })
            .detach();
        });
    draft_drain.finish();
    if startup_failed.get() {
        std::process::ExitCode::FAILURE
    } else {
        std::process::ExitCode::SUCCESS
    }
}

/// Whether no main window is left, so closing the last one quits the app and
/// the log and Settings windows close with it: they show what a main window's
/// work did, and no other window can open one.
fn no_main_window_left(cx: &App) -> bool {
    !cx.windows()
        .iter()
        .any(|handle| handle.downcast::<SpaceportWindow>().is_some())
}

/// The launch a restored window opens on: the target it showed when the last
/// launch ended, unless that target is a Core group that is gone, which opens
/// `launch` instead. A legacy host opens as saved even when its daemon is not
/// running, because only the window's own connection can tell that, after it
/// opens. A Core group nothing has observed yet opens as saved too, with
/// `launch` as its fallback: its tick opens that one once a document shows the
/// group is gone, rather than making every saved Core window wait.
fn restored_launch(
    saved: Option<crate::window_state::WindowTarget>,
    launch: &WindowLaunch,
    group_gone: impl Fn(&CoreGroupKey) -> bool,
) -> WindowLaunch {
    let Some(window) = saved.and_then(|target| target.launch()) else {
        return launch.clone();
    };
    let WindowLaunch::Core(key) = window else {
        return window;
    };
    if group_gone(&key) {
        return launch.clone();
    }
    // A restored Core window opens on the group it showed, and on this launch's
    // target once a document shows the group is gone.
    match launch {
        WindowLaunch::Legacy(fallback) => WindowLaunch::RestoredCore {
            key,
            fallback: fallback.clone(),
        },
        _ => WindowLaunch::Core(key),
    }
}

/// For a plain launch, the Local target with nothing else asked, asks the
/// running app to come forward with `send` and returns this process's exit
/// status once it has. `None` starts the app: none answers, or the one that
/// does could not come forward (another version, or a hung window), and a
/// second app beats leaving the click with nothing to show.
fn focus_running(
    mode: &cli::LaunchMode,
    target: &ConnectTarget,
    send: impl FnOnce() -> crate::Result<String>,
) -> Option<std::process::ExitCode> {
    if *mode != cli::LaunchMode::Normal || *target != ConnectTarget::Local {
        return None;
    }
    match send() {
        Ok(_) => Some(std::process::ExitCode::SUCCESS),
        Err(crate::Error::Control(crate::control::Error::Unavailable { .. })) => None,
        Err(error) => {
            tracing::warn!(%error, "The running app did not come forward");
            None
        }
    }
}

#[cfg(test)]
mod tests;
