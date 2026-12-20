//! The About box: build identity and attribution, laid out as a demoscene NFO
//! file over a demo stage. It reads embedded constants, never the daemon or
//! the network; links open in the browser.
//!
//! The words are the panel's own — the version, the publisher, the links and
//! the credits, each row one message [`nfo`] lays out. They are read in one of
//! three routes, chosen once an open and kept in [`session`]: the 1.0 layout, a
//! live stage above a transport with the document below it ([`document`], whose
//! stage paints the frames of [`handoff`]); the animated overlay the box has
//! always drawn, which `SPACEPORT_ABOUT_CLASSIC` asks for in a development build
//! ([`scene`], with [`demos`] picking the demo it paints); and the credits alone,
//! which is where a build that cannot draw the stage belongs.
//!
//! The stage shows one of the ten scenes of [`catalog`] in [`session::Style`] and
//! [`session::Palette`], picked once an open by [`pick`]. The window hands the
//! box's clocks the time once a frame, stops them when it is hidden, and closes
//! the handoff — and with it every texture — when the page leaves.
//!
//! Sound is the reader's to ask for and never comes before the asking: pressing
//! Music is the consent, and only then does [`music`] decode the scene's score
//! and open the app's one About stream. While a song plays it is the animation
//! clock, so the picture and the score are one phase; closing the box stops the
//! song and gives the device back on the same route that retires the picture.
//!
//! B1's variation lives in [`model`]: one seed an open, the impulses a pointer
//! leaves on the art and the residue a committed switch carries into the next
//! drawing, all of it behind a baseline mode that takes no seed at all — so a
//! build with B1 off draws exactly what it drew before, and the transition that
//! draws the variation is #1410.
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
mod handoff;
mod keys;
mod mark;
#[cfg(feature = "integration-test")]
pub(crate) mod measure;
// B1's model is deliberately not part of the drawing yet: the transition that
// draws it is #1410, and the model is held to the kit's goldens by its own
// tests until then. Baseline mode is the default, so nothing below is reached
// by a release build.
#[allow(
    dead_code,
    reason = "2026-12-21: the B1 model's consumers are its goldens and #1410"
)]
mod model;
mod music;
mod nfo;
mod pick;
mod picker;
// Several of a scene's own helpers — a road's row, a bead's shade, a
// strand's sample — are read by the parity tests that hold the drawing to the
// kit, and by no run-time pass. They stay beside the drawing they belong to.
#[allow(
    dead_code,
    reason = "2026-12-20: a scene's helpers are read by its parity tests"
)]
mod render;
mod scene;
mod session;
mod stage;
mod transport;

/// The most frames a second the box asks for. The About box is the one place
/// allowed to burn a frame: the cost is a window scene rebuild per frame, about
/// what a working agent's mark costs at [`spaceport_motion::MARK_MAX_FPS`], and
/// it stops the moment the box closes, because the scene goes with it. Thirty
/// was enough to keep a demo's drift smooth; at sixty the frame test that
/// counts the scene's requests stops counting them, so the raise waits on that.
pub(crate) const FPS: f32 = scene::FPS;

#[cfg(any(test, feature = "integration-test"))]
pub(crate) use catalog::Scene;
#[cfg(test)]
pub(crate) use demos::Demo;
use demos::Ink;
use document::Room;
pub(crate) use handoff::FrameView;
pub(crate) use music::{Music, Owner};
#[cfg(test)]
pub(crate) use session::Control;
pub(crate) use session::{AboutSession, Field, Route};
#[cfg(any(test, feature = "integration-test"))]
pub(crate) use session::{Palette, Style};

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
        // What this open starts on: the scene the stage draws and the demo the
        // legacy overlay paints, picked once by [`pick`] and never rotated.
        let opening = pick::opening();
        // One session an open, holding the route this build draws and every fact
        // the page owns for as long as it is open. Nothing of it survives the
        // close. The host's reduced motion is one of those facts: a box that
        // opens under it opens on a composed still.
        self.about = AboutSession::open(
            scene::classic(),
            opening.demo,
            Field::Ok,
            cx.reduce_motion(),
        );
        self.about.scene = opening.scene;
        // B1's model, taken once an open beside the pick: the baseline in every
        // release build and in a development one whose pin does not ask for it,
        // which holds no seed, no impulse, no residue and no clock at all. A
        // box that opens under the host's reduced motion opens held, so nothing
        // of the model is carried into a still.
        self.about.model = model::Model::opening(cx.reduce_motion());
        // Every open starts silent: the reader's consent is the press of the
        // Music control, and nothing of the last open's sound is left to hear.
        self.about_music = Music::new();
        self.about.sound = !self.about_music.silent();
        // The stage's own view, one an open: its textures and the job in flight
        // belong to this box, and closing it gives them back.
        self.about_frame = cx.new(|_| FrameView::new());
        self.about_since = None;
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

    /// The window went away or came back. A box that is not being looked at
    /// suspends both its clocks and asks for no picture; a box that is back
    /// resumes only what the same open still asks for, so a pause stays a pause
    /// across a trip to another window.
    pub(crate) fn about_visibility(&mut self, window: &Window, cx: &mut Context<Self>) {
        if self.menu.page != Some(Page::About) {
            return;
        }
        let open = self.about.token();
        if window.is_window_active() {
            // The first frame back is a whole frame, not the whole absence.
            self.about_since = None;
            self.about.show(open);
        } else {
            self.about.hide();
            // A box nobody is looking at is silent as well as still: the song
            // gives back what it was playing while the consent the reader gave
            // stays, so the window that comes back asks for it again at the
            // phase the frozen picture holds.
            self.about_music.stop();
        }
        cx.notify();
    }

    /// The box gives everything it was holding back: the sound it was playing and
    /// the device it played on, the stage's picture and the job in flight. Called
    /// wherever the page leaves About, so a song or a frame that lands afterwards
    /// finds nothing to accept and releases only its own memory.
    pub(crate) fn close_about_frame(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.about_music.close();
        let held = cx.entity_id();
        Owner::release(cx, held);
        self.about_frame.update(cx, |frame, _| frame.close(window));
        self.about_since = None;
    }
}

#[cfg(test)]
mod tests;
