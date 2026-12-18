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
}
