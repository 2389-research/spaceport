//! Why this instance's presence key or record could not be read, signed,
//! published or withdrawn. Every source is kept; a variant never carries the
//! private key's bytes.
use spaceport_control_protocol::presence::{DirectoryError, Error as PresenceError};
use std::{io, path::PathBuf};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("The system clock cannot name a presence window")]
    Clock,
    #[error("Could not create the presence state directory {}: {source}", path.display())]
    CreateDirectory {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("The presence state file {} holds no key", path.display())]
    EmptyKeyFile { path: PathBuf },
    #[error("The presence key in {} could not be used: {source}", path.display())]
    Key {
        path: PathBuf,
        #[source]
        source: PresenceError,
    },
    #[error("Could not hold the presence publisher lock at {}: {source}", path.display())]
    Lock {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("The presence key file {} has no parent directory", path.display())]
    NoParent { path: PathBuf },
    #[error("{} is not a regular file", path.display())]
    NotFile { path: PathBuf },
    #[error("Could not read the presence key file {}: {source}", path.display())]
    Read {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("Could not {action} the presence record: {source}")]
    Record {
        action: &'static str,
        #[source]
        source: DirectoryError,
    },
    #[error("The presence record could not be signed: {0}")]
    Sign(#[from] PresenceError),
    #[error("The presence key file {} holds {len} bytes, past the {limit}-byte limit", path.display())]
    TooLong { path: PathBuf, len: u64, limit: u64 },
    #[error("Could not write the presence key file {}: {source}", path.display())]
    Write {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
}
