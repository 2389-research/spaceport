// ABOUTME: B4's actions: Hide, Show, the timed reveal, Peek's hold and the fold, plus their clock.
// ABOUTME: Every one is this window's own state; none of them writes a preference.

//! The four command-palette actions and the one remappable hold, as the window
//! keeps them (PRD §06, IN-01, IN-02).
//!
//! They are catalog commands like every other: [`crate::actions::RunCommand`]
//! carries the keymap's chord, the keybindings page lists them for a remap, and
//! the palette offers them without one. None of them carries a default chord —
//! IN-01 keeps printable keys, every shipped shortcut and any terminal prefix
//! with the pane — so Peek ships unbound and Hide, Show and Reveal are reached
//! from the palette.
//!
//! Peek is a hold: the key-down hides the badge's pixels and hit testing, a
//! repeat finds the hold already on, and the key-up ends it. Blur, a dialog, a
//! destination change and the window's own close stand it down as well, because
//! the hold belongs to a reader who is looking at this window.
//!
//! The two clocks are the badge's own: a reveal ends when the motion clock
//! passes its fifth second, and the tooltip is due once the pointer has rested
//! on the plate for its dwell. [`SpaceportWindow::identity_clock`] takes that
//! instant once a frame, so a test hands over a later one instead of waiting.

use gpui::{Context, KeyDownEvent, KeyUpEvent, Window};
use std::time::Instant;

use super::SpaceportWindow;
use crate::controls::Command;
use crate::i18n::fl;

impl SpaceportWindow {
    /// The clock the badge's gestures run on: a reveal that has run out comes
    /// back, the one tooltip falls due, and a hold that outlived its window
    /// stands down. Called once a frame, before the badge is measured.
    pub(crate) fn identity_clock(&mut self, now: Instant, window: &Window, cx: &mut Context<Self>) {
        // The badge's own timeline only moves forward: turning slow motion off
        // returns the motion clock to real time, which may be behind the
        // stretched instant this window last read.
        self.identity.now = self.identity.now.max(now);
        let now = self.identity.now;
        let mut redraw = self.identity.control.tick(now);
        // Peek, a press in hand and the tooltip belong to the window the reader
        // is looking at, and to no dialog over it.
        if !self.active || self.menu.page.is_some() {
            redraw |= self.identity.control.stand_down();
        }
        if redraw {
            cx.notify();
        }
        // IN-02's answer to a pane too small for the size asked for: the request
        // and the compact tab stay, and the window says why once.
        if std::mem::take(&mut self.identity.explain) {
            self.show_flash(
                crate::window::Flash::warning(fl!("identity-fold-explain")),
                cx,
            );
        }
        // A reveal still running and a tooltip not yet due are the two things
        // that end on their own: keep the frames coming until they do.
        if self.identity.control.waiting(now) {
            window.request_animation_frame();
        }
    }

    /// Hide Session Identity: this window's badge comes off the screen until
    /// Show Session Identity. The fold and the size asked for survive, and
    /// nothing is written.
    pub(crate) fn hide_identity(&mut self, cx: &mut Context<Self>) {
        self.identity.control.hide();
        cx.notify();
    }

    /// Show Session Identity: the badge comes back at the size the reader last
    /// asked for, which may still be the compact tab the pane has room for.
    pub(crate) fn show_identity(&mut self, cx: &mut Context<Self>) {
        self.identity.control.show();
        cx.notify();
    }

    /// Reveal Covered Text: the badge leaves the pane's corner for five seconds,
    /// so a reader can read what it covers without changing anything.
    pub(crate) fn reveal_covered_text(&mut self, cx: &mut Context<Self>) {
        self.identity.control.reveal(self.identity.now);
        cx.notify();
    }

    /// Peek Session Identity's key-down, or the palette row that stands in for
    /// it: the badge's pixels and hit testing go until the key comes up.
    pub(crate) fn peek_identity(&mut self, cx: &mut Context<Self>) {
        self.identity.control.hold();
        cx.notify();
    }

    /// A key came up: Peek ends, whichever chord was bound to it. A chord the
    /// pane also reads still reaches the pane, because this changes nothing but
    /// the badge.
    pub(crate) fn identity_key_up(
        &mut self,
        event: &KeyUpEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.identity.control.release_hold_key(&event.keystroke.key) {
            cx.notify();
        }
    }

    /// The one key the badge answers itself: Escape dismisses its tooltip
    /// before the pane reads it. Every other key, IME composition and paste are
    /// the pane's and pass straight through.
    pub(crate) fn identity_key_down(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // A bound Peek chord owns the release that ends its hold: the action
        // ran on this key, so remember which key it was and let that key's
        // release end the hold, not an unrelated key-up.
        if self
            .keymap()
            .triggers(Command::PeekSessionIdentity, &event.keystroke, false)
            && self.identity.control.peeking()
        {
            self.identity
                .control
                .set_hold_key(event.keystroke.key.clone());
        }
        if event.keystroke.key != "escape" || !self.identity.control.tip(self.identity.now) {
            return;
        }
        self.identity.control.dismiss_tip();
        cx.stop_propagation();
        window.prevent_default();
        cx.notify();
    }
}
