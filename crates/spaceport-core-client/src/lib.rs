#![doc = include_str!("../README.md")]
// Tests start real processes; production code builds them with `new_command`.
#![cfg_attr(test, allow(clippy::disallowed_methods))]

mod backend;
mod connection;
mod endpoint;
mod error;
pub mod event;
pub mod frame;
pub mod hello;
mod method;
mod start;
mod stream;
pub mod wire;

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests;

#[cfg(all(test, unix))]
#[path = "../../test-support/executable.rs"]
mod test_executable;

pub use backend::{CoreBackend, CoreBatch, CoreChanges, CoreTerminal, DocumentInvalidation};
pub use connection::{Core, MAX_PUT_BYTES};
pub use endpoint::Endpoint;
pub use error::{Error, RefusalHint, Result, Violation};
pub use method::Method;
pub use start::{PROGRAM, restart, start};
pub use stream::{Attachment, Chunk, Closed, End, MAX_BUFFERED, Subscription};
