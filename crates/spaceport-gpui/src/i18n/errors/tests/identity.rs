use super::*;
use crate::identity::error::Error;

#[test]
fn every_identity_variant_has_a_message() {
    assert_localized(&[
        Error::Duplicate {
            id: "2c274234-e054-59b9-b23f-ea0fcc19552a".into(),
            scope: "spaceport-demo".into(),
        },
        Error::Scheme {
            found: 2,
            wanted: 1,
        },
        Error::Slot {
            slot: 1536,
            slots: 1536,
        },
        Error::Taken { slot: 192 },
    ]);
}
