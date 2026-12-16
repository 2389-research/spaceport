//! Launch at login's failures, from `error-launch-at-login.ftl`.

use super::Localize;
use crate::{i18n::fl, launch_at_login::Error};

impl Localize for Error {
    fn localize(&self) -> String {
        #[cfg(windows)]
        match self {
            Self::NoLauncher { path } => fl!(
                "error-launch-at-login-no-launcher",
                path = path.display().to_string()
            ),
            Self::CurrentExe(_) => fl!("error-launch-at-login-current-exe"),
            Self::Registry { operation, .. } => {
                fl!("error-launch-at-login-registry", operation = *operation)
            }
        }
        #[cfg(target_os = "macos")]
        match self {
            Self::TooOld => fl!("error-launch-at-login-too-old"),
            Self::Unavailable => fl!("error-launch-at-login-unavailable"),
            Self::AddRefused { reason } => {
                fl!("error-launch-at-login-add-refused", reason = reason.clone())
            }
            Self::RemoveRefused { reason } => {
                fl!(
                    "error-launch-at-login-remove-refused",
                    reason = reason.clone()
                )
            }
        }
    }
}
