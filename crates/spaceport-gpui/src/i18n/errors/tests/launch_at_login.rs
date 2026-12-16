//! Each platform's launch at login failures read as its own system speaks:
//! Windows's startup entry and launcher, and macOS's login item and approval.

use super::*;
use crate::launch_at_login::Error;

/// Every variant this platform can report has a message, in English and in
/// the pseudo-locale.
#[test]
fn every_launch_at_login_variant_has_a_message() {
    #[cfg(windows)]
    let errors = {
        let registry = |operation| Error::Registry {
            operation,
            source: windows_result::Error::empty(),
        };
        vec![
            Error::NoLauncher {
                path: std::path::PathBuf::from(r"C:\Program Files\Sheprd\herdr-gpui-launcher.exe"),
            },
            Error::CurrentExe(std::io::Error::other("disk on fire")),
            registry("open"),
            registry("read"),
            registry("write"),
            registry("remove"),
        ]
    };
    #[cfg(target_os = "macos")]
    let errors = vec![
        Error::TooOld,
        Error::Unavailable,
        Error::AddRefused {
            reason: "Operation not permitted".into(),
        },
        Error::RemoveRefused {
            reason: "Operation not permitted".into(),
        },
    ];
    assert_localized(&errors);
}
