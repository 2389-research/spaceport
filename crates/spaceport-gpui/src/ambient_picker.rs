//! The ambient gallery the main window opens beside the sidebar: the field its
//! query is typed into, the gallery `spaceport-settings-window` draws from it,
//! and the scene a pick keeps.
//!
//! It is the Settings window's gallery at a smaller width, opened by the
//! `ambient_style` command as a popover past the sidebar's end edge, so the
//! scene being changed stays on screen and a sidebar the collapsed mode took
//! away entirely is shown again with it. Moving through the tiles draws the
//! style under the keys or the pointer on the live sidebar at once; a pick
//! writes `[sidebar] ambient` first and `ambient_colour_studies` after it only
//! when a tile's colour disc changed the list, and every dismissal puts back
//! the style and the list that were in force when the gallery opened without
//! writing: the same preview-then-commit the Settings theme grid keeps, and the #1218
//! rule that closing a picker never saves.
// i18n: migrated
use crate::{
    SpaceportWindow,
    config::{Config, preferences::Preference},
    i18n::fl,
    menu::Page,
    search_input::{Changed, SearchInput},
};
use gpui::{prelude::*, *};
use spaceport_settings::{Ambient, AmbientColours};
use spaceport_settings_window::{look::SettingsLook, pages::sidebar::ambient};

/// The gap the popover keeps from the sidebar's edge and the title bar.
const GAP: f32 = 12.;

/// Hands `event` back to the picker's field, which the key was not dispatched
/// to: the gallery held the keyboard, so the field is not on the key's path and
/// would never see it. The field takes the keyboard first, which is what says
/// the next key is its own, and then the key is applied to it once — text the
/// key types is inserted, and an edit like Backspace is made. The key's
/// propagation stops here, because it has already been applied.
pub(crate) fn hand_back_to_field(
    field: &Entity<SearchInput>,
    event: &KeyDownEvent,
    window: &mut Window,
    cx: &mut App,
) {
    let focus = field.read(cx).focus.clone();
    if focus.is_focused(window) {
        return;
    }
    window.focus(&focus, cx);
    field.update(cx, |input, cx| match event.keystroke.key_char.as_ref() {
        Some(typed) => input.replace_text_in_range(None, typed, window, cx),
        None => input.key_down(event, window, cx),
    });
    cx.stop_propagation();
}

/// The style and the listed studies in force when the gallery opened, which
/// its check and colour discs mark and which dismissing it restores.
#[derive(Clone, Debug, PartialEq)]
struct Baseline {
    ambient: Ambient,
    colour_studies: Vec<Ambient>,
}

/// The gallery this window has open, with the field that filters it and the
/// style and colour studies a dismissal puts back.
pub(super) struct AmbientPicker {
    picker: ambient::Picker,
    search: Entity<SearchInput>,
    /// The gallery's own keyboard: the focus the cursor keys are handed to, so
    /// that the tile they are on is announced as the list's active descendant.
    gallery: FocusHandle,
    /// The style and studies in force when the gallery opened, which its check
    /// and discs mark and which dismissing it restores.
    baseline: Baseline,
    _changed: Subscription,
}

impl SpaceportWindow {
    /// Opens the ambient gallery beside the sidebar, on the scene in force.
    pub(crate) fn open_ambient_picker(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.open_menu(window, cx) {
            return;
        }
        self.menu.page = Some(Page::AmbientStyle);
        // A sidebar collapsed away is brought back before the anchor is taken,
        // so the gallery hangs beside the scene it previews.
        self.reveal_sidebar(window, cx);
        self.menu.anchor = ambient_anchor(self, window);
        let current = self.config.sidebar_style.ambient;
        let baseline = Baseline {
            ambient: current,
            colour_studies: self.config.sidebar_style.ambient_colour_studies.clone(),
        };
        let search = cx.new(SearchInput::new);
        search.update(cx, |input, cx| {
            input.set_placeholder_with(|| fl!("settings-ambient-picker-search"), cx);
            input.set_appearance(self.config.ui.clone(), self.theme.clone(), cx);
        });
        let changed = cx.subscribe(&search, |this, search, _: &Changed, cx| {
            let text = search.read(cx).text().to_owned();
            if let Some(ambient) = &mut this.menu.ambient {
                ambient.picker.query(&text);
            }
            // The keys land on the first tile the query leaves, so the scene
            // the pick would keep is drawn before Enter keeps it.
            this.preview_ambient_selection(cx);
            cx.notify();
        });
        let focus = search.read(cx).focus.clone();
        let gallery = cx.focus_handle();
        self.menu.ambient = Some(AmbientPicker {
            picker: ambient::Picker::new(current),
            search,
            gallery,
            baseline,
            _changed: changed,
        });
        window.focus(&focus, cx);
        cx.notify();
    }

