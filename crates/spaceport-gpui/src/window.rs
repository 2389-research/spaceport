// ABOUTME: Hold the presentation state and workers for one Spaceport window.
// ABOUTME: Poll only the active backend when a terminal fixture owns the window.
//! The window entity: the state one GPUI window owns for one client of one
//! daemon, and the poll task that folds worker results into it. Behavior is
//! split by responsibility across the submodules below; the fields live here
//! because every one of them describes this window's own presentation state.

mod accessibility;
mod announcement;
mod backdrop;
pub(crate) mod chrome_focus;
pub(crate) mod clipboard;
#[cfg(target_os = "macos")]
pub(crate) use clipboard::macos::run_helper as run_clipboard_helper;
mod commands;
mod config_diagnostic;
mod construct;
mod copy_mode;
mod device_themes;
mod double_shift;
pub(crate) mod file_drop;
mod file_links;
mod find;
mod flash;
pub(crate) use commands::Refusal;
pub(crate) use commands::run_window_command;
pub(crate) use flash::Flash;
pub(crate) use zen::slide_start;
mod function_keys;
pub(crate) mod identity;
pub(crate) mod image_source;
mod images;
mod input;
mod layout_save;
pub(crate) use layout_save::LayoutSaves;
mod lifecycle;
pub(crate) use lifecycle::reasserts;
mod links;
mod monitors;
pub(crate) use links::PressedLink;
#[cfg(test)]
pub(crate) use links::PressedTarget;
mod mouse;
mod navigate;
mod pending_input;
pub(crate) mod prefix;
mod reconnecting;
mod regions;
mod render;
mod report_issue;
mod select_hint;
mod selection;
mod server_keys;
mod sound;
mod status_bar;
pub(crate) mod system_notifications;
pub(crate) mod tab_card;
mod tab_drag;
#[cfg(target_os = "macos")]
mod tab_float;
mod tab_ghost;
pub(crate) mod tab_start;
mod tab_strip;
mod tab_tear;
mod toasts;
mod transfers;
pub(crate) mod wsl_drop;
mod zen;
#[cfg(test)]
pub(crate) use transfers::tests::Peer as MockPeer;

#[cfg(test)]
mod agent_model_tests;
#[cfg(test)]
mod chrome_focus_tests;
#[cfg(test)]
mod font_size_tests;
#[cfg(all(test, feature = "integration-test"))]
mod idle_reassert_tests;
#[cfg(test)]
mod key_action_tests;
#[cfg(all(test, feature = "integration-test"))]
mod resize_tests;
#[cfg(test)]
mod shortcut_tests;
#[cfg(test)]
mod status_bar_tests;
#[cfg(test)]
mod tests;

#[cfg(feature = "integration-test")]
use crate::smoke;
use crate::{
    config, endpoint, menu,
    navigation::OwnedNavigationTarget,
    preferences,
    presentation::Presentation,
    sessions, sidebar,
    state::LiveState,
    terminal::{Selection, WheelAccumulator},
    terminal_painter,
};
use gpui::{prelude::*, *};
use spaceport_client::ConnectOptions;
use spaceport_sidebar::device_scope::DeviceScope;

pub(crate) use server_keys::ActiveServerKeymap;

