// ABOUTME: Say what a visible Rex workspace does with each workspace, tab and pane command.
// ABOUTME: Refuse the ones this client asked Rex nothing verified for, and say why.

use crate::{controls::Command, i18n::fl};

/// How a visible Rex workspace answers one command from the catalog. Every
/// command has a row: a new one cannot be added to the catalog without
/// landing in one of these, because [`route`] names them all.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Route {
    /// This window answers it: chrome, palettes and dialogs, a step through the
    /// sidebar's workspaces, tabs or agents, and the Herdr endpoint such a step
    /// lands on. No Rex request is made and none is needed.
    Local,
    /// Rex creates a workspace for it, which its own receipt confirms.
    Create,
    /// Pane focus moves this window's selection. Rex owns the layout and the
    /// server's focus, so no request is made.
    Select,
    /// This client asked Rex nothing that does it, so the command is refused
    /// and [`Refusal`] says why.
    Refused(Refusal),
}

/// Why a visible Rex workspace refuses a command the Herdr backend runs. Each
/// reason is one need this client has not met, so a person or a script learns
/// what would make the command work instead of only that it did not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Refusal {
    /// Rex owns the layout and its panes. Splitting, moving, renaming,
    /// closing or creating a tab or pane needs a request whose partial
    /// outcomes are proven first, which is the R4 evidence gate of the Rex
    /// contract; until then none is asked. Ending a workspace is the one
    /// verified mutation and is offered by its sidebar row action and
    /// `spaceport rex end`, not by a catalog command.
    Unverified,
    /// Stepping back to the pane focused before this one. This window keeps
    /// that history for Herdr endpoints and herdr-core tabs, and a Rex
    /// workspace takes its selection from the server's roster instead.
    History,
    /// Another backend's or another view's command: Herdr's detach and
    /// reconnect, herdr-core's terminals and mirrors, a browser or chat split.
    Elsewhere,
}

impl Refusal {
    /// The sentence a person reads, in the window's flash and in the control
    /// socket's answer alike. `command` is the catalog's name for the command
    /// in the locale shown.
    pub(crate) fn message(self, command: String) -> String {
        match self {
            Self::Unverified => fl!("sidebar-rex-action-unverified", command = command),
            Self::History => fl!("sidebar-rex-action-history", command = command),
            Self::Elsewhere => fl!("sidebar-rex-action-elsewhere", command = command),
        }
    }

    /// Whether the window says so when the command is refused. A person asked
    /// for this workspace, tab or pane in a Rex workspace, so the answer is
    /// theirs to read; another backend's command keeps the silence it has
    /// always had.
    pub(crate) fn explains(self) -> bool {
        matches!(self, Self::Unverified | Self::History)
    }
}

/// What the visible Rex workspace does with `command`.
pub(crate) fn route(command: Command) -> Route {
    use Command::*;
    use Refusal::{Elsewhere, History, Unverified};
    match command {
        // Rex creates a workspace and this window follows its receipt.
        Workspace => Route::Create,
        // The selection moves inside the tab Rex already laid out.
        FocusLeft | FocusRight | FocusUp | FocusDown | NextPane | PreviousPane => Route::Select,
        // Stepping back through panes is kept for the two backends this window
        // places itself.
        LastPane => Route::Refused(History),
        // Rex's layout, tabs and panes change only under a request this client
        // has not verified: R4 in the Rex contract holds every one of them.
        RenameWorkspace | MoveWorkspaceUp | MoveWorkspaceDown => Route::Refused(Unverified),
        Tab | RenameTab | MoveTabPrevious | MoveTabNext | CloseTab | ReopenClosedTab => {
            Route::Refused(Unverified)
        }
        SplitRight | SplitDown | RenamePane | MovePane | EqualizeSplits | Zoom | ClearPane
        | ClosePane | ResizeMode | ResizeLeft | ResizeRight | ResizeUp | ResizeDown | SwapLeft
        | SwapRight | SwapUp | SwapDown => Route::Refused(Unverified),
        // Another backend's or another view's command: a Rex workspace runs
        // none of them, and a key never reaches the Herdr host behind it.
        OpenNotificationTarget
        | NewWindow
        | Find
        | FindNext
        | FindPrevious
        | CopyMode
        | EditScrollback
        | Back
        | Forward
        | NewCoreTerminal
        | MirrorCorePane
        | ReloadConfig
        | Detach
        | Reconnect
        | InstallBrowserSkill
        | SplitEditor
        | CycleWindows => Route::Refused(Elsewhere),
        // Sidebar steps, chrome, palettes, dialogs and quitting answer in this
        // window, whichever runtime fills it.
        //
        // Moving the workspace between this app's windows is one of them: the
        // device keeps observing it, and Rex is asked nothing.
        MoveWorkspaceToNewWindow
        | PreviousWorkspace
        | NextWorkspace
        | WorkspaceNumber(_)
        | PreviousTab
        | NextTab
        | TabNumber(_)
        | PreviousAgent
        | NextAgent
        | AgentNumber(_)
        | ToggleSidebar
        | ToggleStatusBar
        | FocusNextRegion
        | FocusPreviousRegion
        | ToggleZenMode
        | DevicesOverview
        | IncreaseFontSize
        | DecreaseFontSize
        | ResetFontSize
        | Settings
        | Logs
        | Keybinds
        | Sessions
        | Themes
        | AmbientStyle
        | CycleAmbientStyle
        | WorkspacePicker
        | Palette
        | ResumePalette
        | Quit
        | CheckForUpdates
        | About
        | ToggleFullScreen
        | CloseWindow
        | ToggleSessionIdentitySize
        | HideSessionIdentity
        | ShowSessionIdentity
        | RevealCoveredText
        | PeekSessionIdentity
        | ShowTabPanes => Route::Local,
    }
}

/// Whether the window silently does nothing when `command` is run while a Rex
/// workspace is shown: refused for a reason the person is not told, so the
/// dispatcher and the menu row's description read the one rule.
pub(crate) fn refuses_silently(command: Command) -> bool {
    matches!(route(command), Route::Refused(reason) if !reason.explains())
}
