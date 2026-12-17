//! The tag naming the app that holds a setting, and the two apps it can name.
//!
//! A tag is a word, so it is read here in the language the window shows; a row
//! and a section heading take it as a value and draw it on the title line.
use gpui::{prelude::*, *};
use spaceport_i18n::fl;
use spaceport_settings::{Theme, corners};

/// Where a setting is stored: Herdr's own config, which its terminal client
/// reads too, or Spaceport's file, which only this app reads. The tags name
/// the apps rather than the files, since that is what decides who sees it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Herdr,
    Spaceport,
}

impl Source {
    /// The message naming the app that holds this setting.
    fn words(self) -> String {
        match self {
            Self::Herdr => fl!("settings-source-herdr"),
            Self::Spaceport => fl!("settings-source-herdr-ui"),
        }
    }
}

/// The tag itself, as a small bordered label in the app's own ink.
pub(super) fn tag(theme: &Theme, source: Source) -> Div {
    let color = match source {
        Source::Herdr => theme.ink(0x8fb8d9),
        Source::Spaceport => theme.ink(0xc9b26f),
    };
    div()
        .text_size(px(9.))
        .line_height(px(13.))
        .px(px(5.))
        .rounded(px(corners::SMALL))
        .border_1()
        .border_color(rgb(theme.active))
        .text_color(rgb(color))
        .font_weight(FontWeight::MEDIUM)
        .child(source.words())
}
