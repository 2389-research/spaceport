use super::*;
use crate::{Error, window::clipboard::Error as ClipboardError};

#[test]
fn every_clipboard_variant_shows_its_display() {
    assert_verbatim(
        &[
            ClipboardError::Changed,
            ClipboardError::Encoding(String::from_utf8(vec![0xff]).unwrap_err().utf8_error()),
            ClipboardError::Process(std::io::Error::other("disk on fire")),
            ClipboardError::Size { limit: 16_777_216 },
            ClipboardError::Timeout,
            ClipboardError::Unsupported,
        ]
        .map(Error::Clipboard),
    );
}

#[cfg(target_os = "macos")]
#[test]
fn every_macos_reader_variant_shows_its_display() {
    use crate::window::clipboard::macos::Error as Native;
    use std::os::unix::process::ExitStatusExt as _;
    let errors = [
        Native::Exited(std::process::ExitStatus::from_raw(256)),
        Native::Missing("/Applications/Herdr.app/Contents/MacOS/herdr-gpui".into()),
        Native::Process(std::io::Error::other("disk on fire")),
        Native::Response,
        Native::TextEncoding,
    ]
    .map(ClipboardError::Native)
    .map(Error::Clipboard);
    assert_verbatim(&errors);
}