pub(crate) struct SpaceportWindow {
    // keep-sorted start
    /// Another window may take the app's one About song from this box.
    pub(crate) _about_music: Subscription,
    pub(crate) _activation: Subscription,
    pub(crate) _appearance: Subscription,
    pub(crate) _browser_tabs: Subscription,
    pub(crate) _device_tags: Subscription,
    pub(crate) _host_theme: Subscription,
    /// The key whose chord holds Peek, so its release ends the hold.
    pub(crate) _identity_keys: Subscription,
    /// Another window may mute or unmute what this one shows.
    pub(crate) _notification_mutes: Subscription,
    pub(crate) _poll: Task<()>,
    pub(crate) _prefix_interceptor: Subscription,
    /// Hands back the workspace a closed window held for this one.
    #[cfg(any(target_os = "macos", target_os = "linux", test))]
    pub(crate) _rex_give_back: Subscription,
    /// Gives a closed window's Rex surface back to its device.
    #[cfg(any(target_os = "macos", target_os = "linux", test))]
    pub(crate) _rex_surface: Subscription,
    pub(crate) _sidebar_invalidation: Subscription,
    /// Clears `chrome_region` when the terminal takes focus back.
    pub(crate) _terminal_focus: Subscription,
    /// Lists again the tabs carried off to a window that closed.
    pub(crate) _window_closed: Subscription,
    /// Another window may edit a note this one shows.
    pub(crate) _worktree_notes: Subscription,
    /// The About box's own state while it is open: the route it draws, the scene
    /// it shows and what the reader has done to it. Replaced by every open, so a
    /// redraw never changes the scene under the reader and nothing survives the
    /// close.
    pub(crate) about: crate::about::AboutSession,
    /// The stage's frame handoff, one an open: the picture the reader is looking
    /// at, the job drawing the next one and the textures the window no longer
    /// paints. See [`crate::about::FrameView`].
    pub(crate) about_frame: Entity<crate::about::FrameView>,
    /// The box's own sound: the stream, the song it plays and the score it is
    /// waiting on. One an open, and replaced by every open, so nothing of the
    /// last box is heard. See [`crate::about::Music`].
    pub(crate) about_music: crate::about::Music,
    /// When the box was last handed the window's time, so a frame hands it the
    /// seconds that have run since and no more than
    /// [`crate::about::scene::FPS`] a second.
    pub(crate) about_since: Option<std::time::Instant>,
    pub(crate) active: bool,
    /// The activity bar's panel and filter.
    pub(crate) activity: sidebar::Activity,
    pub(crate) agent_section_folds: std::collections::BTreeSet<sidebar::AgentSection>,
    pub(crate) agent_sort: preferences::AgentSort,
    /// Whether the user chose the sort with the panel toggle, now or in a
    /// stored session. Until then the daemon's `ui.agent_panel_sort` decides,
    /// including after a config reload, as upstream's manual override does.
    pub(crate) agent_sort_modified: bool,
    /// The ambient lane grip's keyboard focus, so arrows step the lane while it
    /// holds the keyboard rather than moving between controls.
    pub(crate) ambient_lane_focus: FocusHandle,
    /// The runs of the panel the sidebar's own parts fill, as the ambient layer
    /// behind its rows last measured them.
    pub(crate) ambient_occupancy: spaceport_sidebar::ambient::Occupancy,
    /// The ambient scene's own view, beside the sidebar's rows; see
    /// `sidebar::AmbientView`.
    pub(crate) ambient_view: Entity<sidebar::AmbientView>,
    /// A tab torn off another window, waiting for its host to be listed.
    pub(crate) arrival: Option<(tab_tear::TornTab, AnyWindowHandle)>,
    /// The picture and platform appearance `[backdrop]` asks for.
    pub(crate) backdrop: backdrop::State,
    pub(crate) bell: crate::bell::Bell,
    /// The blink half this window asked for last, for the herdr surface's
    /// cursor. Kept apart from every pane view's own, which share the painter.
    pub(crate) blink_asked: terminal_painter::BlinkAsked,
    pub(crate) bounds: Bounds<Pixels>,
    /// Briefing's own answer draft for the chosen row's pending question, kept
    /// on the window so a terminal trip does not drop it; see
    /// [`crate::briefing::question`].
    pub(crate) briefing_draft: crate::briefing::question::Draft,
    /// The visit this window left for a terminal, kept for the person's return
    /// to Briefing; see [`crate::briefing::return_path`].
    pub(crate) briefing_return: crate::briefing::return_path::DesktopReturn,
    /// The open Briefing roster and chosen row's detail across the window's
    /// body; see [`crate::briefing::surface`].
    pub(crate) briefing_surface: Option<crate::briefing::BriefingSurface>,
    /// Browser tabs this window shows, and its pages for them.
    pub(crate) browser: crate::browser::Browser,
    pub(crate) catalog: endpoint::Catalog,
    pub(crate) cell_width: f32,
    /// Native views of the `herdr-acp` chats in this daemon's panes.
    pub(crate) chats: crate::chat::Chats,
    /// The chrome region whose controls take Tab; see `chrome_focus`.
    pub(crate) chrome_region: Option<chrome_focus::Region>,
    pub(crate) config: config::Config,
    pub(crate) config_load: Option<Task<()>>,
    pub(crate) config_load_revision: u64,
    pub(crate) config_watch: Option<Task<()>>,
    /// The terminal size the last loaded config asked for. Increase/decrease
    /// write straight to `config.terminal.size`, so this is what Reset Font
    /// Size restores; a session adjustment never reaches disk.
    pub(crate) configured_terminal_size: f32,
    /// Keyboard copy mode, when it holds the keyboard.
    pub(crate) copy_mode: Option<copy_mode::CopyModeState>,
    /// The launch target a restored window opens once its Core group is gone,
    /// and nothing for a window opened for a group now.
    pub(crate) core_fallback: Option<spaceport_client::ConnectTarget>,
    /// herdr-core (Herdr 2): the connection and the terminal tabs it shows.
    pub(crate) core_terminals: crate::core_terminals::CoreTerminals,
    /// Prepared daemon announcement and release notes text.
    pub(crate) daemon_text: crate::release_notes::DaemonText,
    /// Notes waiting for their agents to be ready for them.
    /// A press on a device's header that may lift it for reordering.
    pub(crate) device_drag: Option<sidebar::DeviceDrag>,
    /// The devices the sidebar lists.
    pub(crate) device_filter: DeviceScope,
    /// The device IDs in the order the user dragged them into; see
    /// `endpoint::order`.
    pub(crate) device_order: Vec<String>,
    /// The tag the sidebar's switch narrows the list to.
    pub(crate) device_tag_filter: Option<String>,
    /// The sections folded in the sidebar, for this run like a host's fold;
    /// see `sidebar::tag_groups`.
    pub(crate) device_tag_folds: std::collections::HashSet<Option<String>>,
    /// This app's copy of every device's tags.
    pub(crate) device_tags: std::sync::Arc<crate::device_tags::Tags>,
    /// Each saved device's terminal theme, read off the UI thread.
    pub(crate) device_themes: device_themes::DeviceThemes,
    /// The Devices overview's activity history and open tabs.
    pub(crate) devices_overview: crate::devices_overview::Overview,
    pub(crate) endpoints: Vec<endpoint::Endpoint>,
    pub(crate) file_transfer: transfers::FileTransfer,
    /// The find bar, over the pane it searches.
    pub(crate) find: Option<find::FindBar>,
    /// How the find bar was left over each pane, to bring it back there.
    pub(crate) find_memory: crate::find::memory::Memory,
    /// The brief message over the terminal, and when it stops showing.
    pub(crate) flash: Option<(Flash, std::time::Instant)>,
    pub(crate) flash_motion: flash::Motion,
    pub(crate) focus: FocusHandle,
    /// Each group's picture on screen, and the cached view painting it; see
    /// `group_terminals::picture`. A frame that changed nothing else replays
    /// those scenes instead of painting the groups' grids again.
    pub(crate) group_pictures: Vec<crate::group_terminals::GroupPicture>,
    /// The connection behind each terminal group of this window's split
    /// layouts, and the groups whose connections are parked or retrying; see
    /// `group_terminals`. It holds connections, presentation and painters, none
    /// of which a tab's own state names, so the window owns it rather than the
    /// browser that decides which group shows which tab.
    pub(crate) group_terminals: crate::group_terminals::GroupTerminals,
    /// Unknown keys in the GUI config, ignored but reported; follows `config`.
    pub(crate) gui_config_diagnostic: crate::config_diagnostic::ConfigDiagnostic,
    pub(crate) held_keys: crate::terminal::HeldKeys,
    /// Every watched host's CPU and memory load, sampled on its own thread.
    pub(crate) host_load: crate::host_load::HostLoad,
    /// The sidebar row the pointer is resting on, waiting to open its menu.
    pub(crate) hover: Option<sidebar::HoverRest>,
    /// The menu that resting opened, which the pointer closes by leaving it.
    pub(crate) hover_menu: Option<sidebar::HoverMenu>,
    /// The list scrolled under a still pointer, so the row it now covers waits
    /// for the pointer to move over it before its dwell counts. The point is
    /// where the pointer stood when the scroll voided the claim: an entry there
    /// reports the row slid under, and one past the slop is the pointer's own
    /// move.
    pub(crate) hover_scrolled: Option<Point<Pixels>>,
    pub(crate) hovered_terminal_link: bool,
    /// Names the missing icon font once a pane draws an icon it lacks.
    pub(crate) icon_font_notice: crate::icon_font_notice::IconFontNotice,
    /// This window's session identities: the slots and suffixes it accepted,
    /// its own fold, and the badge over the focused pane's corner (LY-01–LY-03).
    /// Nothing here is a preference; see `window::identity`.
    pub(crate) identity: identity::Identity,
    #[cfg(feature = "integration-test")]
    pub(crate) input_probe: smoke::InputProbe,
    pub(crate) integrations: crate::integrations::Integrations,
    /// What a key code types in the active layout, to restore a dropped Shift.
    pub(crate) key_layout: fn(u16) -> Option<prefix::KeyChars>,
    /// The key code and Shift of the key being handled, from AppKit's event.
    pub(crate) key_press: fn() -> Option<(u16, bool)>,
    /// The keymap `config` was resolved into when it loaded. Built beside the
    /// settings it came from, so a change to either arrives as one pair.
    pub(crate) keymap: spaceport_keymap::Keymap,
    /// When this window last forwarded user input; gates re-claiming a frame another client sized.
    pub(crate) last_input: Option<std::time::Instant>,
    /// The last pointer position over the panes, so a move event that did not move is not use.
    pub(crate) last_pointer: Option<Point<Pixels>>,
    pub(crate) last_queued_options: Option<ConnectOptions>,
    pub(crate) links: links::DaemonLinks,
    pub(crate) listening_ports: crate::listening_ports::ListeningPorts,
    pub(crate) live: LiveState,
    /// Draws the moving status marks the sidebar and the tab strip reserve
    /// room for; see `mark_layer`.
    pub(crate) mark_layer: Entity<crate::mark_layer::MarkLayer>,
    pub(crate) marked: String,
    /// Where the IME's caret or converted clause is within `marked`, in
    /// UTF-16; `None` puts the caret after it.
    pub(crate) marked_selection: Option<std::ops::Range<usize>>,
    pub(crate) menu: menu::MenuState,
    /// The focus changes asked of the daemon, for the native GUI harness.
    #[cfg(feature = "integration-test")]
    pub(crate) navigations: smoke::Navigations,
    /// The revision of the app-wide network reading this window last drew.
    pub(crate) network_quality_seen: u64,
    /// Which notice cards had lines too long for their row when last laid out.
    pub(crate) notice_overflow: std::rc::Rc<config_diagnostic::Overflow>,
    pub(crate) notices: crate::notice::Notices,
    pub(crate) options: ConnectOptions,
    /// The activity bar's Overview page.
    pub(crate) overview: crate::overview::Page,
    pub(crate) painter: std::rc::Rc<std::cell::RefCell<terminal_painter::TerminalPainter>>,
    pub(crate) pending_images: Vec<images::PendingImage>,
    pub(crate) pending_input: pending_input::PendingInput,
    pub(crate) pending_navigation: Option<OwnedNavigationTarget>,
    /// The latest preference click a theme save held back, written once that
    /// save is reconciled.
    pub(crate) pending_preference: Option<Box<dyn FnOnce() -> crate::Result<()> + Send>>,
    pub(crate) pending_releases: Vec<endpoint::Release>,
    pub(crate) pending_resize: Option<(ConnectOptions, std::time::Instant)>,
    pub(crate) pending_toast: Option<u64>,
    /// Remote ports forwarded to this machine; they end with the window.
    pub(crate) port_forwards: crate::port_forward::PortForwards,
    /// The overrides file a preference save writes and reloads, when a test
    /// owns one in place of the file this process resolves.
    #[cfg(test)]
    pub(crate) preference_overrides: Option<std::path::PathBuf>,
    /// Comment, merge, and review reads for the focused branch's open PR.
    /// The daemon's prefix was typed, so the next keystroke completes a chord.
    pub(crate) prefix_armed: bool,
    /// The frame on screen, kept across the gap between two projections.
    pub(crate) presentation: Presentation,
    pub(crate) pressed_terminal_link: Option<PressedLink>,
    /// The terminal grid's cached regions; see `regions`.
    pub(crate) regions: Vec<regions::RegionLayers>,
    /// Herdr's resize mode: direction keys resize the focused pane until
    /// Escape, Enter, or the mode's own shortcut ends it.
    pub(crate) resize_mode: bool,
    pub(crate) rex_enabled: bool,
    #[cfg(all(target_os = "macos", feature = "rex-terminal-preview"))]
    pub(crate) rex_terminal: Option<crate::rex::desktop::Terminals>,
    pub(crate) scrollbar_drag: Option<mouse::ScrollbarDrag>,
    pub(crate) selected_endpoint: usize,
    pub(crate) selected_generation: u64,
    /// The terminal cells the pointer is choosing. A release copies them and
    /// clears this, so a highlight only ever belongs to a drag in progress.
    pub(crate) selection: Option<Selection>,
    pub(crate) selection_epoch: u64,
    pub(crate) selection_follow: selection::Follow,
    pub(crate) sent_focus: Option<bool>,
    /// The selected device's server keymap, when it opted into one.
    pub(crate) server_keys: Option<server_keys::ServerKeymap>,
    /// Local sessions on this machine, scanned on a worker while the popup is open.
    pub(crate) sessions: sessions::Sessions,
    /// Where the footer's device picker last painted, so the Sessions shortcut
    /// opens the list where the picker opens.
    pub(crate) sessions_anchor: std::rc::Rc<std::cell::Cell<Point<Pixels>>>,
    pub(crate) settings: crate::settings_panel::SettingsPanel,
    pub(super) shift_taps: double_shift::ShiftTaps,
    /// The locked ambient lane's height, in pixels above the device footer;
    /// `None` keeps the lane dynamic, in the largest gap the rows leave.
    pub(crate) sidebar_ambient_lane: Option<f32>,
    /// Whether the user set the lane before a stored one arrived, which the
    /// stored value then leaves alone.
    pub(crate) sidebar_ambient_lane_modified: bool,
    pub(crate) sidebar_drag: Option<sidebar::SidebarDrag>,
    /// Whether the last spaces list render was folded to its headers for a
    /// lifted device, whose geometry the next frame must not pin from.
    pub(crate) sidebar_folded: std::cell::Cell<bool>,
    /// The sidebar's height, in pixels, from the last frame it laid out: the
    /// panel a lane drag and its clamp are read against.
    pub(crate) sidebar_height_px: std::cell::Cell<f32>,
    pub(crate) sidebar_modified: bool,
    pub(crate) sidebar_nested_reveal: sidebar::NestedReveal,
    /// A spaces row revealed last frame, which the next render moves out from
    /// under the pinned host header if it landed there.
    pub(crate) sidebar_pin_reveal: std::cell::Cell<Option<usize>>,
    pub(crate) sidebar_preferences: Option<preferences::Preferences>,
    /// The row each list has scrolled into view, so a new selection is revealed
    /// while the user's own scrolling of an unchanged one is left alone.
    pub(crate) sidebar_revealed: [std::cell::Cell<Option<usize>>; 2],
    /// Spaces and agents lists, in that order.
    pub(crate) sidebar_scroll: [ScrollHandle; 2],
    pub(crate) sidebar_search: sidebar::SidebarSearch,
    pub(crate) sidebar_slide: sidebar::SidebarSlide,
    pub(crate) sidebar_split: Option<f32>,
    pub(crate) sidebar_split_modified: bool,
    /// Herdr's `ui.sidebar_start_collapsed` still applies: no shared settings
    /// have loaded yet and the user has not toggled the sidebar since startup.
    pub(crate) sidebar_start_pending: bool,
    /// The sidebar as a cached view; see `sidebar::SidebarView`.
    pub(crate) sidebar_view: Entity<sidebar::SidebarView>,
    /// Expanded; collapsed leaves the rail or nothing, as Herdr's
    /// `ui.sidebar_collapsed_mode` chooses (see `sidebar_mode`).
    pub(crate) sidebar_visible: bool,
    pub(crate) sidebar_width: Option<f32>,
    pub(crate) sidebar_workspaces_expanded: bool,
    /// Shared by every window; see `app::shared_sound`.
    pub(crate) sound: std::rc::Rc<spaceport_sound::Service>,
    /// What a screen reader hears about Herdr 1 terminal output, when
    /// `[features] announce_output` asks for it.
    pub(crate) speech: crate::terminal::Speech,
    /// The wait for output to go quiet before it is announced.
    pub(crate) speech_wait: Option<Task<()>>,
    /// The resize cursor of the pane border under the pointer, if any.
    pub(crate) split_cursor: Option<CursorStyle>,
    pub(crate) split_drag: Option<mouse::SplitDrag>,
    /// Starts as `config.status_bar.show`; Toggle Status Bar flips it for the
    /// session, and a reload that changes the setting applies it again.
    pub(crate) status_bar_visible: bool,
    /// Whether the leftmost strip gave Back and Forward their full width
    /// when it was last laid out; see `SpaceportWindow::strip_leading`.
    pub(crate) strip_navigation_fits: bool,
    /// Notified in place of this view by a surface-only update, which redraws
    /// the window while the cached sidebar keeps its layout.
    pub(crate) surface_signal: Entity<SurfaceSignal>,
    /// The card over the tab the pointer rests on; see `window::tab_card`.
    pub(crate) tab_cards: tab_card::TabCards,
    /// A press on a tab that may lift it for reordering.
    pub(crate) tab_drag: Option<tab_drag::TabDrag>,
    pub(crate) terminal_mouse: Option<mouse::Gesture>,
    pub(crate) theme: config::Theme,
    /// The system appearance `theme` was loaded for, which is what Herdr is
    /// told. It trails the system while the theme for a new appearance
    /// loads, so Herdr never pairs the new appearance with the old colors.
    pub(crate) theme_light: bool,
    /// Last title pushed to the OS, so the window is renamed only when it changes.
    pub(crate) title: String,
    /// Toasts sliding in and out of their corners.
    pub(crate) toast_motion: toasts::motion::ToastMotion,
    pub(crate) toasts_hidden: bool,
    /// Whether the selected endpoint's refused handshake was announced. Reset
    /// once it has none, so a later refusal is announced again.
    pub(crate) version_notice_shown: bool,
    /// The window's width at its last render, which caps side panels.
    pub(crate) viewport_width: f32,
    /// Tells a sleep from the clocks, so connections are checked on waking.
    pub(crate) wake: endpoint::WakeClock,
    pub(crate) wheel: WheelAccumulator,
    /// This window's own ID, so a device's Rex surface names the one window
    /// that draws it.
    #[cfg_attr(
        not(any(target_os = "macos", target_os = "linux")),
        allow(
            dead_code,
            reason = "2026-12-17: Rex surfaces exist on macOS and Linux only"
        )
    )]
    pub(crate) window_id: WindowId,
    /// A press on a workspace row that may lift it for reordering.
    pub(crate) workspace_drag: Option<sidebar::WorkspaceDrag>,
    /// Files dropped on a WSL pane whose paths are still being mapped; input
    /// typed meanwhile is held so it lands after them.
    pub(crate) wsl_paste: Option<wsl_drop::WslPaste>,
    /// Hides the chrome over the status bar and sidebar flags; see `zen`.
    pub(crate) zen: zen::ZenState,
    // keep-sorted end
}

