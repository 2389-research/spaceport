//! The focused terminal's accessibility insertion action, and the output it
//! announces to a screen reader. Its transcript stays a terminal, not a locally
//! editable document: setting AXValue inserts text at the daemon's cursor,
//! never replaces the displayed output or selection.
// i18n: migrated

use super::SpaceportWindow;
use crate::i18n::{Localize, fl};
use crate::terminal::{InputTarget, QUIET, Transcript, spoken};
use gpui::{accesskit::ActionData, prelude::*, *};
use spaceport_client::protocol::{ClientPaneInputEvent, MAX_FRAME_SIZE};

/// The input destination represented by the last rendered node. A delayed
/// accessibility request must not type into a different connection or popup.
#[derive(PartialEq, Eq)]
struct InsertionTarget {
    connection: (u64, u64),
    boot: String,
    input: InputTarget,
}

impl SpaceportWindow {
    pub(super) fn accessible_terminal(
        &self,
        terminal: Stateful<Div>,
        window: &Window,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        terminal
            .track_focus(&self.focus)
            .role(Role::Terminal)
            .aria_label(fl!("window-input-terminal"))
            // AccessKit maps Terminal to AXTextArea on macOS. SetValue makes
            // AXValue settable without changing the transcript's reading role.
            .when_some(
                self.accessible_insertion_target(window),
                |terminal, target| {
                    let view = cx.weak_entity();
                    terminal.on_a11y_action(AccessibleAction::SetValue, move |data, window, cx| {
                        let _ = view.update(cx, |this, cx| {
                            this.insert_accessible_text(&target, data, window, cx);
                        });
                    })
                },
            )
            // Keep selection tools and screen readers on the existing visible
            // rows, built only while an assistive client is listening.
            .when(
                window.is_a11y_active() && self.live.surface_ready(),
                |terminal| {
                    let surface = self.live.surface.clone();
                    let selection = self.selection.clone();
                    let cell_width = self.cell_width;
                    let cell_height = self.config.terminal.line_height();
                    let origin = (
                        f32::from(self.bounds.origin.x),
                        f32::from(self.bounds.origin.y),
                    );
                    let scale = window.scale_factor();
                    let announcement = self
                        .config
                        .features
                        .announce_output
                        .then(|| self.speech.current().cloned())
                        .flatten();
                    terminal.a11y_synthetic_children(move |builder| {
                        if let Some(transcript) = surface.as_deref().and_then(|surface| {
                            Transcript::read(surface, selection.as_ref(), cell_width, cell_height)
                        }) {
                            transcript.expose(builder, origin, scale);
                        }
                        if let Some(announcement) = &announcement {
                            announcement.expose(builder);
                        }
                    })
                },
            )
    }

    /// Announces Herdr 1 terminal output to a screen reader when
    /// `[features] announce_output` asks for it: a bell at once, and output
    /// once it has been quiet for [`QUIET`]. The words are exposed by
    /// [`Self::accessible_terminal`], which only a listening client asks for.
    pub(super) fn poll_speech(&mut self, cx: &mut Context<Self>) {
        if !self.config.features.announce_output {
            return;
        }
        // Read before the window rings it: `ring_bell` takes the bell, and an
        // announcement is owed whether or not `[bell]` asks for a ring.
        let now = cx.background_executor().now();
        if self.bell.arrived() && self.speech.bell(fl!("window-input-announce-bell"), now) {
            cx.notify();
        }
        let revision = self
            .live
            .surface
            .as_ref()
            .map(|surface| surface.surface_revision);
        let Some(revision) = revision else {
            return;
        };
        if self.speech.output(revision, now) {
            self.arm_speech(cx);
        }
    }

    /// Waits out [`QUIET`] from the output just noted. One wait runs at a time:
    /// output that changes meanwhile makes the next check wait again.
    fn arm_speech(&mut self, cx: &mut Context<Self>) {
        if self.speech_wait.is_some() {
            return;
        }
        self.speech_wait = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(QUIET).await;
            // The window may have closed while waiting; nothing is owed then.
            let _ = this.update(cx, |this, cx| this.settle_speech(cx));
        }));
    }

    fn settle_speech(&mut self, cx: &mut Context<Self>) {
        self.speech_wait = None;
        if !self.speech.due(cx.background_executor().now()) {
            self.arm_speech(cx);
            return;
        }
        let text = self.spoken_output();
        self.speech.settled(text);
        cx.notify();
    }

    /// The words the settled output leaves: the focused pane's last row with
    /// text on it, cut to what one announcement speaks.
    fn spoken_output(&self) -> Option<String> {
        let surface = self.live.surface.as_deref()?;
        let height = self.config.terminal.line_height();
        let transcript =
            Transcript::read(surface, self.selection.as_ref(), self.cell_width, height)?;
        spoken(transcript.last_line()?)
    }

    fn accessible_insertion_target(&self, window: &Window) -> Option<InsertionTarget> {
        if !self.focus.is_focused(window)
            || self.menu.page.is_some()
            || self.copy_mode_active()
            || !self.marked.is_empty()
            || self.mouse_focus_pending()
            || !self.live.status.is_connected()
            || !self.input_ready()
        {
            return None;
        }
        Some(InsertionTarget {
            connection: (
                self.selection_epoch,
                self.endpoints[self.selected_endpoint].generation,
            ),
            boot: self.live.snapshot.as_ref()?.boot_id.clone(),
            input: self.focused_input_target()?,
        })
    }

    fn insert_accessible_text(
        &mut self,
        target: &InsertionTarget,
        data: Option<&ActionData>,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let Some(ActionData::Value(text)) = data else {
            return;
        };
        if text.is_empty() || self.accessible_insertion_target(window).as_ref() != Some(target) {
            return;
        }
        // Bound the extra allocation before entering the semantic input queue;
        // the client also checks the size of the complete encoded message.
        if text.len() > MAX_FRAME_SIZE {
            self.notices.show(
                crate::notice::Cause::Input,
                fl!(
                    "window-input-accessibility-failed",
                    error = spaceport_client::protocol::Error::FrameLimit.localize()
                ),
            );
            cx.notify();
            return;
        }
        self.shift_taps.cancel();
        self.clear_retained_selection(cx);
        // Paste preserves bracketed-paste policy at the daemon and the ordered,
        // bounded input queue. No clipboard read or simulated key is involved.
        self.send(ClientPaneInputEvent::Paste(text.to_string()), cx);
    }
}

#[cfg(test)]
mod tests;
