//! The About box: build identity and attribution, laid out as a demoscene NFO
//! file over a demo stage. It reads embedded constants, never the daemon or
//! the network; links open in the browser.
//!
//! The words are the panel's own — the version, the publisher, the links and
//! the credits, each row one message [`nfo`] lays out. They are read in one of
//! three routes, chosen once an open and kept in [`session`]: the 1.0 layout, a
//! still in its own stage above a transport with the document below it
//! ([`document`]); the animated overlay the box has always drawn, which
//! `SPACEPORT_ABOUT_CLASSIC` asks for in a development build ([`scene`], with
//! [`demos`] picking the demo it paints); and the credits alone, which is where a
//! build that cannot draw the stage belongs.
//!
//! Everything the box says is an embedded constant: no daemon, no network, no
//! file at run time.
// i18n: migrated
use crate::{SpaceportWindow, menu::Page};
use gpui::{prelude::*, *};

mod catalog;
mod demos;
mod document;
mod effects;
// The frame lifecycle lands before any scene asks it for a frame: the handoff
// draws the ground and chrome every scene shares, so nothing starts a job yet.
#[allow(
    dead_code,
    reason = "2026-12-19: the frame handoff lands once, for the scenes that ask it for a frame from slice 3 on"
)]
mod handoff;
mod keys;
mod mark;
mod nfo;
// The typed catalog's resolver lands once: what an open starts on is read by
// the live stage and the transport, which are the next commit of this branch.
#[allow(
    dead_code,
    reason = "2026-12-19: the opening the pins resolve is read by the transport and the live stage in this branch's next commit"
)]
mod pick;
// The foundation lands before any scene reads it: the rasters, the lettering,
// the score strips, the frame and the ticker are for the scenes of slice 3, so
// nothing here is used yet.
#[allow(
    dead_code,
    reason = "2026-12-19: the render foundation lands once, for the scenes that draw on it from slice 3 on"
)]
mod render;
mod scene;
mod session;
mod stage;
mod transport;

#[cfg(test)]
pub(crate) use catalog::Scene;
#[cfg(test)]
pub(crate) use demos::Demo;
use demos::Ink;
use document::Room;
pub(crate) use session::{AboutSession, Field, Route};
#[cfg(test)]
pub(crate) use session::{Control, Palette, Style};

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
        // One session an open, holding the route this build draws, the demo a
        // QA pin may have named, and every fact the page owns for as long as it
        // is open. Nothing of it survives the close.
        self.about = AboutSession::open(scene::classic(), demos::choose(), Field::Ok);
        self.menu.page = Some(Page::About);
    }

    /// The box, in the route its session opened on. `viewport` is the window's
    /// own, which the 1.0 route measures its stage and document against.
    pub(super) fn render_about(&self, viewport: Size<Pixels>, cx: &mut Context<Self>) -> Div {
        let about = &self.about;
        match about.route {
            Route::Document => self.render_about_document(Room::of(viewport), cx),
            Route::Legacy | Route::Plain => {
                // One ink for the stage and the words over it: what the credits
                // are drawn in depends on what the demo paints under them.
                let ink = Ink::of(&self.theme);
                let credits = self.render_about_nfo(about.demo, &ink, cx);
                let plain = about.route == Route::Plain;
                scene::panel(credits, ink, self.config.ui.size, plain, about.demo)
            }
        }
    }
}

#[cfg(test)]
mod tests;
