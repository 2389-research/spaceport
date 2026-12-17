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
    #[error("unsupported Rex API revision {0}")]
    Incompatible(u32),
    #[error("malformed Rex observation")]
    Malformed(#[from] serde_json::Error),
    #[error("missing Rex method {0}")]
    MissingMethod(&'static str),
    #[error(transparent)]
    Replay(#[from] crate::replay::Error),
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    #[error(transparent)]
    Ssh(#[from] crate::ssh::Error),
    #[error("Rex session view revision went backwards")]
    StaleView,
    #[error("inconsistent Rex status records")]
    Status,
    #[error("Rex observation stream failed")]
    Stream(#[from] std::io::Error),
    #[cfg(feature = "terminal")]
    #[error(transparent)]
    Surface(#[from] crate::surface::Error),
    #[error("Rex observation exceeds the frame limit")]
    TooLarge,
    #[error("incomplete Rex observation")]
    Truncated,
    #[error("expected an authenticated Rex peer")]
    Untrusted,
    #[error("expected Rex server version 1.0.1")]
    Version,
}
