// ABOUTME: Say that a handoff closed, which is the only thing this crate can refuse.
// ABOUTME: Keep the window's own transport errors out of the runtime's spelling.

/// What the runtime itself cannot do: nothing here opens a socket, so the only
/// failure left is a handoff whose other half is gone.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    /// The window stopped taking from this connection, or the connection
    /// stopped publishing to it.
    #[error("the roster handoff was closed")]
    Closed,
}

pub type Result<T> = core::result::Result<T, Error>;
