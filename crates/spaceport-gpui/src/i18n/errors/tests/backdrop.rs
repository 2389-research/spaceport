use super::*;
use crate::{Error, backdrop};
use std::{io, path::PathBuf};

#[test]
fn every_backdrop_variant_shows_its_display() {
    let path = || PathBuf::from("/tmp/sky.png");
    assert_verbatim(
        &[
            backdrop::Error::Decode {
                path: path(),
                source: image::ImageError::IoError(io::Error::other("truncated")),
            },
            backdrop::Error::EmptyImage,
            backdrop::Error::ImagePathEncoding,
            backdrop::Error::NotAFile { path: path() },
            backdrop::Error::Opacity,
            backdrop::Error::Read {
                path: path(),
                source: io::Error::other("disk on fire"),
            },
            backdrop::Error::RelativeImage,
            backdrop::Error::TooLarge { path: path() },
        ]
        .map(Error::Backdrop),
    );
}
