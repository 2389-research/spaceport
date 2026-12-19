//! What the keyboard does while the About box has it: Tab walks the page's own
//! stops, Enter takes the one it is on, and the box's own keys drive the stage —
//! Left and Right for the previous and next scene, 1–9 and 0 for a scene by its
//! picker number, V for the treatment, H for the lettering, Space for the
//! drawing's motion, M for the sound, F to expand and return, and Escape to
//! unwind the page's surfaces before the box itself closes. The arrows are the
//! volume row's while that row holds the keyboard: a slider under the reader's
//! keys steps, and the scene does not move under it.
//!
//! The page owns these keys because the box is a menu page: the overlay hands
//! every key to the page first, and a key the page does not spend falls through
//! to the chrome, which closes the box as it always has. Nothing here reaches
//! another page, another window or a pane. A key held with a platform modifier —
//! Command, Control, Alt — is never spent here: the box's own state does not
//! move on it. What the overlay does with a key no page spends is the overlay's
//! own business and this page leaves it as it was.
//!
//! Only the 1.0 route's stops exist to walk. The legacy overlay has none of them
//! on screen, so it keeps the chrome's own keys — Enter and Escape close the box
//! in one step, as they did before this page had a keyboard of its own.

use super::session::{Field, Route};
use crate::{SpaceportWindow, menu::Page};
use gpui::*;

impl SpaceportWindow {
    /// One key press while the About box is open. Answers whether the page spent
    /// it; a key it does not spend is the chrome's, exactly as before.
    pub(crate) fn about_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.menu.page != Some(Page::About) || self.about.route != Route::Document {
            return false;
        }
        let key = event.keystroke.key.as_str();
        let plain = !event.keystroke.modifiers.modified();
        match key {
            "tab" => {
                self.about.focused = self.about.step(event.keystroke.modifiers.shift);
                self.spend(window, cx);
            }
            "f" if plain => {
                self.about.toggle_expanded();
                self.spend(window, cx);
            }
            "v" if plain => {
                self.about.toggle_style();
                self.spend(window, cx);
            }
            "h" if plain => {
                self.about.toggle_lettering();
                self.spend(window, cx);
            }
            "space" if plain => {
                self.about.toggle_motion();
                self.spend(window, cx);
            }
            // The sound is the reader's to ask for, and asking is the consent:
            // the same press the Music control takes.
            "m" if plain => {
                self.toggle_about_music(cx);
                self.spend(window, cx);
            }
            // The arrows step the volume while the volume row holds the
            // keyboard, and otherwise walk the catalog's display order, as the
            // picker menu lists it, wrapping at both ends.
            "left" if plain => {
                if !self.about_volume_key(false, cx) {
                    self.about.skip(false);
                }
                self.spend(window, cx);
            }
            "right" if plain => {
                if !self.about_volume_key(true, cx) {
                    self.about.skip(true);
                }
                self.spend(window, cx);
            }
            // 1 to 9 count up from the first scene, and 0 is the tenth: the
            // digits name every scene without a tenth key.
            "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" if plain => {
                if let Ok(number) = key.parse::<u8>() {
                    self.about.choose(number);
                    self.about.picker = false;
                    self.spend(window, cx);
                } else {
                    return false;
                }
            }
            "enter" => {
                self.about_enter(window, cx);
            }
            // The reading area scrolls whatever the window's size leaves out of
            // its box, so a keyboard can reach a folded row the way the wheel
            // does. Keys move the document only while it is on screen and no
            // surface is over it.
            "up" | "down" | "pageup" | "pagedown"
                if plain && !self.about.options && !self.about.picker && !self.about.expanded =>
            {
                self.about_scroll(key, cx);
                self.spend(window, cx);
            }
            // The page's own surfaces go first: the options, the scene menu, the
            // expansion, and only then the box, which the chrome closes.
            "escape" if self.about.escape() => self.spend(window, cx),
            _ => return false,
        }
        true
    }

    /// What Enter does on the stop the page's keyboard is holding.
    fn about_enter(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match self.about.focused {
            Field::Copy => self.copy_version(cx),
            Field::Expand => {
                self.about.toggle_expanded();
                self.spend(window, cx);
            }
            Field::Next => {
                self.about.skip(true);
                self.spend(window, cx);
            }
            Field::Ok => self.dismiss_menu(window, cx),
            Field::Options => {
                self.about.toggle_options();
                self.spend(window, cx);
            }
            Field::Pause => {
                self.about.toggle_motion();
                self.spend(window, cx);
            }
            Field::Music => {
                self.toggle_about_music(cx);
                self.spend(window, cx);
            }
            Field::Picker => {
                self.about.toggle_picker();
                self.spend(window, cx);
            }
            Field::Previous => {
                self.about.skip(false);
                self.spend(window, cx);
            }
            // One of the display options: what the stage draws and how.
            option @ (Field::FullColor
            | Field::Mono
            | Field::Tint
            | Field::Vector
            | Field::Pixel
            | Field::Lettering
            | Field::GroundDark
            | Field::GroundLight) => {
                self.take_option(option);
                self.spend(window, cx);
            }
            field => {
                if let Some(url) = field.url() {
                    cx.open_url(url);
                    self.spend(window, cx);
                }
            }
        }
    }

    /// Scrolls the reading area by one press: a line's worth for the arrows, a
    /// page for the page keys, from the same three-line step the keybind list
    /// takes.
    fn about_scroll(&mut self, key: &str, cx: &mut Context<Self>) {
        let reading = &self.about.reading;
        let distance = if key.starts_with("page") {
            reading.bounds().size.height * 0.8
        } else {
            px(self.config.ui.line_height() * 3.)
        };
        let direction = if key.ends_with("up") { 1. } else { -1. };
        reading.set_offset(reading.offset() + point(px(0.), distance * direction));
        cx.notify();
    }

    /// Steps the volume one step up or down while the volume row holds the
    /// keyboard, and answers whether it was that row's key: the arrows are the
    /// scene's everywhere else, and for a box with no song to set the level of.
    fn about_volume_key(&mut self, up: bool, cx: &mut Context<Self>) -> bool {
        if self.about.focused != Field::Volume || !Field::Volume.available(&self.about) {
            return false;
        }
        self.step_about_volume(up, cx);
        true
    }

    /// Copies the version alone, and says so in the row's own words: success
    /// marks the row as copied, and a clipboard that refuses the write leaves
    /// the version on screen to be selected instead. Neither moves a row.
    pub(crate) fn copy_version(&mut self, cx: &mut Context<Self>) {
        self.about.copy(crate::APP_VERSION, |version| {
            cx.write_to_clipboard(ClipboardItem::new_string(version.to_owned()));
            true
        });
        cx.notify();
    }

    /// The page's claim on a key it acted on: nothing above it sees the press,
    /// and the window does not act on the platform's own meaning for it.
    fn spend(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        cx.stop_propagation();
        window.prevent_default();
        cx.notify();
    }
}
