use super::*;
use crate::{Error, window::wsl_drop::Error as WslDropError};

#[test]
fn every_wsl_drop_variant_shows_its_display() {
    assert_verbatim(&[WslDropError::Busy, WslDropError::TargetGone].map(Error::WslDrop));
}
