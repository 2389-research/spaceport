//! The About box: build identity and attribution, laid out as a demoscene NFO
//! file over a demo stage, inside the Demo Disk's case. It reads embedded
//! constants, never the daemon or the network; links open in the browser.
//!
//! The words are the panel's own — the version, the publisher, the links and
//! the credits, each row one message [`nfo`] lays out — and the picture behind
//! them is decoration: [`demos`] picks which demo this launch shows and
//! [`scene`] paints it. [`frame`] is the case those sit in, with its title bar,
//! one captured still in the recessed well, the empty scroller rule band and
//! [`transport`]'s controls; [`still`] records how the picture was captured.
//! `SPACEPORT_ABOUT_CLASSIC` asks for the same document without the scene, for
//! QA.
// i18n: migrated
use crate::{SpaceportWindow, menu::Page};
use gpui::{prelude::*, *};

mod demos;
mod effects;
mod frame;
mod mark;
mod nfo;
mod scene;
mod still;
mod transport;

pub(crate) use demos::Demo;
use demos::Ink;
pub(crate) use transport::Controls;

pub(super) const WEBSITE: &str = "https://herdr.dev/";
pub(super) const REPOSITORY: &str = "https://github.com/2389-research/spaceport";
const UPSTREAM_REPOSITORY: &str = "https://github.com/sheprd-labs/sheprd";
pub(super) const SHEPRD_NAME: &str = "Sheprd"; // i18n: data
pub(super) const COPYRIGHT_YEAR: &str = "© 2026";
/// The framework the window draws with, the language it is written in, and the
/// GPU terminal the emulator follows: the names a greetz row flies out to, kept
/// verbatim in every language.
pub(super) const GPUI_NAME: &str = "GPUI"; // i18n: data
pub(super) const RUST_NAME: &str = "Rust"; // i18n: data
pub(super) const ALACRITTY_NAME: &str = "Alacritty"; // i18n: data
// i18n: data
pub(super) const AUTHOR: &str = "Fabien Penso";
// i18n: data
pub(super) const PUBLISHER: &str = "2389 Research, Inc.";
// i18n: data
pub(super) const LICENSE: &str = "Apache-2.0";
const LICENSE_URL: &str = "https://www.apache.org/licenses/LICENSE-2.0";
/// The third-party notice the license row points at.
pub(super) const NOTICE: &str = "https://github.com/2389-research/spaceport/blob/main/NOTICE";

/// The width the case takes in `viewport`: PRD §3's formula, which the popup
/// chrome sizes the About page to so the plate fills it edge to edge.
pub(crate) fn case_width(viewport: Size<Pixels>) -> Pixels {
    frame::Case::of(viewport).plate
}

impl SpaceportWindow {
    pub(super) fn open_about(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.open_menu(window, cx) {
            return;
        }
        // One demo a launch: picked here, and kept for as long as the box is
        // open, so a redraw never changes the scene under the reader. The
        // transport opens on the scene its still was taken from.
        self.about_demo = demos::choose();
        self.about_controls.reset();
        self.menu.page = Some(Page::About);
    }

    pub(super) fn render_about(&self, viewport: Size<Pixels>, cx: &mut Context<Self>) -> Div {
        let demo = self.about_demo;
        let case = frame::Case::of(viewport);
        // One ink for the stage and the words over it: what the credits are
        // drawn in depends on what the demo paints under them.
        let ink = Ink::of(&self.theme);
        let credits = self.render_about_nfo(demo, &ink, cx);
        let document = scene::panel(credits, ink, self.config.ui.size, scene::classic(), demo);
        div()
            .flex()
            .flex_col()
            .w(case.plate)
            .child(self.render_about_case(case, cx))
            .child(document)
    }
}

#[cfg(test)]
mod tests;
