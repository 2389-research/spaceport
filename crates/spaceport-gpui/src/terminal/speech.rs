//! What a screen reader hears about the terminal's output, and when.
//!
//! Its own setting, `[features] announce_output`, is off unless asked for. Two
//! triggers then speak: a bell, and output that has stayed quiet for
//! [`QUIET`]. This decides what to say; the window owns the wake-up and hands
//! each check its instant, so a test drives it without waiting on a clock.
//!
//! The words are a live region under the terminal's own node, in the same
//! AccessKit subtree as its rows.

use gpui::{
    A11ySubtreeBuilder,
    accesskit::{Live, Node, Role},
};
use std::time::{Duration, Instant};

/// How long output stays quiet before it is announced, so a command that
/// prints in bursts is spoken once rather than once per burst.
pub(crate) const QUIET: Duration = Duration::from_millis(400);

/// A burst of bells speaks once: a bell this soon after the last one said is
/// dropped rather than queued, so a program ringing in a loop cannot talk over
/// everything else the screen reader says.
pub(crate) const BELL_INTERVAL: Duration = Duration::from_millis(500);

/// The longest text one announcement speaks. Terminal output is untrusted and
/// a screen reader speaks every character it is given.
pub(crate) const MAX_CHARS: usize = 200;

/// One thing said, kept until the next thing replaces it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Spoken {
    /// Counts announcements, so each gets an AccessKit node of its own and the
    /// same words said twice are announced twice rather than deduplicated.
    pub(crate) seq: u64,
    pub(crate) text: String,
}

impl Spoken {
    /// The live region AccessKit announces. Its macOS, Windows and AT-SPI
    /// adapters announce a live node that appears or whose value changes, so
    /// the words are the node's value, and also its label for the adapters that
    /// read one.
    pub(crate) fn node(&self) -> Node {
        let mut node = Node::new(Role::Status);
        node.set_live(Live::Polite);
        node.set_label(self.text.as_str());
        node.set_value(self.text.as_str());
        node
    }

    /// Adds what was said as a child of the terminal's node, beside its rows.
    pub(crate) fn expose(&self, builder: &mut A11ySubtreeBuilder) {
        let id = builder.synthetic_node_id(("spoken", self.seq));
        builder.push_child(id, self.node());
    }
}

/// The words for one row of terminal output: trimmed, and cut to
/// [`MAX_CHARS`] characters. `None` when the row holds nothing to say.
pub(crate) fn spoken(line: &str) -> Option<String> {
    let line = line.trim();
    if line.is_empty() {
        return None;
    }
    Some(line.chars().take(MAX_CHARS).collect())
}

/// When the terminal's output is announced.
#[derive(Default)]
pub(crate) struct Speech {
    /// The surface revision not yet announced, and when it last changed.
    waiting: Option<(u64, Instant)>,
    /// The revision already announced, so the redraw it causes is not read as
    /// new output.
    announced: Option<u64>,
    current: Option<Spoken>,
    seq: u64,
    /// When a bell was last said, so a burst says one thing.
    last_bell: Option<Instant>,
}

impl Speech {
    /// Notes the surface revision on screen. True when it is output the
    /// announcements have not accounted for, which is when the window arms a
    /// wake-up [`QUIET`] from now.
    pub(crate) fn output(&mut self, revision: u64, now: Instant) -> bool {
        if self.announced == Some(revision) {
            return false;
        }
        match self.waiting.as_mut() {
            Some((waiting, since)) if *waiting == revision => false,
            Some((waiting, since)) => {
                *waiting = revision;
                *since = now;
                true
            }
            None => {
                self.waiting = Some((revision, now));
                true
            }
        }
    }

    /// Whether the output has been quiet for [`QUIET`] since it last changed.
    pub(crate) fn due(&self, now: Instant) -> bool {
        self.waiting
            .is_some_and(|(_, since)| now.saturating_duration_since(since) >= QUIET)
    }

    /// Announces the output that settled. `text` is what to say, and `None`
    /// when the output left nothing worth reading.
    pub(crate) fn settled(&mut self, text: Option<String>) {
        let Some((revision, _)) = self.waiting.take() else {
            return;
        };
        self.announced = Some(revision);
        if let Some(text) = text {
            self.say(text);
        }
    }

    /// Announces a bell, which is the program asking to be noticed rather than
    /// saying anything of its own. True when one was said: a burst within
    /// [`BELL_INTERVAL`] of the last is dropped.
    pub(crate) fn bell(&mut self, text: String, now: Instant) -> bool {
        if self
            .last_bell
            .is_some_and(|last| now.saturating_duration_since(last) < BELL_INTERVAL)
        {
            return false;
        }
        self.last_bell = Some(now);
        self.say(text);
        true
    }

    /// What the live region holds.
    pub(crate) fn current(&self) -> Option<&Spoken> {
        self.current.as_ref()
    }

    fn say(&mut self, text: String) {
        self.seq = self.seq.wrapping_add(1);
        self.current = Some(Spoken {
            seq: self.seq,
            text,
        });
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests;
