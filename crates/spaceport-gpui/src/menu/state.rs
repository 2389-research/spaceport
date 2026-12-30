//! State one window's menu owns: which page is open, what it targets, and the
//! daemon answers still outstanding. Every modal action is fenced by the
//! selection epoch and connection generation it was started under, so a reply
//! from a replaced connection can never be applied to the current one.

// i18n: migrated
use super::{Page, WorkspaceMenuAction, WorkspaceTarget};
use crate::dialog_input::DialogInput;
use gpui::{App, Bounds, Entity, FocusHandle, Pixels, Point, ScrollHandle, Subscription};

/// What an open menu covers, as its last frame laid it out. Tests and native
/// checks read it to find the menu in the window.
#[cfg(any(windows, test, feature = "integration-test"))]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) enum Cover {
    /// Not laid out yet.
    #[default]
    Unknown,
    /// A dialog dims the whole window.
    All,
    /// A popover or menu covers only its own panel.
    Panel(Bounds<Pixels>),
}

#[cfg(test)]
impl Cover {
    /// Whether a page drawn at `page` would hide this menu. Before the menu
    /// is laid out nothing is, so pages keep showing for that one frame.
    pub(crate) fn covers(self, page: Option<Bounds<Pixels>>) -> bool {
        match self {
            Self::Unknown => false,
            Self::All => true,
            Self::Panel(panel) => page.is_some_and(|page| page.intersects(&panel)),
        }
    }
}

