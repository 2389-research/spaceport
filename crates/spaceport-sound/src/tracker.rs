//! The About box's tracker score, decoded in safe Rust off the UI thread.
//!
//! Each of the box's ten scenes carries one four-channel M.K. module, and the
//! kit's `reference/tracker.js` plays them in the browser preview: speed six,
//! one tempo, `C` to set a volume and `A` to slide it, and nothing else. This
//! is that player over the modules the box ships — not a general MOD player. A
//! module outside the set is refused with an [`Error`] rather than played
//! wrongly, and [`decode`] checks every byte it will later read before it
//! mixes a sample.
//!
//! One module decodes at a time, on the caller's thread. Nothing here opens an
//! audio device, reads a file or implies consent: an About box asks before it
//! plays, and playing what this returns is the caller's to do.
//!
//! # The numbers
//!
//! A row is `15 / BPM` seconds and holds six ticks, and every tick's boundary
//! is rounded from the row's absolute start, so the six do not drift over a
//! loop of a million frames. A period reads its sample at
//! `3546895 / (period × 32000)` bytes a frame, one byte a sample, smoothed by
//! `.62` of its distance to the last. The four channels pan `[.47, .53, .69,
//! .31]` — narrower than hard-panned Amiga hardware — and keep `.76` of their
//! level before `tanh(× 1.45)` reserves headroom and 128 frames fade at each
//! edge of the loop.
//!
//! The modules divide their samples into one-shots (a kick, a crash: a repeat
//! of two bytes, which never loops) and periodic tones (a repeat of sixteen or
//! thirty-two bytes from the start of the sample). Instrument fine tune is not
//! read, because the scores write none and the kit's player ignores it.

mod error;
mod mix;
mod module;
#[cfg(test)]
mod tests;

pub use error::Error;

/// The rate the ten modules are written for, and the rate they decode at.
pub const RATE: u32 = 32_000;

/// One module's loop, decoded: one sample a frame in each channel.
#[derive(Debug, Default)]
pub struct Loop {
    /// The left channel of the loop.
    pub left: Vec<f32>,
    /// The right channel of the loop.
    pub right: Vec<f32>,
}

impl Loop {
    /// The frames the loop holds, which both channels carry.
    pub fn frames(&self) -> usize {
        self.left.len()
    }
}

/// Decode one module — its bytes, header and all — to the loop it plays.
pub fn decode(bytes: &[u8]) -> Result<Loop, Error> {
    let module = module::Module::read(bytes)?;
    let (mut left, mut right) = mix::mix(&module);
    mix::shape(&mut left, &mut right);
    Ok(Loop { left, right })
}
