// ABOUTME: Distinguish incompatible Rex replies from untrusted or incomplete reads.
// ABOUTME: Keep parser errors available without printing the server's payload.
pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("ambiguous Rex method {0}")]
    AmbiguousMethod(&'static str),
    #[error(transparent)]
    Control(#[from] crate::control::Error),
    #[error("Rex watch disconnected, last observation is stale")]
    Disconnected,
    #[error("Rex session revision history reached its limit")]
    HistoryFull,
    #[error("ambiguous or missing Rex identity")]
    Identity,
    #[error("Rex speaks API revision {0}, but Spaceport needs 31")]
    Incompatible(u32),
    #[error("malformed Rex observation")]
    Malformed(#[from] serde_json::Error),
    #[error("missing Rex method {0}")]
    MissingMethod(&'static str),
    #[error("{}", refused_revision(.0))]
    NoSharedRevision(Option<crate::Span>),
    #[cfg(test)]
    #[error(transparent)]
    Replay(#[from] crate::replay::Error),
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    #[error(transparent)]
    Ssh(#[from] crate::ssh::Error),
    #[error("inconsistent Rex resume record")]
    Resume,
    #[error("Rex session view revision went backwards")]
    StaleView,
    #[error("inconsistent Rex status records")]
    Status,
    #[error("Rex observation stream failed")]
    Stream(#[from] std::io::Error),
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    #[error(transparent)]
    Surface(#[from] crate::surface::Error),
    #[error("Rex observation exceeds the frame limit")]
    TooLarge,
    #[error("incomplete Rex observation")]
    Truncated,
    #[error("expected an authenticated Rex peer")]
    Untrusted,
}

impl Error {
    /// Retry only observation setup or reads. This never authorizes retrying a write.
    pub fn retryable_transport(&self) -> bool {
        use tungstenite::{Error as Socket, error::ProtocolError};
        match self {
            Self::Disconnected => true,
            Self::Stream(io) => transient(io),
            #[cfg(any(target_os = "macos", target_os = "linux"))]
            // An SSH child can exit before sending its pin on login or host-key refusal.
            // Only retry an explicit setup timeout. Established channels use Socket above.
            Self::Ssh(crate::ssh::Error::Stream(io)) => matches!(
                io.kind(),
                std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock
            ),
            Self::Control(crate::control::Error::Socket(error)) => match error.as_ref() {
                Socket::Io(io) => transient(io),
                Socket::ConnectionClosed
                | Socket::Protocol(ProtocolError::ResetWithoutClosingHandshake) => true,
                _ => false,
            },
            _ => false,
        }
    }
}

/// The sentence a refused handshake reads as: the revisions the server named,
/// when it sent them, and Spaceport's own revision otherwise.
fn refused_revision(speaks: &Option<crate::Span>) -> String {
    match speaks {
        Some(span) => format!(
            "this Rex server speaks API revision {} to {}, but Spaceport needs {}",
            span.low,
            span.high,
            crate::API_REVISION
        ),
        None => format!(
            "this Rex server does not speak API revision {}",
            crate::API_REVISION
        ),
    }
}

fn transient(io: &std::io::Error) -> bool {
    use std::io::ErrorKind::*;
    matches!(
        io.kind(),
        ConnectionRefused
            | ConnectionReset
            | ConnectionAborted
            | NotConnected
            | BrokenPipe
            | TimedOut
            | WouldBlock
            | UnexpectedEof
            | NetworkDown
            | NetworkUnreachable
            | HostUnreachable
    )
}