/// See `SpaceportWindow::surface_signal`.
pub(crate) struct SurfaceSignal;

impl SpaceportWindow {
    /// Whether a Rex surface draws over this window's Herdr panes. The
    /// keyboard returns at this check, and so does every pointer, wheel, drop
    /// or link path that would otherwise reach the covered pane or its
    /// endpoint: the Rex view's own elements take those events. Only the
    /// window holding the device's surface draws it, so a second window keeps
    /// its own panes and keys.
    pub(crate) fn rex_visible(&self, _cx: &App) -> bool {
        #[cfg(any(target_os = "macos", target_os = "linux", test))]
        return crate::rex::Monitor::try_current(_cx)
            .is_some_and(|monitor| monitor.shows(self.window_id));
        #[cfg(not(any(target_os = "macos", target_os = "linux", test)))]
        false
    }

    /// Whether this window's one group is Rex's alone: the device surface it
    /// draws, or the state of the workspace it gave to another window. The
    /// strip lists no Herdr tabs either way, and the body is the Rex one.
    pub(crate) fn rex_strip(&self, cx: &App) -> bool {
        #[cfg(any(target_os = "macos", target_os = "linux", test))]
        return self.rex_visible(cx) || self.rex_moved(cx).is_some();
        #[cfg(not(any(target_os = "macos", target_os = "linux", test)))]
        {
            let _ = cx;
            false
        }
    }

