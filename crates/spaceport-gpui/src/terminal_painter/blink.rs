//! The cursor a program asked to blink (DECSCUSR 1, 3, 5): it shows and
//! hides in turns of one phase on the app's motion clock, holds solid while
//! the user types, and stays solid when reduced motion is on.

use std::time::{Duration, Instant};

/// Typing holds the cursor solid this long after the last key, so it does not
/// blink between the keys of a word.
pub(crate) const TYPE_HOLD: Duration = Duration::from_millis(500);

/// What the painter knows of a cursor that may blink: when its blink started,
/// when the user last typed, and the half it last asked the window to draw.
#[derive(Debug)]
pub(crate) struct CursorBlink {
    /// Whether the half asked for last was shown; a frame is only asked for
    /// when the half turns, so a resting cursor costs no redraws.
    asked: bool,
    /// When this cursor's blink started; its halves are measured from here.
    origin: Instant,
    /// When the user last typed into the terminal.
    typed_at: Option<Instant>,
}

impl Default for CursorBlink {
    fn default() -> Self {
        Self::new(spaceport_motion::now())
    }
}

impl CursorBlink {
    /// A cursor shown from `now`, in the first of its halves.
    pub(crate) fn new(now: Instant) -> Self {
        Self {
            asked: true,
            origin: now,
            typed_at: None,
        }
    }

    /// Records that the user typed at `now`, which holds the cursor solid.
    pub(crate) fn typed(&mut self, now: Instant) {
        self.typed_at = Some(now);
    }

    /// Whether `shape`, a DECSCUSR parameter, draws its cursor at `now`.
    /// Steady shapes, reduced motion, and typing all show it.
    pub(crate) fn shown(&self, shape: u8, now: Instant, reduced: bool) -> bool {
        !blinks(shape) || reduced || self.typing(now) || self.shown_half(now)
    }

    /// Whether `shape`'s cursor draws differently than the half last asked
    /// for, so the window must draw a frame. True at most once per turn.
    pub(crate) fn turn(&mut self, shape: u8, now: Instant, reduced: bool) -> bool {
        let shown = self.shown(shape, now, reduced);
        if shown == self.asked {
            return false;
        }
        self.asked = shown;
        true
    }

    /// Whether the blink is in its shown half at `now`.
    fn shown_half(&self, now: Instant) -> bool {
        let phase = now.saturating_duration_since(self.origin).as_millis()
            / spaceport_motion::BLINK_PHASE.as_millis();
        phase.is_multiple_of(2)
    }

    fn typing(&self, now: Instant) -> bool {
        self.typed_at
            .is_some_and(|at| now.saturating_duration_since(at) < TYPE_HOLD)
    }
}

/// Whether `shape`, a DECSCUSR parameter, asks for a blinking cursor: 1 is a
/// block, 3 an underline, and 5 a bar. 0 is the user's own shape, which the
/// app does not blink for them, and 2, 4, and 6 are the steady ones.
fn blinks(shape: u8) -> bool {
    matches!(shape, 1 | 3 | 5)
}