    /// Brings back a sidebar that its collapsed mode took away entirely, so the
    /// style the gallery previews is on screen beside it. The same toggle the
    /// sidebar's own button runs shows it, and a sidebar the window already
    /// shows keeps its place. Zen mode's chrome is not the gallery's to bring
    /// back, so there the gallery keeps the window's edge.
    fn reveal_sidebar(&mut self, window: &Window, cx: &mut Context<Self>) {
        let width = f32::from(window.viewport_size().width);
        if self.zen_layout() || self.sidebar_column_width(width).is_some() {
            return;
        }
        self.toggle_sidebar();
        cx.notify();
    }

    /// Puts back the style and the listed studies that were in force when the
    /// gallery opened, writing nothing, and lets go of it. Every dismissal runs
    /// this before the menu's state goes; a pick takes the gallery first, so
    /// its own dismissal keeps what it chose.
    pub(super) fn cancel_ambient_preview(&mut self, cx: &mut Context<Self>) {
        let Some(ambient) = self.menu.ambient.take() else {
            return;
        };
        let style = &mut self.config.sidebar_style;
        if style.ambient != ambient.baseline.ambient
            || style.ambient_colour_studies != ambient.baseline.colour_studies
        {
            style.ambient = ambient.baseline.ambient;
            style.ambient_colour_studies = ambient.baseline.colour_studies;
            cx.notify();
        }
    }

    /// Draws `style` on the sidebar now, as a preview does.
    fn preview_ambient_style(&mut self, style: Ambient, cx: &mut Context<Self>) {
        if self.config.sidebar_style.ambient == style {
            return;
        }
        self.config.sidebar_style.ambient = style;
        cx.notify();
    }

    /// Draws the style the gallery's keys are on, or the one in force when a
    /// query left no tile to draw.
    fn preview_ambient_selection(&mut self, cx: &mut Context<Self>) {
        let Some(ambient) = &self.menu.ambient else {
            return;
        };
        let style = ambient.picker.tile().unwrap_or(ambient.baseline.ambient);
        self.preview_ambient_style(style, cx);
    }

    /// Keeps `style` in `[sidebar] ambient` and, when the gallery changed the
    /// listed studies, the list in `ambient_colour_studies`: the style is
    /// written first and the list second, so a second failure leaves the style
    /// applied and the list as the file had it. The two writes are serial and
    /// not one transaction.
    fn set_ambient_pick(&mut self, style: Ambient, baseline: Baseline, cx: &mut Context<Self>) {
        let studies = self.config.sidebar_style.ambient_colour_studies.clone();
        let list_changed = studies != baseline.colour_studies;
        self.preview_ambient_style(style, cx);
        // A test that owns the overrides file writes that one, so the pick it
        // exercises reaches no other test's settings.
        #[cfg(test)]
        if let Some(overrides) = self.preference_overrides() {
            self.save_preference(
                move || {
                    Config::save_preference_path(Preference::SidebarAmbient(style), &overrides)
                        .map_err(crate::Error::from)?;
                    if list_changed {
                        Config::save_preference_path(
                            Preference::SidebarAmbientColourStudies(studies),
                            &overrides,
                        )
                        .map_err(crate::Error::from)?;
                    }
                    Ok(())
                },
                cx,
            );
            return;
        }
        self.save_preference(
            move || {
                save_ambient_style(style)?;
                if list_changed {
                    Config::save_preference(Preference::SidebarAmbientColourStudies(studies))
                        .map_err(crate::Error::from)?;
                }
                Ok(())
            },
            cx,
        );
    }

