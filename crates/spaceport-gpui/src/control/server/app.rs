// ABOUTME: Answers application, window and command requests from the local control socket.
// ABOUTME: Reports disabled Core actions before they can dispatch to a window.
//! `status`, `app`, `window`, `ui`, and `run`.
mod agent_idle;

use super::{in_free_window, in_window, main_windows, window_for};
use crate::{
    SpaceportWindow,
    app::WindowLaunch,
    constants::APP_VERSION,
    control::protocol::{
        Call, Caller, ErrorCode, PROTOCOL_VERSION, Response,
        app::{
            AppOp, CommandOp, CoreCatalog, CoreCatalogState, CoreWorkspaceInfo, FontSize, HostInfo,
            Reply, Size, Status, UiOp, WindowInfo, WindowOp,
        },
    },
    controls::{COMMANDS, Command},
    core_terminals,
    endpoint::Phase,
    i18n::Localize,
    settings_window,
    window::Refusal,
};
use gpui::{App, Window, px, size};
use spaceport_client::ConnectTarget;
use std::time::Duration;

/// How long `app quit` waits, so its answer reaches the caller first.
const QUIT_DELAY: Duration = Duration::from_millis(200);

impl SpaceportWindow {
    /// The hosts this window shows, with their connection status.
    pub(crate) fn control_hosts(&self, cx: &App) -> Vec<HostInfo> {
        let mutes = crate::notification_mutes::Mutes::of(cx);
        self.endpoints
            .iter()
            .enumerate()
            .map(|(index, endpoint)| {
                let selected = index == self.selected_endpoint;
                // The selected host's live state is the window's own.
                let status = match endpoint.phase() {
                    Phase::Online | Phase::Connecting if selected => {
                        if self.live.status.is_connected() {
                            Phase::Online.status().to_owned()
                        } else {
                            Phase::Connecting.status().to_owned()
                        }
                    }
                    _ => endpoint.status(),
                };
                HostInfo {
                    id: endpoint.id.clone(),
                    label: endpoint.label.clone(),
                    status,
                    selected: selected && !self.rex_visible(cx),
                    muted: mutes.is_some_and(|mutes| mutes.host(&endpoint.id)),
                    tags: self.device_tags.of(&endpoint.id).to_vec(),
                }
            })
            .collect()
    }

    fn control_info(&self, window: &Window, cx: &App) -> WindowInfo {
        let bounds = window.bounds();
        let core_group = self.selected_core_group();
        let workspace = if core_group.is_some() || self.rex_visible(cx) {
            None
        } else {
            self.live
                .snapshot
                .as_ref()
                .and_then(|snapshot| snapshot.focused_workspace_id.clone())
        };
        WindowInfo {
            id: window.window_handle().window_id().as_u64(),
            title: self.title.clone(),
            active: window.is_window_active(),
            fullscreen: window.is_fullscreen(),
            width: f32::from(bounds.size.width),
            height: f32::from(bounds.size.height),
            workspace,
            core_workspace: core_group.map(|key| CoreWorkspaceInfo {
                hub_core_id: key.hub_core_id().to_owned(),
                machine_id: key.machine_id().map(str::to_owned),
                document_name: key.document_name().to_owned(),
                group_id: key.group_id().to_string(),
                current: self.core_group_available(key, cx),
            }),
            hosts: self.control_hosts(cx),
        }
    }
}

fn windows(cx: &mut App) -> Vec<WindowInfo> {
    main_windows(cx)
        .into_iter()
        .filter_map(|handle| {
            handle
                .update(cx, |view, window, cx| view.control_info(window, cx))
                .ok()
        })
        .collect()
}

