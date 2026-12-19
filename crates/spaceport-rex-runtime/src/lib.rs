//! One Rex device's runtime below GPUI: the connection record every event
//! carries, the bounded handoff a roster reaches the window on, and the curve a
//! lost device is opened again on.
//!
//! This is the first slice of [#1046](https://github.com/2389-research/spaceport/issues/1046)
//! acting on the shared interfaces in `docs/spaceport/docs/11-rex-runtime-interfaces.md`.
//! The window renders what this crate hands it and compares generations; it
//! never mints one, and nothing here holds a window, a socket or a message.
//!
//! What stays in `spaceport-gpui` for now: `rex::Monitor` as a window's view of
//! one record, the input and screen channels, the fleet budget (`rex/budget.rs`)
//! and the executor task that waits out a backoff, which reads the curve here
//! and decides nothing itself. Supervision without a window is
//! [#1047](https://github.com/2389-research/spaceport/issues/1047)'s; the fleet
//! pools are slice 2 of #1046.

// keep-sorted start
pub mod device;
pub mod epoch;
mod error;
pub mod recovery;
pub mod registry;
pub mod session;
pub mod subscription;
// keep-sorted end

pub use error::{Error, Result};