    /// Lists or unlists `style` in the sidebar's ambient colours for the
    /// preview the gallery draws; a pick writes the list and a dismissal puts
    /// it back.
    fn toggle_ambient_colour_study(&mut self, style: Ambient, cx: &mut Context<Self>) {
        // While the global setting owns the answer, the disc is drawn disabled:
        // a key on its tile does not override it either.
        if self.config.sidebar_style.ambient_colours == AmbientColours::Own {
            return;
        }
        spaceport_settings::ambient_colours::toggle(
            &mut self.config.sidebar_style.ambient_colour_studies,
            style,
        );
        cx.notify();
    }

    /// `save` persists the choice; the cycle command takes the same write, and
    /// tests pass one that leaves the real config alone.
    fn set_ambient_style_with(
        &mut self,
        style: Ambient,
        save: impl Fn(Ambient) -> crate::Result<()> + Send + 'static,
        cx: &mut Context<Self>,
    ) {
        self.preview_ambient_style(style, cx);
        self.save_preference(move || save(style), cx);
    }

    /// Steps the sidebar to the next style in [`Ambient::ALL`], wrapping from
    /// the last back to off, and keeps it without opening the gallery. A
    /// gallery already open is dismissed first, which puts back the style in
    /// force, so a cycle steps from what the file holds rather than from a
    /// preview it never kept.
    pub(super) fn cycle_ambient_style(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.cycle_ambient_style_with(save_ambient_style, window, cx);
    }

    /// `save` persists the style stepped to; tests pass one that leaves the
    /// real config alone.
    pub(super) fn cycle_ambient_style_with(
        &mut self,
        save: impl Fn(Ambient) -> crate::Result<()> + Send + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.menu.ambient.is_some() {
            self.dismiss_menu(window, cx);
        }
        let next = self.config.sidebar_style.ambient.next();
        self.set_ambient_style_with(next, save, cx);
    }