pub(super) fn status(_: &Caller, cx: &mut App) -> Response {
    let epoch = core_terminals::machine_catalog_epoch(cx);
    let machine_count = core_terminals::machine_catalog(cx).map(|machines| machines.len());
    let error = core_terminals::machine_catalog_error_code(cx);
    let state = if epoch.is_none() {
        CoreCatalogState::NotStarted
    } else if core_terminals::machine_catalog_stale(cx) {
        CoreCatalogState::Disconnected
    } else if !core_terminals::machine_catalog_fresh(cx) {
        CoreCatalogState::Synchronizing
    } else if machine_count.is_some() {
        CoreCatalogState::Current
    } else if error.is_some() {
        CoreCatalogState::Unavailable
    } else {
        CoreCatalogState::Synchronizing
    };
    let machine_count = if state == CoreCatalogState::Current {
        machine_count
    } else {
        None
    };
    Response::Status(Status {
        version: APP_VERSION.to_owned(),
        protocol: PROTOCOL_VERSION,
        pid: std::process::id(),
        windows: windows(cx),
        core_catalog: CoreCatalog {
            epoch,
            state,
            machine_count,
            error: error.map(str::to_owned),
        },
    })
}

/// Brings `handle`'s window forward. Deferred: activating a window updates
/// it, which cannot happen inside another update.
fn activate(handle: gpui::WindowHandle<SpaceportWindow>, cx: &mut App) {
    cx.activate(true);
    cx.defer(move |cx| {
        let _ = handle.update(cx, |_, window, _| window.activate_window());
    });
}

pub(super) fn app(call: Call<AppOp>, cx: &mut App) -> Response {
    match call.op {
        AppOp::Focus => match window_for(&call.caller, cx) {
            Ok(handle) => {
                activate(handle, cx);
                Response::done("Brought Spaceport forward")
            }
            Err(response) => response,
        },
        AppOp::Hide => {
            cx.hide();
            Response::done("Hid Spaceport")
        }
        AppOp::Quit => {
            let timer = cx.background_executor().clone();
            cx.spawn(async move |cx| {
                timer.timer(QUIT_DELAY).await;
                cx.update(|cx| {
                    // Settings goes with the app, so what it was holding is
                    // committed rather than lost with the window.
                    settings_window::commit_edits_before_quit(cx);
                    crate::chat::draft_store::Store::request_quit(cx);
                });
            })
            .detach();
            Response::done("Quitting Spaceport; Herdr and its terminals keep running")
        }
    }
}

/// The selected Core group or legacy launch endpoint of a window.
fn launch_for_window(view: &SpaceportWindow, cx: &App) -> Result<WindowLaunch, Response> {
    if let Some(key) = view.selected_core_group() {
        return view
            .core_group_available(key, cx)
            .then(|| WindowLaunch::Core(key.clone()))
            .ok_or_else(|| {
                Response::error(
                    ErrorCode::NotFound,
                    "Selected Core group is no longer available",
                )
            });
    }
    view.legacy_new_window_target()
        .map(WindowLaunch::Legacy)
        .ok_or_else(|| Response::error(ErrorCode::NotFound, "Window has no launch target"))
}

/// `--window` names a window's exact selected target. Otherwise a daemon
/// socket names the caller's legacy host; outside a pane, use the frontmost
/// window's selected target or the local default when no window exists.
fn new_window_target(caller: &Caller, cx: &mut App) -> Result<WindowLaunch, Response> {
    if caller.window.is_some() {
        let handle = window_for(caller, cx)?;
        return handle
            .read_with(cx, launch_for_window)
            .map_err(|_| Response::error(ErrorCode::NoWindow, "The window closed"))?;
    }
    if let Some(daemon) = caller.daemon_socket.as_deref() {
        let daemon = std::path::Path::new(daemon);
        let known = main_windows(cx).into_iter().find_map(|handle| {
            handle
                .read_with(cx, |view, _| {
                    view.endpoints
                        .iter()
                        .find(|endpoint| {
                            endpoint.connection.target.socket_path().ok().as_deref() == Some(daemon)
                        })
                        .map(|endpoint| endpoint.connection.target.clone())
                })
                .ok()
                .flatten()
        });
        return Ok(WindowLaunch::Legacy(
            known.unwrap_or_else(|| ConnectTarget::Socket(daemon.to_owned())),
        ));
    }
    let Some(handle) = main_windows(cx).first().copied() else {
        return Ok(WindowLaunch::Legacy(ConnectTarget::Local));
    };
    handle
        .read_with(cx, launch_for_window)
        .map_err(|_| Response::error(ErrorCode::NoWindow, "The window closed"))?
}

