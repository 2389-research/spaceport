//! Notification sound failures, from `error-sound.ftl`. The audio library's
//! and the system's text stays as it is.

use crate::Error;
use spaceport_i18n::{Localize, fl};

impl Localize for Error {
    fn localize(&self) -> String {
        match self {
            Self::Cancelled => fl!("error-sound-cancelled"),
            Self::ConfigSize => fl!("error-sound-config-size"),
            Self::Decode(error) => fl!("error-sound-decode", error = error.to_string()),
            Self::Device(error) => fl!("error-sound-device", error = error.to_string()),
            Self::File { path, source } => fl!(
                "error-sound-file",
                path = path.display().to_string(),
                error = source.to_string()
            ),
            Self::FileSize => fl!("error-sound-file-size"),
            Self::Io(error) => error.to_string(),
            // The About box's own stream: a device it could not open is the
            // box's message to draw, and the box words it itself.
            Self::Music(error) => error.to_string(),
            Self::Path { path, source } => fl!(
                "error-path",
                path = path.display().to_string(),
                error = source.localize()
            ),
            Self::Stream(error) => fl!("error-sound-stream", error = error.to_string()),
            Self::Timeout => fl!("error-sound-timeout"),
            Self::Toml(error) => error.to_string(),
            // A bundled module that will not decode is a defect in the build,
            // logged where it happens; the box draws its scene without music.
            Self::Tracker(error) => error.to_string(),
        }
    }
}

#[cfg(test)]
mod tests;