    /// Answers what the gallery reported: a tile under the pointer or the keys
    /// previews, a pick keeps it and closes, and a dismissal writes nothing.
    fn answer_ambient_picker(
        &mut self,
        report: ambient::Report,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match report {
            ambient::Report::Preview(style) => self.preview_ambient_style(style, cx),
            ambient::Report::Dismiss => self.dismiss_menu(window, cx),
            ambient::Report::Pick(style) => {
                // Taken before the dismissal, so closing the gallery keeps the
                // style and studies picked rather than restoring the ones it
                // opened on.
                if let Some(ambient) = self.menu.ambient.take() {
                    self.set_ambient_pick(style, ambient.baseline, cx);
                }
                self.dismiss_menu(window, cx);
            }
            ambient::Report::ToggleColour(style) => self.toggle_ambient_colour_study(style, cx),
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
    pub(super) fn ambient_picker_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(ambient) = &self.menu.ambient else {
            return;
        };
        if ambient.search.read(cx).is_composing() {
            return;
        }
        let columns = ambient::popover_columns(ambient::POPOVER_WIDTH);
        let intent = self
            .menu
            .ambient
            .as_mut()
            .and_then(|ambient| ambient.picker.key(event, columns));
        let Some(intent) = intent else {
            // A key the gallery has nothing for is the field's: it takes the
            // keyboard back, and the query it types or edits filters the gallery
            // again.
            let field = self
                .menu
                .ambient
                .as_ref()
                .map(|ambient| ambient.search.clone());
            if let Some(field) = field {
                hand_back_to_field(&field, event, window, cx);
            }
            return;
        };
        cx.stop_propagation();
        window.prevent_default();
        match intent {
            ambient::Intent::Step => {
                // The keys are the cursor's now: the gallery holds them, so the
                // tile they land on is the one assistive technology announces.
                let focus = self
                    .menu
                    .ambient
                    .as_ref()
                    .map(|ambient| ambient.gallery.clone());
                if let Some(focus) = focus {
                    window.focus(&focus, cx);
                }
                self.preview_ambient_selection(cx);
            }
            ambient::Intent::Dismiss => self.dismiss_menu(window, cx),
            ambient::Intent::Pick(style) => {
                if let Some(ambient) = self.menu.ambient.take() {
                    self.set_ambient_pick(style, ambient.baseline, cx);
                }
                self.dismiss_menu(window, cx);
            }
            ambient::Intent::ToggleColour(style) => {
                // The disc's press is the gallery's own key: while the field
                // still holds the keyboard, Space is the query's, and the
                // field types it.
                let holds = self
                    .menu
                    .ambient
                    .as_ref()
                    .is_some_and(|ambient| ambient.gallery.is_focused(window));
                if holds {
                    self.toggle_ambient_colour_study(style, cx);
                } else {
                    let field = self
                        .menu
                        .ambient
                        .as_ref()
                        .map(|ambient| ambient.search.clone());
                    if let Some(field) = field {
                        hand_back_to_field(&field, event, window, cx);
                    }
                }
            }
        }
    }

    /// The gallery over the window, drawn by `spaceport-settings-window` from
    /// the query this window's field holds.
    pub(crate) fn render_ambient_picker(
        &self,
        viewport: Size<Pixels>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(ambient) = &self.menu.ambient else {
            return div().into_any_element();
        };
        let query = ambient.search.read(cx).text().to_owned();
        let view = cx.entity().downgrade();
        ambient::popover(
            SettingsLook::new(&self.theme, self.config.ui.size),
            ambient::Values {
                // The check marks the style the file holds, not the one being
                // previewed: a tile's ring is where the keys are.
                current: ambient.baseline.ambient,
                colours: self.config.sidebar_style.ambient_colours,
                colour_studies: &self.config.sidebar_style.ambient_colour_studies,
                ornaments: self.config.sidebar_style.ambient_ornaments,
                items: ambient.picker.items(),
                query: &query,
                selected: ambient.picker.selected(),
                tile_width: ambient::popover_tile_width(ambient::POPOVER_WIDTH),
                gallery_height: ambient::popover_gallery_height(f32::from(viewport.height)),
            },
            ambient::Supplied {
                search: div()
                    .child(ambient.search.clone())
                    // The field takes plain Left, Right, Home and End as caret
                    // moves and stops them there, so the gallery's keys are
                    // captured on the field's own wrapper first.
                    .capture_key_down(cx.listener(Self::ambient_picker_key))
                    .into_any_element(),
                scroll: ambient.picker.scroll(),
                keys: ambient::Keys {
                    focus: ambient.gallery.clone(),
                    on_key_down: Box::new(cx.listener(Self::ambient_picker_key)),
                },
            },
            move |report, window, cx| {
                let _ = view.update(cx, |this, cx| {
                    this.answer_ambient_picker(report, window, cx)
                });
            },
        )
        .into_any_element()
    }
}

/// The style write a pick and a cycle both take: `[sidebar] ambient` and
/// nothing else. A pick follows it with `ambient_colour_studies` when the
/// gallery's discs changed the list.
fn save_ambient_style(style: Ambient) -> crate::Result<()> {
    Config::save_preference(Preference::SidebarAmbient(style)).map_err(crate::Error::from)
}

/// Where the popover hangs: just past the sidebar column's end edge, under the
/// title bar, so the scene it changes stays in view beside it. The anchor is the
/// panel's start corner, which a right-to-left window mirrors to its end one:
/// there the popover grows toward the window's start from the column's other
/// edge, `GAP` clear of it.
fn ambient_anchor(view: &SpaceportWindow, window: &Window) -> Point<Pixels> {
    let viewport = window.viewport_size();
    let width = f32::from(viewport.width);
    let column = view.sidebar_column_width(width).unwrap_or(0.);
    let x = match crate::direction::is_rtl() {
        false => column + GAP,
        true => width - column - GAP,
    };
    point(px(x), px(crate::titlebar::HEIGHT + GAP))
}
