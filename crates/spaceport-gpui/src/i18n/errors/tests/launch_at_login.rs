//! Each platform's launch at login failures read as its own system speaks:
//! Windows's startup entry and launcher, and macOS's login item and approval.

use super::*;
use crate::{Error, launch_at_login::Error as LoginError};

/// Every variant this platform can report shows its `Display` verbatim, in
/// every locale.
#[test]
fn every_launch_at_login_variant_shows_its_display() {
    #[cfg(windows)]
    let errors = {
        let registry = |operation| LoginError::Registry {
            operation,
            source: windows_result::Error::empty(),
        };
        vec![
            LoginError::NoLauncher {
                path: std::path::PathBuf::from(r"C:\Program Files\Sheprd\herdr-gpui-launcher.exe"),
            },
            LoginError::CurrentExe(std::io::Error::other("disk on fire")),
            registry("open"),
            registry("read"),
            registry("write"),
            registry("remove"),
        ]
    };
    #[cfg(target_os = "macos")]
    let errors = vec![
        LoginError::TooOld,
        LoginError::Unavailable,
        LoginError::AddRefused {
            reason: "Operation not permitted".into(),
        },
        LoginError::RemoveRefused {
            reason: "Operation not permitted".into(),
        },
    ];
    let errors: Vec<Error> = errors.into_iter().map(Error::LaunchAtLogin).collect();
    assert_verbatim(&errors);
}
