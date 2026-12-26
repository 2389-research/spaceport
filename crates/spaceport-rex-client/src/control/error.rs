// ABOUTME: Classify control failures without printing private replies or handshake data.
// ABOUTME: Every failure ends this observation epoch.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Rex event backlog reached the local limit")]
    Backlog,
    #[error("Rex request was cancelled before sending")]
    Cancelled,
    #[error("Rex control response did not match the pending request")]
    Correlation,
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    #[error("Rex session creation was not confirmed")]
    CreationUnknown(#[source] Box<crate::Error>),
    #[error("Rex refused access")]
    Denied,
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    #[error("Rex session end was not confirmed")]
    EndUnknown(#[source] Box<crate::Error>),
    #[error("Rex control handshake failed")]
    Handshake,
    #[error("invalid Rex control message")]
    Invalid,
    #[error("invalid Rex control JSON")]
    Json(#[from] serde_json::Error),
    #[error("Rex observation did not settle")]
    Moving,
    #[error("Rex request failed with status {0}")]
    Refused(u16),
    #[error("Rex event order lost, last observation is stale")]
    Sequence,
    #[error("Rex control stream failed, last observation is stale")]
    Socket(#[source] Box<tungstenite::Error>),
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    #[error("Rex tab move was not confirmed")]
    TransferUnknown(#[source] Box<crate::Error>),
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    #[error("Rex no longer holds the ended session")]
    UndoExpired,
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    #[error("Rex undo was not confirmed")]
    UndoUnknown(#[source] Box<crate::Error>),
    #[error("Rex does not serve a method this client asked for")]
    Unsupported,
}

impl From<tungstenite::Error> for Error {
    fn from(source: tungstenite::Error) -> Self {
        Self::Socket(Box::new(source))
    }
}

impl Error {
    pub(super) fn is_timeout(&self) -> bool {
        use std::io::ErrorKind::{TimedOut, WouldBlock};
        matches!(self,Self::Socket(source) if matches!(source.as_ref(),tungstenite::Error::Io(io) if matches!(io.kind(),TimedOut|WouldBlock)))
    }
}
