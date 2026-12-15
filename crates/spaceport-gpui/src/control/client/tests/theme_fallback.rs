//! When `theme set` saves the settings file instead of asking the app.
use super::*;
use crate::control::client::settings::not_shown;

fn rejected(code: ErrorCode) -> crate::Error {
    crate::control::Error::Rejected {
        code,
        message: String::new(),
    }
    .into()
}

fn not_running() -> crate::Error {
    crate::control::Error::Unavailable {
        path: "control.sock".into(),
        source: std::io::ErrorKind::NotFound.into(),
    }
    .into()
}

#[test]
fn a_theme_is_saved_only_where_no_window_shows_the_caller() {
    // The app is gone, so the file it writes is what applies at its next
    // start, whether or not the caller named a window.
    assert!(not_shown(&not_running(), None));
    assert!(not_shown(&not_running(), Some(9)));

    // The app runs, but no window shows the caller to apply the change to.
    for code in [ErrorCode::NoWindow, ErrorCode::WorkspaceNotFound] {
        assert!(not_shown(&rejected(code), None), "{code:?}");
        // A window the caller named is not the caller's workspace: its
        // absence is the app's answer, not a missing window.
        assert!(!not_shown(&rejected(code), Some(9)), "{code:?}");
    }

    // Any other answer refuses the change, so the caller must hear it.
    for code in [
        ErrorCode::NotFound,
        ErrorCode::Busy,
        ErrorCode::WindowBusy,
        ErrorCode::Failed,
        ErrorCode::InvalidRequest,
        ErrorCode::Timeout,
        ErrorCode::Unsupported,
    ] {
        assert!(!not_shown(&rejected(code), None), "{code:?}");
        assert!(!not_shown(&rejected(code), Some(9)), "{code:?}");
    }
}
