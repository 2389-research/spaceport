//! The ambient picker the Sidebar page opens: the field its query is typed
//! into, the gallery `spaceport-settings-window` draws from it, and the scene a
//! pick commits.
// i18n: migrated
use super::*;
use crate::ambient_picker::hand_back_to_field;
use crate::search_input::{Changed, SearchInput};
use spaceport_settings::Ambient;
use spaceport_settings_window::look::SettingsLook;
use spaceport_settings_window::pages::sidebar::ambient;

/// The picker the window has open, with the field that filters it.
pub(in crate::settings_window) struct AmbientChooser {
    pub(super) picker: Option<ambient::Picker>,
    pub(super) search: Entity<SearchInput>,
    /// The gallery's own keyboard: the focus the cursor keys are handed to, so
    /// that the tile they are on is announced as the list's active descendant.
    pub(super) gallery: FocusHandle,
    _changed: Subscription,
}

impl AmbientChooser {
    /// The chooser with no picker open, its field empty and subscribed so a
    /// typed query refilters the gallery.
    pub(super) fn new(cx: &mut Context<SettingsWindow>) -> Self {
        let search = cx.new(SearchInput::new);
        search.update(cx, |input, cx| {
            input.set_placeholder_with(|| crate::i18n::fl!("settings-ambient-picker-search"), cx)
        });
        let changed = cx.subscribe(&search, |this, search, _: &Changed, cx| {
            let text = search.read(cx).text().to_owned();
            if let Some(picker) = this.controls.ambient.picker.as_mut() {
                picker.query(&text);
            }
            cx.notify();
        });
        Self {
            picker: None,
            search,
            gallery: cx.focus_handle(),
            _changed: changed,
        }
    }

    /// Whether the gallery is over the window.
    pub(in crate::settings_window) fn is_open(&self) -> bool {
        self.picker.is_some()
    }

    /// Opens the gallery on `current`, with an empty field.
    ///
    /// A clear of a field that held a query is a change the window hears about
    /// after this returns, and the gallery ignores a query that lists what it
    /// already lists: the picker installed here lists every style, so that
    /// change leaves the keys on `current` instead of dropping them to the
    /// first tile.
    pub(super) fn open(&mut self, current: Ambient, cx: &mut Context<SettingsWindow>) {
        self.picker = None;
        self.search.update(cx, |input, cx| input.clear(cx));
        self.picker = Some(ambient::Picker::new(current));
    }
}

impl SettingsWindow {
    /// Opens the ambient gallery on the scene in force, with an empty query and
    /// the keys in its field.
    pub(in crate::settings_window) fn open_ambient_picker(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let current = self.config.sidebar_style.ambient;
        self.controls.ambient.open(current, cx);
        let focus = self.controls.ambient.search.read(cx).focus.clone();
        window.focus(&focus, cx);
        cx.notify();
    }

    /// Closes the gallery, if one is open, and gives the window its focus back.
    pub(in crate::settings_window) fn dismiss_ambient_picker(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.controls.ambient.picker.take().is_some() {
            window.focus(&self.focus, cx);
            cx.notify();
        }
    }

    /// The ambient gallery over the window, drawn by
    /// `spaceport-settings-window` from the query this window's field holds.
    pub(in crate::settings_window) fn render_ambient_picker(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        if self.section != Section::Sidebar {
            return None;
        }
        let picker = self.controls.ambient.picker.as_ref()?;
        let query = self.controls.ambient.search.read(cx).text().to_owned();
        let (width, height) = crate::settings_window::page_size(window);
        let view = cx.entity().downgrade();
        Some(ambient::picker(
            SettingsLook::new(&self.theme, self.config.ui.size),
            ambient::Values {
                current: self.config.sidebar_style.ambient,
                colours: self.config.sidebar_style.ambient_colours,
                colour_studies: &self.config.sidebar_style.ambient_colour_studies,
                ornaments: self.config.sidebar_style.ambient_ornaments,
                items: picker.items(),
                query: &query,
                selected: picker.selected(),
                tile_width: ambient::tile_width(width),
                gallery_height: ambient::gallery_height(height),
            },
            ambient::Supplied {
                search: div()
                    .child(self.controls.ambient.search.clone())
                    // The field takes plain Left, Right, Home and End as
                    // caret moves and stops them there, so the gallery's
                    // keys are captured on the field's own wrapper first.
                    .capture_key_down(cx.listener(Self::ambient_picker_key))
                    .into_any_element(),
                scroll: picker.scroll(),
                keys: ambient::Keys {
                    focus: self.controls.ambient.gallery.clone(),
                    on_key_down: Box::new(cx.listener(Self::ambient_picker_key)),
                },
            },
            move |report, window, cx| {
                let _ = view.update(cx, |this, cx| {
                    this.answer_ambient_picker(report, window, cx)
                });
            },
        ))
    }

    /// Answers what the ambient gallery reported.
    fn answer_ambient_picker(
        &mut self,
        report: ambient::Report,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match report {
            // The Sidebar page shows the scene in its own row and previews on
            // every other control, so the tile under the pointer needs nothing
            // drawn here; the main window's popover draws the live sidebar.
            ambient::Report::Preview(_) => {}
            ambient::Report::Dismiss => self.dismiss_ambient_picker(window, cx),
            ambient::Report::Pick(style) => {
                self.dismiss_ambient_picker(window, cx);
                self.set_ambient(style, cx);
            }
            ambient::Report::ToggleColour(style) => self.toggle_ambient_colour(style, cx),
        }
    }

    /// Takes the gallery's keys, whether the field or the gallery holds the
    /// keyboard: the field's wrapper captures them before the field would keep
    /// plain Left, Right, Home and End as caret moves, and every other key still
    /// reaches the field to filter with.
    ///
    /// The gallery answers its own keys while it holds the keyboard. Every other
    /// key is the field's, and it was dispatched along the gallery's path, where
    /// the field is not: it is handed back and applied to the field once, so a
    /// reader who steps the cursor and then goes on typing filters the gallery
    /// again instead of stepping it, and loses no key on the way.
    fn ambient_picker_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.controls.ambient.picker.is_none()
            || self.controls.ambient.search.read(cx).is_composing()
        {
            return;
        }
        let (width, _) = crate::settings_window::page_size(window);
        let columns = ambient::columns(width);
        let intent = self
            .controls
            .ambient
            .picker
            .as_mut()
            .and_then(|picker| picker.key(event, columns));
        let Some(intent) = intent else {
            // A key the gallery has nothing for is the field's: it takes the
            // keyboard back, and the query it types or edits filters the gallery
            // again.
            hand_back_to_field(&self.controls.ambient.search.clone(), event, window, cx);
            return;
        };
        cx.stop_propagation();
        window.prevent_default();
        match intent {
            ambient::Intent::Step => {
                // The keys are the cursor's now: the gallery holds them, so the
                // tile they land on is the one assistive technology announces.
                let focus = self.controls.ambient.gallery.clone();
                window.focus(&focus, cx);
                cx.notify();
            }
            ambient::Intent::Dismiss => self.dismiss_ambient_picker(window, cx),
            ambient::Intent::Pick(style) => {
                self.dismiss_ambient_picker(window, cx);
                self.set_ambient(style, cx);
            }
            ambient::Intent::ToggleColour(style) => {
                // The disc's press is the gallery's own key: while the field
                // still holds the keyboard, Space is the query's, and the
                // field types it.
                if self.controls.ambient.gallery.is_focused(window) {
                    self.toggle_ambient_colour(style, cx);
                } else {
                    hand_back_to_field(&self.controls.ambient.search.clone(), event, window, cx);
                }
            }
        }
    }
}
