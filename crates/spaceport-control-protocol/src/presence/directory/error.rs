//! Why a directory of records could not be read or written. A file that is not
//! a record is not an error: [`Poll::unreadable`](super::Poll::unreadable)
//! counts it, so one bad file never hides its peers.
use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// The directory, or one file in it, could not be created, opened, written,
    /// removed or read.
    #[error("Could not {action} {}: {source}", path.display())]
    Io {
        action: &'static str,
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    /// A peer directory could not be reached, or its answer could not be read:
    /// a dial, a stream or the answer's deadline failed. The peer is named by
    /// its transport name (an EndpointId or address), for the message alone.
    #[error("Could not {action} peer {peer}: {source}")]
    Peer {
        action: &'static str,
        peer: String,
        #[source]
        source: Box<dyn std::error::Error + Send + Sync>,
    },
}
