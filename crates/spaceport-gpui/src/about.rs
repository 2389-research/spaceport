//! The About box: build identity and attribution, laid out as a demoscene NFO
//! file over a demo stage. It reads embedded constants, never the daemon or
//! the network; links open in the browser.
//!
//! The words are the panel's own — the version, the publisher, the links and
//! the credits, each row one message [`nfo`] lays out — and the scene behind
//! them is decoration: [`demos`] picks which one this launch shows and
//! [`scene`] paints it. `SPACEPORT_ABOUT_CLASSIC` asks for the same document
//! without the scene, for QA.
//!
//! One open of the box is one [`AboutSession`], created here after the menu
//! guard passes and taken down by [`SpaceportWindow::close_about`] whichever
//! way the reader leaves.
// i18n: migrated
use crate::{SpaceportWindow, menu::Page, motion};
use gpui::{prelude::*, *};

mod demos;
mod effects;
mod mark;
mod nfo;
mod scene;
mod session;

pub(crate) use demos::Demo;
use demos::Ink;
pub(crate) use session::AboutSession;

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

impl SpaceportWindow {
    pub(super) fn open_about(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.open_menu(window, cx) {
            return;
        }
        // One session, and the one demo in it for this launch: picked here and
        // kept for as long as the box is open, so a redraw never changes the
        // scene under the reader.
        self.about = Some(AboutSession::open(demos::choose(), motion::now()));
        self.menu.page = Some(Page::About);
    }

    /// The one way the box closes, whichever way the reader leaves it: OK,
    /// Escape, another page taking the overlay, or the window going away, which
    /// the session's own drop takes. The session's token is revoked first, so
    /// nothing it asked for can land in a box that has gone.
    pub(super) fn close_about(&mut self) {
        let Some(mut about) = self.about.take() else {
            return;
        };
        about.close(motion::now());
    }

    pub(super) fn render_about(&self, cx: &mut Context<Self>) -> Div {
        // The open's own token is the session's, not something a closure holds
        // for a frame. A page forced open without `open_about`, as a test can
        // force one, draws the stage's first demo as a closed box draws
        // nothing.
        let demo = self
            .about
            .as_ref()
            .map_or(Demo::Starfield, AboutSession::selection);
        // One ink for the stage and the words over it: what the credits are
        // drawn in depends on what the demo paints under them.
        let ink = Ink::of(&self.theme);
        let credits = self.render_about_nfo(demo, &ink, cx);
        scene::panel(credits, ink, self.config.ui.size, scene::classic(), demo)
    }
}

#[cfg(test)]
mod tests;
