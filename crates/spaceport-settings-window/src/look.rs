//! The look a Settings page draws in: the theme it paints with, and the scale
//! its fixed text sizes take from the UI size the window is configured with.
//!
//! The kit's sizes are pixels written for a 12 px UI font, the size a config
//! defaults to. Drawn as written they ignore a window whose UI size is set
//! larger or smaller, which makes that size a setting nothing reads. A look
//! carries the window's size down the builders, so every fixed size is drawn
//! at its share of it; the colours still come from the theme a look reads as.
use core::ops::Deref;
use gpui::{Pixels, px};
use spaceport_settings::Theme;

/// The UI font size the kit's fixed sizes were drawn for:
/// [`spaceport_settings::Config::default`] sets it, and at this size every
/// size draws as written.
pub const BASE_UI_SIZE: f32 = 12.;

/// The smallest size the kit draws text at, whatever the window's UI size: the
/// size a row's tag already takes. Below it text stops being legible, so a
/// window set smaller keeps the sizes a reader can still read.
const MIN_TEXT: f32 = 9.;

/// The theme a page draws in and the scale its fixed sizes take, made once per
/// render from the window's UI size.
#[derive(Clone, Copy, Debug)]
pub struct SettingsLook<'a> {
    theme: &'a Theme,
    /// The window's UI font size, which every fixed size is drawn at its
    /// share of.
    size: f32,
}

impl<'a> SettingsLook<'a> {
    /// The look of a window drawn in `theme` with its UI font set to
    /// `ui_size` pixels.
    pub fn new(theme: &'a Theme, ui_size: f32) -> Self {
        Self {
            theme,
            size: ui_size,
        }
    }

    /// The UI size this look was made for: what a closure that must own the
    /// theme it draws rebuilds its look from.
    pub fn ui_size(&self) -> f32 {
        self.size
    }

    /// The size a fixed size — a text size, or the line height beside it — is
    /// drawn at in this look.
    pub fn text(&self, size: f32) -> Pixels {
        px((size * scale_for(self.size)).max(MIN_TEXT))
    }
}

/// A look is the theme it paints with, so a builder reading a colour needs no
/// second argument.
impl Deref for SettingsLook<'_> {
    type Target = Theme;

    fn deref(&self) -> &Theme {
        self.theme
    }
}

/// What `ui_size` multiplies the kit's fixed sizes by. A size that is not a
/// positive number draws them as written rather than collapsing them onto
/// [`MIN_TEXT`].
fn scale_for(ui_size: f32) -> f32 {
    if ui_size.is_finite() && ui_size > 0. {
        ui_size / BASE_UI_SIZE
    } else {
        1.
    }
}

#[cfg(test)]
mod tests;
