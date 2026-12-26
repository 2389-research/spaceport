# The Settings window: its frame, section list, search, and footer, and the
# title and description of every row search can find (catalog.rs), which
# the pages show the rows by too. Each page's other text has its own file.

settings-title = Settings
settings-search-placeholder = Search settings
settings-sections-label = Settings sections
settings-sections = Sections
settings-results = Results
settings-search-empty = No settings match.
# A search result: the page it is on, then the row's title.
settings-search-result = { $section } › { $title }
settings-loading = Loading preferences…
settings-finishing = Finishing preferences before closing…
settings-saved = All changes saved.
# $drafts lists the unsaved parts, each one of the settings-draft- messages.
settings-unsaved = Unsaved: { $drafts } — saved when this window closes
# The same footer line while a session identity preview is among the drafts:
# closing the window discards that preview (PF-02), so the line cannot promise
# the close saves it; Save now or the page's Keep changes does.
settings-unsaved-identity = Unsaved: { $drafts } — Save now keeps them; closing keeps theme, layout and sidebar, not session identity
settings-draft-theme = theme
settings-draft-layout = layout
settings-draft-sidebar = sidebar
settings-draft-session-identity = session identity
settings-save-now = Save now
settings-reload = Reload
settings-error-system-appearance = Apply system appearance: { $error }
# Which app a setting belongs to, as a tag beside it.
settings-source-herdr = Herdr
settings-source-herdr-ui = Spaceport
# The footer after a save: what went wrong saving or reading the files back.
settings-saved-unreloaded = Saved; could not reload current preferences
settings-save-failed-reloaded = Save failed; reloaded current preferences
settings-save-failed = Save failed; reload before editing again
settings-saved-daemon-unqueued = Saved; daemon reload not queued: { $error }
settings-error-save = Save settings: { $error }
settings-error-reload = Could not reload settings; keeping current preferences: { $error }
settings-error-load-herdr = Load Herdr settings: { $error }

## Shared by the pages' controls.

# Why rows that edit Herdr's own file are disabled.
settings-shared-read-only = Herdr's settings are read-only on this platform.
settings-shared-unavailable = Herdr's settings are unavailable. Reload to retry.
# The first entry of a dropdown that can follow Herdr's file, with the
# value Herdr has; the other entries override it.
settings-use-herdr = Use Herdr setting · { $value }
settings-on = On
settings-off = Off
# Where a notification appears in the window.
settings-position-top-left = Top left
settings-position-top-center = Top center
settings-position-top-right = Top right
settings-position-bottom-left = Bottom left
settings-position-bottom-center = Bottom center
settings-position-bottom-right = Bottom right
# Under a number field with steppers: the values it takes.
settings-number-range = { $min } to { $max }
# Units after a number field's value.
settings-unit-percent = %
settings-unit-pixels = px
settings-unit-seconds = s
# A host with no colour of its own, in place of a colour's hex code.
settings-swatch-none = none

## Groups of pages in the section list.

settings-group-appearance = Appearance
settings-group-behaviour = Behaviour
settings-group-connect = Connect
settings-group-advanced = Advanced

## Pages, and the line under each page's title.

settings-section-general = General
settings-section-theme = Theme
settings-section-sidebar = Sidebar
settings-section-indicators = Indicators
settings-section-fonts = Fonts
settings-section-status-bar = Status bar
settings-section-session-identity = Session identity
settings-section-tabs-and-panes = Tabs & panes
settings-section-notifications = Notifications
settings-section-integrations = Integrations
settings-section-sharing = Sharing
settings-section-configuration = Configuration
settings-lead-theme = Hover a theme to try it in the app; click to keep it.
settings-lead-sidebar = Changes apply to every open window immediately.
settings-lead-indicators = How agent status shows in the sidebar, tabs and the collapsed rail. Working always moves; reduced motion holds it still.
settings-lead-fonts = Each face can have its own family and size.
settings-lead-status-bar = Which items the bottom bar shows, and how compactly.
settings-lead-session-identity = Off by default. A badge names the session a pane holds, and nothing outside this page shows or turns it on.
settings-lead-integrations = Agents Herdr can launch and track.
settings-lead-sharing = Share this instance's presence, and list the instances that share with you. Counts only: no session name, pane, path or command leaves this machine.
settings-lead-configuration = Files behind these settings. Saved edits reload automatically.

## Rows, in catalog order: each title, then its description.

