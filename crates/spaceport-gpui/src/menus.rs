// ABOUTME: Defines shared native and in-window application menus.
// ABOUTME: Dispatches menu items through the shared action catalog.
//! Shared definitions for the macOS native and the Linux and Windows
//! in-window menu bars.
//! Every item dispatches the same action the palette and the keymap use.
// i18n: migrated

pub(crate) mod in_window;

use crate::i18n::fl;
#[cfg(target_os = "macos")]
use crate::{Hide, HideOthers, Minimize, ShowAll};
use crate::{
    MenuCommand, PlaySound, Quit, ShowLogs,
    actions::{
        Copy, Cut, Paste, RingBellPreview, SelectAll, SetChatLayout, SetLayout, SetTabLayout,
        ShowToastPreview, TogglePseudoLocale, ToggleSlowAnimations,
    },
    config::{ChatLayoutMode, Config, Label as _, LayoutMode, TabLayoutMode},
    controls::Command,
};
use gpui::{App, Menu, MenuItem, OsAction};
use spaceport_client::protocol::SemanticNotificationKind;
use spaceport_i18n::Pseudo;

/// Linux and Windows have no global menu bar, so each window draws its own.
pub(crate) const IN_WINDOW: bool = cfg!(any(target_os = "linux", windows));

/// Only headings are needed while the in-window menus are closed.
struct Headings(Vec<(gpui::SharedString, bool)>);
impl gpui::Global for Headings {}

/// Installs the menu bar, checking the layout the latest config picked.
pub(crate) fn install(cx: &mut App) {
    let mut menus = cx
        .try_global::<crate::app::InitialAppearance>()
        .map_or_else(
            || menus(&Config::default()),
            |appearance| menus(&appearance.shown.config),
        );
    for menu in &mut menus {
        for item in &mut menu.items {
            if let MenuItem::Action {
                action, disabled, ..
            } = item
                && action
                    .as_any()
                    .downcast_ref::<MenuCommand>()
                    .is_some_and(|action| action.command == Command::CheckForUpdates)
            {
                *disabled = !crate::updates::menu_available(cx);
            }
        }
    }
    cx.set_global(Headings(
        menus
            .iter()
            .map(|menu| (menu.name.clone(), menu.disabled))
            .collect(),
    ));
    cx.set_menus(menus);
}

/// View > Layout: Herdr's densities, their rounded versions, the layouts
/// with a design of their own, then Devices, which lists agents by device;
/// the one in use checked.
fn layout_menu(current: LayoutMode) -> MenuItem {
    let items = LayoutMode::ALL
        .iter()
        .enumerate()
        .flat_map(|(index, &mode)| {
            let group = matches!(index, 3 | 6 | 9).then(MenuItem::separator);
            group.into_iter().chain([
                MenuItem::action(mode.label(), SetLayout { mode }).checked(mode == current)
            ])
        });
    MenuItem::submenu(Menu::new(fl!("menus-layout")).items(items))
}

/// View > Tab Layout: how tab strips draw their tabs, the one in use checked.
fn tab_layout_menu(current: TabLayoutMode) -> MenuItem {
    let items = TabLayoutMode::ALL.iter().map(|&mode| {
        MenuItem::action(mode.label(), SetTabLayout { mode }).checked(mode == current)
    });
    MenuItem::submenu(Menu::new(fl!("menus-tab-layout")).items(items))
}

/// View > Agent Layout: how chat views draw, the one in use checked.
fn chat_layout_menu(current: ChatLayoutMode) -> MenuItem {
    let items = ChatLayoutMode::ALL.iter().map(|&mode| {
        MenuItem::action(mode.label(), SetChatLayout { mode }).checked(mode == current)
    });
    MenuItem::submenu(Menu::new(fl!("menus-chat-layout")).items(items))
}

