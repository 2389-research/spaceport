//! One Rex device's runtime below GPUI: the connection record every event
//! carries, the operation ledger each device keeps, the bounded handoff a
//! roster reaches the window on, the curve a lost device is opened again on,
//! and the stream pools every device shares.
//!
//! This is the runtime side of [#1046](https://github.com/2389-research/spaceport/issues/1046)
//! acting on the shared interfaces in `docs/spaceport/docs/11-rex-runtime-interfaces.md`.
//! The window renders what this crate hands it and compares generations; it
//! never mints one, and nothing here holds a window, a socket or a message.
//!
//! What stays in `spaceport-gpui` for now: `rex::Monitor` as a window's view of
//! one record, the input and screen channels, and the window's executor loop
//! that awaits its tick and drives the retry supervisor here (`supervisor`).
//! Supervision without a window is
//! [#1047](https://github.com/2389-research/spaceport/issues/1047)'s.

// keep-sorted start
pub mod budget;
pub mod device;
pub mod epoch;
mod error;
pub mod operation;
pub mod recovery;
pub mod registry;
pub mod session;
pub mod subscription;
pub mod supervisor;
pub mod terminal;
// keep-sorted end

pub use error::{Error, Result};
