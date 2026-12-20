// ABOUTME: Say what the runtime itself cannot do: a closed handoff or a refused attachment.
// ABOUTME: Keep the window's own transport errors out of the runtime's spelling.

/// What the runtime itself cannot do: publish through a handoff whose other
/// half is gone, or open a terminal attachment the device's connection no
/// longer covers.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// The window stopped taking from this connection, or the connection
    /// stopped publishing to it.
    #[error("the roster handoff was closed")]
    Closed,
    /// A terminal attachment opened no stream.
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    #[error(transparent)]
    Terminal(#[from] crate::terminal::Error),
}

pub type Result<T> = core::result::Result<T, Error>;
