use super::*;
use crate::{Error, identity::error::Error as IdentityError};

#[test]
fn every_identity_variant_shows_its_display() {
    assert_verbatim(
        &[
            IdentityError::Duplicate {
                id: "2c274234-e054-59b9-b23f-ea0fcc19552a".into(),
                scope: "spaceport-demo".into(),
            },
            IdentityError::Scheme {
                found: 2,
                wanted: 1,
            },
            IdentityError::Slot {
                slot: 1536,
                slots: 1536,
            },
            IdentityError::Taken { slot: 192 },
        ]
        .map(Error::Identity),
    );
}
