//! Why a `[session_identity]` value cannot be used.

/// One key of `[session_identity]`, as the file wrote it, that this build
/// cannot read. The text is what the person has to change.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    // keep-sorted start
    #[error("session_identity.color_mode must be \"full\", \"monochrome\" or \"tinted\", not {0}")]
    ColorMode(String),
    #[error("session_identity.enabled must be true or false, not {0}")]
    Enabled(String),
    #[error("session_identity.motion must be \"system\" or \"still\", not {0}")]
    Motion(String),
    #[error("session_identity.starting_size must be \"expanded\" or \"tab\", not {0}")]
    StartingSize(String),
    #[error("session_identity.tint must be \"theme\" or a #rgb or #rrggbb colour, not {0}")]
    Tint(String),
    #[error("session_identity.treatment must be a treatment number from 1 to 75, not {0}")]
    Treatment(String),
    // keep-sorted end
}
