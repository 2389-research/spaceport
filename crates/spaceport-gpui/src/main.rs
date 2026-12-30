// ABOUTME: Declares the native Spaceport application and its runtime modules.
// ABOUTME: Keeps test-only entry points separate from ordinary application startup.
// objc 0.2's selectors expand a legacy cargo-clippy cfg in the native test adapter.
#![cfg_attr(feature = "integration-test", allow(unexpected_cfgs))]
// Tests start real processes; production code builds them with `new_command`.
#![cfg_attr(test, allow(clippy::disallowed_methods))]

mod about;
mod accessibility;
mod actions;
mod agent_entry;
mod agent_skill;
mod ago;
mod ambient_picker;
mod app;
#[cfg(any(target_os = "macos", windows, test))]
mod app_badge;
mod app_icon;
mod aux_window;
mod backdrop;
mod bell;
mod briefing;
mod browser;
mod bundled;
mod caffeine;
mod caption;
mod chat;
mod cli;
mod close_modal;
mod config;
mod config_diagnostic;
mod connection;
mod constants;
mod contrast;
mod control;
mod copy_mode;
mod core_feature;
mod core_terminals;
mod daemon;
mod device_tags;
mod devices_overview;
mod dialog_input;
mod direction;
mod disguise;
mod endpoint;
mod error;
mod find;
mod font_picker;
mod fonts;
mod group_menu;
mod group_terminals;
mod herdr_settings;
mod hint;
mod host_load;
mod i18n;
mod icon_font_notice;
mod icons;
mod identity;
mod input;
mod integrations;
#[cfg(windows)]
mod jump_list;
mod keymap;
#[cfg(any(windows, target_os = "macos"))]
mod launch_at_login;
mod link;
mod links;
mod listening_ports;
mod log_targets;
mod log_window;
mod mark_layer;
mod menu;
mod menus;
mod motion;
#[cfg(all(feature = "integration-test", target_os = "macos"))]
mod native_geometry;
mod navigation;
mod network_quality;
mod notice;
mod notification_mutes;
mod notifications;
mod osc7501;
mod overview;
mod palette;
mod pane_menu;
mod pane_move;
mod panel_resize;
mod port_forward;
mod preferences;
mod presence;
mod presentation;
mod processes;
#[cfg(any(windows, test))]
mod progress;
mod release_notes;
mod restart_manager;
#[cfg(any(target_os = "macos", target_os = "linux", test))]
mod rex;
mod rex_feature;
mod rex_filter;
mod scrollback;
mod sessions;
mod settings_panel;
mod settings_window;
mod sidebar;
mod smooth_scroll;
mod state;
mod storage_warning;
mod tab_layout;
mod tab_menu;
mod taskbar;
mod terminal;
mod terminal_painter;
mod titlebar;
mod toggles;
mod updates;
mod window;
mod window_state;
mod worker_stop;
mod worktree_banner;
mod worktree_identity;
mod worktree_notes;

#[cfg(feature = "integration-test")]
mod performance;
#[cfg(test)]
mod response_envelope_tests;
#[cfg(feature = "integration-test")]
mod smoke;
#[cfg(all(test, target_os = "linux"))]
mod test_bus;
#[cfg(all(test, unix))]
#[path = "../../test-support/executable.rs"]
mod test_executable;
#[cfg(all(test, any(target_os = "linux", target_os = "macos")))]
#[allow(unsafe_code)]
#[path = "../../test-support/process.rs"]
mod test_process;

pub use error::{Error, Result};

// The command catalog and its default shortcuts, without GPUI.
use spaceport_commands as controls;
// The text fields and the editing model they share, in `spaceport-textfield`:
// the search field, the composer, and the editing model a dialog's draft reads
// too, at the crate-wide paths the app has always named them by. The dialog's
// own module stays beside this, where the window draws its frame.
pub(crate) use spaceport_textfield::{multiline_input, search_input, text_editing};
// The log file and crash reports, without GPUI.
use spaceport_diagnostics::{self as diagnostics, crash};
// Git status, without GPUI.
// Shared with herdr-client's own SSH and probe children.
use spaceport_client::{local_path, login_env};
// Shared host scripts and agent metadata.

pub(crate) use {
    actions::{
        Hide, HideOthers, MenuCommand, Minimize, PlaySound, Quit, RunCommand, ShowAll, ShowLogs,
        ZoomWindow, bind_keys,
    },
    app::{open_additional_window, open_additional_window_then},
    constants::{APP_VERSION, TAB_HEIGHT, TAB_WIDTH, WINDOW_TITLE},
    menus::menus,
    navigation::NavigationTarget,
    window::SpaceportWindow,
};

// Re-exported at the root because they are referenced crate-wide; the domain
// modules below are where they are defined and changed.
#[cfg(feature = "integration-test")]
pub(crate) use app::open_window;
// Only the macOS smoke checks drive the connection status from the root.
#[cfg(all(feature = "integration-test", target_os = "macos"))]
pub(crate) use state::ConnectionStatus;

pub(crate) use {controls::Command, state::LiveState, terminal::WheelAccumulator};

fn main() -> std::process::ExitCode {
    // Every chat holds a socket; lift the descriptor limit before one opens.
    spaceport_client::nofile::raise();
    let exit = app::run();
    if exit != std::process::ExitCode::SUCCESS {
        return exit;
    }
    #[cfg(feature = "integration-test")]
    return std::process::ExitCode::from(
        smoke::EXIT_CODE.load(std::sync::atomic::Ordering::SeqCst),
    );
    #[cfg(not(feature = "integration-test"))]
    std::process::ExitCode::SUCCESS
}