settings-theme-mode = Appearance
settings-theme-side = Editing
settings-theme-side-description = Which side of the pair the themes below change.
settings-theme-follow = Follow Herdr's theme
settings-theme-follow-description = Use the theme set in Herdr's own config instead of a choice made in Spaceport.
settings-theme-contrast = High contrast
settings-theme-contrast-description = Raise text and marker contrast on every theme.
settings-theme-source = Source
settings-theme-source-description = Ghostty themes apply to this app; Herdr themes are shared.
settings-theme-backdrop = Backdrop
settings-theme-backdrop-description = What shows behind the main window: solid, translucent or a picture.
settings-theme-padding-left = Left
settings-theme-padding-right = Right
settings-theme-padding-right-description = Terminal padding on the right.
settings-theme-padding-top = Top
settings-theme-padding-top-description = Terminal padding above the terminal.
settings-theme-padding-bottom = Bottom
settings-theme-padding-bottom-description = Terminal padding below the terminal.
settings-sidebar-layout = Layout preset
settings-sidebar-layout-description = Row shape and density; spacing below starts from the preset.
settings-sidebar-select = Selection marks
settings-sidebar-select-description = What selecting a workspace highlights beyond its own row.
settings-sidebar-device-footer = Device footer
settings-sidebar-device-footer-description = The device picker and its buttons. Auto shows it with two or more devices.
settings-sidebar-show-agents = Show agents
settings-sidebar-show-agents-description = List running agents in the sidebar.
settings-sidebar-agents-placement = Agents placement
settings-sidebar-agents-placement-description = Their own section below the workspaces, or under the workspace each one runs in.
settings-sidebar-show-agents-header = Show agents header
settings-sidebar-show-agent-idle-age = Show idle age
settings-sidebar-show-agent-idle-age-description = Show how long each agent has been idle in the sidebar and on single-agent tabs. Hiding the age does not affect sorting or Quiet.
settings-sidebar-agent-idle-icon = Idle icon
settings-sidebar-agent-idle-icon-description = Choose a symbol for the idle age, or select Number only to hide the symbol.
settings-sidebar-show-search = Show search
settings-sidebar-show-search-description = The search field above the workspaces.
settings-sidebar-repository-icons = Show repository icons
settings-sidebar-repository-icons-description = The repository owner's avatar at the start of each workspace row.
settings-sidebar-device-icons = Show device icons
settings-sidebar-device-icons-description = A mark before each device's name: this machine, SSH or WSL.
settings-sidebar-show-core-groups = Show Core groups
settings-sidebar-show-core-groups-description = The Core groups section below the workspaces, which lists the groups Core watches.
settings-sidebar-ambient = Ambient scene
settings-sidebar-ambient-description = A faint animated scene behind the sidebar rows: one of seventy-six scenes. Off by default.
settings-sidebar-ambient-colours = Scene colours
settings-sidebar-ambient-colours-description = The theme's own two inks, or the two hues the handoff drew each study in. One study can draw its own pair from its gallery tile.
settings-sidebar-ambient-colours-own = Its own
settings-sidebar-ambient-colours-theme = Theme
settings-sidebar-ambient-ornaments = Frames and readouts
settings-sidebar-ambient-ornaments-description = The edge cues, backlight and readouts drawn around the scene's figure, or the figure alone.
settings-sidebar-ambient-ornaments-all = All
settings-sidebar-ambient-ornaments-none = None
settings-sidebar-indent = Indent
settings-sidebar-indent-description = Pixels each nesting level steps in.
settings-sidebar-row-padding = Row padding
settings-sidebar-row-padding-description = Vertical padding around a row's text. No effect on card layouts.
settings-sidebar-row-gap = Row gap
settings-sidebar-row-gap-description = Space between a row's status dot and its label.
settings-sidebar-host-gap = Host gap
settings-sidebar-host-gap-description = Space between a host header's parts.
settings-sidebar-host-colours = Host colours
settings-sidebar-host-colours-description = Tint a host's header, workspaces, worktrees and agents.
settings-indicators-edge-rail = Edge rail
settings-indicators-edge-rail-description = A bar on the leading edge of each working, blocked, or done row, whichever icons you pick.
settings-indicators-sets = Icons
settings-indicators-sets-description = Dots, Solid, Outline, Tiles, Wave, Braille or Orca status icons. Working always moves.
settings-fonts-terminal = Terminal
settings-fonts-sidebar = Sidebar
settings-fonts-tabs = Tabs
settings-fonts-ui = Interface
settings-fonts-all-row = All faces
settings-status-network-quality = Network latency and loss
settings-status-network-quality-description = Times one TCP connect to 1.1.1.1:443 every 15 seconds from this machine, about a megabyte a day.
settings-status-keep-awake = Keep awake
settings-status-keep-awake-description = The cup keeps the machine from sleeping. System only lets the display sleep and lock, like caffeinate -i. A cup already on keeps its scope until it is turned off and on again.
settings-status-theme = Theme
settings-status-shortcuts = Shortcuts
settings-status-report-issue = Report issue
settings-general-language = Language
settings-general-language-description = The language Spaceport shows. System follows the order of your system's preferred languages. Text without a translation shows in English.
settings-general-app-icon = App icon
settings-general-app-icon-description = The artwork Spaceport shows for itself. macOS draws it in the Dock, and picks up a change at once; Linux and Windows take their icon from the desktop entry and the executable.
settings-general-ports = Show listening ports
settings-general-ports-description = Port chips on workspaces with a dev server.
settings-general-host-load = Show host load
settings-general-host-load-description = CPU and memory beside each host's name; memory is pressure on macOS.
settings-general-smooth-scroll = Smooth scrolling
settings-general-smooth-scroll-description = Scroll terminal history between rows; off steps whole rows.
settings-general-copy-on-select = Copy on select
settings-general-copy-on-select-description = Off: ⌘C / Ctrl-C copies the highlighted selection.
settings-general-copied-toast = Copied notification
settings-general-clipboard-position = Notification position
settings-general-browser-skill = Teach local agents to use Spaceport commands
settings-general-browser-skill-description = Writes spaceport/SKILL.md to the skill folder in ~/.claude and ~/.agents, whichever exist. A production release keeps it current.
settings-general-launch-at-login = Launch at login
settings-general-launch-at-login-description = Open Spaceport when you sign in.
settings-tabs-layout = Tab layout
settings-tabs-layout-description = How tab strips draw their tabs. Also under View > Tab Layout.
settings-tabs-agent-title = Show agent titles on tabs
settings-tabs-agent-title-description = A tab with no name of its own shows its agent's terminal title in place of its number.
settings-tabs-herdr-2 = New terminals use Herdr 2
settings-tabs-herdr-2-description = New tabs on this computer run in herdr-core, with native split panes. Herdr 1 tabs keep running beside them.
settings-tabs-position = Position
settings-tabs-hide-single = Hide with a single tab
settings-tabs-confirm-tab = Confirm before closing a Herdr tab
settings-tabs-confirm-tab-description = When busy: an agent is working or waiting on you.
settings-tabs-confirm-pane = Confirm before closing a pane
settings-tabs-confirm-pane-description = Also for Herdr 2 tabs. When busy: an agent is working, waiting, finished or unclear, or a Herdr 2 program is running. A build or an editor in Herdr 1 closes without asking.
settings-tabs-confirm-when-busy = When busy
settings-tabs-confirm-always = Always
settings-tabs-confirm-never = Never
settings-tabs-focus-follows-mouse = Focus follows mouse
settings-tabs-focus-follows-mouse-description = The pointer chooses the active pane within a split terminal tab.
settings-tabs-pane-history = Restore scrollback after Herdr restarts
settings-tabs-pane-history-description = Experimental. Herdr saves pane output to session-history.json and replays it when the daemon restarts.
settings-notif-delivery = Deliver agent notifications
settings-notif-delivery-description = Spaceport shows them in-app. System uses OS notifications; clicking one opens its pane. Terminal is for other clients only.
settings-notif-finished = Finished notifications
settings-notif-show = Show toasts
settings-notif-delay = Delay
settings-notif-position = Position
settings-notif-sound = Play agent sounds
settings-notif-volume = Volume
settings-notif-volume-description = Sounds and Test play at this level, even when sounds are off.
settings-integrations-search = Integrations
settings-integrations-search-description = Agents Herdr can launch and track.
settings-config-local = Spaceport settings
settings-config-local-description = The file holding Spaceport's own settings on this machine.
settings-config-shared = Herdr configuration
settings-config-shared-description = Herdr's configuration file, which its terminal client reads too.
settings-config-reload = Reload configuration
settings-config-reload-description = Re-reads both files. Does not restart the daemon.

settings-save-queue-full = Too many pending changes. Wait for saving to finish, then try again.
