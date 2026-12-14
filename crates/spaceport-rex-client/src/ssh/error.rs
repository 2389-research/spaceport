// ABOUTME: Keep SSH login failures distinct from a conflicting Rex identity.
// ABOUTME: Suppress remote diagnostics and preserve underlying errors for the caller.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("expected a Rex SSH host or user@host")]
    InvalidTarget,
    #[error("Rex SSH setup expired or was cancelled")]
    SetupEnded,
    #[error("Rex SSH connection failed")]
    Stream(#[from] std::io::Error),
    #[error("Rex SSH identity does not match the login or server")]
    Identity,
    #[error("invalid Rex SSH identity")]
    InvalidPin(#[source] Box<crate::Error>),
}
