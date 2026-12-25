// ABOUTME: Separates launcher, terminal and metadata failures from program exit codes.
// ABOUTME: Never print terminal bytes or a daemon response.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("OSC 7501 I/O failed: {0}")]
    Io(#[from] std::io::Error),
    #[error("Could not encode program status: {0}")]
    Encode(#[from] serde_json::Error),
    #[cfg(unix)]
    #[error("Run the launcher in an interactive Herdr 1 pane with its API socket")]
    Pane,
    #[cfg(unix)]
    #[error("Herdr did not acknowledge the program status metadata")]
    Refused,
}

#[cfg(unix)]
impl From<rustix::io::Errno> for Error {
    fn from(value: rustix::io::Errno) -> Self {
        Self::Io(value.into())
    }
}