pub(crate) struct MenuState {
    pub page: Option<Page>,
    pub(crate) application: Option<crate::menus::in_window::OpenMenu>,
    pub(crate) application_bar: crate::menus::in_window::Geometry,
    /// How the open popup, or the dimming a closed dialog left, moves.
    pub(crate) appear: super::appear::Appear,
    /// Written by the menu's layout, read by native interaction checks.
    #[cfg(any(windows, test, feature = "integration-test"))]
    pub(crate) cover: std::rc::Rc<std::cell::Cell<Cover>>,
    pub(super) device_setup: Option<super::devices::Setup>,
    pub(super) wsl_setup: Option<super::devices::WslSetup>,
    /// The saved distribution the removal confirmation names.
    pub(super) wsl_remove: Option<String>,
    pub(super) session_edit: Option<super::sessions::Edit>,
    /// The saved Rex device whose panel covers the picker.
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    pub(in crate::menu) rex_device: Option<super::devices::RexDevice>,
    /// The device whose sessions the picker shows under it, by endpoint id so
    /// a catalog change cannot unfold another one.
    pub(crate) unfolded_device: Option<String>,
    /// How tall the unfolded sessions were last frame, which their unfolding
    /// grows towards.
    pub(super) unfolded_height: std::rc::Rc<std::cell::Cell<Pixels>>,
    /// Where each line in the unfolded block last painted, so the keys can
    /// scroll to one session inside it rather than to the block.
    pub(super) unfolded_rows: std::rc::Rc<std::cell::RefCell<Vec<Bounds<Pixels>>>>,
    /// When a device last unfolded, so the list follows its sessions into
    /// view while they open.
    pub(super) unfolded_since: Option<std::time::Instant>,
    /// How open the unfolded sessions already were when they began to open,
    /// as when they reverse a fold that had not finished.
    pub(super) unfold_from: f32,
    /// The sessions still closing under the device that folded them.
    pub(super) folding: Option<super::devices::picker::Folding>,
    /// The link the open-link question is about.
    pub(super) open_link: Option<super::LinkQuestion>,
    pub(super) devices_scroll: ScrollHandle,
    /// The footer menu's list, so a row the keyboard selects scrolls into view.
    pub(super) footer_scroll: ScrollHandle,
    pub(super) catalog_keys: super::devices::catalog_keys::Keys,
    /// The picker line to scroll into view once the list has been laid out:
    /// on the frame it first appears, GPUI drops a scroll request unapplied.
    pub(super) devices_reveal: std::cell::Cell<Option<usize>>,
    pub(crate) usage_scroll: ScrollHandle,
    // Selection epoch and connection generation fence captured modal actions.
    pub(super) endpoint_target: (u64, u64),
    pub anchor: Point<Pixels>,
    /// Ignore repeated right presses until the opening gesture is released.
    pub(crate) opening_right_click: bool,
    pub focus: FocusHandle,
    pub(super) selected: Option<usize>,
    pub(super) workspace_selected: Option<WorkspaceMenuAction>,
    pub(super) target: Option<WorkspaceTarget>,
    pub input: Option<DialogInput>,
    pub(crate) error: Option<String>,
    /// The name a new tab or workspace dialog proposed. Submitting it
    /// unchanged, or nothing, leaves naming to the daemon, as Herdr does.
    pub(super) suggested_name: Option<String>,
    pub(super) keybinds_scroll: ScrollHandle,
    pub(crate) keybinds_search: Option<Entity<crate::search_input::SearchInput>>,
    pub(super) shortcut_editor: Option<super::shortcut_editor::Editor>,
    pub(super) _keybinds_subscription: Option<Subscription>,
    /// The ambient gallery open beside the sidebar, and the style a dismissal
    /// puts back.
    pub(crate) ambient: Option<crate::ambient_picker::AmbientPicker>,
    pub(crate) palette: Option<crate::palette::Palette>,
    /// Whether Go To shows its preview; Alt-P toggles it for the session.
    pub(crate) palette_preview: bool,
    /// What the last closed palette leaves for Resume Palette.
    pub(crate) palette_resume: Option<crate::palette::Resume>,
    pub(crate) close: Option<crate::close_modal::CloseConfirmation>,
    pub(crate) tab: Option<crate::tab_menu::TabMenu>,
    /// A Rex tab's own right-click menu: the tab it names and where its keys
    /// stand, on the menu or on its workspace picker.
    #[cfg(any(target_os = "macos", target_os = "linux", test))]
    pub(crate) rex_tab: Option<crate::rex::tab_menu::TabMenu>,
    /// A herdr-core tab's or pane's right-click menu.
    pub(crate) core: Option<crate::core_terminals::menu::CoreMenu>,
    pub(crate) group: Option<crate::group_menu::GroupMenu>,
    pub(crate) host: Option<super::devices::HostMenu>,
    pub(crate) pane: Option<crate::pane_menu::PaneMenu>,
    /// The pane details page: the workspace its rows list, and the row the
    /// keys are on.
    #[cfg(any(target_os = "macos", target_os = "linux", test))]
    pub(crate) pane_details: Option<crate::pane_menu::PaneDetails>,
    /// The process page, drained and drawn for whichever menu opened it: the
    /// pane menu's Herdr pane, or a herdr-core pane's menu.
    pub(crate) processes: Option<crate::pane_menu::PaneProcesses>,
    /// Saved devices whose removal is running, by endpoint ID. Kept after
    /// success until the catalog drops the device, so its header pulses
    /// until it disappears; the confirmation closes as soon as it starts.
    pub(crate) removing_devices: std::collections::HashSet<String>,
    pub(crate) version_notice: Option<super::VersionNotice>,
}