/// Whether the menu bar built from `new` differs from the one built from
/// `old`, so a config reload knows to install it again.
pub(crate) fn changed(old: &Config, new: &Config) -> bool {
    old.layout.mode != new.layout.mode
        || old.tab_layout != new.tab_layout
        || old.chat.layout != new.chat.layout
        || old.features.qa_menu != new.features.qa_menu
}

/// The menu bar, with the config's layout checked under View > Layout, its
/// tab layout under View > Tab Layout, and its chat layout under View >
/// Agent Layout, and QA last when `features.qa_menu` is on.
#[allow(clippy::too_many_lines, reason = "2026-11-27 baseline: 302 lines")]
pub(crate) fn menus(config: &Config) -> Vec<Menu> {
    let mut menus = vec![
        Menu {
            name: fl!("menus-herdr").into(),
            disabled: false,
            items: vec![
                MenuItem::action(
                    fl!("menus-about-herdr"),
                    MenuCommand {
                        command: Command::About,
                    },
                ),
                // Only the macOS menu bar can run Sparkle; the in-window bars
                // of Linux and Windows have no update route to offer.
                #[cfg(target_os = "macos")]
                MenuItem::action(
                    fl!("commands-check-for-updates"),
                    MenuCommand {
                        command: Command::CheckForUpdates,
                    },
                )
                // Off until `install` asks the updater, so a bar built without
                // one behind it never offers the check.
                .disabled(true),
                MenuItem::separator(),
                MenuItem::action(
                    fl!("menus-command-palette"),
                    MenuCommand {
                        command: Command::Palette,
                    },
                ),
                MenuItem::action(
                    fl!("menus-settings"),
                    MenuCommand {
                        command: Command::Settings,
                    },
                ),
                MenuItem::action(
                    fl!("menus-keyboard-shortcuts"),
                    MenuCommand {
                        command: Command::Keybinds,
                    },
                ),
                MenuItem::action(
                    fl!("commands-themes"),
                    MenuCommand {
                        command: Command::Themes,
                    },
                ),
                // macOS reserves Hide for every app; without these items
                // Cmd-H has no key equivalent and does nothing.
                #[cfg(target_os = "macos")]
                MenuItem::separator(),
                #[cfg(target_os = "macos")]
                MenuItem::action(fl!("menus-hide-herdr"), Hide),
                #[cfg(target_os = "macos")]
                MenuItem::action(fl!("menus-hide-others"), HideOthers),
                #[cfg(target_os = "macos")]
                MenuItem::action(fl!("menus-show-all"), ShowAll),
                MenuItem::separator(),
                MenuItem::action(fl!("menus-quit-herdr"), Quit),
            ],
        },
        Menu {
            name: fl!("menus-file").into(),
            disabled: false,
            items: vec![
                MenuItem::action(
                    fl!("menus-new-workspace"),
                    MenuCommand {
                        command: Command::Workspace,
                    },
                ),
                MenuItem::action(
                    fl!("menus-new-tab"),
                    MenuCommand {
                        command: Command::Tab,
                    },
                ),
                MenuItem::action(
                    fl!("menus-go-to"),
                    MenuCommand {
                        command: Command::WorkspacePicker,
                    },
                ),
                MenuItem::separator(),
                MenuItem::action(
                    fl!("menus-close-pane"),
                    MenuCommand {
                        command: Command::ClosePane,
                    },
                ),
                MenuItem::action(
                    fl!("menus-close-tab"),
                    MenuCommand {
                        command: Command::CloseTab,
                    },
                ),
                MenuItem::action(
                    fl!("menus-reopen-closed-tab"),
                    MenuCommand {
                        command: Command::ReopenClosedTab,
                    },
                ),
            ],
        },
        // OS actions also route these items to native text fields, such as
        // the file panels, the way every macOS app's Edit menu does.
        Menu {
            name: fl!("menus-edit").into(),
            disabled: false,
            items: vec![
                MenuItem::os_action(fl!("menus-cut"), Cut, OsAction::Cut),
                MenuItem::os_action(fl!("menus-copy"), Copy, OsAction::Copy),
                MenuItem::os_action(fl!("menus-paste"), Paste, OsAction::Paste),
                MenuItem::separator(),
                MenuItem::os_action(fl!("menus-select-all"), SelectAll, OsAction::SelectAll),
            ],
        },
        Menu {
            name: fl!("menus-view").into(),
            disabled: false,
            items: vec![
                MenuItem::action(
                    fl!("menus-increase-font-size"),
                    MenuCommand {
                        command: Command::IncreaseFontSize,
                    },
                ),
                MenuItem::action(
                    fl!("menus-decrease-font-size"),
                    MenuCommand {
                        command: Command::DecreaseFontSize,
                    },
                ),
                MenuItem::separator(),
                MenuItem::action(
                    fl!("menus-reset-font-size"),
                    MenuCommand {
                        command: Command::ResetFontSize,
                    },
                ),
                MenuItem::separator(),
                layout_menu(config.layout.mode),
                tab_layout_menu(config.tab_layout),
                chat_layout_menu(config.chat.layout),
                MenuItem::action(
                    fl!("menus-devices-overview"),
                    MenuCommand {
                        command: Command::DevicesOverview,
                    },
                ),
                MenuItem::separator(),
                MenuItem::action(
                    fl!("menus-toggle-full-screen"),
                    MenuCommand {
                        command: Command::ToggleFullScreen,
                    },
                ),
                MenuItem::action(
                    fl!("menus-toggle-zen-mode"),
                    MenuCommand {
                        command: Command::ToggleZenMode,
                    },
                ),
            ],
        },
        Menu {
            name: fl!("menus-terminal").into(),
            disabled: false,
            items: vec![
                MenuItem::action(
                    fl!("menus-split-vertically-right"),
                    MenuCommand {
                        command: Command::SplitRight,
                    },
                ),
                MenuItem::action(
                    fl!("menus-split-horizontally-down"),
                    MenuCommand {
                        command: Command::SplitDown,
                    },
                ),
                MenuItem::separator(),
                MenuItem::action(
                    fl!("menus-next-tab"),
                    MenuCommand {
                        command: Command::NextTab,
                    },
                ),
                MenuItem::action(
                    fl!("menus-previous-tab"),
                    MenuCommand {
                        command: Command::PreviousTab,
                    },
                ),
                MenuItem::action(
                    fl!("menus-back"),
                    MenuCommand {
                        command: Command::Back,
                    },
                ),
                MenuItem::action(
                    fl!("menus-forward"),
                    MenuCommand {
                        command: Command::Forward,
                    },
                ),
                MenuItem::action(
                    fl!("menus-toggle-pane-zoom"),
                    MenuCommand {
                        command: Command::Zoom,
                    },
                ),
                MenuItem::action(
                    fl!("menus-clear-pane"),
                    MenuCommand {
                        command: Command::ClearPane,
                    },
                ),
                MenuItem::action(
                    fl!("menus-find"),
                    MenuCommand {
                        command: Command::Find,
                    },
                ),
                MenuItem::action(
                    fl!("menus-find-next"),
                    MenuCommand {
                        command: Command::FindNext,
                    },
                ),
                MenuItem::action(
                    fl!("menus-find-previous"),
                    MenuCommand {
                        command: Command::FindPrevious,
                    },
                ),
                MenuItem::action(
                    fl!("menus-copy-mode"),
                    MenuCommand {
                        command: Command::CopyMode,
                    },
                ),
                MenuItem::action(
                    fl!("menus-open-scrollback-in-editor"),
                    MenuCommand {
                        command: Command::EditScrollback,
                    },
                ),
                MenuItem::action(
                    fl!("menus-open-notification-target"),
                    MenuCommand {
                        command: Command::OpenNotificationTarget,
                    },
                ),
                MenuItem::action(
                    fl!("menus-toggle-sidebar"),
                    MenuCommand {
                        command: Command::ToggleSidebar,
                    },
                ),
                MenuItem::action(
                    fl!("menus-toggle-status-bar"),
                    MenuCommand {
                        command: Command::ToggleStatusBar,
                    },
                ),
                MenuItem::separator(),
                MenuItem::action(
                    fl!("menus-reconnect"),
                    MenuCommand {
                        command: Command::Reconnect,
                    },
                ),
            ],
        },
        Menu {
            name: fl!("menus-window").into(),
            disabled: false,
            items: vec![
                // Without this item Cmd-M has no key equivalent and does
                // nothing; the pane zoom above is unrelated to the window.
                #[cfg(target_os = "macos")]
                MenuItem::action(fl!("menus-minimize"), Minimize),
                #[cfg(target_os = "macos")]
                MenuItem::separator(),
                MenuItem::action(
                    fl!("menus-new-window"),
                    MenuCommand {
                        command: Command::NewWindow,
                    },
                ),
                MenuItem::action(
                    fl!("menus-move-workspace-to-new-window"),
                    MenuCommand {
                        command: Command::MoveWorkspaceToNewWindow,
                    },
                ),
                MenuItem::action(
                    fl!("menus-cycle-through-windows"),
                    MenuCommand {
                        command: Command::CycleWindows,
                    },
                ),
                MenuItem::action(
                    fl!("menus-close-window"),
                    MenuCommand {
                        command: Command::CloseWindow,
                    },
                ),
                MenuItem::separator(),
                MenuItem::action(fl!("menus-logs"), ShowLogs),
            ],
        },
    ];
    if config.features.qa_menu {
        menus.push(qa_menu());
    }
    menus
}