    /// Gives this window's hold on the Rex surfaces back when the window goes
    /// away, so nothing keeps drawing or typing for it on any device: the one
    /// in front or one the window held behind it. The sessions stay where they
    /// are, and another window can pick them up.
    #[cfg(any(target_os = "macos", target_os = "linux", test))]
    pub(crate) fn release_rex_surface(cx: &mut App) -> Subscription {
        cx.on_window_closed(|cx, closed| {
            crate::rex::Monitor::release_window_everywhere(closed, cx);
        })
    }

    /// Redraws for a surface-only update. Notifying this view instead would
    /// also invalidate the cached sidebar, rebuilding every row for a frame
    /// whose rows did not change.
    pub(crate) fn redraw_terminal(&mut self, cx: &mut Context<Self>) {
        self.surface_signal.update(cx, |_, cx| cx.notify());
    }

    /// Every notification of this view reaches the cached sidebar, so it
    /// redraws exactly when it did as part of this view.
    pub(crate) fn invalidate_sidebar(cx: &mut Context<Self>) -> Subscription {
        cx.observe_self(|this, cx| {
            let indicators = sidebar::Indicators::new(
                this.settings.shared.as_ref(),
                this.config.status_icons,
                this.config.edge_rail,
                matches!(
                    cx.window_appearance(),
                    WindowAppearance::Light | WindowAppearance::VibrantLight
                ),
                &this.theme,
            );
            this.sidebar_view.update(cx, |view, cx| {
                view.set_indicators(indicators, cx);
                cx.notify();
            });
        })
    }

