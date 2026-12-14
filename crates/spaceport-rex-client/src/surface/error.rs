// ABOUTME: Describe failures decoding the initial snapshot or Rex stream controls.
// ABOUTME: Keep terminal contents and connection secrets out of diagnostics.
pub type Result<T> = std::result::Result<T, Error>;
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    #[error("Rex snapshot checksum mismatch")]
    Checksum,
    #[error("Rex terminal stream ended")]
    Closed,
    #[error("invalid Rex terminal stream")]
    Invalid,
    #[error("Rex terminal data exceeds the diagnostic limit")]
    Limit,
    #[error("incomplete Rex terminal stream")]
    Truncated,
    #[error("unsupported terminal snapshot state")]
    Unsupported,
    #[error("unsupported Ghostty snapshot version")]
    Version,
}
