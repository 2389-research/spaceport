use super::*;
use crate::{Error, notification_mutes::Error as MutesError};

#[test]
fn every_variant_shows_its_display() {
    assert_verbatim(
        &[
            MutesError::Invalid,
            MutesError::Json(serde_json::from_str::<u8>("x").unwrap_err()),
        ]
        .map(Error::NotificationMutes),
    );
}
