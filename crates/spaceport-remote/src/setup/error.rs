//! Why removing or renaming a saved device failed.

pub type Result<T, E = Error> = std::result::Result<T, E>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    // keep-sorted start
    #[error("This device is already being removed. Wait for that to finish, then try again.")]
    Busy,
    #[error(transparent)]
    Client(#[from] spaceport_client::Error),
    #[error("Device names are at most 128 bytes, without control characters.")]
    InvalidLabel,
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error("This device has no saved profile.")]
    NoProfile,
    #[error("Removing the device failed ({status}){}", if detail.is_empty() { String::new() } else { format!(": {detail}") })]
    Remove {
        status: std::process::ExitStatus,
        detail: String,
    },
    // The CLI did not answer in time, so it may have finished anyway.
    #[error(
        "Removing the device timed out. It may still finish; the device list shows whether it did."
    )]
    RemoveTimeout,
    #[error("Renaming the device failed ({status}){}", if detail.is_empty() { String::new() } else { format!(": {detail}") })]
    Rename {
        status: std::process::ExitStatus,
        detail: String,
    },
    // The CLI did not answer in time, so it may have finished anyway.
    #[error(
        "Renaming the device timed out. It may still finish; the device list shows whether it did."
    )]
    RenameTimeout,
    #[error("Saving the device timed out")]
    SetupTimeout,
    // keep-sorted end
}

impl Error {
    /// The command missed its deadline, so whether it changed the saved
    /// catalog is unknown rather than failed; a caller reconciles before it
    /// offers the edit again.
    pub fn outcome_unknown(&self) -> bool {
        matches!(self, Self::RemoveTimeout | Self::RenameTimeout)
    }
}