    /// Another window may edit a note: redraw the sidebar, and rebuild an
    /// open palette's rows without waiting for the next tick.
    pub(crate) fn observe_worktree_notes(window: &Window, cx: &mut Context<Self>) -> Subscription {
        cx.observe_global_in::<crate::worktree_notes::Notes>(window, |this, window, cx| {
            this.refresh_palette(window, cx);
            cx.notify();
        })
    }

    /// Another window may mute or unmute a workspace or tab: redraw its
    /// marks, and re-count the Dock badge on the next tick.
    pub(crate) fn observe_notification_mutes(cx: &mut Context<Self>) -> Subscription {
        cx.observe_global::<crate::notification_mutes::Mutes>(|_, cx| cx.notify())
    }

    /// Theme and appearance changes all notify this view, so each one reaches
    /// the daemon without every place that sets a theme having to report it.
    pub(crate) fn observe_host_theme(cx: &mut Context<Self>) -> Subscription {
        cx.observe_self(|this, _| this.sync_host_theme())
    }

    /// Tell every connection the terminal theme. Only queues, never waits:
    /// each handle skips a theme it already queued.
    pub(crate) fn sync_host_theme(&self) {
        let theme = crate::connection::host_theme(&self.theme, self.theme_light);
        for endpoint in &self.endpoints {
            endpoint.connection.sync_host_theme(endpoint.live(), &theme);
        }
        self.sync_group_host_theme(&theme);
    }

