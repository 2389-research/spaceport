// ABOUTME: Preserves native updater failures and unsupported or busy states.
// ABOUTME: Keeps Sparkle and trust errors typed until the user-facing boundary.
use crate::i18n::{Localize, fl};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("An update check is already in progress.")]
    Busy,
    #[error("A compiled update feed URL is not an https address: {0}")]
    InsecureFeed(String),
    #[error("The compiled update trust configuration names no public key.")]
    MissingPublicKey,
    #[cfg(all(target_os = "macos", feature = "macos-updater"))]
    #[error(transparent)]
    Sparkle(#[from] sparkle_updater::Error),
    #[error("The compiled update trust configuration is invalid: {0}")]
    Trust(#[from] serde_json::Error),
    #[error("Updates are available only in an installed, updater-enabled macOS Spaceport release.")]
    Unsupported,
}

impl Localize for Error {
    fn localize(&self) -> String {
        match self {
            // A failed check says it was a check before the updater's words.
            Self::InsecureFeed(_) | Self::MissingPublicKey | Self::Trust(_) => {
                fl!("updates-error", error = self.to_string())
            }
            #[cfg(all(target_os = "macos", feature = "macos-updater"))]
            Self::Sparkle(_) => fl!("updates-error", error = self.to_string()),
            other => other.to_string(),
        }
    }
}
