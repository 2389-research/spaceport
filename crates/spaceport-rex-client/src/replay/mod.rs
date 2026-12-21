// ABOUTME: Replay recorded Rex control exchanges and the failures they must survive.
// ABOUTME: Redact a capture before it is committed, and never wait on a clock.
//!
//! A fixture is one exchange with a disposable server: the text frames in wire order,
//! the identity the client verified, and the roster the server itself showed. A replay
//! serves those frames to the real control client over an in-memory stream, so a
//! timing-dependent failure becomes a deterministic test instead of a live rerun.
//!
//! A [`Plan`] names one [`Fault`] and the checkpoint it fires at. [`Plan::seeded`] draws
//! both from a fixed seed, and every [`Report`] carries the plan it ran, so a failure
//! names its own first divergence, checkpoint and seed. Nothing here waits: a step is
//! either ready or the capture has nothing more to give.
//!
//! The harness is compiled only for this crate's unit tests: the release library and
//! the command line carry neither it nor the fixtures under `tests/fixtures/replay/`.
//! See that directory's README for what a capture holds and how to commit a
//! minimized regression.

mod driver;
mod error;
mod fixture;
mod inspect;
mod peer;
mod plan;
mod sanitize;

pub use driver::{Outcome, Report, replay};
pub use error::{Error, Private};
pub use fixture::{Fixture, Transport};
pub use plan::{Fault, Plan};
pub use sanitize::sanitize;

#[cfg(test)]
mod tests;
