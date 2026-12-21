use super::*;
use crate::{Error, window::file_drop::Error as FileDropError};

#[test]
fn every_file_drop_variant_shows_its_display() {
    assert_verbatim(
        &[
            FileDropError::Control,
            FileDropError::EmptyPath,
            FileDropError::Encoding,
            FileDropError::Size,
        ]
        .map(Error::FileDrop),
    );
}