pub(super) fn window(call: Call<WindowOp>, cx: &mut App) -> Response {
    let caller = &call.caller;
    match call.op {
        WindowOp::List => Response::App {
            reply: Reply::Windows {
                windows: windows(cx),
            },
        },
        WindowOp::New {} => {
            let target = match new_window_target(caller, cx) {
                Ok(target) => target,
                Err(response) => return response,
            };
            match target {
                WindowLaunch::Legacy(target) => crate::open_additional_window(target, cx),
                // Only a launch restores a window, so it names a fallback.
                WindowLaunch::Core(key) | WindowLaunch::RestoredCore { key, fallback: _ } => {
                    crate::app::open_additional_core_window(key, cx);
                }
            }
            // Opened after this answer; a failure is only logged.
            Response::done("Asked for a new window; `window list` shows it once open")
        }
        WindowOp::Focus => match window_for(caller, cx) {
            Ok(handle) => {
                activate(handle, cx);
                Response::done(format!("Focused window {}", handle.window_id().as_u64()))
            }
            Err(response) => response,
        },
        WindowOp::Fullscreen { switch } => in_window(caller, cx, |_, window, _| {
            let now = window.is_fullscreen();
            if switch.apply(now) != now {
                window.toggle_fullscreen();
            }
            Response::done(if switch.apply(now) {
                "Full screen"
            } else {
                "Not full screen"
            })
        }),
        WindowOp::Size { size: None } => in_window(caller, cx, |_, window, _| {
            let bounds = window.bounds();
            Response::App {
                reply: Reply::Size {
                    width: f32::from(bounds.size.width),
                    height: f32::from(bounds.size.height),
                },
            }
        }),
        WindowOp::Size { size: Some(asked) } if !asked.fits() => Response::error(
            ErrorCode::InvalidRequest,
            format!(
                "A window size must be {}-{} wide and {}-{} high",
                Size::WIDTHS.start(),
                Size::WIDTHS.end(),
                Size::HEIGHTS.start(),
                Size::HEIGHTS.end()
            ),
        ),
        WindowOp::Size { size: Some(asked) } => in_window(caller, cx, |_, window, _| {
            window.resize(size(px(asked.width as f32), px(asked.height as f32)));
            Response::done(format!("Resized to {}x{}", asked.width, asked.height))
        }),
        WindowOp::Detach => in_free_window(caller, cx, |view, window, cx| {
            view.command(Command::Detach, window, cx);
            Response::done("Detached from the selected host; it keeps running")
        }),
        WindowOp::Reconnect => in_free_window(caller, cx, |view, window, cx| {
            match view.run_command(Command::Reconnect, window, cx) {
                Ok(()) => Response::done("Reconnecting to the selected host"),
                Err(refusal) => refused("Reconnect", refusal),
            }
        }),
    }
}

pub(super) fn ui(call: Call<UiOp>, cx: &mut App) -> Response {
    in_window(&call.caller, cx, |view, window, cx| match call.op {
        UiOp::AgentIdle { pane } => agent_idle::read(view, &call.caller, pane.as_deref()),
        UiOp::Sidebar { switch } => {
            let visible = switch.apply(view.sidebar_visible);
            if visible != view.sidebar_visible {
                view.toggle_sidebar();
                cx.notify();
            }
            Response::done(if visible {
                "Sidebar shown"
            } else {
                "Sidebar hidden"
            })
        }
        UiOp::Panel { panel } => {
            if !view.activity_bar_shown() {
                return Response::error(
                    ErrorCode::Unsupported,
                    "The activity bar is off: [sidebar] activity_bar = false",
                );
            }
            view.show_activity_panel(panel, window, cx);
            Response::done(format!("Showing {}", panel.name()))
        }
        UiOp::Workspaces { switch } => {
            if !view.config.layout.mode.lists_workspaces() {
                return Response::error(
                    ErrorCode::Unsupported,
                    "The Devices layout has no Workspaces list",
                );
            }
            let expanded = switch.apply(view.sidebar_workspaces_expanded);
            view.set_workspaces_expanded(expanded, window, cx);
            Response::done(if expanded {
                "Workspaces expanded"
            } else {
                "Workspaces collapsed"
            })
        }
        UiOp::StatusBar { switch } => {
            let visible = switch.apply(view.status_bar_visible);
            if visible != view.status_bar_visible {
                view.status_bar_visible = visible;
                cx.notify();
            }
            Response::done(if visible {
                "Status bar shown"
            } else {
                "Status bar hidden"
            })
        }
        UiOp::FontSize { size } => {
            let step = crate::config::FONT_SIZE_STEP;
            let points = match size {
                FontSize::Larger => view.config.terminal.size + step,
                FontSize::Smaller => view.config.terminal.size - step,
                FontSize::Reset => view.configured_terminal_size,
                FontSize::Points { points } => f32::from(points),
            };
            view.set_terminal_font_size(points, cx);
            Response::App {
                reply: Reply::FontSize {
                    points: view.config.terminal.size,
                },
            }
        }
    })
}

