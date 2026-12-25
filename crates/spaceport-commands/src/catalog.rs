//! The one declaration of every catalog command. Each row of the table at
//! the end of this file names a command once, and `catalog!` writes the
//! [`Command`] enum, [`COMMANDS`], and the macOS and Linux default shortcuts
//! from it, so a command cannot have a variant and no row, or the reverse.

use crate::CommandInfo;

/// A plain row is one command:
///
/// ```text
/// Variant, "keybinding_name", "message-id", mac: ["key", ..], linux: ["key", ..];
/// ```
///
/// A numbered row is one `Variant(u8)` and a command for each number listed.
/// The number ends the keybinding name and each shortcut:
///
/// ```text
/// Variant(1 2 3), "keybinding_name_", "message-id", mac: ["key-"], linux: ["key-"],
///     symbols: ["alt-"];
/// ```
///
/// `symbols` holds one more Linux alias prefix per number, for a backend that
/// reports Shift with a digit as the symbol the digit types: `alt-!` beside
/// `alt-shift-1`. A numbered row with no such alias passes `symbols: []`.
///
/// Doc comments above a row document its variant. The `@` rules are the
/// macro's own steps: `@rows` reads one row at a time into the variants and
/// the commands read so far, then writes the items once no row is left.
macro_rules! catalog {
    // Each number is captured as a token rather than a literal, so that the
    // digit still matches the literal of its own symbol arm below.
    (@rows [$($variants:tt)*] [$($commands:tt)*]
        $(#[$meta:meta])*
        $variant:ident($($number:tt)+), $name:literal, $message:literal,
        mac: $mac:tt, linux: $linux:tt, symbols: $symbols:tt;
        $($rest:tt)*
    ) => {
        catalog! {
            @rows
            [$($variants)* $(#[$meta])* $variant(u8),]
            [$($commands)* $({
                [Command::$variant($number)]
                concat!($name, $number), $message,
                catalog!(@numbered $mac $number),
                catalog!(@symbols $linux $symbols $number)
            })+]
            $($rest)*
        }
    };
    (@rows [$($variants:tt)*] [$($commands:tt)*]
        $(#[$meta:meta])*
        $variant:ident, $name:literal, $message:literal,
        mac: [$($mac:literal),*], linux: [$($linux:literal),*];
        $($rest:tt)*
    ) => {
        catalog! {
            @rows
            [$($variants)* $(#[$meta])* $variant,]
            [$($commands)* {
                [Command::$variant] $name, $message, &[$($mac),*], &[$($linux),*]
            }]
            $($rest)*
        }
    };
    (@rows [$($variants:tt)*] [$({
        [$($command:tt)*] $name:expr, $message:expr, $mac:expr, $linux:expr
    })*]) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Deserialize)]
        pub enum Command {
            $($variants)*
        }

        /// In the order the palette and the keybindings window list them.
        pub const COMMANDS: &[CommandInfo] = &[
            $(CommandInfo {
                command: $($command)*,
                name: $name,
                message: $message,
            },)*
        ];

        pub(crate) mod macos {
            use super::Command;

            pub(crate) fn defaults(command: Command) -> &'static [&'static str] {
                match command {
                    $($($command)* => $mac,)*
                    // A number no row lists.
                    _ => &[],
                }
            }
        }

        pub(crate) mod linux {
            use super::Command;

            /// Linux reserves Super for the desktop and Ctrl for terminal programs.
            /// Explicit defaults keep shifted Mac actions from collapsing onto the
            /// same Ctrl-Shift key, and leave Ctrl-Shift-C/V available for the clipboard.
            pub(crate) fn defaults(command: Command) -> &'static [&'static str] {
                match command {
                    $($($command)* => $linux,)*
                    // A number no row lists.
                    _ => &[],
                }
            }
        }
    };
    (@numbered [$($prefix:literal),*] $number:literal) => {
        &[$(concat!($prefix, $number)),*]
    };
    (@symbols [$($prefix:literal),*] [$($symbol:literal),*] 1) => {
        &[$(concat!($prefix, "1"),)* $(concat!($symbol, "!"),)*]
    };
    (@symbols [$($prefix:literal),*] [$($symbol:literal),*] 2) => {
        &[$(concat!($prefix, "2"),)* $(concat!($symbol, "@"),)*]
    };
    (@symbols [$($prefix:literal),*] [$($symbol:literal),*] 3) => {
        &[$(concat!($prefix, "3"),)* $(concat!($symbol, "#"),)*]
    };
    (@symbols [$($prefix:literal),*] [$($symbol:literal),*] 4) => {
        &[$(concat!($prefix, "4"),)* $(concat!($symbol, "$"),)*]
    };
    (@symbols [$($prefix:literal),*] [$($symbol:literal),*] 5) => {
        &[$(concat!($prefix, "5"),)* $(concat!($symbol, "%"),)*]
    };
    (@symbols [$($prefix:literal),*] [$($symbol:literal),*] 6) => {
        &[$(concat!($prefix, "6"),)* $(concat!($symbol, "^"),)*]
    };
    (@symbols [$($prefix:literal),*] [$($symbol:literal),*] 7) => {
        &[$(concat!($prefix, "7"),)* $(concat!($symbol, "&"),)*]
    };
    (@symbols [$($prefix:literal),*] [$($symbol:literal),*] 8) => {
        &[$(concat!($prefix, "8"),)* $(concat!($symbol, "*"),)*]
    };
    (@symbols [$($prefix:literal),*] [$($symbol:literal),*] 9) => {
        &[$(concat!($prefix, "9"),)* $(concat!($symbol, "("),)*]
    };
    ($($rows:tt)*) => {
        catalog! { @rows [] [] $($rows)* }
    };
}

// The order is the palette's and the keybindings window's, so it is not
// sorted. Each `"keybinding_name"` is a key of the config file's
// `[keybindings]`: renaming one breaks existing configs.
//
// A Linux and Windows default keeps Ctrl-Alt away from a letter wherever the
// app can, because Windows reports AltGr as Ctrl-Alt: a row bound to
// Ctrl-Alt-N would take the `ń` a Polish layout types. The second-tier rows
// keep Ctrl-Alt-Shift, which no layout was checked against: where a layout has
// a capital of its AltGr letter, AltGr-Shift types it, and Ctrl-Alt-Shift with
// an arrow or with `r` may be a GNOME key. Those rows keep their chords until
// a real keyboard says otherwise.
catalog! {
    OpenNotificationTarget, "open_notification_target", "commands-open-notification-target",
        mac: ["cmd-alt-n"], linux: ["ctrl-alt-shift-u"];
    Logs, "logs", "commands-logs", mac: [], linux: [];
    // Ctrl-Shift-N, as Windows Terminal opens a window. Ctrl-Alt-N is a
    // letter on an AltGr layout, where AltGr is Ctrl-Alt on Windows.
    NewWindow, "new_window", "commands-new-window",
        mac: ["cmd-alt-shift-n"], linux: ["ctrl-shift-n"];
    Workspace, "new_workspace", "commands-new-workspace",
        mac: ["cmd-shift-n"], linux: ["ctrl-alt-shift-n"];
    PreviousWorkspace, "previous_workspace", "commands-previous-workspace", mac: [], linux: [];
    NextWorkspace, "next_workspace", "commands-next-workspace", mac: [], linux: [];
    WorkspaceNumber(1 2 3 4 5 6 7 8 9), "focus_workspace_", "commands-focus-workspace",
        mac: [], linux: [], symbols: [];
    RenameWorkspace, "rename_workspace", "commands-rename-workspace", mac: [], linux: [];
    /// Moves the selected workspace one row up its sidebar list, as a drag
    /// of its row does.
    MoveWorkspaceUp, "move_workspace_up", "commands-move-workspace-up", mac: [], linux: [];
    /// Moves the selected workspace one row down its sidebar list.
    MoveWorkspaceDown, "move_workspace_down", "commands-move-workspace-down",
        mac: [], linux: [];
    /// Moves the workspace this window shows into a window of its own, which
    /// draws it; this window keeps the device's list and offers to take it
    /// back.
    // Unbound: the gesture is the Rex tab's menu row, and a chord would take a
    // key from the terminal, as IN-01 asks of every new one.
    MoveWorkspaceToNewWindow, "move_workspace_to_new_window",
        "commands-move-workspace-to-new-window", mac: [], linux: [];
    Tab, "new_tab", "commands-new-tab", mac: ["cmd-t"], linux: ["ctrl-shift-t"];
    SplitRight, "split_right", "commands-split-right", mac: ["cmd-d"], linux: ["ctrl-shift-d"];
    SplitDown, "split_down", "commands-split-down",
        mac: ["cmd-shift-d"], linux: ["ctrl-alt-shift-d"];
    // A pane program pages its own output with Ctrl-PageDown and Ctrl-PageUp.
    NextTab, "next_tab", "commands-next-tab", mac: ["cmd-shift-]"], linux: ["ctrl-shift-pagedown"];
    PreviousTab, "previous_tab", "commands-previous-tab",
        mac: ["cmd-shift-["], linux: ["ctrl-shift-pageup"];
    MoveTabPrevious, "move_tab_previous", "commands-move-tab-previous", mac: [], linux: [];
    MoveTabNext, "move_tab_next", "commands-move-tab-next", mac: [], linux: [];
    RenameTab, "rename_tab", "commands-rename-tab", mac: [], linux: [];
    /// Lists the panes of the tab in use, as resting the pointer on it does.
    ShowTabPanes, "show_tab_panes", "commands-show-tab-panes", mac: [], linux: [];
    FocusLeft, "focus_left", "commands-focus-left",
        mac: ["cmd-alt-left"], linux: ["ctrl-alt-shift-left"];
    FocusRight, "focus_right", "commands-focus-right",
        mac: ["cmd-alt-right"], linux: ["ctrl-alt-shift-right"];
    FocusUp, "focus_up", "commands-focus-up", mac: ["cmd-alt-up"], linux: ["ctrl-alt-shift-up"];
    FocusDown, "focus_down", "commands-focus-down",
        mac: ["cmd-alt-down"], linux: ["ctrl-alt-shift-down"];
    NextPane, "next_pane", "commands-next-pane",
        mac: ["cmd-alt-]"], linux: ["ctrl-alt-shift-]", "ctrl-alt-}"];
    PreviousPane, "previous_pane", "commands-previous-pane",
        mac: ["cmd-alt-["], linux: ["ctrl-alt-shift-[", "ctrl-alt-{"];
    LastPane, "last_pane", "commands-last-pane", mac: [], linux: [];
    /// Back through the panes this endpoint has focused.
    // Back and Forward name both spellings of a shifted bracket, as the font
    // keys name both spellings of a shifted `=`: a host that reports Shift
    // with the symbol it types never sends `ctrl-shift-[`.
    Back, "back", "commands-back", mac: ["cmd-["], linux: ["ctrl-shift-[", "ctrl-{"];
    Forward, "forward", "commands-forward", mac: ["cmd-]"], linux: ["ctrl-shift-]", "ctrl-}"];
    SwapLeft, "swap_pane_left", "commands-swap-pane-left", mac: [], linux: [];
    SwapRight, "swap_pane_right", "commands-swap-pane-right", mac: [], linux: [];
    SwapUp, "swap_pane_up", "commands-swap-pane-up", mac: [], linux: [];
    SwapDown, "swap_pane_down", "commands-swap-pane-down", mac: [], linux: [];
    ResizeLeft, "resize_pane_left", "commands-resize-pane-left", mac: [], linux: [];
    ResizeRight, "resize_pane_right", "commands-resize-pane-right", mac: [], linux: [];
    ResizeUp, "resize_pane_up", "commands-resize-pane-up", mac: [], linux: [];
    ResizeDown, "resize_pane_down", "commands-resize-pane-down", mac: [], linux: [];
    ResizeMode, "resize_mode", "commands-resize-mode", mac: [], linux: [];
    /// Evens every split in the focused tab, as a double-click on a border does.
    EqualizeSplits, "equalize_splits", "commands-equalize-splits", mac: [], linux: [];
    RenamePane, "rename_pane", "commands-rename-pane", mac: [], linux: [];
    MovePane, "move_pane", "commands-move-pane", mac: [], linux: [];
    Zoom, "toggle_zoom", "commands-toggle-zoom",
        mac: ["cmd-shift-enter"], linux: ["ctrl-shift-enter"];
    ClearPane, "clear_pane", "commands-clear-pane", mac: ["cmd-k"], linux: ["ctrl-shift-k"];
    Find, "find", "commands-find", mac: ["cmd-f"], linux: ["ctrl-shift-f"];
    FindNext, "find_next", "commands-find-next", mac: ["cmd-g"], linux: ["ctrl-g"];
    FindPrevious, "find_previous", "commands-find-previous",
        mac: ["cmd-shift-g"], linux: ["ctrl-shift-g"];
    CopyMode, "copy_mode", "commands-copy-mode", mac: ["cmd-shift-c"], linux: ["ctrl-alt-shift-c"];
    EditScrollback, "edit_scrollback", "commands-edit-scrollback", mac: [], linux: [];
    ClosePane, "close_pane", "commands-close-pane", mac: ["cmd-w"], linux: ["ctrl-shift-w"];
    CloseTab, "close_tab", "commands-close-tab", mac: ["cmd-shift-w"], linux: ["ctrl-alt-shift-w"];
    /// Reopens the focused workspace's most recently closed tab.
    // Ctrl-Shift-T is New Tab here, so its partner gains Alt.
    ReopenClosedTab, "reopen_closed_tab", "commands-reopen-closed-tab",
        mac: ["cmd-shift-t"], linux: ["ctrl-alt-shift-t"];
    TabNumber(1 2 3 4 5 6 7 8 9), "focus_tab_", "commands-focus-tab",
        mac: ["cmd-"], linux: ["ctrl-shift-"], symbols: ["ctrl-"];
    PreviousAgent, "previous_agent", "commands-previous-agent", mac: [], linux: [];
    NextAgent, "next_agent", "commands-next-agent", mac: [], linux: [];
    AgentNumber(1 2 3 4 5 6 7 8 9), "focus_agent_", "commands-focus-agent",
        mac: [], linux: [], symbols: [];
    ToggleSidebar, "toggle_sidebar", "commands-toggle-sidebar",
        mac: ["cmd-b"], linux: ["ctrl-shift-b"];
    ToggleStatusBar, "toggle_status_bar", "commands-toggle-status-bar",
        mac: ["cmd-alt-b"], linux: ["ctrl-alt-b"];
    /// Moves keyboard focus to the next of the terminal, the title bar, the
    /// sidebar, and the status bar, where Tab moves between controls.
    // F6 is Windows' own region key, and mc and htop take it in a pane, so
    // the app keeps the F6 name under its own Ctrl prefix.
    FocusNextRegion, "focus_next_region", "commands-focus-next-region",
        mac: ["cmd-f6"], linux: ["ctrl-f6"];
    FocusPreviousRegion, "focus_previous_region", "commands-focus-previous-region",
        mac: ["cmd-shift-f6"], linux: ["ctrl-shift-f6"];
    /// Hides the window's chrome and every group but the one in use.
    ToggleZenMode, "toggle_zen_mode", "commands-toggle-zen-mode",
        mac: ["ctrl-cmd-z"], linux: ["ctrl-shift-z"];
    /// Folds this window's session identity to the tab, or unfolds it again.
    // The badge's own click does the same. No chord: IN-01 keeps printable
    // keys, and every shipped shortcut, with the terminal.
    ToggleSessionIdentitySize, "toggle_session_identity_size",
        "commands-toggle-session-identity-size", mac: [], linux: [];
    /// Hides this window's session identity until [`ShowSessionIdentity`].
    HideSessionIdentity, "hide_session_identity", "commands-hide-session-identity",
        mac: [], linux: [];
    /// Shows a session identity hidden with [`HideSessionIdentity`].
    ShowSessionIdentity, "show_session_identity", "commands-show-session-identity",
        mac: [], linux: [];
    /// Uncovers the pane's text under the badge for five seconds.
    RevealCoveredText, "reveal_covered_text", "commands-reveal-covered-text",
        mac: [], linux: [];
    /// Hides this window's session identity while the key is held.
    // Shipped unbound: IN-01 and the PRD's decisions section both leave the
    // Peek chord to a reader who has verified one, so the row exists to be
    // bound and names no default of its own.
    PeekSessionIdentity, "peek_session_identity", "commands-peek-session-identity",
        mac: [], linux: [];
    DevicesOverview, "devices_overview", "commands-devices-overview", mac: [], linux: [];
    /// Starts a shell in herdr-core (Herdr 2) and shows it in a tab.
    NewCoreTerminal, "new_core_terminal", "commands-new-core-terminal", mac: [], linux: [];
    /// Opens a watch-only view of the focused herdr-core pane in a new tab.
    MirrorCorePane, "mirror_core_pane", "commands-mirror-core-pane", mac: [], linux: [];
    // GPUI drops Shift from punctuation: the physical Ctrl-Shift keys
    // arrive as their symbols on Linux (for example Ctrl-Shift-- as Ctrl-_).
    IncreaseFontSize, "increase_font_size", "commands-increase-font-size",
        mac: ["cmd-=", "cmd-+"], linux: ["ctrl-shift-=", "ctrl-shift-+", "ctrl-+"];
    DecreaseFontSize, "decrease_font_size", "commands-decrease-font-size",
        mac: ["cmd--"], linux: ["ctrl-shift--", "ctrl-_"];
    ResetFontSize, "reset_font_size", "commands-reset-font-size",
        mac: ["cmd-0"], linux: ["ctrl-shift-0", "ctrl-)"];
    Settings, "settings", "commands-settings", mac: ["cmd-,"], linux: ["ctrl-shift-,", "ctrl-<"];
    ReloadConfig, "reload_config", "commands-reload-config", mac: [], linux: [];
    Keybinds, "keybindings", "commands-keybindings", mac: ["cmd-/"], linux: ["ctrl-shift-/", "ctrl-?"];
    Sessions, "sessions", "commands-sessions", mac: ["cmd-shift-s"], linux: ["ctrl-shift-s"];
    Themes, "themes", "commands-themes", mac: [], linux: [];
    /// Opens the ambient gallery beside the sidebar, where a pick keeps only
    /// `[sidebar] ambient`.
    AmbientStyle, "ambient_style", "commands-ambient-style", mac: [], linux: [];
    /// Steps the sidebar to the next ambient style, wrapping from the last back
    /// to off, and keeps only `[sidebar] ambient`.
    CycleAmbientStyle, "cycle_ambient_style", "commands-cycle-ambient-style", mac: [], linux: [];
    WorkspacePicker, "workspace_picker", "commands-workspace-picker",
        mac: ["cmd-p"], linux: ["ctrl-alt-shift-p"];
    Palette, "command_palette", "commands-command-palette",
        mac: ["cmd-shift-p"], linux: ["ctrl-shift-p"];
    /// Reopen the palette as it was last left: query, filters, and selection.
    ResumePalette, "resume_palette", "commands-resume-palette",
        mac: ["cmd-shift-r"], linux: ["ctrl-alt-shift-r"];
    Detach, "detach", "commands-detach", mac: [], linux: [];
    Reconnect, "reconnect", "commands-reconnect", mac: [], linux: [];
    Quit, "quit", "commands-quit", mac: ["cmd-q"], linux: ["ctrl-shift-q"];
    CheckForUpdates, "check-for-updates", "commands-check-for-updates", mac: [], linux: [];
    About, "about", "commands-about", mac: [], linux: [];
    InstallBrowserSkill, "install_browser_skill", "commands-install-browser-skill",
        mac: [], linux: [];
    SplitEditor, "split_editor", "commands-split-editor",
        mac: ["cmd-\\"], linux: ["ctrl-shift-\\", "ctrl-|"];
    // F11 full screen and F6 belong to the pane programs a terminal runs.
    ToggleFullScreen, "toggle_full_screen", "commands-toggle-full-screen",
        mac: ["ctrl-cmd-f"], linux: ["ctrl-shift-f11"];
    CycleWindows, "cycle_windows", "commands-cycle-windows",
        mac: ["cmd-`"], linux: ["ctrl-shift-`", "ctrl-~"];
    /// Closes the window it runs in, leaving the daemon and its terminals.
    // Tiling compositors such as Hyprland draw no close button.
    CloseWindow, "close_window", "commands-close-window",
        mac: ["cmd-alt-shift-w"], linux: ["ctrl-alt-w"];
}