    /// Runs every display frame while the window draws, so a new surface is
    /// shown on the refresh it arrives for instead of on the next timer tick.
    fn poll_on_frame(this: WeakEntity<Self>, window: &mut Window) {
        window.on_next_frame(move |window, cx| {
            let alive = this.update(cx, |view, cx| {
                // The About box's stage asks for a picture of its own; what is
                // under it keeps every tick it had.
                if view.menu.page == Some(menu::Page::About) {
                    view.advance_about(window, cx);
                }
                if view
                    .endpoints
                    .iter()
                    .any(|endpoint| endpoint.connection.has_update())
                    || view.group_terminals_updated()
                    || view.core_terminals.updated(cx)
                {
                    view.tick(window, cx);
                } else {
                    #[cfg(any(target_os = "macos", target_os = "linux"))]
                    crate::rex::input::poll_frame(cx);
                }
            });
            if alive.is_ok() {
                Self::poll_on_frame(this, window);
            }
        });
    }

    /// One display frame while the About box is open: the seconds the window has
    /// run go to the box's clocks, which are the box's to keep, and the stage
    /// asks for the picture at this instant. A box whose reader paused the
    /// motion with the sound off keeps its clocks still and asks for nothing
    /// while the look stands; a paused box with a song playing, or a box under
    /// the host's reduced motion, is a still, and a still asks for a picture
    /// only when the look or the box moved
    /// ([`crate::about::AboutSession::asks_for_picture`]).
    /// No frame is drawn while the box is hidden.
    ///
    /// A stage whose frame failed falls back to the plain document: the credits
    /// alone, with the box's own keys and reading position kept, and no further
    /// picture asked for until the box opens again.
    pub(crate) fn advance_about(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.about.route == crate::about::Route::Document && self.about_frame.read(cx).failed() {
            self.fall_back_to_plain(window, cx);
            return;
        }
        if self.about.route != crate::about::Route::Document {
            return;
        }
        // The host's own setting, read every frame: a box that opens under it
        // opens on a composed still, and one whose reader turns it on mid-play
        // freezes where it is without a second path to keep — and drops what
        // B1's model was carrying, so the still it leaves is clean.
        self.about.reduce_motion(cx.reduce_motion());
        // No more than the scene's own rate: the clock is handed whole frames,
        // so a display that runs faster than the drawing composes nothing. The
        // first frame of an open — or of a box coming back — only starts the
        // interval, because there are no elapsed seconds to hand it yet.
        let now = crate::motion::now();
        let Some(since) = self.about_since else {
            self.about_since = Some(now);
            return;
        };
        let seconds = now.saturating_duration_since(since).as_secs_f64();
        if seconds < 1. / f64::from(crate::about::FPS) {
            return;
        }
        self.about_since = Some(now);
        // The sound before the clocks: a song that is playing is the animation
        // clock the picture follows, and a device that failed is read here, on
        // the frame that would have drawn its song.
        self.follow_about_music(cx);
        let open = self.about.token();
        let moved = self.about.tick(
            open,
            seconds,
            self.about_music.heard(),
            crate::motion::is_slow(),
        );
        // The pointer over the stage, and the geometry the frame the reader is
        // looking at presented, both offered to B1's model before the next frame is
        // asked for: a disturbance is admitted where the pointer is this frame, and
        // a switch made on it carries the tips of the picture on the stage.
        let covered = self.about.options || self.about.picker;
        let art = self
            .about_frame
            .read(cx)
            .art_at(window.mouse_position(), covered);
        self.about.point_at(art);
        self.about.present();
        let stage = self.about_stage_box(window.viewport_size());
        let elapsed = self.about.scene_time.seconds();
        let session = &self.about;
        let stale = self
            .about_frame
            .update(cx, |frame, _| frame.stale(session, elapsed, stage, window));
        if !self.about.asks_for_picture(moved, stale) {
            return;
        }
        let session = &self.about;
        self.about_frame.update(cx, |frame, cx| {
            frame.request(session, elapsed, stage, window, cx)
        });
        cx.notify();
    }