pub(super) fn command(call: Call<CommandOp>, cx: &mut App) -> Response {
    let CommandOp::Run { name } = call.op;
    let Some(info) = COMMANDS.iter().find(|info| info.name == name) else {
        return super::not_found(format!("No command is named {name}"));
    };
    if !crate::core_feature::enabled(cx) && crate::core_feature::command_requires_core(info.command)
    {
        return Response::error(
            ErrorCode::Unsupported,
            crate::core_feature::disabled_message(),
        );
    }
    if info.command == Command::CheckForUpdates
        && let Err(error) = crate::updates::available(cx)
    {
        return update_error(error);
    }
    match info.command {
        Command::CheckForUpdates => in_free_window(&call.caller, cx, |_, _, cx| {
            match crate::updates::check(cx) {
                Ok(()) => Response::done("Opened Check for Updates"),
                Err(error) => update_error(error),
            }
        }),
        // Quitting answers first, as `app quit` does.
        Command::Quit => app(
            Call {
                caller: call.caller,
                op: AppOp::Quit,
            },
            cx,
        ),
        command => in_free_window(&call.caller, cx, |view, window, cx| {
            // A Rex surface holds the window's keys, so only the commands it
            // leaves room for reach the pane behind it. A caller reads what a
            // refused command would have done and the need this client has not
            // met, so a script learns the reason, not just a no.
            #[cfg(any(target_os = "macos", target_os = "linux", test))]
            if view.rex_visible(cx)
                && let crate::rex::Route::Refused(reason) = crate::rex::route(command)
            {
                return Response::error(
                    ErrorCode::Unsupported,
                    reason.message(crate::i18n::command_english(info)),
                );
            }
            let name = crate::i18n::command_english(info);
            match view.run_command(command, window, cx) {
                Ok(()) if command == Command::Workspace && view.rex_visible(cx) => {
                    // New Workspace asks Rex to create one, and Rex's own list
                    // is the confirmation, so the answer reports the request
                    // rather than a workspace that may still be missing.
                    Response::done(format!(
                        "{name} sent to Rex; the workspace appears once Rex confirms it"
                    ))
                }
                Ok(()) => Response::done(format!("Ran {name}")),
                Err(refusal) => refused(&name, refusal),
            }
        }),
    }
}

/// What the window's refusal answers the control socket: the command did not
/// run, so the answer says why instead of claiming it did.
pub(super) fn refused(name: &str, refusal: Refusal) -> Response {
    let message = match refusal {
        Refusal::Fenced => {
            format!("{name} not sent: the window is still activating a terminal")
        }
        Refusal::NotConnected => format!("{name} not sent: the window has no connected host"),
        Refusal::NoTarget => format!("{name} not sent: no focused target for this command"),
        Refusal::QueueFailed => format!("{name} not sent: the client could not queue the request"),
        Refusal::Unsupported(reason) => reason,
        Refusal::HostDisabled => {
            "The selected host is disabled, so it will not reconnect".to_owned()
        }
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        Refusal::RexWorkspace(error) => {
            format!(
                "{name} not sent: {}",
                crate::i18n::errors::rex_workspace::message(&error)
            )
        }
    };
    Response::error(ErrorCode::Failed, message)
}

fn update_error(error: crate::updates::Error) -> Response {
    let code = match &error {
        crate::updates::Error::Busy => ErrorCode::Busy,
        crate::updates::Error::Unsupported => ErrorCode::Unsupported,
        _ => ErrorCode::Failed,
    };
    Response::error(code, error.localize())
}

#[cfg(test)]
mod tests;
