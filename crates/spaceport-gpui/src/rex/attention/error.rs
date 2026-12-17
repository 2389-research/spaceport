//! What the attention inbox refuses, as kinds a caller matches.

/// A saved inbox this app cannot use, or one the disk would not take.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Invalid saved Rex attention inbox")]
    Invalid,
    #[error("Cannot read the saved Rex attention inbox: {0}")]
    Json(#[from] serde_json::Error),
    #[error("Cannot keep the Rex attention inbox: {0}")]
    State(#[from] spaceport_state_file::Error),
}