impl MenuState {
    pub fn new(cx: &App) -> Self {
        Self {
            page: None,
            application: None,
            application_bar: Default::default(),
            appear: Default::default(),
            #[cfg(any(windows, test, feature = "integration-test"))]
            cover: Default::default(),
            device_setup: None,
            wsl_setup: None,
            wsl_remove: None,
            session_edit: None,
            #[cfg(any(target_os = "macos", target_os = "linux"))]
            rex_device: None,
            unfolded_device: None,
            unfolded_height: Default::default(),
            unfolded_rows: Default::default(),
            unfolded_since: None,
            unfold_from: 0.,
            folding: None,
            open_link: None,
            devices_scroll: ScrollHandle::new(),
            footer_scroll: ScrollHandle::new(),
            catalog_keys: Default::default(),
            devices_reveal: std::cell::Cell::new(None),
            usage_scroll: ScrollHandle::new(),
            endpoint_target: (0, 0),
            anchor: Point::default(),
            opening_right_click: false,
            focus: cx.focus_handle(),
            selected: None,
            workspace_selected: None,
            target: None,
            input: None,
            error: None,
            suggested_name: None,
            keybinds_scroll: ScrollHandle::new(),
            keybinds_search: None,
            shortcut_editor: None,
            _keybinds_subscription: None,
            ambient: None,
            palette: None,
            palette_resume: None,
            palette_preview: true,
            close: None,
            removing_devices: Default::default(),
            version_notice: None,
            tab: None,
            #[cfg(any(target_os = "macos", target_os = "linux", test))]
            rex_tab: None,
            core: None,
            group: None,
            host: None,
            pane: None,
            #[cfg(any(target_os = "macos", target_os = "linux", test))]
            pane_details: None,
            processes: None,
        }
    }

    /// Whether a session form covers the All Devices picker, which makes that
    /// page a dialog for as long as it is there. A saved Rex device's panel
    /// covers it the same way.
    pub(crate) fn session_modal(&self, page: Page) -> bool {
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        let device_form = self.session_edit.is_some() || self.rex_device.is_some();
        #[cfg(not(any(target_os = "macos", target_os = "linux")))]
        let device_form = self.session_edit.is_some();
        page == Page::Devices && device_form
    }

    pub fn reset(&mut self) {
        self.application = None;
        #[cfg(any(windows, test, feature = "integration-test"))]
        self.cover.set(Cover::Unknown);
        self.device_setup = None;
        self.wsl_setup = None;
        self.wsl_remove = None;
        self.session_edit = None;
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        {
            self.rex_device = None;
        }
        self.unfolded_device = None;
        self.folding = None;
        self.open_link = None;
        self.devices_scroll.set_offset(Point::default());
        self.footer_scroll.set_offset(Point::default());
        self.catalog_keys = Default::default();
        self.devices_reveal.set(None);
        self.usage_scroll.set_offset(Point::default());
        self.opening_right_click = false;
        self.tab = None;
        #[cfg(any(target_os = "macos", target_os = "linux", test))]
        {
            self.rex_tab = None;
        }
        self.core = None;
        self.group = None;
        self.host = None;
        self.pane = None;
        #[cfg(any(target_os = "macos", target_os = "linux", test))]
        {
            self.pane_details = None;
        }
        self.processes = None;
        self.page = None;
        if let Some(palette) = self.palette.take() {
            self.palette_resume = Some(palette.resume());
        }
        // The shortcuts page's search field goes with the page; its
        // subscription first, since it watches that field.
        self._keybinds_subscription = None;
        self.keybinds_search = None;
        self.shortcut_editor = None;
        self.selected = None;
        self.workspace_selected = None;
        self.target = None;
        self.input = None;
        self.error = None;
        self.version_notice = None;
        self.suggested_name = None;
        self.close = None;
    }
}

#[cfg(test)]
mod cover_tests {
    use super::Cover;
    use gpui::{Bounds, point, px, size};

    #[test]
    fn only_pages_under_a_menu_step_aside() {
        let at = |x: f32, width: f32| Bounds::new(point(px(x), px(0.)), size(px(width), px(400.)));
        // A sessions popover on the left, a page on the right.
        let popover = Cover::Panel(at(40., 300.));
        assert!(!popover.covers(Some(at(900., 700.))));
        assert!(popover.covers(Some(at(200., 700.))));
        // A dimmed dialog covers every page; an unlaid menu none yet.
        assert!(Cover::All.covers(Some(at(900., 700.))));
        assert!(!Cover::Unknown.covers(Some(at(0., 1900.))));
        // A page not drawn yet is under nothing.
        assert!(!popover.covers(None));
    }
}