/// Previews and test actions for checking the app's surfaces by hand.
fn qa_menu() -> Menu {
    let pseudo = crate::i18n::shown_pseudo();
    Menu {
        name: fl!("menus-qa").into(),
        disabled: false,
        items: vec![
            MenuItem::action(fl!("menus-qa-play-sound"), PlaySound),
            MenuItem::action(fl!("menus-qa-ring-bell"), RingBellPreview),
            MenuItem::action(fl!("menus-qa-slow-animations"), ToggleSlowAnimations)
                .checked(crate::motion::is_slow()),
            MenuItem::action(
                fl!("menus-qa-pseudo-accented"),
                TogglePseudoLocale {
                    pseudo: Pseudo::Accented,
                },
            )
            .checked(pseudo == Some(Pseudo::Accented)),
            MenuItem::action(
                fl!("menus-qa-pseudo-bidi"),
                TogglePseudoLocale {
                    pseudo: Pseudo::Bidi,
                },
            )
            .checked(pseudo == Some(Pseudo::Bidi)),
            #[cfg(any(target_os = "macos", windows))]
            MenuItem::action(
                fl!("menus-qa-badge-enable"),
                crate::actions::SetBadgePreview { enabled: true },
            ),
            #[cfg(any(target_os = "macos", windows))]
            MenuItem::action(
                fl!("menus-qa-badge-disable"),
                crate::actions::SetBadgePreview { enabled: false },
            ),
            MenuItem::separator(),
            MenuItem::action(
                fl!("menus-qa-toast-needs-attention"),
                ShowToastPreview {
                    kind: SemanticNotificationKind::NeedsAttention,
                },
            ),
            MenuItem::action(
                fl!("menus-qa-toast-finished"),
                ShowToastPreview {
                    kind: SemanticNotificationKind::Finished,
                },
            ),
            MenuItem::action(
                fl!("menus-qa-toast-update-installed"),
                ShowToastPreview {
                    kind: SemanticNotificationKind::UpdateInstalled,
                },
            ),
            MenuItem::action(
                fl!("menus-qa-toast-custom"),
                ShowToastPreview {
                    kind: SemanticNotificationKind::Custom,
                },
            ),
            MenuItem::separator(),
            MenuItem::action(
                fl!("menus-qa-notification"),
                crate::actions::ShowSystemNotificationPreview,
            ),
        ],
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests;
