// ABOUTME: Name the fixture, plan and capture failures a replay can report.
// ABOUTME: Reject private material by kind instead of echoing the recorded text.
use super::fixture::Transport;
use super::plan::Fault;

pub type Result<T> = std::result::Result<T, Error>;

/// A capture that cannot be replayed, or a fault that cannot reach its checkpoint.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("replay fault {0:?} has no frame after its checkpoint")]
    Fault(Fault),
    #[error("replay fixture format {0} is not supported")]
    Format(u8),
    #[error("replay fixture frame {index} is not a Rex {expected} message")]
    Frame {
        expected: &'static str,
        index: usize,
    },
    #[error("replay fault {0:?} cannot be injected into a frame of that direction")]
    Inapplicable(Fault),
    #[error("invalid replay fixture JSON")]
    Json(#[from] serde_json::Error),
    #[error("replay fixture names the checkpoint {0:?} more than once")]
    Named(String),
    #[error("replay capture contains {0}")]
    Private(#[from] Private),
    #[error("replay fixture records protocol {0}")]
    Protocol(String),
    #[error("replay fixture target does not belong to this capture")]
    Target,
    #[error("replay fixture exceeds the capture limit")]
    TooLarge,
    #[error("replay fixture frame {0} carries no elapsed time")]
    Untimed(usize),
    #[error("replay fixture endpoint is not a {0} address")]
    Transport(Transport),
    #[error("replay fixture names no checkpoint {0:?}")]
    Unknown(String),
}

/// Why a capture may not be replayed or committed.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum Private {
    #[error("the credential field {0}")]
    Field(&'static str),
    #[error("private key material")]
    Key,
    #[error("a {0} token")]
    Token(&'static str),
}