    /// Shows the credits alone after the stage could not draw a picture. The
    /// song goes with the stage, the handoff is shut, and the box keeps its
    /// words, its keys and its reading position; nothing is asked of the
    /// renderer again until the box opens anew.
    fn fall_back_to_plain(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.close_about_frame(window, cx);
        self.about.route = crate::about::Route::Plain;
        cx.notify();
    }

    /// Stored chrome yields to anything changed before it arrived. A stored
    /// sort is a past toggle, so it overrides the daemon's from then on.
    pub(crate) fn apply_stored_chrome(&mut self, chrome: preferences::Chrome) {
        let resave = self
            .activity
            .restore(chrome.activity_panel, &chrome.activity_last_opened);
        if !self.sidebar_modified {
            self.sidebar_width = chrome.sidebar_width;
        }
        if !self.sidebar_split_modified {
            self.sidebar_split = chrome.sidebar_split;
        }
        if !self.sidebar_ambient_lane_modified {
            self.sidebar_ambient_lane = chrome.sidebar_ambient_lane;
        }
        // A device dragged before the stored order loaded keeps its place.
        if self.device_order.is_empty() {
            self.device_order = chrome.device_order;
            self.arrange_devices();
        }
        if !self.agent_sort_modified
            && let Some(sort) = chrome.agent_sort
        {
            self.agent_sort = sort;
            self.agent_sort_modified = true;
        }
        // The file holds this window's own host's folds. A fold made before
        // the stored ones loaded keeps the list as the user left it.
        if let Some(endpoint) = self.endpoints.first_mut()
            && endpoint.collapsed_repos.is_empty()
        {
            endpoint.collapsed_repos = chrome.collapsed_repos.iter().cloned().collect();
        }
        // Saved once the whole chrome is merged, so the save keeps it all.
        if resave {
            self.save_chrome();
        }
    }

    #[allow(clippy::too_many_lines, reason = "2026-11-27 baseline: 116 lines")]
    fn tick(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        crate::rex::input::poll(self, window, cx);
        #[cfg(all(target_os = "macos", feature = "rex-terminal-preview"))]
        if cx.has_global::<crate::rex::desktop::Fixture>() {
            if let Some(pane) = &self.rex_terminal {
                pane.poll(cx);
            }
            return;
        }
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        if crate::rex::Monitor::try_current(cx).is_some_and(crate::rex::Monitor::standalone) {
            return;
        }
        if let Some(chrome) = self.sidebar_preferences.as_mut().and_then(|p| p.loaded()) {
            self.apply_stored_chrome(chrome);
            cx.notify();
        }
        let old_pane = self
            .live
            .snapshot
            .as_ref()
            .and_then(|s| s.focused_pane_id.clone());
        let focused_tab = |live: &LiveState| {
            live.snapshot
                .as_ref()
                .map(|s| (s.focused_workspace_id.clone(), s.focused_tab_id.clone()))
        };
        let old_tab = focused_tab(&self.live);
        self.poll_endpoints(cx);
        let own = window.window_handle().window_id();
        self.follow_focus(own, std::time::Instant::now(), cx);
        if self
            .icon_font_notice
            .observe(self.config.icon_font_missing, self.live.surface.as_deref())
        {
            cx.notify();
        }
        // A config reload rebuilds the GUI config card; a language switch,
        // which only redraws the windows, writes it again here.
        let config = &self.config;
        if self
            .gui_config_diagnostic
            .relocale(|| config::diagnostic(config))
        {
            cx.notify();
        }
        self.post_system_notifications(window, cx);
        self.poll_speech(cx);
        self.ring_bell(window);
        self.blink_cursor(cx);
        self.poll_integrations(cx);
        self.poll_links(window, cx);
        if self.settings.task.is_none() {
            let mut reload = false;
            for endpoint in &self.endpoints {
                reload |= endpoint.connection.take_settings_reload();
            }
            if reload {
                self.load_shared_settings(cx);
            }
        }
        // Switching Herdr tabs, from a shortcut, an agent, or the sidebar,
        // moves the group holding the window's connection to the new tab, or
        // brings the terminal back from behind a page. Arriving in another
        // workspace does the same for that workspace's group, so its tab is
        // the one just navigated to.
        if let (Some((old_workspace, old_tab)), Some((workspace, Some(tab)))) =
            (old_tab, focused_tab(&self.live))
            && (old_workspace != workspace || old_tab.as_ref() != Some(&tab))
        {
            self.terminal_focus_moved(&tab, old_workspace != workspace, cx);
        }
        // After the focus check: a swap replaces `live` with another
        // connection's, which is not a move of this one's focus.
        if self.poll_group_terminals() {
            self.redraw_terminal(cx);
        }
        self.reconcile_group_terminals(cx);
        // After polling: a connection that just got its first snapshot, or a
        // reconnect, is told the theme without waiting for it to change.
        self.sync_host_theme();
        self.save_group_layouts(cx);
        self.poll_browser(window, cx);
        self.poll_chats(window, cx);
        self.offer_browser_skill(window, cx);
        self.poll_sessions(cx);
        self.flush_scrollbar(cx);
        self.flush_split(cx);
        self.poll_find(window, cx);
        self.follow_selection(cx);
        self.poll_copy_mode(window, cx);
        #[cfg(windows)]
        crate::taskbar::button::track(window);
        #[cfg(any(target_os = "macos", windows))]
        crate::app_badge::sync(window.window_handle().window_id(), &self.endpoints, cx);
        self.observe_agent_work(window, cx);
        self.cancel_stale_image();
        self.poll_file_transfer(cx);
        crate::link::follow::poll(self, window, cx);
        #[cfg(windows)]
        crate::jump_list::JumpList::observe(self, cx);
        #[cfg(windows)]
        crate::taskbar::button::set_progress(
            window.window_handle().window_id(),
            crate::taskbar::button::Bar::from_progress(self.taskbar_progress()),
        );
        self.poll_device_setup(window, cx);
        self.poll_hover_menu(std::time::Instant::now(), window, cx);
        self.poll_tab_card(std::time::Instant::now(), window, cx);
        let now = std::time::Instant::now();
        let notices_expired = self.expire_status_notices(now);
        if self.tick_flash(now) || notices_expired {
            cx.notify();
        }
        self.poll_tab_rename(window, cx);
        self.poll_pane_rename(window, cx);
        self.poll_pane_processes(cx);
        if old_pane
            != self
                .live
                .snapshot
                .as_ref()
                .and_then(|s| s.focused_pane_id.clone())
        {
            self.discard_composition(cx);
        }
        self.poll_devices_overview(cx);
        self.poll_core_terminals(window, cx);
        self.poll_overview(cx);
        let network_quality = crate::network_quality::poll(self.config.show_network_quality, cx);
        if network_quality != self.network_quality_seen {
            self.network_quality_seen = network_quality;
            cx.notify();
        }
        self.update_port_forwards(window, cx);
        if self.update_listening_ports() {
            cx.notify();
        }
        if self.update_host_load() {
            cx.notify();
            // A scene that holds one frame has no other way to hear of it.
            self.see_ambient_fleet(cx);
        }
        self.announce_version_mismatch(window, cx);
        self.resize();
        self.refresh_palette(window, cx);
        self.report_focus();
        self.sync_window_title(window, cx);
    }
}
